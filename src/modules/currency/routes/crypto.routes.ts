import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { getCryptoPrice, getCryptoSymbols } from "../controller/crypto.controller.js";

const router = Router();

router.get("/crypto/symbols", authenticate, getCryptoSymbols);
router.get("/crypto/:symbol", authenticate, getCryptoPrice);

export default router;