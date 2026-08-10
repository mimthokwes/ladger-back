// src/modules/health/routes/health.routes.ts
import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import {
  getHealthProfile,
  updateHealthProfile,
  getHealthLogs,
  createHealthLog,
  deleteHealthLog,
  getHealthObligations,
  createHealthObligation,
  updateHealthObligation,
  toggleHealthObligation,
  deleteHealthObligation,
} from "../controllers/health.controller.js";

const router = Router();

router.use(authenticate);

// Profile
router.get("/profile", getHealthProfile);
router.put("/profile", updateHealthProfile);

// Logs (Riwayat Timbangan & BMI)
router.get("/logs", getHealthLogs);
router.post("/logs", createHealthLog);
router.delete("/logs/:id", deleteHealthLog);

// Obligations & Habits Checklist
router.get("/obligations", getHealthObligations);
router.post("/obligations", createHealthObligation);
router.put("/obligations/:id", updateHealthObligation);
router.patch("/obligations/:id/toggle", toggleHealthObligation);
router.delete("/obligations/:id", deleteHealthObligation);

export default router;
