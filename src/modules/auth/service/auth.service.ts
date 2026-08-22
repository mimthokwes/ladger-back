import bcrypt from "bcryptjs";
import { eq } from "drizzle-orm";
import { db } from "#config/db.js";
import { users } from "#db/schema.js";
import { signToken } from "#utils/jwt.js";
import type { RegisterInput, LoginInput, UpdateUserInput } from "../validation/auth.validation.js";

const SALT_ROUNDS = 10;

export async function registerUser(input: RegisterInput) {
  const existing = await db.query.users.findFirst({
    where: eq(users.email, input.email),
  });
  if (existing) {
    throw new Error("EMAIL_ALREADY_USED");
  }

  const passwordHash = await bcrypt.hash(input.password, SALT_ROUNDS);

  const [result] = await db.insert(users).values({
    name: input.name,
    email: input.email,
    passwordHash,
    role: "user",
  });

  const userId = result.insertId;
  const user = await db.query.users.findFirst({
    where: eq(users.id, userId),
  });

  if (!user) {
    throw new Error("USER_CREATION_FAILED");
  }

  const token = signToken({ userId: user.id, role: user.role });

  return { user: { id: user.id, name: user.name, email: user.email, role: user.role }, token };
}

export async function loginUser(input: LoginInput) {
  const user = await db.query.users.findFirst({
    where: eq(users.email, input.email),
  });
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
  const existingUser = await db.query.users.findFirst({
    where: eq(users.id, userId),
  });

  if (!existingUser) {
    throw new Error("USER_NOT_FOUND");
  }

  const passwordHash = input.password
    ? await bcrypt.hash(input.password, SALT_ROUNDS)
    : undefined;

  const updateData: Partial<typeof users.$inferInsert> = {};
  if (input.name) updateData.name = input.name;
  if (passwordHash) updateData.passwordHash = passwordHash;

  if (Object.keys(updateData).length > 0) {
    await db.update(users).set(updateData).where(eq(users.id, userId));
  }

  const updated = await db.query.users.findFirst({
    where: eq(users.id, userId),
  });

  if (!updated) {
    throw new Error("USER_NOT_FOUND");
  }

  return { user: { id: updated.id, name: updated.name, email: updated.email, role: updated.role } };
}

export async function loginWithGoogle(input: { credential?: string; token?: string; email?: string; name?: string }) {
  let email = input.email;
  let name = input.name;

  if (input.credential) {
    try {
      const response = await fetch(`https://oauth2.googleapis.com/tokeninfo?id_token=${input.credential}`);
      if (response.ok) {
        const payload = (await response.json()) as { email?: string; name?: string; email_verified?: string | boolean };
        if (payload.email) {
          email = payload.email;
          name = payload.name || name;
        }
      } else {
        // Fallback to decoding JWT token payload
        const parts = input.credential.split(".");
        if (parts.length === 3) {
          const payloadJson = Buffer.from(parts[1], "base64").toString("utf-8");
          const payload = JSON.parse(payloadJson);
          if (payload.email) {
            email = payload.email;
            name = payload.name || name;
          }
        }
      }
    } catch {
      // Fallback decoding if network fails
      const parts = input.credential.split(".");
      if (parts.length === 3) {
        const payloadJson = Buffer.from(parts[1], "base64").toString("utf-8");
        const payload = JSON.parse(payloadJson);
        if (payload.email) {
          email = payload.email;
          name = payload.name || name;
        }
      }
    }
  } else if (input.token) {
    try {
      const response = await fetch("https://www.googleapis.com/oauth2/v3/userinfo", {
        headers: { Authorization: `Bearer ${input.token}` },
      });
      if (response.ok) {
        const payload = (await response.json()) as { email?: string; name?: string };
        if (payload.email) {
          email = payload.email;
          name = payload.name || name;
        }
      }
    } catch (err) {
      console.error("Google userinfo fetch error:", err);
    }
  }

  if (!email) {
    throw new Error("INVALID_GOOGLE_TOKEN");
  }

  let user = await db.query.users.findFirst({
    where: eq(users.email, email),
  });

  if (!user) {
    const randomPassword = "G_" + Math.random().toString(36).substring(2, 15) + "_Secure!";
    const passwordHash = await bcrypt.hash(randomPassword, SALT_ROUNDS);

    const [result] = await db.insert(users).values({
      name: name || email.split("@")[0] || "Pengguna Google",
      email,
      passwordHash,
      role: "user",
    });

    user = await db.query.users.findFirst({
      where: eq(users.id, result.insertId),
    });
  }

  if (!user) {
    throw new Error("USER_NOT_FOUND");
  }

  const token = signToken({ userId: user.id, role: user.role });

  return { user: { id: user.id, name: user.name, email: user.email, role: user.role }, token };
}

export async function getMeService(userId: number) {
  const user = await db.query.users.findFirst({
    where: eq(users.id, userId),
    columns: {
      id: true,
      name: true,
      email: true,
      role: true,
    },
  });

  return user ?? null;
}