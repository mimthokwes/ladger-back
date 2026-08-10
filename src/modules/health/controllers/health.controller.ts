// src/modules/health/controllers/health.controller.ts
import { Request, Response } from "express";
import { healthService } from "../services/health.service.js";
import {
  updateHealthProfileSchema,
  createHealthLogSchema,
  createHealthObligationSchema,
  updateHealthObligationSchema,
} from "../validators/health.schema.js";

export const getHealthProfile = async (req: Request, res: Response) => {
  try {
    const userId = req.userId as number;
    const profile = await healthService.getProfile(userId);
    res.json({ profile });
  } catch (error: any) {
    res.status(500).json({ error: error.message || "Failed to fetch health profile" });
  }
};

export const updateHealthProfile = async (req: Request, res: Response) => {
  try {
    const userId = req.userId as number;
    const validated = updateHealthProfileSchema.parse(req.body);
    const profile = await healthService.upsertProfile(userId, validated);
    res.json({ message: "Health profile updated successfully", profile });
  } catch (error: any) {
    if (error.errors) {
      return res.status(400).json({ error: error.errors[0]?.message || "Validation error" });
    }
    res.status(500).json({ error: error.message || "Failed to update health profile" });
  }
};

export const getHealthLogs = async (req: Request, res: Response) => {
  try {
    const userId = req.userId as number;
    const logs = await healthService.getLogs(userId);
    res.json({ logs });
  } catch (error: any) {
    res.status(500).json({ error: error.message || "Failed to fetch health logs" });
  }
};

export const createHealthLog = async (req: Request, res: Response) => {
  try {
    const userId = req.userId as number;
    const validated = createHealthLogSchema.parse(req.body);
    const log = await healthService.createLog(userId, validated);
    res.status(201).json({ message: "Health log created successfully", log });
  } catch (error: any) {
    if (error.errors) {
      return res.status(400).json({ error: error.errors[0]?.message || "Validation error" });
    }
    res.status(500).json({ error: error.message || "Failed to create health log" });
  }
};

export const deleteHealthLog = async (req: Request, res: Response) => {
  try {
    const userId = req.userId as number;
    const id = Number(req.params.id);
    if (isNaN(id)) {
      return res.status(400).json({ error: "Invalid log ID" });
    }
    await healthService.deleteLog(userId, id);
    res.json({ message: "Health log deleted successfully" });
  } catch (error: any) {
    res.status(500).json({ error: error.message || "Failed to delete health log" });
  }
};

export const getHealthObligations = async (req: Request, res: Response) => {
  try {
    const userId = req.userId as number;
    const obligations = await healthService.getObligations(userId);
    res.json({ obligations });
  } catch (error: any) {
    res.status(500).json({ error: error.message || "Failed to fetch health obligations" });
  }
};

export const createHealthObligation = async (req: Request, res: Response) => {
  try {
    const userId = req.userId as number;
    const validated = createHealthObligationSchema.parse(req.body);
    const obligation = await healthService.createObligation(userId, validated);
    res.status(201).json({ message: "Health obligation created successfully", obligation });
  } catch (error: any) {
    if (error.errors) {
      return res.status(400).json({ error: error.errors[0]?.message || "Validation error" });
    }
    res.status(500).json({ error: error.message || "Failed to create health obligation" });
  }
};

export const updateHealthObligation = async (req: Request, res: Response) => {
  try {
    const userId = req.userId as number;
    const id = Number(req.params.id);
    if (isNaN(id)) {
      return res.status(400).json({ error: "Invalid obligation ID" });
    }
    const validated = updateHealthObligationSchema.parse(req.body);
    const obligation = await healthService.updateObligation(userId, id, validated);
    res.json({ message: "Health obligation updated successfully", obligation });
  } catch (error: any) {
    if (error.errors) {
      return res.status(400).json({ error: error.errors[0]?.message || "Validation error" });
    }
    res.status(500).json({ error: error.message || "Failed to update health obligation" });
  }
};

export const toggleHealthObligation = async (req: Request, res: Response) => {
  try {
    const userId = req.userId as number;
    const id = Number(req.params.id);
    if (isNaN(id)) {
      return res.status(400).json({ error: "Invalid obligation ID" });
    }
    const obligation = await healthService.toggleObligation(userId, id);
    res.json({ message: "Health obligation status toggled", obligation });
  } catch (error: any) {
    res.status(500).json({ error: error.message || "Failed to toggle health obligation" });
  }
};

export const deleteHealthObligation = async (req: Request, res: Response) => {
  try {
    const userId = req.userId as number;
    const id = Number(req.params.id);
    if (isNaN(id)) {
      return res.status(400).json({ error: "Invalid obligation ID" });
    }
    await healthService.deleteObligation(userId, id);
    res.json({ message: "Health obligation deleted successfully" });
  } catch (error: any) {
    res.status(500).json({ error: error.message || "Failed to delete health obligation" });
  }
};
