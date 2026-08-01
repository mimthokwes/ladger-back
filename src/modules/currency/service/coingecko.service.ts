import { getSymbolToIdMap } from "./coingecko-symbols.service.js";

export const SUPPORTED_CURRENCIES = ["idr", "usd", "eur", "sgd"] as const;
export type SupportedCurrency = (typeof SUPPORTED_CURRENCIES)[number];

export interface CryptoPriceResult {
  symbol: string;
  price: number;
  change24h: number | null;
  currency: Uppercase<SupportedCurrency>;
  source: "coingecko";
  fetchedAt: Date;
}

interface CoinGeckoSimplePriceResponse {
  [coinId: string]: {
    [currency: string]: number;
  } & {
    [key: `${string}_24h_change`]: number;
  };
}

export async function fetchCryptoPrice(
  symbol: string,
  currency: SupportedCurrency = "usd"
): Promise<CryptoPriceResult> {
  const normalizedSymbol = symbol.toUpperCase();

  const symbolMap = await getSymbolToIdMap();
  const coinEntry = symbolMap[normalizedSymbol];

  if (!coinEntry) {
    throw new Error("CRYPTO_SYMBOL_NOT_SUPPORTED");
  }

  const coinId = coinEntry.id;
  const url = `https://api.coingecko.com/api/v3/simple/price?ids=${coinId}&vs_currencies=${currency}&include_24hr_change=true`;

  let response: Response;
  try {
    response = await fetch(url, { signal: AbortSignal.timeout(8000) });
  } catch {
    // Network-level failure (DNS, connect timeout, connection refused, etc.)
    throw new Error("CRYPTO_PRICE_FETCH_FAILED");
  }

  if (!response.ok) {
    throw new Error("CRYPTO_PRICE_FETCH_FAILED");
  }

  const data = (await response.json()) as CoinGeckoSimplePriceResponse;
  const price = data[coinId]?.[currency];
  const change24h = data[coinId]?.[`${currency}_24h_change`];

  if (typeof price !== "number") {
    throw new Error("CRYPTO_PRICE_FETCH_FAILED");
  }

  return {
    symbol: normalizedSymbol,
    price,
    change24h: typeof change24h === "number" ? change24h : null,
    currency: currency.toUpperCase() as Uppercase<SupportedCurrency>,
    source: "coingecko",
    fetchedAt: new Date(),
  };
}