import { eq, desc, inArray } from "drizzle-orm";
import { db } from "#config/db.js";
import {
  instrumentTx,
  instruments,
  type InstrumentTx,
  type TxType,
} from "#db/schema.js";
import { getInstrumentById } from "./instrument.service.js";
import { getOrSetCache } from "#utils/cache.js";
import { redis } from "#config/redis.js";

interface CreateInstrumentTxInput {
  type: TxType;
  quantity: number;
  price: number;
  fee: number;
  transactionDate: Date;
  notes?: string;
}

type UpdateInstrumentTxInput = Partial<CreateInstrumentTxInput>;

function transactionsCacheKey(instrumentId: number): string {
  return `investment:transactions:${instrumentId}`;
}

export async function createInstrumentTx(
  userId: number,
  instrumentId: number,
  data: CreateInstrumentTxInput
): Promise<InstrumentTx> {
  await getInstrumentById(userId, instrumentId); // ownership check via parent instrument

  const [result] = await db.insert(instrumentTx).values({
    instrumentId,
    type: data.type,
    quantity: String(data.quantity),
    price: String(data.price),
    fee: String(data.fee),
    transactionDate: data.transactionDate,
    notes: data.notes || null,
  });

  const tx = await db.query.instrumentTx.findFirst({
    where: eq(instrumentTx.id, result.insertId),
  });

  await redis.del(transactionsCacheKey(instrumentId));

  return tx!;
}

export async function getInstrumentTxs(
  userId: number,
  instrumentId: number
): Promise<InstrumentTx[]> {
  await getInstrumentById(userId, instrumentId); // ownership check via parent instrument

  return getOrSetCache(transactionsCacheKey(instrumentId), 43200, () =>
    db.query.instrumentTx.findMany({
      where: eq(instrumentTx.instrumentId, instrumentId),
      orderBy: [desc(instrumentTx.transactionDate)],
    })
  );
}

export async function getInstrumentTxById(
  userId: number,
  txId: number
): Promise<InstrumentTx & { instrument: typeof instruments.$inferSelect }> {
  const tx = await db.query.instrumentTx.findFirst({
    where: eq(instrumentTx.id, txId),
    with: {
      instrument: true,
    },
  });

  if (!tx) {
    throw new Error("TRANSACTION_NOT_FOUND");
  }

  if (tx.instrument.userId !== userId) {
    throw new Error("FORBIDDEN");
  }

  return tx;
}

export async function updateInstrumentTx(
  userId: number,
  txId: number,
  data: UpdateInstrumentTxInput
): Promise<InstrumentTx> {
  const existingTx = await getInstrumentTxById(userId, txId); // ownership check

  const updateData: Partial<typeof instrumentTx.$inferInsert> = {};
  if (data.type !== undefined) updateData.type = data.type;
  if (data.quantity !== undefined) updateData.quantity = String(data.quantity);
  if (data.price !== undefined) updateData.price = String(data.price);
  if (data.fee !== undefined) updateData.fee = String(data.fee);
  if (data.transactionDate !== undefined) updateData.transactionDate = data.transactionDate;
  if (data.notes !== undefined) updateData.notes = data.notes;

  if (Object.keys(updateData).length > 0) {
    await db
      .update(instrumentTx)
      .set(updateData)
      .where(eq(instrumentTx.id, txId));
  }

  const tx = await db.query.instrumentTx.findFirst({
    where: eq(instrumentTx.id, txId),
  });

  await redis.del(transactionsCacheKey(existingTx.instrumentId));

  return tx!;
}

export async function deleteInstrumentTx(userId: number, txId: number): Promise<void> {
  const existingTx = await getInstrumentTxById(userId, txId); // ownership check

  await db.delete(instrumentTx).where(eq(instrumentTx.id, txId));

  await redis.del(transactionsCacheKey(existingTx.instrumentId));
}

export async function getRecentUserTransactions(userId: number, limit = 20) {
  const userInstruments = await db.query.instruments.findMany({
    where: eq(instruments.userId, userId),
    columns: { id: true },
  });

  const instrumentIds = userInstruments.map((i) => i.id);
  if (instrumentIds.length === 0) return [];

  return db.query.instrumentTx.findMany({
    where: inArray(instrumentTx.instrumentId, instrumentIds),
    with: {
      instrument: true,
    },
    orderBy: [desc(instrumentTx.transactionDate)],
    limit,
  });
}