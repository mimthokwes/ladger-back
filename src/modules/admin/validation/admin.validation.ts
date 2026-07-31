// src/modules/admin/admin.validation.ts
import { z } from "zod";
import { Role } from "@prisma/client";

export const updateUserByAdminSchema = z.object({
  name: z.string().min(1).optional(),
  password: z.string().min(8).optional(),
  role: z.enum(Role).optional(),
});

export type UpdateUserByAdminInput = z.infer<typeof updateUserByAdminSchema>;