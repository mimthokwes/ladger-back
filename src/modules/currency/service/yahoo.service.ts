import YahooFinance from "yahoo-finance2";

const yahooFinance = new YahooFinance({ suppressNotices: ['yahooSurvey'] });

interface YahooQuoteResult {
  regularMarketPrice?: number;
  [key: string]: unknown;
}

export interface StockPriceResult {
  symbol: string;
  price: number;
  currency: "IDR";
  source: "yahoo";
  fetchedAt: Date;
}

export async function fetchStockPrice(symbol: string): Promise<StockPriceResult> {
  const normalizedSymbol = symbol.toUpperCase();
  const ticker = normalizedSymbol.includes(".") ? normalizedSymbol : `${normalizedSymbol}.JK`;

  try {
    const quote = (await yahooFinance.quote(ticker)) as YahooQuoteResult;

    if (typeof quote.regularMarketPrice !== "number") {
      throw new Error("STOCK_PRICE_FETCH_FAILED");
    }

    return {
      symbol: normalizedSymbol,
      price: quote.regularMarketPrice,
      currency: "IDR",
      source: "yahoo",
      fetchedAt: new Date(),
    };
  } catch {
    throw new Error("STOCK_PRICE_FETCH_FAILED");
  }
}