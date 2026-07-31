// src/modules/wealth/wealth-category.controller.ts
import { Request, Response } from "express";
import { z } from "zod";
import { createCategorySchema, updateCategorySchema,updateAmountSchema } from "../validation/wealth-category.validation.js";
import { createCategory, getCategories, updateCategory, updateCategoryAmount, deleteCategory } from "../service/wealth-category.service.js";

export async function create(req: Request, res: Response) {
  const userId = req.userId as number;

  const parsed = createCategorySchema.safeParse(req.body);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  try {
    const category = await createCategory(userId, parsed.data);
    return res.status(201).json({ category });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function list(req: Request, res: Response) {
  const userId = req.userId as number;

  try {
    const categories = await getCategories(userId);
    return res.status(200).json({ categories });
  } catch (err) {
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function update(req: Request, res: Response) {
  const userId = req.userId as number;
  const categoryId = Number(req.params.id);

  if (isNaN(categoryId)) {
    return res.status(400).json({ error: "Invalid category id" });
  }

  const parsed = updateCategorySchema.safeParse(req.body);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  try {
    const category = await updateCategory(userId, categoryId, parsed.data);
    return res.status(200).json({ category });
  } catch (err) {
    if (err instanceof Error && err.message === "CATEGORY_NOT_FOUND") {
      return res.status(404).json({ error: "Category not found" });
    }
    if (err instanceof Error && err.message === "FORBIDDEN") {
      return res.status(403).json({ error: "You don't have access to this category" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function updateAmount(req: Request, res: Response) {
  const userId = req.userId as number;
  const categoryId = Number(req.params.id);

  if (isNaN(categoryId)) {
    return res.status(400).json({ error: "Invalid category id" });
  }

  const parsed = updateAmountSchema.safeParse(req.body);
  if (!parsed.success) {
    return res.status(400).json({ error: z.treeifyError(parsed.error) });
  }

  try {
    const category = await updateCategoryAmount(userId, categoryId, parsed.data.amount);
    return res.status(200).json({ category });
  } catch (err) {
    if (err instanceof Error && err.message === "CATEGORY_NOT_FOUND") {
      return res.status(404).json({ error: "Category not found" });
    }
    if (err instanceof Error && err.message === "FORBIDDEN") {
      return res.status(403).json({ error: "You don't have access to this category" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}

export async function remove(req: Request, res: Response) {
  const userId = req.userId as number;
  const categoryId = Number(req.params.id);

  if (isNaN(categoryId)) {
    return res.status(400).json({ error: "Invalid category id" });
  }

  try {
    await deleteCategory(userId, categoryId);
    return res.status(204).send();
  } catch (err) {
    if (err instanceof Error && err.message === "CATEGORY_NOT_FOUND") {
      return res.status(404).json({ error: "Category not found" });
    }
    if (err instanceof Error && err.message === "FORBIDDEN") {
      return res.status(403).json({ error: "You don't have access to this category" });
    }
    console.error(err);
    return res.status(500).json({ error: "Internal server error" });
  }
}