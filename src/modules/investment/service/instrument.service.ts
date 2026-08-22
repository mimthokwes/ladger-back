import { eq, desc } from "drizzle-orm";
import { db } from "#config/db.js";
import { instruments, type Instrument } from "#db/schema.js";
import { getOrSetCache } from "#utils/cache.js";
import { redis } from "#config/redis.js";

interface CreateInstrumentInput {
  symbol: string;
  name: string;
  type: string;
}

type UpdateInstrumentInput = Partial<CreateInstrumentInput>;

export async function createInstrument(
  userId: number,
  data: CreateInstrumentInput
): Promise<Instrument> {
  const [result] = await db.insert(instruments).values({
    userId,
    symbol: data.symbol,
    name: data.name,
    type: data.type,
  });

  const created = await db.query.instruments.findFirst({
    where: eq(instruments.id, result.insertId),
  });

  await redis.del(`investment:instruments:${userId}`);

  return created!;
}

export async function getInstruments(userId: number): Promise<Instrument[]> {
  const cacheKey = `investment:instruments:${userId}`;

  return getOrSetCache(cacheKey, 43200, async () =>
    db.query.instruments.findMany({
      where: eq(instruments.userId, userId),
      orderBy: [desc(instruments.id)],
    })
  );
}

export async function getInstrumentById(
  userId: number,
  instrumentId: number
): Promise<Instrument> {
  const instrument = await db.query.instruments.findFirst({
    where: eq(instruments.id, instrumentId),
  });

  if (!instrument) {
    throw new Error("INSTRUMENT_NOT_FOUND");
  }

  if (instrument.userId !== userId) {
    throw new Error("FORBIDDEN");
  }

  return instrument;
}

export async function updateInstrument(
  userId: number,
  instrumentId: number,
  data: UpdateInstrumentInput
): Promise<Instrument> {
  await getInstrumentById(userId, instrumentId); // ownership check

  await db
    .update(instruments)
    .set(data)
    .where(eq(instruments.id, instrumentId));

  const updated = await db.query.instruments.findFirst({
    where: eq(instruments.id, instrumentId),
  });

  await redis.del(`investment:instruments:${userId}`);

  return updated!;
}

export async function deleteInstrument(userId: number, instrumentId: number): Promise<void> {
  await getInstrumentById(userId, instrumentId); // ownership check

  await db.delete(instruments).where(eq(instruments.id, instrumentId));

  await redis.del(`investment:instruments:${userId}`);
}