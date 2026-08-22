import fs from "fs/promises";
import { eq, and, desc, count } from "drizzle-orm";
import { db } from "#config/db.js";
import { documents, type DocumentCategory } from "#db/schema.js";
import { resolveAbsoluteDocumentPath } from "#utils/storage.util.js";
import type { CreateDocumentInput } from "../validation/documents.validation.js";

interface CreateDocumentParams extends CreateDocumentInput {
  userId: number;
  originalFilename: string;
  storedFilename: string;
  filePath: string;
  mimeType: string;
  size: number;
}

export async function createDocument(input: CreateDocumentParams) {
  const [result] = await db.insert(documents).values({
    userId: input.userId,
    title: input.title,
    description: input.description,
    category: input.category as DocumentCategory,
    originalFilename: input.originalFilename,
    storedFilename: input.storedFilename,
    filePath: input.filePath,
    mimeType: input.mimeType,
    size: input.size,
  });

  const created = await db.query.documents.findFirst({
    where: eq(documents.id, result.insertId),
  });

  return created;
}

export async function listDocumentsByUser(
  userId: number,
  category: string | undefined,
  page: number,
  limit: number
) {
  const offset = (page - 1) * limit;
  const conditions = [eq(documents.userId, userId)];
  if (category) {
    conditions.push(eq(documents.category, category as DocumentCategory));
  }
  const whereClause = and(...conditions);

  const [items, [totalResult]] = await Promise.all([
    db.query.documents.findMany({
      where: whereClause,
      orderBy: [desc(documents.uploadedAt)],
      limit,
      offset,
    }),
    db.select({ value: count() }).from(documents).where(whereClause),
  ]);

  const total = totalResult?.value ?? 0;

  return { items, total, page, limit };
}

export async function getDocumentForUser(id: number, userId: number) {
  return db.query.documents.findFirst({
    where: and(eq(documents.id, id), eq(documents.userId, userId)),
  });
}

export async function deleteDocumentForUser(id: number, userId: number) {
  const document = await getDocumentForUser(id, userId);
  if (!document) {
    throw new Error("DOCUMENT_NOT_FOUND");
  }

  const absolutePath = resolveAbsoluteDocumentPath(document.filePath);
  await fs.unlink(absolutePath).catch(() => {
    // File already gone from disk; don't block DB cleanup on that.
  });

  await db.delete(documents).where(eq(documents.id, id));
  return document;
}