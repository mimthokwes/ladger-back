import {Redis} from "ioredis";

// Singleton — satu koneksi dipakai di seluruh app, sama seperti pola prisma client kamu
export const redis = new Redis(process.env.REDIS_URL as string);

redis.on("connect", () => {
  console.log("✅ Redis connected");
});

redis.on("error", (err) => {
  console.error("Redis error:", err);
});