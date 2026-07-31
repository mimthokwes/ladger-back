import { Request, Response } from "express";
import { z } from "zod";
import { createInstrumentSchema, updateInstrumentSchema } from "../validation/instrument.validation.js";
import {
  createInstrument,
  getInstruments,
  getInstrumentById,
  updateInstrument,
  deleteInstrument,
} from "../service/instrument.service.js";

export async function create(req: Request, res: Response) {
  const userId = req.userId as number;

  const parsed = createInstrumentSchema.safeParse(req.body);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  try {
    const instrument = await createInstrument(userId, parsed.data);
    return res.status(201).json({ instrument });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function list(req: Request, res: Response) {
  const userId = req.userId as number;

  try {
    const instruments = await getInstruments(userId);
    return res.status(200).json({ instruments });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function detail(req: Request, res: Response) {
  const userId = req.userId as number;
  const instrumentId = Number(req.params.id);

  if (isNaN(instrumentId)) {
    return res.status(400).json({ error: "Invalid instrument id" });
  }

  try {
    const instrument = await getInstrumentById(userId, instrumentId);
    return res.status(200).json({ instrument });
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

export async function update(req: Request, res: Response) {
  const userId = req.userId as number;
  const instrumentId = Number(req.params.id);

  if (isNaN(instrumentId)) {
    return res.status(400).json({ error: "Invalid instrument id" });
  }

  const parsed = updateInstrumentSchema.safeParse(req.body);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  try {
    const instrument = await updateInstrument(userId, instrumentId, parsed.data);
    return res.status(200).json({ instrument });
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

export async function remove(req: Request, res: Response) {
  const userId = req.userId as number;
  const instrumentId = Number(req.params.id);

  if (isNaN(instrumentId)) {
    return res.status(400).json({ error: "Invalid instrument id" });
  }

  try {
    await deleteInstrument(userId, instrumentId);
    return res.status(204).send();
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