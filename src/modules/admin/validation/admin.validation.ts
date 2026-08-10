// src/modules/admin/validation/admin.validation.ts
import { z } from "zod";

export const updateUserByAdminSchema = z.object({
  name: z.string().min(1).optional(),
  password: z.string().min(6).optional(),
  role: z.enum(["user", "admin"]).optional(),
});

export type UpdateUserByAdminInput = z.infer<typeof updateUserByAdminSchema>;