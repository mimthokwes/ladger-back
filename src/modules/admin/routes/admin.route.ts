// src/modules/admin/admin.route.ts
import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { requireAdmin } from "#middlewares/require-admin.middleware.js";
import { updateUserById, listUsers } from "../controller/admin.controller.js";

const router = Router();

router.get("/users", authenticate, requireAdmin, listUsers);
router.put("/users/:id", authenticate, requireAdmin, updateUserById);

export default router;