// src/modules/admin/admin.controller.ts
import { Request, Response } from "express";
import { z } from "zod";
import { updateUserByAdminSchema } from "../validation/admin.validation.js";
import { updateUserByAdmin, getAllUsers } from "../service/admin.service.js";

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
    return res.status(200).json({ user });
  } catch (err) {
    if (err instanceof Error && err.message === "USER_NOT_FOUND") {
      return res.status(404).json({ error: "User not found" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function listUsers(_req: Request, res: Response) {
  try {
    const users = await getAllUsers();
    return res.status(200).json({ users });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}