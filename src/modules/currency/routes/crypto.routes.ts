import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { getCryptoPrice, getCryptoSymbols } from "../controller/crypto.controller.js";

const router = Router();

router.get("/crypto/symbols", getCryptoSymbols);
router.get("/crypto/:symbol", getCryptoPrice);

export default router;