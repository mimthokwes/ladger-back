import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { register, login, logout,updateProfile } from "../controller/auth.controller.js";

const router = Router();

router.post("/register", register);
router.post("/login", login);
router.patch("/profile",authenticate,updateProfile);
router.post("/logout", authenticate, logout);

export default router;