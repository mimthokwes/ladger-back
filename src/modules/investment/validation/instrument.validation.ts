import { z } from "zod";

export const instrumentTypeEnum = z.enum([
  "stock",
  "crypto",
  "bond",
  "mutual_fund",
  "etf",
  "other",
]);

export const createInstrumentSchema = z.object({
  symbol: z
    .string()
    .trim()
    .min(1, "Symbol is required")
    .max(20, "Symbol must be at most 20 characters"),
  name: z
    .string()
    .trim()
    .min(1, "Name is required")
    .max(100, "Name must be at most 100 characters"),
  type: instrumentTypeEnum,
});

export const updateInstrumentSchema = createInstrumentSchema.partial();