// src/validation/wealth-snapshot.validation.ts
import { z } from "zod";

export const createSnapshotSchema = z.object({
  period: z.string().date(), // format "YYYY-MM-DD"
  items: z
    .array(
      z.object({
        categoryId: z.number().int().positive(),
        amount: z.number().nonnegative(),
      })
    )
    .min(1, "At least one item is required"),
});

export type CreateSnapshotInput = z.infer<typeof createSnapshotSchema>;