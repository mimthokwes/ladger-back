// src/modules/admin/admin.service.ts
import bcrypt from "bcrypt";
import { prisma } from "#config/db.js";
import type { UpdateUserByAdminInput } from "../validation/admin.validation.js";

const SALT_ROUNDS = 10;

export async function updateUserByAdmin(userId: number, input: UpdateUserByAdminInput) {
  const existingUser = await prisma.user.findUnique({ where: { id: userId } });

  if (!existingUser) {
    throw new Error("USER_NOT_FOUND");
  }

  const passwordHash = input.password
    ? await bcrypt.hash(input.password, SALT_ROUNDS)
    : undefined;

  const user = await prisma.user.update({
    where: { id: userId },
    data: {
      name: input.name,
      passwordHash,
      role: input.role,
    },
  });

  return { user: { id: user.id, name: user.name, email: user.email, role: user.role } };
}

export async function getAllUsers() {
  const users = await prisma.user.findMany({
    select: {
      id: true,
      name: true,
      email: true,
      role: true,
    },
  });
  return users;
}