// src/jobs/wealth-snapshot.job.ts
import cron from "node-cron";
import { runMonthlySnapshotForAllUsers } from "#modules/wealth/service/wealth-snapshot-cron.service.js";

export function scheduleWealthSnapshotJob() {
  // Jalan tiap hari jam 23:59, tapi cuma eksekusi kalau besok tanggal 1
  cron.schedule("59 23 * * *", async () => {
    const today = new Date();
    const tomorrow = new Date(today);
    tomorrow.setDate(today.getDate() + 1);

    const isLastDayOfMonth = tomorrow.getDate() === 1;
    if (!isLastDayOfMonth) return;

    console.log(`[cron] Running monthly wealth snapshot for period ${today.toISOString()}`);
    try {
      await runMonthlySnapshotForAllUsers(today);
      console.log("[cron] Monthly wealth snapshot completed");
    } catch (err) {
      console.error("[cron] Monthly wealth snapshot failed:", err);
    }
  });
}