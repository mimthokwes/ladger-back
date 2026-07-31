// src/modules/wealth/wealth-snapshot.service.ts
import { prisma } from "#config/db.js";
import type { CreateSnapshotInput } from "../validation/wealth-snapshot.validation.js";

export async function createSnapshot(userId: number, input: CreateSnapshotInput) {
  const categoryIds = input.items.map((item) => item.categoryId);

  const categories = await prisma.wealthCategory.findMany({
    where: { id: { in: categoryIds }, userId },
  });

  if (categories.length !== categoryIds.length) {
    throw new Error("INVALID_CATEGORY");
  }

  const snapshot = await prisma.wealthSnapshot.create({
    data: {
      userId,
      period: new Date(input.period),
      items: {
        create: input.items.map((item) => ({
          categoryId: item.categoryId,
          amount: item.amount,
        })),
      },
    },
    include: {
      items: { include: { category: true } },
    },
  });

  return snapshot;
}

export async function getSnapshots(userId: number) {
  const snapshots = await prisma.wealthSnapshot.findMany({
    where: { userId },
    orderBy: { period: "desc" },
    include: {
      items: { include: { category: true } },
    },
  });

  return snapshots.map((snapshot) => ({
    ...snapshot,
    netWorth: calculateNetWorth(snapshot.items),
  }));
}

export async function getSnapshotById(userId: number, snapshotId: number) {
  const snapshot = await prisma.wealthSnapshot.findUnique({
    where: { id: snapshotId },
    include: {
      items: { include: { category: true } },
    },
  });

  if (!snapshot) {
    throw new Error("SNAPSHOT_NOT_FOUND");
  }
  if (snapshot.userId !== userId) {
    throw new Error("FORBIDDEN");
  }

  return { ...snapshot, netWorth: calculateNetWorth(snapshot.items) };
}

export async function deleteSnapshot(userId: number, snapshotId: number) {
  const existing = await prisma.wealthSnapshot.findUnique({ where: { id: snapshotId } });

  if (!existing) {
    throw new Error("SNAPSHOT_NOT_FOUND");
  }
  if (existing.userId !== userId) {
    throw new Error("FORBIDDEN");
  }

  await prisma.wealthSnapshot.delete({ where: { id: snapshotId } });
}

function calculateNetWorth(items: { amount: unknown; category: { type: string } }[]) {
  return items.reduce((total, item) => {
    const amount = Number(item.amount);
    return item.category.type === "liability" ? total - amount : total + amount;
  }, 0);
}