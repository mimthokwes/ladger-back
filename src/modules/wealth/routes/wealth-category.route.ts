// src/modules/wealth/wealth-category.route.ts
import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { create, list, update, remove, updateAmount } from "../controller/wealth-category.controller.js";

const router = Router();

router.post("/categories", authenticate, create);
router.get("/categories", authenticate, list);
router.patch("/categories/:id", authenticate, update);
router.delete("/categories/:id", authenticate, remove);
router.patch("/categories/:id/amount", authenticate, updateAmount);

export default router;