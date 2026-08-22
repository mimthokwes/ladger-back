// src/modules/wealth/wealth-snapshot.service.ts
import { eq, and, desc, inArray } from "drizzle-orm";
import { db } from "#config/db.js";
import {
  wealthCategories,
  wealthSnapshots,
  snapshotItems,
} from "#db/schema.js";
import type { CreateSnapshotInput } from "../validation/wealth-snapshot.validation.js";

async function getSnapshotDetailsById(snapshotId: number) {
  const [snapshot] = await db
    .select()
    .from(wealthSnapshots)
    .where(eq(wealthSnapshots.id, snapshotId));

  if (!snapshot) return null;

  const itemsWithCategories = await db
    .select({
      id: snapshotItems.id,
      snapshotId: snapshotItems.snapshotId,
      categoryId: snapshotItems.categoryId,
      amount: snapshotItems.amount,
      category: wealthCategories,
    })
    .from(snapshotItems)
    .leftJoin(wealthCategories, eq(snapshotItems.categoryId, wealthCategories.id))
    .where(eq(snapshotItems.snapshotId, snapshotId));

  const items = itemsWithCategories
    .filter((item): item is typeof item & { category: typeof wealthCategories.$inferSelect } => item.category !== null)
    .map((item) => ({
      id: item.id,
      snapshotId: item.snapshotId,
      categoryId: item.categoryId,
      amount: item.amount,
      category: item.category,
    }));

  return {
    ...snapshot,
    items,
  };
}

export async function createSnapshot(userId: number, input: CreateSnapshotInput) {
  const categoryIds = input.items.map((item) => item.categoryId);

  const categories = await db
    .select()
    .from(wealthCategories)
    .where(and(inArray(wealthCategories.id, categoryIds), eq(wealthCategories.userId, userId)));

  if (categories.length !== categoryIds.length) {
    throw new Error("INVALID_CATEGORY");
  }

  const snapshot = await db.transaction(async (tx) => {
    const [snapshotResult] = await tx.insert(wealthSnapshots).values({
      userId,
      period: new Date(input.period),
    });

    const snapshotId = snapshotResult.insertId;

    if (input.items.length > 0) {
      await tx.insert(snapshotItems).values(
        input.items.map((item) => ({
          snapshotId,
          categoryId: item.categoryId,
          amount: Number(item.amount).toFixed(2),
        }))
      );
    }

    const created = await getSnapshotDetailsById(snapshotId);
    return created;
  });

  return snapshot;
}

export async function getSnapshots(userId: number) {
  const snapshots = await db
    .select()
    .from(wealthSnapshots)
    .where(eq(wealthSnapshots.userId, userId))
    .orderBy(desc(wealthSnapshots.period));

  if (snapshots.length === 0) {
    return [];
  }

  const snapshotIds = snapshots.map((s) => s.id);

  const itemsWithCategories = await db
    .select({
      id: snapshotItems.id,
      snapshotId: snapshotItems.snapshotId,
      categoryId: snapshotItems.categoryId,
      amount: snapshotItems.amount,
      category: wealthCategories,
    })
    .from(snapshotItems)
    .leftJoin(wealthCategories, eq(snapshotItems.categoryId, wealthCategories.id))
    .where(inArray(snapshotItems.snapshotId, snapshotIds));

  const itemsBySnapshotId = new Map<
    number,
    Array<{
      id: number;
      snapshotId: number;
      categoryId: number;
      amount: string;
      category: typeof wealthCategories.$inferSelect;
    }>
  >();

  for (const item of itemsWithCategories) {
    if (!item.category) continue;
    const list = itemsBySnapshotId.get(item.snapshotId) || [];
    list.push({
      id: item.id,
      snapshotId: item.snapshotId,
      categoryId: item.categoryId,
      amount: item.amount,
      category: item.category,
    });
    itemsBySnapshotId.set(item.snapshotId, list);
  }

  return snapshots.map((snapshot) => {
    const items = itemsBySnapshotId.get(snapshot.id) || [];
    return {
      ...snapshot,
      items,
      netWorth: calculateNetWorth(items),
    };
  });
}

export async function getSnapshotById(userId: number, snapshotId: number) {
  const snapshot = await getSnapshotDetailsById(snapshotId);

  if (!snapshot) {
    throw new Error("SNAPSHOT_NOT_FOUND");
  }
  if (snapshot.userId !== userId) {
    throw new Error("FORBIDDEN");
  }

  return { ...snapshot, netWorth: calculateNetWorth(snapshot.items) };
}

export async function deleteSnapshot(userId: number, snapshotId: number) {
  const [existing] = await db
    .select()
    .from(wealthSnapshots)
    .where(eq(wealthSnapshots.id, snapshotId));

  if (!existing) {
    throw new Error("SNAPSHOT_NOT_FOUND");
  }
  if (existing.userId !== userId) {
    throw new Error("FORBIDDEN");
  }

  await db.delete(wealthSnapshots).where(eq(wealthSnapshots.id, snapshotId));
}

function calculateNetWorth(items: { amount: unknown; category: { type: string } }[]) {
  return items.reduce((total, item) => {
    const amount = Number(item.amount);
    return item.category.type === "liability" ? total - amount : total + amount;
  }, 0);
}