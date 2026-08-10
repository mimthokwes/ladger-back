// src/modules/health/validators/health.schema.ts
import { z } from "zod";

export const updateHealthProfileSchema = z.object({
  birthDate: z.string().optional().nullable(),
  gender: z.string().max(20).optional().nullable(),
  bloodType: z.string().max(10).optional().nullable(),
  heightCm: z.number().positive().max(300),
  weightKg: z.number().positive().max(500),
  targetWeightKg: z.number().positive().max(500).optional().nullable(),
  allergies: z.string().max(1000).optional().nullable(),
  notes: z.string().max(2000).optional().nullable(),
});

export const createHealthLogSchema = z.object({
  loggedAt: z.string().optional(),
  weightKg: z.number().positive().max(500),
  heightCm: z.number().positive().max(300).optional(),
  bloodPressure: z.string().max(20).optional().nullable(),
  heartRate: z.number().int().positive().max(300).optional().nullable(),
  notes: z.string().max(1000).optional().nullable(),
});

export const createHealthObligationSchema = z.object({
  title: z.string().min(1).max(255),
  category: z.enum(["routine", "appointment", "habit", "medical"]).default("routine"),
  frequency: z.enum(["once", "daily", "weekly", "monthly", "yearly"]).default("once"),
  targetCount: z.number().int().min(1).default(1),
  dueDate: z.string().optional().nullable(),
  notes: z.string().max(1000).optional().nullable(),
});

export const updateHealthObligationSchema = z.object({
  title: z.string().min(1).max(255).optional(),
  category: z.enum(["routine", "appointment", "habit", "medical"]).optional(),
  frequency: z.enum(["once", "daily", "weekly", "monthly", "yearly"]).optional(),
  targetCount: z.number().int().min(1).optional(),
  completedCount: z.number().int().min(0).optional(),
  dueDate: z.string().optional().nullable(),
  isCompleted: z.boolean().optional(),
  notes: z.string().max(1000).optional().nullable(),
});
