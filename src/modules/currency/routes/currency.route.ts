import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { getCryptoPrice, getStockPrice,getCryptoSymbols } from "../controller/currency.controller.js";

const router = Router();

router.get("/crypto/symbols", authenticate, getCryptoSymbols);
router.get("/crypto/:symbol", authenticate, getCryptoPrice);
router.get("/stock/:symbol", authenticate, getStockPrice);

export default router;