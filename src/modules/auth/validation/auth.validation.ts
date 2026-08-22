import { z } from "zod";

export const registerSchema = z.object({
  name: z.string().min(2).max(255),
  email: z.string().email().max(255),
  password: z.string().min(8).max(72), // 72 = batas aman bcrypt
});

export const loginSchema = z.object({
  email: z.string().email(),
  password: z.string().min(1),
});

export const updateSchema = z
  .object({
    name: z.string().min(2).max(255).optional(),
    password: z.string().min(8).max(72).optional(),
  })
  .refine((data) => data.name !== undefined || data.password !== undefined, {
    message: "At least one of name or password must be provided",
  });


export const googleAuthSchema = z.object({
  credential: z.string().optional(),
  token: z.string().optional(),
  email: z.string().email().optional(),
  name: z.string().optional(),
});

export type RegisterInput = z.infer<typeof registerSchema>;
export type LoginInput = z.infer<typeof loginSchema>;
export type UpdateUserInput = z.infer<typeof updateSchema>;
export type GoogleAuthInput = z.infer<typeof googleAuthSchema>;