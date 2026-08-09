import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { getStockPrice, searchStock, resolveStock } from "../controller/stock.controller.js";

const router = Router();

// More specific paths must come before the ":symbol" catch-all
router.get("/stock/search", authenticate, searchStock);
router.get("/stock/resolve", authenticate, resolveStock);
router.get("/stock/:symbol", authenticate, getStockPrice);

export default router;