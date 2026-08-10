import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { getStockPrice, searchStock, resolveStock } from "../controller/stock.controller.js";

const router = Router();

// More specific paths must come before the ":symbol" catch-all
router.get("/stock/search", searchStock);
router.get("/stock/resolve", resolveStock);
router.get("/stock/:symbol", getStockPrice);

export default router;