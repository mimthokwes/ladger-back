// src/scripts/seed.ts
import bcrypt from "bcryptjs";
import { eq } from "drizzle-orm";
import { db, pool } from "../config/db.js";
import { users } from "../db/schema.js";
import dotenv from "dotenv";

dotenv.config({ quiet: true });

const SALT_ROUNDS = 12;

async function main() {
  const adminEmail = process.env.ADMIN_SEED_EMAIL;
  const adminPassword = process.env.ADMIN_SEED_PASSWORD;
  const adminName = process.env.ADMIN_SEED_NAME ?? "Admin";

  if (!adminEmail || !adminPassword) {
    throw new Error(
      "ADMIN_SEED_EMAIL dan ADMIN_SEED_PASSWORD wajib di-set di environment sebelum menjalankan seeder."
    );
  }

  if (adminPassword.length < 8) {
    throw new Error("ADMIN_SEED_PASSWORD minimal 8 karakter.");
  }

  const passwordHash = await bcrypt.hash(adminPassword, SALT_ROUNDS);

  const existing = await db.query.users.findFirst({
    where: eq(users.email, adminEmail),
  });

  let adminId: number;

  if (existing) {
    await db
      .update(users)
      .set({
        name: adminName,
        passwordHash,
        role: "admin",
      })
      .where(eq(users.id, existing.id));
    adminId = existing.id;
  } else {
    const [result] = await db.insert(users).values({
      name: adminName,
      email: adminEmail,
      passwordHash,
      role: "admin",
    });
    adminId = result.insertId;
  }

  console.log(`✅ Admin user ready: ${adminEmail} (id: ${adminId})`);
}

main()
  .catch((e) => {
    console.error("❌ Seeder gagal:", e);
    process.exit(1);
  })
  .finally(async () => {
    await pool.end();
  });
