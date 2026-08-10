import type { Request, Response } from "express";
import { z } from "zod";
import {
  createDocumentSchema,
  listDocumentsQuerySchema,
  documentIdParamSchema,
} from "../validation/documents.validation.js";
import {
  createDocument,
  listDocumentsByUser,
  getDocumentForUser,
  deleteDocumentForUser,
} from "../service/documents.service.js";
import { resolveAbsoluteDocumentPath } from "#utils/storage.util.js";
import { encryptFileInPlace, readDecryptedFile } from "#utils/crypto.util.js";

export async function uploadDocument(req: Request, res: Response) {
  if (!req.file) {
    return res.status(400).json({ error: "No file uploaded" });
  }

  const parsed = createDocumentSchema.safeParse(req.body);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  const userId = req.userId as number;
  const { storedFilename, relativePath } = (req as any).documentUpload;
  const absolutePath = resolveAbsoluteDocumentPath(relativePath);

  try {
    // Encrypt file on disk at-rest using AES-256-GCM
    await encryptFileInPlace(absolutePath);

    const document = await createDocument({
      ...parsed.data,
      userId,
      originalFilename: req.file.originalname,
      storedFilename,
      filePath: relativePath,
      mimeType: req.file.mimetype,
      size: req.file.size,
    });

    return res.status(201).json({ document });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function listDocuments(req: Request, res: Response) {
  const parsed = listDocumentsQuerySchema.safeParse(req.query);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  const userId = req.userId as number;
  const { category, page, limit } = parsed.data;

  try {
    const result = await listDocumentsByUser(userId, category, page, limit);
    return res.status(200).json(result);
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function getDocument(req: Request, res: Response) {
  const parsedParams = documentIdParamSchema.safeParse(req.params);
  if (!parsedParams.success) {
    return res.status(400).json({ error: z.treeifyError(parsedParams.error) });
  }

  const userId = req.userId as number;

  try {
    const document = await getDocumentForUser(parsedParams.data.id, userId);
    if (!document) {
      return res.status(404).json({ error: "Document not found" });
    }
    return res.status(200).json({ document });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function downloadDocument(req: Request, res: Response) {
  const parsedParams = documentIdParamSchema.safeParse(req.params);
  if (!parsedParams.success) {
    return res.status(400).json({ error: z.treeifyError(parsedParams.error) });
  }

  const userId = req.userId as number;

  try {
    const document = await getDocumentForUser(parsedParams.data.id, userId);
    if (!document) {
      return res.status(404).json({ error: "Document not found" });
    }

    const absolutePath = resolveAbsoluteDocumentPath(document.filePath);
    const decryptedBuffer = await readDecryptedFile(absolutePath);

    res.setHeader(
      "Content-Disposition",
      `attachment; filename="${encodeURIComponent(document.originalFilename)}"`
    );
    res.setHeader("Content-Type", document.mimeType || "application/octet-stream");
    res.setHeader("Content-Length", decryptedBuffer.length);

    return res.send(decryptedBuffer);
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function deleteDocument(req: Request, res: Response) {
  const parsedParams = documentIdParamSchema.safeParse(req.params);
  if (!parsedParams.success) {
    return res.status(400).json({ error: z.treeifyError(parsedParams.error) });
  }

  const userId = req.userId as number;

  try {
    await deleteDocumentForUser(parsedParams.data.id, userId);
    return res.status(200).json({ message: "Document deleted" });
  } catch (err) {
    if (err instanceof Error && err.message === "DOCUMENT_NOT_FOUND") {
      return res.status(404).json({ error: "Document not found" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}