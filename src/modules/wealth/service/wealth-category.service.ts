// src/modules/wealth/wealth-category.service.ts
import { eq, asc } from "drizzle-orm";
import { db } from "#config/db.js";
import { wealthCategories } from "#db/schema.js";
import type { CreateCategoryInput, UpdateCategoryInput } from "../validation/wealth-category.validation.js";
import { getOrSetCache } from "#utils/cache.js";
import { redis } from "#config/redis.js";

function categoriesCacheKey(userId: number): string {
  return `wealth:categories:${userId}`;
}

export async function createCategory(userId: number, input: CreateCategoryInput) {
  const [result] = await db.insert(wealthCategories).values({
    userId,
    name: input.name,
    type: input.type,
    sortOrder: input.sortOrder,
    currentAmount: "0.00",
  });

  const category = await db.query.wealthCategories.findFirst({
    where: eq(wealthCategories.id, result.insertId),
  });

  await redis.del(categoriesCacheKey(userId));

  return category!;
}

export async function getCategories(userId: number) {
  return getOrSetCache(categoriesCacheKey(userId), 43200, () =>
    db.query.wealthCategories.findMany({
      where: eq(wealthCategories.userId, userId),
      orderBy: [asc(wealthCategories.sortOrder)],
    })
  );
}

export async function updateCategory(userId: number, categoryId: number, input: UpdateCategoryInput) {
  const existing = await db.query.wealthCategories.findFirst({
    where: eq(wealthCategories.id, categoryId),
  });

  if (!existing) {
    throw new Error("CATEGORY_NOT_FOUND");
  }

  if (existing.userId !== userId) {
    throw new Error("FORBIDDEN");
  }

  const updateData: Partial<typeof wealthCategories.$inferInsert> = {};
  if (input.name !== undefined) updateData.name = input.name;
  if (input.type !== undefined) updateData.type = input.type;
  if (input.sortOrder !== undefined) updateData.sortOrder = input.sortOrder;

  await db
    .update(wealthCategories)
    .set(updateData)
    .where(eq(wealthCategories.id, categoryId));

  const category = await db.query.wealthCategories.findFirst({
    where: eq(wealthCategories.id, categoryId),
  });

  await redis.del(categoriesCacheKey(userId));

  return category!;
}

export async function updateCategoryAmount(userId: number, categoryId: number, amount: number) {
  const existing = await db.query.wealthCategories.findFirst({
    where: eq(wealthCategories.id, categoryId),
  });

  if (!existing) {
    throw new Error("CATEGORY_NOT_FOUND");
  }
  if (existing.userId !== userId) {
    throw new Error("FORBIDDEN");
  }

  await db
    .update(wealthCategories)
    .set({ currentAmount: amount.toFixed(2) })
    .where(eq(wealthCategories.id, categoryId));

  const category = await db.query.wealthCategories.findFirst({
    where: eq(wealthCategories.id, categoryId),
  });

  await redis.del(categoriesCacheKey(userId));

  return category!;
}

export async function deleteCategory(userId: number, categoryId: number) {
  const existing = await db.query.wealthCategories.findFirst({
    where: eq(wealthCategories.id, categoryId),
  });

  if (!existing) {
    throw new Error("CATEGORY_NOT_FOUND");
  }

  if (existing.userId !== userId) {
    throw new Error("FORBIDDEN");
  }

  await db.delete(wealthCategories).where(eq(wealthCategories.id, categoryId));

  await redis.del(categoriesCacheKey(userId));
}