import { redis } from "#config/redis.js";

/**
 * Cache-aside helper: try cache first, fall back to fetcher, then populate cache.
 * @param key Redis key
 * @param ttlSeconds how long the cached value stays valid
 * @param fetcher function that queries the actual data source (e.g. Prisma) on cache miss
 */
export async function getOrSetCache<T>(
  key: string,
  ttlSeconds: number,
  fetcher: () => Promise<T>
): Promise<T> {
  const cached = await redis.get(key);

  if (cached) {
    return JSON.parse(cached) as T;
  }

  const fresh = await fetcher();

  await redis.set(key, JSON.stringify(fresh), "EX", ttlSeconds);
  console.log("REDIS RUNNING!!!")

  return fresh;
}