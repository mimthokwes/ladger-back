import { Request, Response } from "express";
import { z } from "zod";
import {
  createInstrumentTxSchema,
  updateInstrumentTxSchema,
} from "../validation/instrument-tx.validation.js";
import {
  createInstrumentTx,
  getInstrumentTxs,
  getInstrumentTxById,
  updateInstrumentTx,
  deleteInstrumentTx,
  getRecentUserTransactions,
} from "../service/instrument-tx.service.js";

export async function create(req: Request, res: Response) {
  const userId = req.userId as number;
  const instrumentId = Number(req.params.instrumentId);

  if (isNaN(instrumentId)) {
    return res.status(400).json({ error: "Invalid instrument id" });
  }

  const parsed = createInstrumentTxSchema.safeParse(req.body);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  try {
    const transaction = await createInstrumentTx(userId, instrumentId, parsed.data);
    return res.status(201).json({ transaction });
  } catch (err) {
    if (err instanceof Error && err.message === "INSTRUMENT_NOT_FOUND") {
      return res.status(404).json({ error: "Instrument not found" });
    }
    if (err instanceof Error && err.message === "FORBIDDEN") {
      return res.status(403).json({ error: "You don't have access to this instrument" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function list(req: Request, res: Response) {
  const userId = req.userId as number;
  const instrumentId = Number(req.params.instrumentId);

  if (isNaN(instrumentId)) {
    return res.status(400).json({ error: "Invalid instrument id" });
  }

  try {
    const transactions = await getInstrumentTxs(userId, instrumentId);
    return res.status(200).json({ transactions });
  } catch (err) {
    if (err instanceof Error && err.message === "INSTRUMENT_NOT_FOUND") {
      return res.status(404).json({ error: "Instrument not found" });
    }
    if (err instanceof Error && err.message === "FORBIDDEN") {
      return res.status(403).json({ error: "You don't have access to this instrument" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function detail(req: Request, res: Response) {
  const userId = req.userId as number;
  const txId = Number(req.params.txId);

  if (isNaN(txId)) {
    return res.status(400).json({ error: "Invalid transaction id" });
  }

  try {
    const transaction = await getInstrumentTxById(userId, txId);
    return res.status(200).json({ transaction });
  } catch (err) {
    if (err instanceof Error && err.message === "TRANSACTION_NOT_FOUND") {
      return res.status(404).json({ error: "Transaction not found" });
    }
    if (err instanceof Error && err.message === "FORBIDDEN") {
      return res.status(403).json({ error: "You don't have access to this transaction" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function update(req: Request, res: Response) {
  const userId = req.userId as number;
  const txId = Number(req.params.txId);

  if (isNaN(txId)) {
    return res.status(400).json({ error: "Invalid transaction id" });
  }

  const parsed = updateInstrumentTxSchema.safeParse(req.body);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  try {
    const transaction = await updateInstrumentTx(userId, txId, parsed.data);
    return res.status(200).json({ transaction });
  } catch (err) {
    if (err instanceof Error && err.message === "TRANSACTION_NOT_FOUND") {
      return res.status(404).json({ error: "Transaction not found" });
    }
    if (err instanceof Error && err.message === "FORBIDDEN") {
      return res.status(403).json({ error: "You don't have access to this transaction" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function remove(req: Request, res: Response) {
  const userId = req.userId as number;
  const txId = Number(req.params.txId);

  if (isNaN(txId)) {
    return res.status(400).json({ error: "Invalid transaction id" });
  }

  try {
    await deleteInstrumentTx(userId, txId);
    return res.status(204).send();
  } catch (err) {
    if (err instanceof Error && err.message === "TRANSACTION_NOT_FOUND") {
      return res.status(404).json({ error: "Transaction not found" });
    }
    if (err instanceof Error && err.message === "FORBIDDEN") {
      return res.status(403).json({ error: "You don't have access to this transaction" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function listRecent(req: Request, res: Response) {
  const userId = req.userId as number;
  try {
    const transactions = await getRecentUserTransactions(userId);
    return res.status(200).json({ transactions });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}