// src/modules/admin/service/admin.service.ts
import bcrypt from "bcryptjs";
import os from "os";
import { eq, desc, count, sum } from "drizzle-orm";
import { db } from "#config/db.js";
import {
  users,
  wealthCategories,
  wealthSnapshots,
  snapshotItems,
  monthlyCashflows,
  instruments,
  instrumentTx,
  documents,
  healthProfiles,
  healthLogs,
  healthObligations,
} from "#db/schema.js";
import type { UpdateUserByAdminInput } from "../validation/admin.validation.js";

const SALT_ROUNDS = 10;

export async function getAllUsers() {
  const userList = await db.query.users.findMany({
    columns: {
      id: true,
      name: true,
      email: true,
      role: true,
      createdAt: true,
      updatedAt: true,
    },
    orderBy: [desc(users.createdAt)],
    with: {
      wealthCategories: { columns: { id: true } },
      instruments: { columns: { id: true } },
      documents: { columns: { id: true } },
      healthLogs: { columns: { id: true } },
    },
  });

  return userList.map((u) => ({
    id: u.id,
    name: u.name,
    email: u.email,
    role: u.role,
    createdAt: u.createdAt,
    updatedAt: u.updatedAt,
    _count: {
      wealthCategories: u.wealthCategories.length,
      instruments: u.instruments.length,
      documents: u.documents.length,
      healthLogs: u.healthLogs.length,
    },
  }));
}

export async function getSystemStats() {
  const [
    [totalUsersRow],
    [adminCountRow],
    [totalCategoriesRow],
    [totalInstrumentsRow],
    [totalTransactionsRow],
    [totalDocumentsRow],
    [docSizesRow],
    [totalHealthProfilesRow],
    [totalHealthLogsRow],
  ] = await Promise.all([
    db.select({ value: count() }).from(users),
    db.select({ value: count() }).from(users).where(eq(users.role, "admin")),
    db.select({ value: count() }).from(wealthCategories),
    db.select({ value: count() }).from(instruments),
    db.select({ value: count() }).from(instrumentTx),
    db.select({ value: count() }).from(documents),
    db.select({ value: sum(documents.size) }).from(documents),
    db.select({ value: count() }).from(healthProfiles),
    db.select({ value: count() }).from(healthLogs),
  ]);

  const totalUsers = totalUsersRow?.value ?? 0;
  const adminCount = adminCountRow?.value ?? 0;
  const totalCategories = totalCategoriesRow?.value ?? 0;
  const totalInstruments = totalInstrumentsRow?.value ?? 0;
  const totalTransactions = totalTransactionsRow?.value ?? 0;
  const totalDocuments = totalDocumentsRow?.value ?? 0;
  const docSizesSum = Number(docSizesRow?.value ?? 0);
  const totalHealthProfiles = totalHealthProfilesRow?.value ?? 0;
  const totalHealthLogs = totalHealthLogsRow?.value ?? 0;

  return {
    users: {
      total: totalUsers,
      admins: adminCount,
      standard: totalUsers - adminCount,
    },
    platform: {
      wealthCategories: totalCategories,
      instruments: totalInstruments,
      transactions: totalTransactions,
      documents: totalDocuments,
      totalStorageBytes: docSizesSum,
      healthProfiles: totalHealthProfiles,
      healthLogs: totalHealthLogs,
    },
    system: {
      uptimeSeconds: Math.floor(process.uptime()),
      nodeVersion: process.version,
      platform: `${os.type()} ${os.release()}`,
      memoryUsageMB: Math.round(process.memoryUsage().heapUsed / 1024 / 1024),
      totalMemoryMB: Math.round(os.totalmem() / 1024 / 1024),
      freeMemoryMB: Math.round(os.freemem() / 1024 / 1024),
    },
  };
}

export async function getFullBackupData() {
  const [
    allUsers,
    allWealthCategories,
    allWealthSnapshots,
    allSnapshotItems,
    allMonthlyCashflows,
    allInstruments,
    allTransactions,
    allDocuments,
    allHealthProfiles,
    allHealthLogs,
    allHealthObligations,
  ] = await Promise.all([
    db.query.users.findMany({
      columns: {
        id: true,
        name: true,
        email: true,
        passwordHash: true,
        role: true,
        createdAt: true,
        updatedAt: true,
      },
    }),
    db.query.wealthCategories.findMany(),
    db.query.wealthSnapshots.findMany(),
    db.query.snapshotItems.findMany(),
    db.query.monthlyCashflows.findMany(),
    db.query.instruments.findMany(),
    db.query.instrumentTx.findMany(),
    db.query.documents.findMany(),
    db.query.healthProfiles.findMany(),
    db.query.healthLogs.findMany(),
    db.query.healthObligations.findMany(),
  ]);

  return {
    version: "1.0.0",
    platform: "Ladger — Personal Assistant",
    exportedAt: new Date().toISOString(),
    stats: {
      usersCount: allUsers.length,
      wealthCategoriesCount: allWealthCategories.length,
      instrumentsCount: allInstruments.length,
      documentsCount: allDocuments.length,
      healthProfilesCount: allHealthProfiles.length,
    },
    data: {
      users: allUsers,
      wealthCategories: allWealthCategories,
      wealthSnapshots: allWealthSnapshots,
      snapshotItems: allSnapshotItems,
      monthlyCashflows: allMonthlyCashflows,
      instruments: allInstruments,
      transactions: allTransactions,
      documents: allDocuments,
      healthProfiles: allHealthProfiles,
      healthLogs: allHealthLogs,
      healthObligations: allHealthObligations,
    },
  };
}

export async function updateUserByAdmin(userId: number, input: UpdateUserByAdminInput) {
  const existingUser = await db.query.users.findFirst({
    where: eq(users.id, userId),
  });

  if (!existingUser) {
    throw new Error("USER_NOT_FOUND");
  }

  const passwordHash = input.password
    ? await bcrypt.hash(input.password, SALT_ROUNDS)
    : undefined;

  const updateData: Partial<typeof users.$inferInsert> = {
    name: input.name,
    role: input.role,
  };
  if (passwordHash) {
    updateData.passwordHash = passwordHash;
  }

  await db.update(users).set(updateData).where(eq(users.id, userId));

  const user = await db.query.users.findFirst({
    where: eq(users.id, userId),
    columns: {
      id: true,
      name: true,
      email: true,
      role: true,
      createdAt: true,
      updatedAt: true,
    },
  });

  return user;
}

export async function deleteUserByAdmin(userId: number, currentAdminId: number) {
  if (userId === currentAdminId) {
    throw new Error("CANNOT_DELETE_SELF");
  }

  const existing = await db.query.users.findFirst({
    where: eq(users.id, userId),
  });
  if (!existing) {
    throw new Error("USER_NOT_FOUND");
  }

  await db.delete(users).where(eq(users.id, userId));
  return { id: userId, email: existing.email };
}