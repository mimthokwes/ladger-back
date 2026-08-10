// src/modules/health/services/health.service.ts
import { prisma } from "#config/db.js";
import { Prisma } from "@prisma/client";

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
    let profile = await prisma.healthProfile.findUnique({
      where: { userId },
    });

    if (!profile) {
      profile = await prisma.healthProfile.create({
        data: {
          userId,
          heightCm: new Prisma.Decimal(170),
          weightKg: new Prisma.Decimal(65),
        },
      });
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

    const profile = await prisma.healthProfile.upsert({
      where: { userId },
      create: {
        userId,
        birthDate: data.birthDate ? new Date(data.birthDate) : null,
        gender: data.gender || null,
        bloodType: data.bloodType || null,
        heightCm: new Prisma.Decimal(data.heightCm),
        weightKg: new Prisma.Decimal(data.weightKg),
        targetWeightKg: data.targetWeightKg ? new Prisma.Decimal(data.targetWeightKg) : null,
        allergies: data.allergies || null,
        notes: data.notes || null,
      },
      update: {
        birthDate: data.birthDate ? new Date(data.birthDate) : null,
        gender: data.gender || null,
        bloodType: data.bloodType || null,
        heightCm: new Prisma.Decimal(data.heightCm),
        weightKg: new Prisma.Decimal(data.weightKg),
        targetWeightKg: data.targetWeightKg ? new Prisma.Decimal(data.targetWeightKg) : null,
        allergies: data.allergies || null,
        notes: data.notes || null,
      },
    });

    // Auto-create initial health log entry for weight history
    await prisma.healthLog.create({
      data: {
        userId,
        weightKg: new Prisma.Decimal(data.weightKg),
        heightCm: new Prisma.Decimal(data.heightCm),
        bmi: new Prisma.Decimal(bmiEval.bmi),
        notes: "Pembaruan profil berat badan",
      },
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
    const logs = await prisma.healthLog.findMany({
      where: { userId },
      orderBy: { loggedAt: "asc" },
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
      const profile = await prisma.healthProfile.findUnique({ where: { userId } });
      height = profile ? Number(profile.heightCm) : 170;
    }

    const bmiEval = calculateBMI(data.weightKg, height);

    const log = await prisma.healthLog.create({
      data: {
        userId,
        loggedAt: data.loggedAt ? new Date(data.loggedAt) : new Date(),
        weightKg: new Prisma.Decimal(data.weightKg),
        heightCm: new Prisma.Decimal(height),
        bmi: new Prisma.Decimal(bmiEval.bmi),
        bloodPressure: data.bloodPressure || null,
        heartRate: data.heartRate || null,
        notes: data.notes || null,
      },
    });

    // Also update current weight in healthProfile
    await prisma.healthProfile.upsert({
      where: { userId },
      create: {
        userId,
        heightCm: new Prisma.Decimal(height),
        weightKg: new Prisma.Decimal(data.weightKg),
      },
      update: {
        weightKg: new Prisma.Decimal(data.weightKg),
        heightCm: new Prisma.Decimal(height),
      },
    });

    return {
      ...log,
      weightKg: Number(log.weightKg),
      heightCm: Number(log.heightCm),
      bmi: Number(log.bmi),
    };
  },

  deleteLog: async (userId: number, id: number) => {
    const log = await prisma.healthLog.findFirst({
      where: { id, userId },
    });
    if (!log) throw new Error("Log kesehatan tidak ditemukan");

    await prisma.healthLog.delete({ where: { id } });
  },

  // ── Health Obligations & Habits ───────────────────────────────────────────
  getObligations: async (userId: number) => {
    return prisma.healthObligation.findMany({
      where: { userId },
      orderBy: [{ isCompleted: "asc" }, { dueDate: "asc" }, { createdAt: "desc" }],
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
    return prisma.healthObligation.create({
      data: {
        userId,
        title: data.title.trim(),
        category: data.category || "routine",
        frequency: data.frequency || "once",
        targetCount: data.targetCount || 1,
        completedCount: 0,
        dueDate: data.dueDate ? new Date(data.dueDate) : null,
        notes: data.notes || null,
      },
    });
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
    const existing = await prisma.healthObligation.findFirst({
      where: { id, userId },
    });
    if (!existing) throw new Error("Kewajiban kesehatan tidak ditemukan");

    const isDone = data.isCompleted !== undefined ? data.isCompleted : existing.isCompleted;

    return prisma.healthObligation.update({
      where: { id },
      data: {
        ...(data.title && { title: data.title.trim() }),
        ...(data.category && { category: data.category }),
        ...(data.frequency && { frequency: data.frequency }),
        ...(data.targetCount !== undefined && { targetCount: data.targetCount }),
        ...(data.completedCount !== undefined && { completedCount: data.completedCount }),
        ...(data.dueDate !== undefined && {
          dueDate: data.dueDate ? new Date(data.dueDate) : null,
        }),
        ...(data.isCompleted !== undefined && {
          isCompleted: data.isCompleted,
          completedAt: data.isCompleted ? new Date() : null,
        }),
        ...(data.notes !== undefined && { notes: data.notes }),
      },
    });
  },

  toggleObligation: async (userId: number, id: number) => {
    const existing = await prisma.healthObligation.findFirst({
      where: { id, userId },
    });
    if (!existing) throw new Error("Kewajiban kesehatan tidak ditemukan");

    const newCompleted = !existing.isCompleted;
    return prisma.healthObligation.update({
      where: { id },
      data: {
        isCompleted: newCompleted,
        completedAt: newCompleted ? new Date() : null,
        completedCount: newCompleted ? existing.targetCount : 0,
      },
    });
  },

  deleteObligation: async (userId: number, id: number) => {
    const existing = await prisma.healthObligation.findFirst({
      where: { id, userId },
    });
    if (!existing) throw new Error("Kewajiban kesehatan tidak ditemukan");

    await prisma.healthObligation.delete({ where: { id } });
  },
};
