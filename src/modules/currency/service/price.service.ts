import { redis } from "#config/redis.js";
// import { getOrSetCache } from "#utils/cache.js";
import {
  fetchCryptoPrice,
  type CryptoPriceResult,
  type SupportedCurrency,
} from "./coingecko.service.js";
import { fetchStockPrice, type StockPriceResult } from "./yahoo.service.js";

const ONE_DAY_SECONDS = 60 * 60 * 2;

export type PriceType = "crypto" | "stock";
export type PriceResult = CryptoPriceResult | StockPriceResult;

function priceCacheKey(
  type: PriceType,
  symbol: string,
  currency: string,
): string {
  return `price:current:${type}:${symbol.toUpperCase()}:${currency.toLowerCase()}`;
}

export async function refreshPrice(
  type: PriceType,
  symbol: string,
  currency: SupportedCurrency = "idr",
): Promise<PriceResult> {
  // Stock prices always come in IDR (IDX-listed only) — currency choice only applies to crypto.
  const cachedPrice = await redis.get(priceCacheKey(type, symbol, currency));

  let result;
  if (cachedPrice) {
    // console.log("REDIS RUNNING!!!")
    return JSON.parse(cachedPrice) as PriceResult;
  } else {
    const result1: PriceResult =
      type === "crypto"
        ? await fetchCryptoPrice(symbol, currency)
        : await fetchStockPrice(symbol);

    // console.log("system running !!!")
    result = result1;
  }

  // console.log("result :",result);
  const cacheKey = priceCacheKey(
    type,
    symbol,
    type === "crypto" ? currency : "idr",
  );
  // console.log("cachekey :", cacheKey);

  await redis.set(cacheKey, JSON.stringify(result), "EX", ONE_DAY_SECONDS);
  // console.log(result)

  return result;
}

