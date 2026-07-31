import { z } from "zod";

export const categoryTypes = ["cash", "investment", "property", "receivable", "liability"] as const;

export const createCategorySchema = z.object({
  name: z.string().min(1),
  type: z.enum(categoryTypes),
  sortOrder: z.number().int().nonnegative(),
});

export const updateCategorySchema = z.object({
  name: z.string().min(1).optional(),
  type: z.enum(categoryTypes).optional(),
  sortOrder: z.number().int().nonnegative().optional(),
});

export const updateAmountSchema = z.object({
  amount: z.number().nonnegative(),
});

export type CategoryType = (typeof categoryTypes)[number];
export type CreateCategoryInput = z.infer<typeof createCategorySchema>;
export type UpdateCategoryInput = z.infer<typeof updateCategorySchema>;
export type UpdateAmountInput = z.infer<typeof updateAmountSchema>;