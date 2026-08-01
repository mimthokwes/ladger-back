import fs from "fs/promises";
import { prisma } from "#config/db.js";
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
  return prisma.document.create({ data: input });
}

export async function listDocumentsByUser(
  userId: number,
  category: string | undefined,
  page: number,
  limit: number
) {
  const skip = (page - 1) * limit;
  const where = { userId, ...(category ? { category: category as any } : {}) };

  const [items, total] = await Promise.all([
    prisma.document.findMany({
      where,
      orderBy: { uploadedAt: "desc" },
      skip,
      take: limit,
    }),
    prisma.document.count({ where }),
  ]);

  return { items, total, page, limit };
}

// Filters by userId in the query itself so one user can never fetch
// another user's document by guessing an id.
export async function getDocumentForUser(id: number, userId: number) {
  return prisma.document.findFirst({ where: { id, userId } });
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

  await prisma.document.delete({ where: { id } });
  return document;
}