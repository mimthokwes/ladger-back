import { redis } from "#config/redis.js";

const SYMBOL_MAP_CACHE_KEY = "coingecko:symbol-map";
const THIRTY_DAYS_SECONDS = 60 * 60 * 24 * 30;
const COINS_PER_PAGE = 250;
const PAGES_TO_FETCH = 2;

export interface CoinEntry {
  id: string;
  name: string;
  image: string;
}

// Built-in resilient fallback map for top cryptocurrencies
const DEFAULT_COINS_MAP: Record<string, CoinEntry> = {
  BTC: { id: "bitcoin", name: "Bitcoin", image: "https://assets.coingecko.com/coins/images/1/large/bitcoin.png" },
  ETH: { id: "ethereum", name: "Ethereum", image: "https://assets.coingecko.com/coins/images/279/large/ethereum.png" },
  SOL: { id: "solana", name: "Solana", image: "https://assets.coingecko.com/coins/images/4128/large/solana.png" },
  USDT: { id: "tether", name: "Tether", image: "https://assets.coingecko.com/coins/images/325/large/Tether.png" },
  BNB: { id: "binancecoin", name: "BNB", image: "https://assets.coingecko.com/coins/images/825/large/bnb-icon2_2x.png" },
  XRP: { id: "ripple", name: "XRP", image: "https://assets.coingecko.com/coins/images/44/large/xrp-symbol-white-128.png" },
  DOGE: { id: "dogecoin", name: "Dogecoin", image: "https://assets.coingecko.com/coins/images/5/large/dogecoin.png" },
  ADA: { id: "cardano", name: "Cardano", image: "https://assets.coingecko.com/coins/images/975/large/cardano.png" },
  AVAX: { id: "avalanche-2", name: "Avalanche", image: "https://assets.coingecko.com/coins/images/12559/large/Avalanche_Circle_RedWhite_Trans.png" },
  TRX: { id: "tron", name: "TRON", image: "https://assets.coingecko.com/coins/images/1094/large/tron-logo.png" },
  LINK: { id: "chainlink", name: "Chainlink", image: "https://assets.coingecko.com/coins/images/877/large/chainlink-new-logo.png" },
  DOT: { id: "polkadot", name: "Polkadot", image: "https://assets.coingecko.com/coins/images/12171/large/polkadot.png" },
  MATIC: { id: "matic-network", name: "Polygon", image: "https://assets.coingecko.com/coins/images/4713/large/polygon.png" },
  POL: { id: "polygon-ecosystem-token", name: "Polygon Ecosystem Token", image: "https://assets.coingecko.com/coins/images/4713/large/polygon.png" },
  SHIB: { id: "shiba-inu", name: "Shiba Inu", image: "https://assets.coingecko.com/coins/images/11939/large/shiba.png" },
  NEAR: { id: "near", name: "NEAR Protocol", image: "https://assets.coingecko.com/coins/images/10365/large/near.png" },
  SUI: { id: "sui", name: "Sui", image: "https://assets.coingecko.com/coins/images/26375/large/sui_asset.jpeg" },
  PEPE: { id: "pepe", name: "Pepe", image: "https://assets.coingecko.com/coins/images/29850/large/pepe-token.jpeg" },
  LTC: { id: "litecoin", name: "Litecoin", image: "https://assets.coingecko.com/coins/images/2/large/litecoin.png" },
  BCH: { id: "bitcoin-cash", name: "Bitcoin Cash", image: "https://assets.coingecko.com/coins/images/780/large/bitcoin-cash-circle.png" },
  UNI: { id: "uniswap", name: "Uniswap", image: "https://assets.coingecko.com/coins/images/12504/large/uniswap-uni.png" },
  APT: { id: "aptos", name: "Aptos", image: "https://assets.coingecko.com/coins/images/26455/large/aptos_round.png" },
  ICP: { id: "internet-computer", name: "Internet Computer", image: "https://assets.coingecko.com/coins/images/14495/large/Internet_Computer_logo.png" },
  FIL: { id: "filecoin", name: "Filecoin", image: "https://assets.coingecko.com/coins/images/12817/large/filecoin.png" },
  RENDER: { id: "render-token", name: "Render", image: "https://assets.coingecko.com/coins/images/11636/large/render.png" },
  FET: { id: "fetch-ai", name: "Artificial Superintelligence Alliance", image: "https://assets.coingecko.com/coins/images/5681/large/Fetch.jpg" },
  ARB: { id: "arbitrum", name: "Arbitrum", image: "https://assets.coingecko.com/coins/images/16547/large/photo_2023-03-29_21.47.00.jpeg" },
  OP: { id: "optimism", name: "Optimism", image: "https://assets.coingecko.com/coins/images/25244/large/Optimism.png" },
  TIA: { id: "celestia", name: "Celestia", image: "https://assets.coingecko.com/coins/images/31967/large/celestia.png" },
  SEI: { id: "sei-network", name: "Sei", image: "https://assets.coingecko.com/coins/images/28205/large/Sei_Logo_-_Transparent.png" },
  KAS: { id: "kaspa", name: "Kaspa", image: "https://assets.coingecko.com/coins/images/25751/large/kaspa-icon-exchanges.png" },
};

async function buildSymbolToIdMap(): Promise<Record<string, CoinEntry>> {
  const map: Record<string, CoinEntry> = { ...DEFAULT_COINS_MAP };

  try {
    for (let page = 1; page <= PAGES_TO_FETCH; page++) {
      const url =
        `https://api.coingecko.com/api/v3/coins/markets` +
        `?vs_currency=usd&order=market_cap_desc&per_page=${COINS_PER_PAGE}&page=${page}`;

      const response = await fetch(url, { signal: AbortSignal.timeout(5000) });

      if (!response.ok) {
        break; // Keep DEFAULT_COINS_MAP on rate-limit
      }

      const coins = (await response.json()) as any[];

      for (const coin of coins) {
        if (coin.symbol) {
          const symbol = String(coin.symbol).toUpperCase();
          if (!map[symbol]) {
            map[symbol] = { id: coin.id, name: coin.name, image: coin.image };
          }
        }
      }
    }
  } catch {
    // If external call fails, continue with default map
  }

  return map;
}

export async function getSymbolToIdMap(): Promise<Record<string, CoinEntry>> {
  try {
    const cached = await redis.get(SYMBOL_MAP_CACHE_KEY);
    if (cached) {
      return JSON.parse(cached) as Record<string, CoinEntry>;
    }
  } catch {
    // Redis error fallback
  }

  const map = await buildSymbolToIdMap();

  try {
    await redis.set(SYMBOL_MAP_CACHE_KEY, JSON.stringify(map), "EX", THIRTY_DAYS_SECONDS);
  } catch {
    // Redis set error fallback
  }

  return map;
}