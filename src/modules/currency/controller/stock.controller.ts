import { Request, Response } from "express";
import { refreshPrice, resolveStockPrice } from "../service/price.service.js";
import { searchStockSymbol } from "../service/yahoo.service.js";

export async function getStockPrice(req: Request, res: Response) {
  const symbol = Array.isArray(req.params.symbol) ? req.params.symbol[0] : req.params.symbol;

  try {
    const price = await refreshPrice("stock", symbol);
    return res.status(200).json({ price });
  } catch (err) {
    if (err instanceof Error && err.message === "STOCK_PRICE_FETCH_FAILED") {
      return res
        .status(502)
        .json({ error: `Failed to fetch price for '${symbol}' from Yahoo Finance` });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

/**
 * GET /stock/search?q=Toyota
 * Returns raw search matches — use this if the frontend always wants
 * to show a dropdown, even when there's only one match.
 */
export async function searchStock(req: Request, res: Response) {
  const query = typeof req.query.q === "string" ? req.query.q : undefined;

  if (!query) {
    return res.status(400).json({ error: "Query parameter 'q' is required" });
  }

  try {
    const matches = await searchStockSymbol(query);
    return res.status(200).json({ matches });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

/**
 * GET /stock/resolve?q=Toyota
 * Search by name and auto-fetch the price if there's exactly one match.
 * If there are multiple matches, returns them without a price so the
 * frontend can prompt the user to choose an exchange.
 */
export async function resolveStock(req: Request, res: Response) {
  const query = typeof req.query.q === "string" ? req.query.q : undefined;

  if (!query) {
    return res.status(400).json({ error: "Query parameter 'q' is required" });
  }

  try {
    const { matches, result } = await resolveStockPrice(query);

    if (matches.length === 0) {
      return res.status(404).json({ error: "STOCK_NOT_FOUND" });
    }

    return res.status(200).json({ matches, price: result });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}