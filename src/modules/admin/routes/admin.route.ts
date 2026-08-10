// src/modules/admin/routes/admin.route.ts
import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { requireAdmin } from "#middlewares/require-admin.middleware.js";
import {
  listUsers,
  getStats,
  downloadBackup,
  updateUserById,
  deleteUser,
} from "../controller/admin.controller.js";

const router = Router();

// All admin routes require authentication and admin role
router.use(authenticate, requireAdmin);

router.get("/stats", getStats);
router.get("/backup", downloadBackup);
router.get("/users", listUsers);
router.put("/users/:id", updateUserById);
router.delete("/users/:id", deleteUser);

export default router;