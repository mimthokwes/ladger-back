// src/modules/investment/route/investment.route.ts
import { Router } from "express";
import instrumentTxRoutes from "./instrument-tx.routes.js";
import instrumentRoutes from "./instrument.routes.js";

const router = Router();

router.use(instrumentTxRoutes);
router.use(instrumentRoutes);

export default router;