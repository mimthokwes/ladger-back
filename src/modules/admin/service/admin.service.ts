// src/modules/admin/service/admin.service.ts
import bcrypt from "bcrypt";
import os from "os";
import { prisma } from "#config/db.js";
import type { UpdateUserByAdminInput } from "../validation/admin.validation.js";

const SALT_ROUNDS = 10;

export async function getAllUsers() {
  const users = await prisma.user.findMany({
    select: {
      id: true,
      name: true,
      email: true,
      role: true,
      createdAt: true,
      updatedAt: true,
      _count: {
        select: {
          wealthCategories: true,
          instruments: true,
          documents: true,
          healthLogs: true,
        },
      },
    },
    orderBy: { createdAt: "desc" },
  });

  return users;
}

export async function getSystemStats() {
  const [
    totalUsers,
    adminCount,
    totalCategories,
    totalInstruments,
    totalTransactions,
    totalDocuments,
    docSizes,
    totalHealthProfiles,
    totalHealthLogs,
  ] = await Promise.all([
    prisma.user.count(),
    prisma.user.count({ where: { role: "admin" } }),
    prisma.wealthCategory.count(),
    prisma.instrument.count(),
    prisma.instrumentTx.count(),
    prisma.document.count(),
    prisma.document.aggregate({ _sum: { size: true } }),
    prisma.healthProfile.count(),
    prisma.healthLog.count(),
  ]);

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
      totalStorageBytes: docSizes._sum.size || 0,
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
    users,
    wealthCategories,
    wealthSnapshots,
    snapshotItems,
    monthlyCashflows,
    instruments,
    transactions,
    documents,
    healthProfiles,
    healthLogs,
    healthObligations,
  ] = await Promise.all([
    prisma.user.findMany({
      select: {
        id: true,
        name: true,
        email: true,
        passwordHash: true,
        role: true,
        createdAt: true,
        updatedAt: true,
      },
    }),
    prisma.wealthCategory.findMany(),
    prisma.wealthSnapshot.findMany(),
    prisma.snapshotItem.findMany(),
    prisma.monthlyCashflow.findMany(),
    prisma.instrument.findMany(),
    prisma.instrumentTx.findMany(),
    prisma.document.findMany(),
    prisma.healthProfile.findMany(),
    prisma.healthLog.findMany(),
    prisma.healthObligation.findMany(),
  ]);

  return {
    version: "1.0.0",
    platform: "Ladger — Personal Assistant",
    exportedAt: new Date().toISOString(),
    stats: {
      usersCount: users.length,
      wealthCategoriesCount: wealthCategories.length,
      instrumentsCount: instruments.length,
      documentsCount: documents.length,
      healthProfilesCount: healthProfiles.length,
    },
    data: {
      users,
      wealthCategories,
      wealthSnapshots,
      snapshotItems,
      monthlyCashflows,
      instruments,
      transactions,
      documents,
      healthProfiles,
      healthLogs,
      healthObligations,
    },
  };
}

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
      ...(passwordHash ? { passwordHash } : {}),
      role: input.role,
    },
    select: {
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

  const existing = await prisma.user.findUnique({ where: { id: userId } });
  if (!existing) {
    throw new Error("USER_NOT_FOUND");
  }

  await prisma.user.delete({ where: { id: userId } });
  return { id: userId, email: existing.email };
}