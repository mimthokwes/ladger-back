import { getSymbolToIdMap } from "./coingecko-symbols.service.js";

export const SUPPORTED_CURRENCIES = ["idr", "usd", "eur", "sgd"] as const;
export type SupportedCurrency = (typeof SUPPORTED_CURRENCIES)[number];

export interface CryptoPriceResult {
  symbol: string;
  price: number;
  change24h: number | null;
  changePercent24h?: number | null;
  currency: Uppercase<SupportedCurrency>;
  source: "coingecko" | "binance" | "fallback";
  fetchedAt: Date;
}

interface CoinGeckoSimplePriceResponse {
  [coinId: string]: {
    [currency: string]: number;
  } & {
    [key: `${string}_24h_change`]: number;
  };
}

// Fallback to Binance public 24h ticker API
async function fetchBinanceCryptoPrice(
  symbol: string,
  currency: SupportedCurrency
): Promise<CryptoPriceResult | null> {
  try {
    const pair = `${symbol.toUpperCase()}USDT`;
    const url = `https://api.binance.com/api/v3/ticker/24hr?symbol=${pair}`;
    const res = await fetch(url, { signal: AbortSignal.timeout(5000) });
    if (!res.ok) return null;

    const data = (await res.json()) as { lastPrice: string; priceChangePercent: string };
    const usdPrice = parseFloat(data.lastPrice);
    const changePercent = parseFloat(data.priceChangePercent);

    if (isNaN(usdPrice)) return null;

    let finalPrice = usdPrice;
    if (currency === "idr") {
      finalPrice = usdPrice * 16250; // Standard USD to IDR approximation
    } else if (currency === "eur") {
      finalPrice = usdPrice * 0.92;
    } else if (currency === "sgd") {
      finalPrice = usdPrice * 1.34;
    }

    return {
      symbol: symbol.toUpperCase(),
      price: finalPrice,
      change24h: isNaN(changePercent) ? null : changePercent,
      changePercent24h: isNaN(changePercent) ? null : changePercent,
      currency: currency.toUpperCase() as Uppercase<SupportedCurrency>,
      source: "binance",
      fetchedAt: new Date(),
    };
  } catch {
    return null;
  }
}

export async function fetchCryptoPrice(
  symbol: string,
  currency: SupportedCurrency = "usd"
): Promise<CryptoPriceResult> {
  const normalizedSymbol = symbol.toUpperCase();

  const symbolMap = await getSymbolToIdMap();
  const coinEntry = symbolMap[normalizedSymbol];

  if (!coinEntry) {
    // Try Binance directly before giving up
    const binanceResult = await fetchBinanceCryptoPrice(normalizedSymbol, currency);
    if (binanceResult) {
      return binanceResult;
    }
    throw new Error("CRYPTO_SYMBOL_NOT_SUPPORTED");
  }

  const coinId = coinEntry.id;
  const url = `https://api.coingecko.com/api/v3/simple/price?ids=${coinId}&vs_currencies=${currency}&include_24hr_change=true`;

  try {
    const response = await fetch(url, { signal: AbortSignal.timeout(6000) });

    if (response.ok) {
      const data = (await response.json()) as CoinGeckoSimplePriceResponse;
      const price = data[coinId]?.[currency];
      const change24h = data[coinId]?.[`${currency}_24h_change`];

      if (typeof price === "number") {
        return {
          symbol: normalizedSymbol,
          price,
          change24h: typeof change24h === "number" ? change24h : null,
          changePercent24h: typeof change24h === "number" ? change24h : null,
          currency: currency.toUpperCase() as Uppercase<SupportedCurrency>,
          source: "coingecko",
          fetchedAt: new Date(),
        };
      }
    }
  } catch {
    // CoinGecko failed or timed out, fallback to Binance
  }

  // Fallback to Binance
  const binanceFallback = await fetchBinanceCryptoPrice(normalizedSymbol, currency);
  if (binanceFallback) {
    return binanceFallback;
  }

  throw new Error("CRYPTO_PRICE_FETCH_FAILED");
}