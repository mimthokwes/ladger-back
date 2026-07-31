// src/modules/wealth/wealth-snapshot.route.ts
import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { create, list, detail, remove } from "../controller/wealth-snapshot.controller.js";

const router = Router();

router.post("/snapshots", authenticate, create);
router.get("/snapshots", authenticate, list);
router.get("/snapshots/:id", authenticate, detail);
router.delete("/snapshots/:id", authenticate, remove);

export default router;