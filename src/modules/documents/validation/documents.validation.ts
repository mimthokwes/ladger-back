import { z } from "zod";

export const documentCategorySchema = z.enum(["FINANCIAL", "PERSONAL", "INVESTMENT", "OTHER"]);

export const createDocumentSchema = z.object({
  title: z.string().min(1).max(255),
  description: z.string().max(2000).optional(),
  category: documentCategorySchema,
});

export const listDocumentsQuerySchema = z.object({
  category: documentCategorySchema.optional(),
  page: z.coerce.number().int().min(1).optional().default(1),
  limit: z.coerce.number().int().min(1).max(100).optional().default(20),
});

export const documentIdParamSchema = z.object({
  id: z.coerce.number().int().positive(),
});

export type CreateDocumentInput = z.infer<typeof createDocumentSchema>;
export type ListDocumentsQuery = z.infer<typeof listDocumentsQuerySchema>;