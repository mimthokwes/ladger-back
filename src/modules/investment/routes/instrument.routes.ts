// route/instrument.route.ts
import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { create, list, detail, update, remove } from "../controller/instrument.controller.js";

const router = Router();

router.post("/instruments", authenticate, create);
router.get("/instruments", authenticate, list);
router.get("/instruments/:id", authenticate, detail);
router.patch("/instruments/:id", authenticate, update);
router.delete("/instruments/:id", authenticate, remove);

export default router;