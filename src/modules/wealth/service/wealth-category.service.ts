// src/modules/wealth/wealth-category.service.ts
import { prisma } from "#config/db.js";
import type { CreateCategoryInput, UpdateCategoryInput } from "../validation/wealth-category.validation.js";
import { getOrSetCache } from "#utils/cache.js";
import { redis } from "#config/redis.js";

function categoriesCacheKey(userId: number): string {
  return `wealth:categories:${userId}`;
}

export async function createCategory(userId: number, input: CreateCategoryInput) {
  const category = await prisma.wealthCategory.create({
    data: {
      userId,
      name: input.name,
      type: input.type,
      sortOrder: input.sortOrder,
    },
  });

  await redis.del(categoriesCacheKey(userId));

  return category;
}

export async function getCategories(userId: number) {
  return getOrSetCache(categoriesCacheKey(userId), 43200, () =>
    prisma.wealthCategory.findMany({
      where: { userId },
      orderBy: { sortOrder: "asc" },
    })
  );
}

export async function updateCategory(userId: number, categoryId: number, input: UpdateCategoryInput) {
  const existing = await prisma.wealthCategory.findUnique({ where: { id: categoryId } });

  if (!existing) {
    throw new Error("CATEGORY_NOT_FOUND");
  }

  if (existing.userId !== userId) {
    throw new Error("FORBIDDEN");
  }

  const category = await prisma.wealthCategory.update({
    where: { id: categoryId },
    data: {
      name: input.name,
      type: input.type,
      sortOrder: input.sortOrder,
    },
  });

  await redis.del(categoriesCacheKey(userId));

  return category;
}

export async function updateCategoryAmount(userId: number, categoryId: number, amount: number) {
  const existing = await prisma.wealthCategory.findUnique({ where: { id: categoryId } });

  if (!existing) {
    throw new Error("CATEGORY_NOT_FOUND");
  }
  if (existing.userId !== userId) {
    throw new Error("FORBIDDEN");
  }

  const category = await prisma.wealthCategory.update({
    where: { id: categoryId },
    data: { currentAmount: amount },
  });

  await redis.del(categoriesCacheKey(userId));

  return category;
}

export async function deleteCategory(userId: number, categoryId: number) {
  const existing = await prisma.wealthCategory.findUnique({ where: { id: categoryId } });

  if (!existing) {
    throw new Error("CATEGORY_NOT_FOUND");
  }

  if (existing.userId !== userId) {
    throw new Error("FORBIDDEN");
  }

  await prisma.wealthCategory.delete({ where: { id: categoryId } });

  await redis.del(categoriesCacheKey(userId));
}