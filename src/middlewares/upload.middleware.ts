import multer from "multer";
import path from "path";
import { randomUUID } from "crypto";
import type { Request } from "express";
import { MAX_FILE_SIZE_BYTES, ALLOWED_MIME_TYPES } from "#config/storage.config.js";
import {
  buildRelativeDocumentPath,
  resolveAbsoluteDocumentPath,
  ensureDirExists,
} from "#utils/storage.util.js";

// Multer needs the destination folder to exist and the final filename decided
// before it writes the file, so both are computed here rather than in the
// controller. Requires `authenticate` to run first so req.userId is set.
const storage = multer.diskStorage({
  destination: (req: Request, file, callback) => {
    const userId = req.userId as number;
    const ext = path.extname(file.originalname);
    const storedFilename = `${randomUUID()}${ext}`;
    const relativePath = buildRelativeDocumentPath(userId, storedFilename);
    const absoluteDir = path.dirname(resolveAbsoluteDocumentPath(relativePath));

    ensureDirExists(absoluteDir);

    // Read back by the controller after upload finishes.
    (req as any).documentUpload = { storedFilename, relativePath };

    callback(null, absoluteDir);
  },
  filename: (req: Request, file, callback) => {
    const { storedFilename } = (req as any).documentUpload;
    callback(null, storedFilename);
  },
});

function fileFilter(req: Request, file: Express.Multer.File, callback: multer.FileFilterCallback) {
  if (!ALLOWED_MIME_TYPES.includes(file.mimetype)) {
    callback(new Error("UNSUPPORTED_FILE_TYPE"));
    return;
  }
  callback(null, true);
}

export const uploadDocument = multer({
  storage,
  fileFilter,
  limits: { fileSize: MAX_FILE_SIZE_BYTES },
}).single("file");