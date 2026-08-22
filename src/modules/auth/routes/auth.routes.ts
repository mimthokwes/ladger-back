import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { register, login, googleAuth, logout, updateProfile, getMe } from "../controller/auth.controller.js";

const router = Router();

router.post("/register", register);
router.post("/login", login);
router.post("/google", googleAuth);
router.get("/me", authenticate, getMe);
router.patch("/profile", authenticate, updateProfile);
router.post("/logout", authenticate, logout);

export default router;