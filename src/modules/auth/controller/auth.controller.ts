import type { Request, Response } from "express";
import { z } from "zod";
import {
  registerSchema,
  loginSchema,
  updateSchema,
} from "../validation/auth.validation.js";
import {
  registerUser,
  loginUser,
  loginWithGoogle,
  updateUser,
  getMeService,
} from "../service/auth.service.js";

const COOKIE_OPTIONS = {
  httpOnly: true,
  secure: process.env.NODE_ENV === "production",
  sameSite: "strict" as const,
  maxAge: 7 * 24 * 60 * 60 * 1000, // 7 days, keep in sync with JWT_EXPIRES_IN
};

export async function register(req: Request, res: Response) {
  const parsed = registerSchema.safeParse(req.body);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  try {
    const { user, token } = await registerUser(parsed.data);
    res.cookie("token-ledger", token, COOKIE_OPTIONS);
    return res.status(201).json({ user });
  } catch (err) {
    if (err instanceof Error && err.message === "EMAIL_ALREADY_USED") {
      return res.status(409).json({ error: "Email is already registered" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function login(req: Request, res: Response) {
  const parsed = loginSchema.safeParse(req.body);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  try {
    const { user, token } = await loginUser(parsed.data);
    res.cookie("token-ledger", token, COOKIE_OPTIONS);
    return res.status(200).json({ user });
  } catch (err) {
    if (err instanceof Error && err.message === "INVALID_CREDENTIALS") {
      return res.status(401).json({ error: "Invalid email or password" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function googleAuth(req: Request, res: Response) {
  try {
    const { user, token } = await loginWithGoogle(req.body);
    res.cookie("token-ledger", token, COOKIE_OPTIONS);
    return res.status(200).json({ user });
  } catch (err) {
    console.error("Google login error:", err);
    return res.status(400).json({ error: "Gagal memverifikasi akun Google." });
  }
}

export async function getMe(req: Request, res: Response) {
  const userId = req.userId as number;

  try {
    const user = await getMeService(userId);

    if (!user) {
      return res.status(404).json({ error: "User not found" });
    }

    res.set("Cache-Control", "no-cache");
    return res.status(200).json({ user });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function updateProfile(req: Request, res: Response) {
  const userId = req.userId as number;

  const parsed = updateSchema.safeParse(req.body);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  try {
    const user = await updateUser(userId, parsed.data);
    return res.status(200).json({ user });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}
export async function logout(_req: Request, res: Response) {
  res.clearCookie("token-ledger", COOKIE_OPTIONS);
  return res.status(200).json({ message: "Logged out" });
}
