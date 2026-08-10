import YahooFinance from "yahoo-finance2";

const yahooFinance = new YahooFinance({ suppressNotices: ["yahooSurvey"] });
const LOGO_DEV_TOKEN = process.env.LOGO_DEV_PUBLISHABLE_KEY;

interface YahooQuoteResult {
  regularMarketPrice?: number;
  regularMarketChange?: number;
  regularMarketChangePercent?: number;
  currency?: string;
  [key: string]: unknown;
}

export interface StockSearchResult {
  symbol: string;
  name: string;
  exchange: string;
  type: string;
}

export interface StockPriceResult {
  symbol: string;
  resolvedTicker: string; // actual ticker used to fetch the quote, e.g. "AAPL" or "BBCA.JK"
  name?: string;
  exchange?: string;
  price: number;
  change24h: number | null;
  changePercent24h: number | null;
  logoUrl: string | null;
  currency: string; // dynamic, read from Yahoo's response
  source: "yahoo";
  fetchedAt: Date;
}

async function fetchLogoUrl(ticker: string): Promise<string | null> {
  if (!LOGO_DEV_TOKEN) return null;
  try {
    const summary = await yahooFinance.quoteSummary(ticker, {
      modules: ["assetProfile"],
    });
    const website = summary.assetProfile?.website;
    if (!website) return null;
    const domain = new URL(website).hostname.replace(/^www\./, "");
    return `https://img.logo.dev/${domain}?token=${LOGO_DEV_TOKEN}&format=png&size=128`;
  } catch {
    // Not fatal — just return null if profile fetch fails
    return null;
  }
}

async function tryQuote(ticker: string): Promise<YahooQuoteResult | null> {
  try {
    const quote = (await yahooFinance.quote(ticker)) as YahooQuoteResult;
    if (typeof quote.regularMarketPrice !== "number") return null;
    return quote;
  } catch {
    return null;
  }
}

/**
 * Search for a stock symbol by company name or partial ticker.
 * Useful when the user only knows the company name (e.g. "Toyota")
 * and not the exact ticker (e.g. "7203.T").
 */
export async function searchStockSymbol(query: string): Promise<StockSearchResult[]> {
  try {
    const result = await yahooFinance.search(query);

    return result.quotes
      .filter((q) => "symbol" in q && (q as any).symbol)
      .map((q) => {
        const item = q as unknown as Record<string, unknown>;

        const symbol = String(item.symbol ?? "");
        const name = String(item.shortname ?? item.longname ?? symbol);
        const exchange = String(item.exchange ?? "GLOBAL");
        const type = String(item.quoteType ?? "ASSET");

        return { symbol, name, exchange, type };
      });
  } catch (err) {
    console.error("searchStockSymbol error:", err);
    return [];
  }
}

/**
 * Resolution strategy for a raw symbol string:
 * 1. If it already has an exchange suffix (e.g. "7203.T", "BBCA.JK", "BTC-USD"), use it as-is.
 * 2. Otherwise, try it as a global ticker first (e.g. "AAPL", "TSLA").
 * 3. If that fails, try it as crypto on Yahoo ("BTC-USD", "ETH-USD").
 * 4. If that fails, fall back to the Indonesian exchange by appending ".JK".
 */
export async function fetchStockPrice(symbol: string): Promise<StockPriceResult> {
  const normalizedSymbol = symbol.toUpperCase();
  const alreadyHasSuffix = normalizedSymbol.includes(".") || normalizedSymbol.includes("-");

  let resolvedTicker = normalizedSymbol;
  let quote: YahooQuoteResult | null = null;

  if (alreadyHasSuffix) {
    quote = await tryQuote(normalizedSymbol);
  } else {
    // 1. Try global stock ticker
    quote = await tryQuote(normalizedSymbol);

    // 2. Try crypto ticker with -USD
    if (!quote) {
      const cryptoTicker = `${normalizedSymbol}-USD`;
      quote = await tryQuote(cryptoTicker);
      if (quote) {
        resolvedTicker = cryptoTicker;
      }
    }

    // 3. Try Indonesian Stock Exchange ticker with .JK
    if (!quote) {
      const jkTicker = `${normalizedSymbol}.JK`;
      quote = await tryQuote(jkTicker);
      if (quote) {
        resolvedTicker = jkTicker;
      }
    }
  }

  if (!quote) {
    throw new Error("STOCK_PRICE_FETCH_FAILED");
  }

  const logoUrl = await fetchLogoUrl(resolvedTicker);

  return {
    symbol: normalizedSymbol,
    resolvedTicker,
    name: (quote.shortName as string) ?? (quote.longName as string) ?? normalizedSymbol,
    exchange: (quote.exchange as string) ?? (resolvedTicker.endsWith(".JK") ? "IDX" : "GLOBAL"),
    price: quote.regularMarketPrice as number,
    change24h:
      typeof quote.regularMarketChange === "number" ? quote.regularMarketChange : null,
    changePercent24h:
      typeof quote.regularMarketChangePercent === "number"
        ? quote.regularMarketChangePercent
        : null,
    logoUrl,
    currency: quote.currency ?? (resolvedTicker.endsWith(".JK") ? "IDR" : "USD"),
    source: "yahoo",
    fetchedAt: new Date(),
  };
}