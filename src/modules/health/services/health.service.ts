// src/modules/health/services/health.service.ts
import { eq, and, asc, desc } from "drizzle-orm";
import { db } from "#config/db.js";
import { healthProfiles, healthLogs, healthObligations } from "#db/schema.js";

export interface BMIEvaluation {
  bmi: number;
  category: "underweight" | "normal" | "overweight" | "obese";
  label: string;
  isWarning: boolean;
  warningMessage: string;
  idealWeightMin: number;
  idealWeightMax: number;
}

export function calculateBMI(weightKg: number, heightCm: number): BMIEvaluation {
  const heightM = heightCm / 100;
  const rawBMI = heightM > 0 ? weightKg / (heightM * heightM) : 0;
  const bmi = Math.round(rawBMI * 10) / 10;

  const idealWeightMin = Math.round(18.5 * heightM * heightM * 10) / 10;
  const idealWeightMax = Math.round(24.9 * heightM * heightM * 10) / 10;

  let category: "underweight" | "normal" | "overweight" | "obese" = "normal";
  let label = "Normal (Ideal)";
  let isWarning = false;
  let warningMessage = "Berat badan Anda berada dalam rentang ideal dan sehat.";

  if (bmi < 18.5) {
    category = "underweight";
    label = "Kurus (Underweight)";
    isWarning = true;
    warningMessage = `Berat badan Anda di bawah batas ideal (${idealWeightMin} - ${idealWeightMax} kg). Disarankan menambah asupan nutrisi dan massa otot.`;
  } else if (bmi >= 18.5 && bmi <= 24.9) {
    category = "normal";
    label = "Normal (Ideal)";
    isWarning = false;
    warningMessage = "Berat badan Anda berada dalam rentang ideal dan sehat. Pertahankan pola hidup sehat!";
  } else if (bmi >= 25.0 && bmi <= 29.9) {
    category = "overweight";
    label = "Kelebihan Berat (Overweight)";
    isWarning = true;
    warningMessage = `Berat badan Anda melebihi rentang ideal (${idealWeightMin} - ${idealWeightMax} kg). Tingkatkan olahraga rutin dan jaga pola makan seimbang.`;
  } else {
    category = "obese";
    label = "Obesitas (Obese)";
    isWarning = true;
    warningMessage = `BMI Anda berada pada kategori obesitas. Disarankan konsultasi dengan ahli gizi dan targetkan penurunan berat ke kisaran ${idealWeightMin} - ${idealWeightMax} kg.`;
  }

  return {
    bmi,
    category,
    label,
    isWarning,
    warningMessage,
    idealWeightMin,
    idealWeightMax,
  };
}

export function calculateBirthdayDetails(birthDate: Date | null): {
  age: number | null;
  isBirthdayToday: boolean;
  daysUntilNextBirthday: number | null;
  formattedBirthDate: string | null;
} {
  if (!birthDate) {
    return {
      age: null,
      isBirthdayToday: false,
      daysUntilNextBirthday: null,
      formattedBirthDate: null,
    };
  }

  const today = new Date();
  const birth = new Date(birthDate);

  let age = today.getFullYear() - birth.getFullYear();
  const monthDiff = today.getMonth() - birth.getMonth();
  if (monthDiff < 0 || (monthDiff === 0 && today.getDate() < birth.getDate())) {
    age--;
  }

  const isBirthdayToday =
    today.getDate() === birth.getDate() && today.getMonth() === birth.getMonth();

  // Next birthday calculation
  let nextBirthdayYear = today.getFullYear();
  const nextBirthday = new Date(nextBirthdayYear, birth.getMonth(), birth.getDate());
  if (nextBirthday < today && !isBirthdayToday) {
    nextBirthday.setFullYear(nextBirthdayYear + 1);
  }

  const diffMs = nextBirthday.getTime() - today.getTime();
  const daysUntilNextBirthday = isBirthdayToday ? 0 : Math.ceil(diffMs / (1000 * 60 * 60 * 24));

  return {
    age: Math.max(0, age),
    isBirthdayToday,
    daysUntilNextBirthday,
    formattedBirthDate: birth.toISOString().split("T")[0],
  };
}

