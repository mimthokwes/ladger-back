import { Request, Response } from "express";
import { refreshPrice } from "../service/price.service.js";
import { getSymbolToIdMap } from "../service/coingecko-symbols.service.js";
import { SUPPORTED_CURRENCIES, type SupportedCurrency } from "../service/coingecko.service.js";

export async function getCryptoPrice(req: Request, res: Response) {
  const symbol = Array.isArray(req.params.symbol) ? req.params.symbol[0] : req.params.symbol;
  const currencyParam = req.query.currency;
  const currency = (
    typeof currencyParam === "string" ? currencyParam.toLowerCase() : "usd"
  ) as SupportedCurrency;

  if (!SUPPORTED_CURRENCIES.includes(currency)) {
    return res.status(400).json({
      error: `Unsupported currency '${currency}'. Supported: ${SUPPORTED_CURRENCIES.join(", ")}`,
    });
  }

  try {
    const price = await refreshPrice("crypto", symbol, currency);
    return res.status(200).json({ price });
  } catch (err) {
    if (err instanceof Error && err.message === "CRYPTO_SYMBOL_NOT_SUPPORTED") {
      return res.status(400).json({ error: `Crypto symbol '${symbol}' is not supported yet` });
    }
    if (err instanceof Error && err.message === "CRYPTO_PRICE_FETCH_FAILED") {
      return res.status(502).json({ error: "Failed to fetch price from CoinGecko" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

// getStockPrice tidak berubah — stock tetap fixed IDR

export async function getStockPrice(req: Request, res: Response) {
  const symbol = Array.isArray(req.params.symbol) ? req.params.symbol[0] : req.params.symbol;

  try {
    const price = await refreshPrice("stock", symbol);

    // console.log(price)

    return res.status(200).json({ price });
  } catch (err) {
    if (err instanceof Error && err.message === "STOCK_PRICE_FETCH_FAILED") {
      return res.status(502).json({ error: `Failed to fetch price for '${symbol}' from Yahoo Finance` });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

// get symbols
export async function getCryptoSymbols(req: Request, res: Response) {
  try {
    const symbolMap = await getSymbolToIdMap();

    const symbols = Object.entries(symbolMap).map(([symbol, entry]) => ({
      symbol,
      id: entry.id,
      name: entry.name,
      image: entry.image,
    }));

    return res.status(200).json({ symbols });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}