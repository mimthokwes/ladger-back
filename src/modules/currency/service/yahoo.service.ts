import YahooFinance from "yahoo-finance2";

const yahooFinance = new YahooFinance({ suppressNotices: ['yahooSurvey'] });

const LOGO_DEV_TOKEN = process.env.LOGO_DEV_PUBLISHABLE_KEY;

interface YahooQuoteResult {
  regularMarketPrice?: number;
  regularMarketChange?: number;
  regularMarketChangePercent?: number;
  [key: string]: unknown;
}

export interface StockPriceResult {
  symbol: string;
  price: number;
  change24h: number | null;
  changePercent24h: number | null;
  logoUrl: string | null;
  currency: "IDR";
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
    // Tidak fatal — cukup return null kalau gagal ambil profil
    return null;
  }
}

export async function fetchStockPrice(symbol: string): Promise<StockPriceResult> {
  const normalizedSymbol = symbol.toUpperCase();
  const ticker = normalizedSymbol.includes(".") ? normalizedSymbol : `${normalizedSymbol}.JK`;

  try {
    const quote = (await yahooFinance.quote(ticker)) as YahooQuoteResult;

    if (typeof quote.regularMarketPrice !== "number") {
      throw new Error("STOCK_PRICE_FETCH_FAILED");
    }

    const logoUrl = await fetchLogoUrl(ticker);

    return {
      symbol: normalizedSymbol,
      price: quote.regularMarketPrice,
      change24h:
        typeof quote.regularMarketChange === "number" ? quote.regularMarketChange : null,
      changePercent24h:
        typeof quote.regularMarketChangePercent === "number"
          ? quote.regularMarketChangePercent
          : null,
      logoUrl,
      currency: "IDR",
      source: "yahoo",
      fetchedAt: new Date(),
    };
  } catch {
    throw new Error("STOCK_PRICE_FETCH_FAILED");
  }
}