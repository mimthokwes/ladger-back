import { prisma } from "#config/db.js"; // sesuaikan alias/path prisma kamu
import type { InstrumentTx, TxType } from "@prisma/client";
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

  const tx = await prisma.instrumentTx.create({
    data: {
      instrumentId,
      type: data.type,
      quantity: data.quantity,
      price: data.price,
      fee: data.fee,
      transactionDate: data.transactionDate,
      notes: data.notes,
    },
  });

  await redis.del(transactionsCacheKey(instrumentId));

  return tx;
}

export async function getInstrumentTxs(
  userId: number,
  instrumentId: number
): Promise<InstrumentTx[]> {
  await getInstrumentById(userId, instrumentId); // ownership check via parent instrument

  return getOrSetCache(transactionsCacheKey(instrumentId), 43200, () =>
    prisma.instrumentTx.findMany({
      where: { instrumentId },
      orderBy: { transactionDate: "desc" },
    })
  );
}

export async function getInstrumentTxById(userId: number, txId: number): Promise<InstrumentTx> {
  const tx = await prisma.instrumentTx.findUnique({
    where: { id: txId },
    include: { instrument: true },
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

  const tx = await prisma.instrumentTx.update({
    where: { id: txId },
    data,
  });

  await redis.del(transactionsCacheKey(existingTx.instrumentId));

  return tx;
}

export async function deleteInstrumentTx(userId: number, txId: number): Promise<void> {
  const existingTx = await getInstrumentTxById(userId, txId); // ownership check

  await prisma.instrumentTx.delete({
    where: { id: txId },
  });

  await redis.del(transactionsCacheKey(existingTx.instrumentId));
}

export async function getRecentUserTransactions(userId: number, limit = 20) {
  return prisma.instrumentTx.findMany({
    where: {
      instrument: { userId },
    },
    include: {
      instrument: true,
    },
    orderBy: { transactionDate: "desc" },
    take: limit,
  });
}