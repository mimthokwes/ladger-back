import path from "path";
import os from "os";

export const STORAGE_BASE_DIR = path.join(os.homedir(), "Data");
export const DOCUMENTS_DIR = path.join(STORAGE_BASE_DIR, "documents");

export const MAX_FILE_SIZE_BYTES = 10 * 1024 * 1024; // 10MB

export const ALLOWED_MIME_TYPES = [
  "image/jpeg",
  "image/png",
  "image/webp",
  "application/pdf",
  "application/msword",
  "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
  "application/vnd.ms-excel",
  "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
];