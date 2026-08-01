import fs from "fs";
import path from "path";
import { DOCUMENTS_DIR } from "#config/storage.config.js";

// Groups files by user then by upload month, e.g. 12/2026-08/<uuid>.pdf
export function buildRelativeDocumentPath(userId: number, storedFilename: string): string {
  const now = new Date();
  const yearMonth = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}`;
  return path.join(String(userId), yearMonth, storedFilename);
}

export function resolveAbsoluteDocumentPath(relativePath: string): string {
  return path.join(DOCUMENTS_DIR, relativePath);
}

export function ensureDirExists(dirPath: string): void {
  if (!fs.existsSync(dirPath)) {
    fs.mkdirSync(dirPath, { recursive: true });
  }
}