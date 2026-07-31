import { z } from "zod";

export const createInstrumentTxSchema = z.object({
  type: z.enum(["buy", "sell"]),
  quantity: z.coerce.number().positive("Quantity must be greater than 0"),
  price: z.coerce.number().nonnegative("Price cannot be negative"),
  fee: z.coerce.number().nonnegative("Fee cannot be negative").default(0),
  transactionDate: z.coerce.date(),
  notes: z.string().trim().max(1000, "Notes must be at most 1000 characters").optional(),
});

export const updateInstrumentTxSchema = createInstrumentTxSchema.partial();