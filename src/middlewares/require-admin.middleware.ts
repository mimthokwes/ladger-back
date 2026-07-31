// src/middlewares/require-admin.middleware.ts
import { Request, Response, NextFunction } from "express";
import { Role } from "@prisma/client";

export function requireAdmin(req: Request, res: Response, next: NextFunction) {
  if (req.role !== Role.admin) {
    return res.status(403).json({ error: "Admin access required" });
  }
  next();
}