export const healthService = {
  // ── Profile ──────────────────────────────────────────────────────────────
  getProfile: async (userId: number) => {
    let profile = await db.query.healthProfiles.findFirst({
      where: eq(healthProfiles.userId, userId),
    });

    if (!profile) {
      const [result] = await db.insert(healthProfiles).values({
        userId,
        heightCm: "170.00",
        weightKg: "65.00",
      });
      profile = await db.query.healthProfiles.findFirst({
        where: eq(healthProfiles.id, result.insertId),
      });
    }

    if (!profile) {
      throw new Error("PROFILE_CREATION_FAILED");
    }

    const weight = Number(profile.weightKg);
    const height = Number(profile.heightCm);
    const bmiEval = calculateBMI(weight, height);
    const bday = calculateBirthdayDetails(profile.birthDate);

    return {
      ...profile,
      heightCm: height,
      weightKg: weight,
      targetWeightKg: profile.targetWeightKg ? Number(profile.targetWeightKg) : null,
      bmiEvaluation: bmiEval,
      birthdayDetails: bday,
    };
  },

  upsertProfile: async (
    userId: number,
    data: {
      birthDate?: string | null;
      gender?: string | null;
      bloodType?: string | null;
      heightCm: number;
      weightKg: number;
      targetWeightKg?: number | null;
      allergies?: string | null;
      notes?: string | null;
    }
  ) => {
    const bmiEval = calculateBMI(data.weightKg, data.heightCm);

    const existingProfile = await db.query.healthProfiles.findFirst({
      where: eq(healthProfiles.userId, userId),
    });

    const profileValues = {
      userId,
      birthDate: data.birthDate ? new Date(data.birthDate) : null,
      gender: data.gender || null,
      bloodType: data.bloodType || null,
      heightCm: data.heightCm.toFixed(2),
      weightKg: data.weightKg.toFixed(2),
      targetWeightKg: data.targetWeightKg ? data.targetWeightKg.toFixed(2) : null,
      allergies: data.allergies || null,
      notes: data.notes || null,
    };

    if (existingProfile) {
      await db
        .update(healthProfiles)
        .set(profileValues)
        .where(eq(healthProfiles.userId, userId));
    } else {
      await db.insert(healthProfiles).values(profileValues);
    }

    const profile = await db.query.healthProfiles.findFirst({
      where: eq(healthProfiles.userId, userId),
    });

    if (!profile) {
      throw new Error("PROFILE_UPDATE_FAILED");
    }

    // Auto-create initial health log entry for weight history
    await db.insert(healthLogs).values({
      userId,
      weightKg: data.weightKg.toFixed(2),
      heightCm: data.heightCm.toFixed(2),
      bmi: bmiEval.bmi.toFixed(2),
      notes: "Pembaruan profil berat badan",
    });

    const bday = calculateBirthdayDetails(profile.birthDate);

    return {
      ...profile,
      heightCm: Number(profile.heightCm),
      weightKg: Number(profile.weightKg),
      targetWeightKg: profile.targetWeightKg ? Number(profile.targetWeightKg) : null,
      bmiEvaluation: bmiEval,
      birthdayDetails: bday,
    };
  },

  // ── Health Logs (Riwayat Timbangan & BMI) ──────────────────────────────────
  getLogs: async (userId: number) => {
    const logs = await db.query.healthLogs.findMany({
      where: eq(healthLogs.userId, userId),
      orderBy: [asc(healthLogs.loggedAt)],
    });

    return logs.map((l) => ({
      ...l,
      weightKg: Number(l.weightKg),
      heightCm: Number(l.heightCm),
      bmi: Number(l.bmi),
    }));
  },

  createLog: async (
    userId: number,
    data: {
      loggedAt?: string;
      weightKg: number;
      heightCm?: number;
      bloodPressure?: string | null;
      heartRate?: number | null;
      notes?: string | null;
    }
  ) => {
    // Get current height from profile if not passed
    let height = data.heightCm;
    if (!height) {
      const profile = await db.query.healthProfiles.findFirst({
        where: eq(healthProfiles.userId, userId),
      });
      height = profile ? Number(profile.heightCm) : 170;
    }

    const bmiEval = calculateBMI(data.weightKg, height);

    const [result] = await db.insert(healthLogs).values({
      userId,
      loggedAt: data.loggedAt ? new Date(data.loggedAt) : new Date(),
      weightKg: data.weightKg.toFixed(2),
      heightCm: height.toFixed(2),
      bmi: bmiEval.bmi.toFixed(2),
      bloodPressure: data.bloodPressure || null,
      heartRate: data.heartRate || null,
      notes: data.notes || null,
    });

    const log = await db.query.healthLogs.findFirst({
      where: eq(healthLogs.id, result.insertId),
    });

    if (!log) {
      throw new Error("LOG_CREATION_FAILED");
    }

    // Also update current weight in healthProfile
    const existingProfile = await db.query.healthProfiles.findFirst({
      where: eq(healthProfiles.userId, userId),
    });

    if (existingProfile) {
      await db
        .update(healthProfiles)
        .set({
          weightKg: data.weightKg.toFixed(2),
          heightCm: height.toFixed(2),
        })
        .where(eq(healthProfiles.userId, userId));
    } else {
      await db.insert(healthProfiles).values({
        userId,
        heightCm: height.toFixed(2),
        weightKg: data.weightKg.toFixed(2),
      });
    }

    return {
      ...log,
      weightKg: Number(log.weightKg),
      heightCm: Number(log.heightCm),
      bmi: Number(log.bmi),
    };
  },

  deleteLog: async (userId: number, id: number) => {
    const log = await db.query.healthLogs.findFirst({
      where: and(eq(healthLogs.id, id), eq(healthLogs.userId, userId)),
    });
    if (!log) throw new Error("Log kesehatan tidak ditemukan");

    await db.delete(healthLogs).where(eq(healthLogs.id, id));
  },

  // ── Health Obligations & Habits ───────────────────────────────────────────
  getObligations: async (userId: number) => {
    return db.query.healthObligations.findMany({
      where: eq(healthObligations.userId, userId),
      orderBy: [
        asc(healthObligations.isCompleted),
        asc(healthObligations.dueDate),
        desc(healthObligations.createdAt),
      ],
    });
  },

  createObligation: async (
    userId: number,
    data: {
      title: string;
      category?: string;
      frequency?: string;
      targetCount?: number;
      dueDate?: string | null;
      notes?: string | null;
    }
  ) => {
    const [result] = await db.insert(healthObligations).values({
      userId,
      title: data.title.trim(),
      category: data.category || "routine",
      frequency: data.frequency || "once",
      targetCount: data.targetCount || 1,
      completedCount: 0,
      dueDate: data.dueDate ? new Date(data.dueDate) : null,
      notes: data.notes || null,
    });

    const obligation = await db.query.healthObligations.findFirst({
      where: eq(healthObligations.id, result.insertId),
    });

    return obligation!;
  },

  updateObligation: async (
    userId: number,
    id: number,
    data: {
      title?: string;
      category?: string;
      frequency?: string;
      targetCount?: number;
      completedCount?: number;
      dueDate?: string | null;
      isCompleted?: boolean;
      notes?: string | null;
    }
  ) => {
    const existing = await db.query.healthObligations.findFirst({
      where: and(eq(healthObligations.id, id), eq(healthObligations.userId, userId)),
    });
    if (!existing) throw new Error("Kewajiban kesehatan tidak ditemukan");

    const updateData: Partial<typeof healthObligations.$inferInsert> = {};
    if (data.title !== undefined) updateData.title = data.title.trim();
    if (data.category !== undefined) updateData.category = data.category;
    if (data.frequency !== undefined) updateData.frequency = data.frequency;
    if (data.targetCount !== undefined) updateData.targetCount = data.targetCount;
    if (data.completedCount !== undefined) updateData.completedCount = data.completedCount;
    if (data.dueDate !== undefined) updateData.dueDate = data.dueDate ? new Date(data.dueDate) : null;
    if (data.isCompleted !== undefined) {
      updateData.isCompleted = data.isCompleted;
      updateData.completedAt = data.isCompleted ? new Date() : null;
    }
    if (data.notes !== undefined) updateData.notes = data.notes;

    await db
      .update(healthObligations)
      .set(updateData)
      .where(eq(healthObligations.id, id));

    const updated = await db.query.healthObligations.findFirst({
      where: eq(healthObligations.id, id),
    });

    return updated!;
  },

  toggleObligation: async (userId: number, id: number) => {
    const existing = await db.query.healthObligations.findFirst({
      where: and(eq(healthObligations.id, id), eq(healthObligations.userId, userId)),
    });
    if (!existing) throw new Error("Kewajiban kesehatan tidak ditemukan");

    const newCompleted = !existing.isCompleted;
    await db
      .update(healthObligations)
      .set({
        isCompleted: newCompleted,
        completedAt: newCompleted ? new Date() : null,
        completedCount: newCompleted ? existing.targetCount : 0,
      })
      .where(eq(healthObligations.id, id));

    const updated = await db.query.healthObligations.findFirst({
      where: eq(healthObligations.id, id),
    });

    return updated!;
  },

  deleteObligation: async (userId: number, id: number) => {
    const existing = await db.query.healthObligations.findFirst({
      where: and(eq(healthObligations.id, id), eq(healthObligations.userId, userId)),
    });
    if (!existing) throw new Error("Kewajiban kesehatan tidak ditemukan");

    await db.delete(healthObligations).where(eq(healthObligations.id, id));
  },
};
