// src/modules/wealth/wealth-snapshot-cron.service.ts
import { prisma } from "#config/db.js";

export async function runMonthlySnapshotForAllUsers(periodDate: Date) {
  const userIds = await prisma.wealthCategory.findMany({
    select: { userId: true },
    distinct: ["userId"],
  });

  for (const { userId } of userIds) {
    await createSnapshotFromCurrentAmounts(userId, periodDate);
  }
}

async function createSnapshotFromCurrentAmounts(userId: number, periodDate: Date) {
  const categories = await prisma.wealthCategory.findMany({ where: { userId } });

  if (categories.length === 0) return;

  await prisma.wealthSnapshot.create({
    data: {
      userId,
      period: periodDate,
      items: {
        create: categories.map((category) => ({
          categoryId: category.id,
          amount: category.currentAmount,
        })),
      },
    },
  });
}