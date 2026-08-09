import { redis } from "#config/redis.js";
import {
  fetchCryptoPrice,
  type CryptoPriceResult,
  type SupportedCurrency,
} from "./coingecko.service.js";
import {
  fetchStockPrice,
  searchStockSymbol,
  type StockPriceResult,
  type StockSearchResult,
} from "./yahoo.service.js";

const ONE_DAY_SECONDS = 60 * 60 * 2;

export type PriceType = "crypto" | "stock";
export type PriceResult = CryptoPriceResult | StockPriceResult;

function priceCacheKey(type: PriceType, symbol: string, currency: string): string {
  // Stock currency is intrinsic to the resolved ticker (IDR for .JK, USD for
  // US tickers, JPY for .T, etc.) — not a user choice like crypto — so it's
  // left out of the cache key to keep one entry per symbol regardless of
  // what currency Yahoo happens to return.
  if (type === "stock") {
    return `price:current:stock:${symbol.toUpperCase()}`;
  }
  return `price:current:crypto:${symbol.toUpperCase()}:${currency.toLowerCase()}`;
}

export async function refreshPrice(
  type: PriceType,
  symbol: string,
  currency: SupportedCurrency = "idr"
): Promise<PriceResult> {
  const cacheKey = priceCacheKey(type, symbol, currency);
  const cachedPrice = await redis.get(cacheKey);

  if (cachedPrice) {
    return JSON.parse(cachedPrice) as PriceResult;
  }

  const result: PriceResult =
    type === "crypto"
      ? await fetchCryptoPrice(symbol, currency)
      : await fetchStockPrice(symbol);

  await redis.set(cacheKey, JSON.stringify(result), "EX", ONE_DAY_SECONDS);

  return result;
}

/**
 * Resolve a stock by company name (e.g. "Toyota") instead of an exact ticker.
 * If there's exactly one match, the price is fetched (through the same cache
 * as refreshPrice) and returned directly. If there are multiple matches
 * (company listed on more than one exchange), the caller must let the user
 * pick one and then call refreshPrice("stock", chosenSymbol).
 */
export async function resolveStockPrice(query: string): Promise<{
  matches: StockSearchResult[];
  result: StockPriceResult | null;
}> {
  const matches = await searchStockSymbol(query);

  if (matches.length === 0) {
    return { matches: [], result: null };
  }

  if (matches.length === 1) {
    const result = (await refreshPrice("stock", matches[0].symbol)) as StockPriceResult;
    return { matches, result };
  }

  return { matches, result: null };
}