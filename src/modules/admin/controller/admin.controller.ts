// src/modules/admin/controller/admin.controller.ts
import { Request, Response } from "express";
import { z } from "zod";
import { updateUserByAdminSchema } from "../validation/admin.validation.js";
import {
  updateUserByAdmin,
  getAllUsers,
  getSystemStats,
  getFullBackupData,
  deleteUserByAdmin,
} from "../service/admin.service.js";

export async function listUsers(_req: Request, res: Response) {
  try {
    const users = await getAllUsers();
    return res.status(200).json({ users });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function getStats(_req: Request, res: Response) {
  try {
    const stats = await getSystemStats();
    return res.status(200).json({ stats });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function downloadBackup(_req: Request, res: Response) {
  try {
    const backupData = await getFullBackupData();
    const filename = `ladger-backup-${new Date().toISOString().split("T")[0]}.json`;

    res.setHeader("Content-Disposition", `attachment; filename="${filename}"`);
    res.setHeader("Content-Type", "application/json");

    return res.status(200).send(JSON.stringify(backupData, null, 2));
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function updateUserById(req: Request, res: Response) {
  const userId = Number(req.params.id);

  if (isNaN(userId)) {
    return res.status(400).json({ error: "Invalid user id" });
  }

  const parsed = updateUserByAdminSchema.safeParse(req.body);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  try {
    const user = await updateUserByAdmin(userId, parsed.data);
    return res.status(200).json({ message: "User updated successfully", user });
  } catch (err) {
    if (err instanceof Error && err.message === "USER_NOT_FOUND") {
      return res.status(404).json({ error: "User not found" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function deleteUser(req: Request, res: Response) {
  const userId = Number(req.params.id);
  const currentAdminId = req.userId as number;

  if (isNaN(userId)) {
    return res.status(400).json({ error: "Invalid user id" });
  }

  try {
    const result = await deleteUserByAdmin(userId, currentAdminId);
    return res.status(200).json({ message: "User deleted successfully", result });
  } catch (err) {
    if (err instanceof Error) {
      if (err.message === "CANNOT_DELETE_SELF") {
        return res.status(400).json({ error: "Tidak dapat menghapus akun admin yang sedang aktif" });
      }
      if (err.message === "USER_NOT_FOUND") {
        return res.status(404).json({ error: "User not found" });
      }
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}