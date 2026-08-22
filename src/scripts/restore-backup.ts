// src/scripts/restore-backup.ts
import fs from "fs";
import path from "path";
import { eq } from "drizzle-orm";
import { db, pool } from "../config/db.js";
import {
  users,
  wealthCategories,
  wealthSnapshots,
  snapshotItems,
  monthlyCashflows,
  instruments,
  instrumentTx,
  documents,
  healthProfiles,
  healthLogs,
  healthObligations,
} from "../db/schema.js";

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
    const existing = await db.query.users.findFirst({ where: eq(users.id, u.id) });
    const userValues = {
      id: u.id,
      name: u.name,
      email: u.email,
      passwordHash: u.passwordHash,
      role: u.role,
      createdAt: u.createdAt ? new Date(u.createdAt) : new Date(),
      updatedAt: u.updatedAt ? new Date(u.updatedAt) : new Date(),
    };
    if (existing) {
      await db.update(users).set(userValues).where(eq(users.id, u.id));
    } else {
      await db.insert(users).values(userValues);
    }
    userCount++;
  }
  console.log(`✅ Users: ${userCount} akun dipulihkan`);

  // B. Restore Wealth Categories
  let categoryCount = 0;
  for (const c of data.wealthCategories || []) {
    const existing = await db.query.wealthCategories.findFirst({ where: eq(wealthCategories.id, c.id) });
    const catValues = {
      id: c.id,
      userId: c.userId,
      name: c.name,
      type: c.type,
      sortOrder: c.sortOrder,
      currentAmount: String(c.currentAmount),
    };
    if (existing) {
      await db.update(wealthCategories).set(catValues).where(eq(wealthCategories.id, c.id));
    } else {
      await db.insert(wealthCategories).values(catValues);
    }
    categoryCount++;
  }
  console.log(`✅ Wealth Categories: ${categoryCount} kategori dipulihkan`);

  // C. Restore Wealth Snapshots
  let snapshotCount = 0;
  for (const s of data.wealthSnapshots || []) {
    const existing = await db.query.wealthSnapshots.findFirst({ where: eq(wealthSnapshots.id, s.id) });
    const snapValues = {
      id: s.id,
      userId: s.userId,
      period: new Date(s.period),
    };
    if (existing) {
      await db.update(wealthSnapshots).set(snapValues).where(eq(wealthSnapshots.id, s.id));
    } else {
      await db.insert(wealthSnapshots).values(snapValues);
    }
    snapshotCount++;
  }
  console.log(`✅ Wealth Snapshots: ${snapshotCount} riwayat snapshot dipulihkan`);

  // D. Restore Snapshot Items
  let snapshotItemCount = 0;
  for (const si of data.snapshotItems || []) {
    const existing = await db.query.snapshotItems.findFirst({ where: eq(snapshotItems.id, si.id) });
    const itemValues = {
      id: si.id,
      snapshotId: si.snapshotId,
      categoryId: si.categoryId,
      amount: String(si.amount),
    };
    if (existing) {
      await db.update(snapshotItems).set(itemValues).where(eq(snapshotItems.id, si.id));
    } else {
      await db.insert(snapshotItems).values(itemValues);
    }
    snapshotItemCount++;
  }
  if (snapshotItemCount > 0) {
    console.log(`✅ Snapshot Items: ${snapshotItemCount} item rincian snapshot dipulihkan`);
  }

  // E. Restore Monthly Cashflows
  let cashflowCount = 0;
  for (const mc of data.monthlyCashflows || []) {
    const existing = await db.query.monthlyCashflows.findFirst({ where: eq(monthlyCashflows.id, mc.id) });
    const cfValues = {
      id: mc.id,
      userId: mc.userId,
      period: new Date(mc.period),
      totalIncome: String(mc.totalIncome),
      totalExpense: String(mc.totalExpense),
      notes: mc.notes || null,
    };
    if (existing) {
      await db.update(monthlyCashflows).set(cfValues).where(eq(monthlyCashflows.id, mc.id));
    } else {
      await db.insert(monthlyCashflows).values(cfValues);
    }
    cashflowCount++;
  }
  if (cashflowCount > 0) {
    console.log(`✅ Monthly Cashflows: ${cashflowCount} data cashflow dipulihkan`);
  }

  // F. Restore Instruments
  let instrumentCount = 0;
  for (const inst of data.instruments || []) {
    const existing = await db.query.instruments.findFirst({ where: eq(instruments.id, inst.id) });
    const instValues = {
      id: inst.id,
      userId: inst.userId,
      symbol: inst.symbol,
      name: inst.name,
      type: inst.type,
    };
    if (existing) {
      await db.update(instruments).set(instValues).where(eq(instruments.id, inst.id));
    } else {
      await db.insert(instruments).values(instValues);
    }
    instrumentCount++;
  }
  console.log(`✅ Instruments: ${instrumentCount} instrumen portofolio dipulihkan`);

  // G. Restore Instrument Transactions
  let txCount = 0;
  for (const tx of data.transactions || []) {
    const existing = await db.query.instrumentTx.findFirst({ where: eq(instrumentTx.id, tx.id) });
    const txValues = {
      id: tx.id,
      instrumentId: tx.instrumentId,
      type: tx.type,
      quantity: String(tx.quantity),
      price: String(tx.price),
      fee: String(tx.fee),
      transactionDate: new Date(tx.transactionDate),
      notes: tx.notes || null,
    };
    if (existing) {
      await db.update(instrumentTx).set(txValues).where(eq(instrumentTx.id, tx.id));
    } else {
      await db.insert(instrumentTx).values(txValues);
    }
    txCount++;
  }
  console.log(`✅ Transactions: ${txCount} riwayat transaksi dipulihkan`);

  // H. Restore Documents Metadata
  let docCount = 0;
  for (const doc of data.documents || []) {
    const existing = await db.query.documents.findFirst({ where: eq(documents.id, doc.id) });
    const docValues = {
      id: doc.id,
      userId: doc.userId,
      title: doc.title,
      description: doc.description || null,
      category: doc.category,
      originalFilename: doc.originalFilename,
      storedFilename: doc.storedFilename,
      filePath: doc.filePath,
      mimeType: doc.mimeType,
      size: doc.size,
      uploadedAt: new Date(doc.uploadedAt),
    };
    if (existing) {
      await db.update(documents).set(docValues).where(eq(documents.id, doc.id));
    } else {
      await db.insert(documents).values(docValues);
    }
    docCount++;
  }
  console.log(`✅ Documents: ${docCount} metadata berkas vault dipulihkan`);

  // I. Restore Health Profiles
  let hpCount = 0;
  for (const hp of data.healthProfiles || []) {
    const existing = await db.query.healthProfiles.findFirst({ where: eq(healthProfiles.id, hp.id) });
    const hpValues = {
      id: hp.id,
      userId: hp.userId,
      birthDate: hp.birthDate ? new Date(hp.birthDate) : null,
      gender: hp.gender || null,
      bloodType: hp.bloodType || null,
      heightCm: String(hp.heightCm),
      weightKg: String(hp.weightKg),
      targetWeightKg: hp.targetWeightKg ? String(hp.targetWeightKg) : null,
      allergies: hp.allergies || null,
      notes: hp.notes || null,
      updatedAt: hp.updatedAt ? new Date(hp.updatedAt) : new Date(),
    };
    if (existing) {
      await db.update(healthProfiles).set(hpValues).where(eq(healthProfiles.id, hp.id));
    } else {
      await db.insert(healthProfiles).values(hpValues);
    }
    hpCount++;
  }
  console.log(`✅ Health Profiles: ${hpCount} profil kesehatan dipulihkan`);

  // J. Restore Health Logs
  let hlCount = 0;
  for (const hl of data.healthLogs || []) {
    const existing = await db.query.healthLogs.findFirst({ where: eq(healthLogs.id, hl.id) });
    const hlValues = {
      id: hl.id,
      userId: hl.userId,
      loggedAt: new Date(hl.loggedAt),
      weightKg: String(hl.weightKg),
      heightCm: String(hl.heightCm),
      bmi: String(hl.bmi),
      bloodPressure: hl.bloodPressure || null,
      heartRate: hl.heartRate ?? null,
      notes: hl.notes || null,
    };
    if (existing) {
      await db.update(healthLogs).set(hlValues).where(eq(healthLogs.id, hl.id));
    } else {
      await db.insert(healthLogs).values(hlValues);
    }
    hlCount++;
  }
  console.log(`✅ Health Logs: ${hlCount} riwayat log timbangan dipulihkan`);

  // K. Restore Health Obligations
  let hoCount = 0;
  for (const ho of data.healthObligations || []) {
    const existing = await db.query.healthObligations.findFirst({ where: eq(healthObligations.id, ho.id) });
    const hoValues = {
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
      notes: ho.notes || null,
      createdAt: ho.createdAt ? new Date(ho.createdAt) : new Date(),
      updatedAt: ho.updatedAt ? new Date(ho.updatedAt) : new Date(),
    };
    if (existing) {
      await db.update(healthObligations).set(hoValues).where(eq(healthObligations.id, ho.id));
    } else {
      await db.insert(healthObligations).values(hoValues);
    }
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
    await pool.end();
  });
