// src/modules/wealth/wealth-snapshot-cron.service.ts
import { eq } from "drizzle-orm";
import { db } from "#config/db.js";
import {
  wealthCategories,
  wealthSnapshots,
  snapshotItems,
} from "#db/schema.js";

export async function runMonthlySnapshotForAllUsers(periodDate: Date) {
  const allCategories = await db.query.wealthCategories.findMany({
    columns: { userId: true },
  });

  const userIds = Array.from(new Set(allCategories.map((c) => c.userId)));

  for (const userId of userIds) {
    await createSnapshotFromCurrentAmounts(userId, periodDate);
  }
}

async function createSnapshotFromCurrentAmounts(userId: number, periodDate: Date) {
  const categories = await db.query.wealthCategories.findMany({
    where: eq(wealthCategories.userId, userId),
  });

  if (categories.length === 0) return;

  await db.transaction(async (tx) => {
    const [result] = await tx.insert(wealthSnapshots).values({
      userId,
      period: periodDate,
    });

    const snapshotId = result.insertId;

    await tx.insert(snapshotItems).values(
      categories.map((category) => ({
        snapshotId,
        categoryId: category.id,
        amount: category.currentAmount,
      }))
    );
  });
}