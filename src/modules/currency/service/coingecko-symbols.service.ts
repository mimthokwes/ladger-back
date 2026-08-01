import { redis } from "#config/redis.js";

const SYMBOL_MAP_CACHE_KEY = "coingecko:symbol-map";
const THIRTY_DAYS_SECONDS = 60 * 60 * 24 * 30;
const COINS_PER_PAGE = 250;
const PAGES_TO_FETCH = 2;

interface CoinGeckoMarketCoin {
  id: string;
  symbol: string;
  name: string;
  image: string;
}

export interface CoinEntry {
  id: string;
  name: string;
  image: string;
}

async function buildSymbolToIdMap(): Promise<Record<string, CoinEntry>> {
  const map: Record<string, CoinEntry> = {};

  for (let page = 1; page <= PAGES_TO_FETCH; page++) {
    const url =
      `https://api.coingecko.com/api/v3/coins/markets` +
      `?vs_currency=usd&order=market_cap_desc&per_page=${COINS_PER_PAGE}&page=${page}`;

    const response = await fetch(url);

    if (!response.ok) {
      throw new Error("SYMBOL_MAP_FETCH_FAILED");
    }

    const coins = (await response.json()) as CoinGeckoMarketCoin[];

    for (const coin of coins) {
      const symbol = coin.symbol.toUpperCase();
      if (!map[symbol]) {
        map[symbol] = { id: coin.id, name: coin.name, image: coin.image };
      }
    }
  }

  return map;
}

export async function getSymbolToIdMap(): Promise<Record<string, CoinEntry>> {
  const cached = await redis.get(SYMBOL_MAP_CACHE_KEY);

  if (cached) {
    return JSON.parse(cached) as Record<string, CoinEntry>;
  }

  const map = await buildSymbolToIdMap();

  await redis.set(SYMBOL_MAP_CACHE_KEY, JSON.stringify(map), "EX", THIRTY_DAYS_SECONDS);

  return map;
}