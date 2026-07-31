import { prisma } from "#config/db.js"; // sesuaikan alias/path prisma kamu
import type { Instrument } from "@prisma/client";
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
  const instrument = await prisma.instrument.create({
    data: {
      userId,
      symbol: data.symbol,
      name: data.name,
      type: data.type,
    },
  });

  await redis.del(`investment:instruments:${userId}`);

  return instrument;
}

export async function getInstruments(userId: number): Promise<Instrument[]> {
  const cacheKey = `investment:instruments:${userId}`;

  return getOrSetCache(cacheKey, 43200, async () =>
    prisma.instrument.findMany({
      where: { userId },
      orderBy: { id: "desc" },
    })
  );
  //   return prisma.instrument.findMany({
  //   where: { userId },
  //   orderBy: { id: "desc" },
  // });
}

export async function getInstrumentById(
  userId: number,
  instrumentId: number
): Promise<Instrument> {
  const instrument = await prisma.instrument.findUnique({
    where: { id: instrumentId },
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

  const instrument = await prisma.instrument.update({
    where: { id: instrumentId },
    data,
  });

  await redis.del(`investment:instruments:${userId}`);

  return instrument;
}

export async function deleteInstrument(userId: number, instrumentId: number): Promise<void> {
  await getInstrumentById(userId, instrumentId); // ownership check

  await prisma.instrument.delete({
    where: { id: instrumentId },
  });

  await redis.del(`investment:instruments:${userId}`);
}