// src/modules/wealth/wealth.route.ts
import { Router } from "express";
import snapshotRoutes from "./wealth-snapshot.route.js";
import categoryRoutes from "./wealth-category.route.js";

const router = Router();

router.use(snapshotRoutes);
router.use(categoryRoutes);

export default router;