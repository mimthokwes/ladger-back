import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { create, list, detail, update, remove, listRecent } from "../controller/instrument-tx.controller.js";

const router = Router();

router.get("/transactions/recent", authenticate, listRecent);
router.post("/instruments/:instrumentId/transactions", authenticate, create);
router.get("/instruments/:instrumentId/transactions", authenticate, list);
router.get("/transactions/:txId", authenticate, detail);
router.patch("/transactions/:txId", authenticate, update);
router.delete("/transactions/:txId", authenticate, remove);

export default router;