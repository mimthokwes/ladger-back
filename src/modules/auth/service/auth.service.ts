import bcrypt from "bcrypt";
import { prisma } from "#config/db.js";
import { signToken } from "#utils/jwt.js";
import type { RegisterInput, LoginInput,UpdateUserInput } from "../validation/auth.validation.js";

const SALT_ROUNDS = 10;

export async function registerUser(input: RegisterInput) {
  const existing = await prisma.user.findUnique({ where: { email: input.email } });
  if (existing) {
    throw new Error("EMAIL_ALREADY_USED");
  }

  const passwordHash = await bcrypt.hash(input.password, SALT_ROUNDS);

  const user = await prisma.user.create({
    data: { 
      name: input.name,
      email: input.email,
      passwordHash,
    },
  });

  const token = signToken({ userId: user.id, role: user.role });

  return { user: { id: user.id, name: user.name, email: user.email, role: user.role }, token };
}

export async function loginUser(input: LoginInput) {
  const user = await prisma.user.findUnique({ where: { email: input.email } });
  if (!user) {
    throw new Error("INVALID_CREDENTIALS");
  }

  const isValid = await bcrypt.compare(input.password, user.passwordHash);
  if (!isValid) {
    throw new Error("INVALID_CREDENTIALS");
  }

  const token = signToken({ userId: user.id, role: user.role });

  return { user: { id: user.id, name: user.name, email: user.email, role: user.role }, token };
}

export async function updateUser(userId: number, input: UpdateUserInput) {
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
      ...(input.name ? { name: input.name } : {}),
      ...(passwordHash ? { passwordHash } : {}),
    },
  });

  return { user: { id: user.id, name: user.name, email: user.email, role: user.role } };
}

export async function getMeService(userId:number) {
  return prisma.user.findUnique({
      where: { id: userId },
      select: {
        id: true,
        name: true,
        email: true,
        role: true,
        // Never select the password field here
      },
    });
}