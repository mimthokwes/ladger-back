// src/scripts/restore-backup.ts
import fs from "fs";
import path from "path";
import { PrismaClient } from "@prisma/client";

const prisma = new PrismaClient();

async function main() {
  console.log("\n==========================================");
  console.log("   LADGER DATABASE RESTORE UTILITY");
  console.log("==========================================\n");

  // 1. Determine backup file path from argument or look for latest ladger-backup-*.json
  const args = process.argv.slice(2);
  let backupFilePath = args[0];

  if (!backupFilePath) {
    const files = fs
      .readdirSync(process.cwd())
      .filter((f) => f.startsWith("ladger-backup-") && f.endsWith(".json"));
    if (files.length > 0) {
      files.sort().reverse();
      backupFilePath = path.join(process.cwd(), files[0]);
      console.log(`ℹ️  Ditemukan file backup otomatis: ${files[0]}`);
    } else {
      console.error("❌ Error: Harap tentukan path file backup JSON!");
      console.log("👉 Contoh penggunaan: npm run db:restore -- ./ladger-backup-2026-08-10.json\n");
      process.exit(1);
    }
  }

  const resolvedPath = path.resolve(backupFilePath);
  if (!fs.existsSync(resolvedPath)) {
    console.error(`❌ Error: File "${resolvedPath}" tidak ditemukan!`);
    process.exit(1);
  }

  console.log(`📂 Membaca file backup: ${resolvedPath}`);
  const rawData = fs.readFileSync(resolvedPath, "utf-8");
  const backup = JSON.parse(rawData);

  if (!backup.data || !backup.data.users) {
    console.error("❌ Error: Format file backup tidak valid atau tidak memiliki data Ladger.");
    process.exit(1);
  }

  const { data } = backup;
  console.log(`📦 Memulihkan data dari platform: ${backup.platform || "Ladger"}`);
  console.log(`🗓  Waktu ekspor backup: ${backup.exportedAt || "Tidak diketahui"}\n`);

  console.log("🔄 Memulai proses pemulihan ke database...\n");

  // A. Restore Users
  let userCount = 0;
  for (const u of data.users || []) {
    await prisma.user.upsert({
      where: { id: u.id },
      update: {
        name: u.name,
        email: u.email,
        passwordHash: u.passwordHash,
        role: u.role,
        updatedAt: u.updatedAt ? new Date(u.updatedAt) : new Date(),
      },
      create: {
        id: u.id,
        name: u.name,
        email: u.email,
        passwordHash: u.passwordHash,
        role: u.role,
        createdAt: u.createdAt ? new Date(u.createdAt) : new Date(),
        updatedAt: u.updatedAt ? new Date(u.updatedAt) : new Date(),
      },
    });
    userCount++;
  }
  console.log(`✅ Users: ${userCount} akun dipulihkan`);

  // B. Restore Wealth Categories
  let categoryCount = 0;
  for (const c of data.wealthCategories || []) {
    await prisma.wealthCategory.upsert({
      where: { id: c.id },
      update: {
        userId: c.userId,
        name: c.name,
        type: c.type,
        sortOrder: c.sortOrder,
        currentAmount: c.currentAmount,
      },
      create: {
        id: c.id,
        userId: c.userId,
        name: c.name,
        type: c.type,
        sortOrder: c.sortOrder,
        currentAmount: c.currentAmount,
      },
    });
    categoryCount++;
  }
  console.log(`✅ Wealth Categories: ${categoryCount} kategori dipulihkan`);

  // C. Restore Wealth Snapshots
  let snapshotCount = 0;
  for (const s of data.wealthSnapshots || []) {
    await prisma.wealthSnapshot.upsert({
      where: { id: s.id },
      update: {
        userId: s.userId,
        period: new Date(s.period),
      },
      create: {
        id: s.id,
        userId: s.userId,
        period: new Date(s.period),
      },
    });
    snapshotCount++;
  }
  console.log(`✅ Wealth Snapshots: ${snapshotCount} riwayat snapshot dipulihkan`);

  // D. Restore Snapshot Items
  let snapshotItemCount = 0;
  for (const si of data.snapshotItems || []) {
    await prisma.snapshotItem.upsert({
      where: { id: si.id },
      update: {
        snapshotId: si.snapshotId,
        categoryId: si.categoryId,
        amount: si.amount,
      },
      create: {
        id: si.id,
        snapshotId: si.snapshotId,
        categoryId: si.categoryId,
        amount: si.amount,
      },
    });
    snapshotItemCount++;
  }
  if (snapshotItemCount > 0) {
    console.log(`✅ Snapshot Items: ${snapshotItemCount} item rincian snapshot dipulihkan`);
  }

  // E. Restore Monthly Cashflows
  let cashflowCount = 0;
  for (const mc of data.monthlyCashflows || []) {
    await prisma.monthlyCashflow.upsert({
      where: { id: mc.id },
      update: {
        userId: mc.userId,
        period: new Date(mc.period),
        totalIncome: mc.totalIncome,
        totalExpense: mc.totalExpense,
        notes: mc.notes,
      },
      create: {
        id: mc.id,
        userId: mc.userId,
        period: new Date(mc.period),
        totalIncome: mc.totalIncome,
        totalExpense: mc.totalExpense,
        notes: mc.notes,
      },
    });
    cashflowCount++;
  }
  if (cashflowCount > 0) {
    console.log(`✅ Monthly Cashflows: ${cashflowCount} data cashflow dipulihkan`);
  }

  // F. Restore Instruments
  let instrumentCount = 0;
  for (const inst of data.instruments || []) {
    await prisma.instrument.upsert({
      where: { id: inst.id },
      update: {
        userId: inst.userId,
        symbol: inst.symbol,
        name: inst.name,
        type: inst.type,
      },
      create: {
        id: inst.id,
        userId: inst.userId,
        symbol: inst.symbol,
        name: inst.name,
        type: inst.type,
      },
    });
    instrumentCount++;
  }
  console.log(`✅ Instruments: ${instrumentCount} instrumen portofolio dipulihkan`);

  // G. Restore Instrument Transactions
  let txCount = 0;
  for (const tx of data.transactions || []) {
    await prisma.instrumentTx.upsert({
      where: { id: tx.id },
      update: {
        instrumentId: tx.instrumentId,
        type: tx.type,
        quantity: tx.quantity,
        price: tx.price,
        fee: tx.fee,
        transactionDate: new Date(tx.transactionDate),
        notes: tx.notes,
      },
      create: {
        id: tx.id,
        instrumentId: tx.instrumentId,
        type: tx.type,
        quantity: tx.quantity,
        price: tx.price,
        fee: tx.fee,
        transactionDate: new Date(tx.transactionDate),
        notes: tx.notes,
      },
    });
    txCount++;
  }
  console.log(`✅ Transactions: ${txCount} riwayat transaksi dipulihkan`);

  // H. Restore Documents Metadata
  let docCount = 0;
  for (const doc of data.documents || []) {
    await prisma.document.upsert({
      where: { id: doc.id },
      update: {
        userId: doc.userId,
        title: doc.title,
        description: doc.description,
        category: doc.category,
        originalFilename: doc.originalFilename,
        storedFilename: doc.storedFilename,
        filePath: doc.filePath,
        mimeType: doc.mimeType,
        size: doc.size,
        uploadedAt: new Date(doc.uploadedAt),
      },
      create: {
        id: doc.id,
        userId: doc.userId,
        title: doc.title,
        description: doc.description,
        category: doc.category,
        originalFilename: doc.originalFilename,
        storedFilename: doc.storedFilename,
        filePath: doc.filePath,
        mimeType: doc.mimeType,
        size: doc.size,
        uploadedAt: new Date(doc.uploadedAt),
      },
    });
    docCount++;
  }
  console.log(`✅ Documents: ${docCount} metadata berkas vault dipulihkan`);

  // I. Restore Health Profiles
  let hpCount = 0;
  for (const hp of data.healthProfiles || []) {
    await prisma.healthProfile.upsert({
      where: { id: hp.id },
      update: {
        userId: hp.userId,
        birthDate: hp.birthDate ? new Date(hp.birthDate) : null,
        gender: hp.gender,
        bloodType: hp.bloodType,
        heightCm: hp.heightCm,
        weightKg: hp.weightKg,
        targetWeightKg: hp.targetWeightKg,
        allergies: hp.allergies,
        notes: hp.notes,
        updatedAt: hp.updatedAt ? new Date(hp.updatedAt) : new Date(),
      },
      create: {
        id: hp.id,
        userId: hp.userId,
        birthDate: hp.birthDate ? new Date(hp.birthDate) : null,
        gender: hp.gender,
        bloodType: hp.bloodType,
        heightCm: hp.heightCm,
        weightKg: hp.weightKg,
        targetWeightKg: hp.targetWeightKg,
        allergies: hp.allergies,
        notes: hp.notes,
        updatedAt: hp.updatedAt ? new Date(hp.updatedAt) : new Date(),
      },
    });
    hpCount++;
  }
  console.log(`✅ Health Profiles: ${hpCount} profil kesehatan dipulihkan`);

  // J. Restore Health Logs
  let hlCount = 0;
  for (const hl of data.healthLogs || []) {
    await prisma.healthLog.upsert({
      where: { id: hl.id },
      update: {
        userId: hl.userId,
        loggedAt: new Date(hl.loggedAt),
        weightKg: hl.weightKg,
        heightCm: hl.heightCm,
        bmi: hl.bmi,
        bloodPressure: hl.bloodPressure,
        heartRate: hl.heartRate,
        notes: hl.notes,
      },
      create: {
        id: hl.id,
        userId: hl.userId,
        loggedAt: new Date(hl.loggedAt),
        weightKg: hl.weightKg,
        heightCm: hl.heightCm,
        bmi: hl.bmi,
        bloodPressure: hl.bloodPressure,
        heartRate: hl.heartRate,
        notes: hl.notes,
      },
    });
    hlCount++;
  }
  console.log(`✅ Health Logs: ${hlCount} riwayat log timbangan dipulihkan`);

  // K. Restore Health Obligations
  let hoCount = 0;
  for (const ho of data.healthObligations || []) {
    await prisma.healthObligation.upsert({
      where: { id: ho.id },
      update: {
        userId: ho.userId,
        title: ho.title,
        category: ho.category,
        frequency: ho.frequency,
        targetCount: ho.targetCount,
        completedCount: ho.completedCount,
        dueDate: ho.dueDate ? new Date(ho.dueDate) : null,
        isCompleted: ho.isCompleted,
        completedAt: ho.completedAt ? new Date(ho.completedAt) : null,
        notes: ho.notes,
        updatedAt: ho.updatedAt ? new Date(ho.updatedAt) : new Date(),
      },
      create: {
        id: ho.id,
        userId: ho.userId,
        title: ho.title,
        category: ho.category,
        frequency: ho.frequency,
        targetCount: ho.targetCount,
        completedCount: ho.completedCount,
        dueDate: ho.dueDate ? new Date(ho.dueDate) : null,
        isCompleted: ho.isCompleted,
        completedAt: ho.completedAt ? new Date(ho.completedAt) : null,
        notes: ho.notes,
        createdAt: ho.createdAt ? new Date(ho.createdAt) : new Date(),
        updatedAt: ho.updatedAt ? new Date(ho.updatedAt) : new Date(),
      },
    });
    hoCount++;
  }
  console.log(`✅ Health Obligations: ${hoCount} rutinitas kesehatan dipulihkan\n`);

  console.log("==========================================");
  console.log("🎉 RESTORE DATABASE SELESAI DENGAN SUKSES!");
  console.log("==========================================\n");
}

main()
  .catch((e) => {
    console.error("❌ Gagal melakukan restore:", e);
    process.exit(1);
  })
  .finally(async () => {
    await prisma.$disconnect();
  });
