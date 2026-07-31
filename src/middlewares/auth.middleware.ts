// src/middlewares/auth.middleware.ts
import { Request, Response, NextFunction } from "express";
import { verifyToken } from "#utils/jwt.js";

export function authenticate(req: Request, res: Response, next: NextFunction) {
  const token = req.cookies["token-ledger"];

  if (!token) {
    return res.status(401).json({ error: "No token provided, access denied" });
  }

  try {
    const decoded = verifyToken(token);
    req.userId = decoded.userId;
    req.role = decoded.role;
    next();
  } catch (error) {
    return res.status(401).json({ error: "Invalid or expired token" });
  }
}