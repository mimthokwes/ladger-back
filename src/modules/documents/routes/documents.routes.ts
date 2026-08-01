import { Router } from "express";
import { authenticate } from "#middlewares/auth.middleware.js";
import { uploadDocument as uploadMiddleware } from "#middlewares/upload.middleware.js";
import {
  uploadDocument,
  listDocuments,
  getDocument,
  downloadDocument,
  deleteDocument,
} from "../controller/documents.controller.js";

const router = Router();

router.use(authenticate);

router.post("/", (req, res, next) => {
  uploadMiddleware(req, res, (err: any) => {
    if (err) {
      if (err.message === "UNSUPPORTED_FILE_TYPE") {
        return res.status(415).json({ error: "Unsupported file type" });
      }
      if (err.code === "LIMIT_FILE_SIZE") {
        return res.status(413).json({ error: "File too large (max 10MB)" });
      }
      console.error(err);
      return res.status(500).json({ error: "Upload failed" });
    }
    next();
  });
}, uploadDocument);

router.get("/", listDocuments);
router.get("/:id", getDocument);
router.get("/:id/download", downloadDocument);
router.delete("/:id", deleteDocument);

export default router;