// src/modules/wealth/wealth-snapshot.controller.ts
import { Request, Response } from "express";
import { z } from "zod";
import { createSnapshotSchema } from "../validation/wealth-snapshot.validation.js";
import {
  createSnapshot,
  getSnapshots,
  getSnapshotById,
  deleteSnapshot,
} from "../service/wealth-snapshot.service.js";

export async function create(req: Request, res: Response) {
  const userId = req.userId as number;

  const parsed = createSnapshotSchema.safeParse(req.body);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  try {
    const snapshot = await createSnapshot(userId, parsed.data);
    return res.status(201).json({ snapshot });
  } catch (err) {
    if (err instanceof Error && err.message === "INVALID_CATEGORY") {
      return res.status(400).json({ error: "One or more categories are invalid" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function list(req: Request, res: Response) {
  const userId = req.userId as number;

  try {
    const snapshots = await getSnapshots(userId);
    return res.status(200).json({ snapshots });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function detail(req: Request, res: Response) {
  const userId = req.userId as number;
  const snapshotId = Number(req.params.id);

  if (isNaN(snapshotId)) {
    return res.status(400).json({ error: "Invalid snapshot id" });
  }

  try {
    const snapshot = await getSnapshotById(userId, snapshotId);
    return res.status(200).json({ snapshot });
  } catch (err) {
    if (err instanceof Error && err.message === "SNAPSHOT_NOT_FOUND") {
      return res.status(404).json({ error: "Snapshot not found" });
    }
    if (err instanceof Error && err.message === "FORBIDDEN") {
      return res.status(403).json({ error: "You don't have access to this snapshot" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function remove(req: Request, res: Response) {
  const userId = req.userId as number;
  const snapshotId = Number(req.params.id);

  if (isNaN(snapshotId)) {
    return res.status(400).json({ error: "Invalid snapshot id" });
  }

  try {
    await deleteSnapshot(userId, snapshotId);
    return res.status(204).send();
  } catch (err) {
    if (err instanceof Error && err.message === "SNAPSHOT_NOT_FOUND") {
      return res.status(404).json({ error: "Snapshot not found" });
    }
    if (err instanceof Error && err.message === "FORBIDDEN") {
      return res.status(403).json({ error: "You don't have access to this snapshot" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}