import express from "express";
import morgan from "morgan";
import cors from "cors";
import helmet from "helmet";
import cookieParser from "cookie-parser";
import dotenv from "dotenv";
import { connectDB } from "#config/db.js";
import { scheduleWealthSnapshotJob } from "./jobs/wealth-snapshot.job.js";

import authRoutes from "#modules/auth/routes/auth.routes.js";
import adminRoute from "#modules/admin/routes/admin.route.js";
import wealthRoutes from "#modules/wealth/routes/wealth.route.js";
import investmentRoutes from "#modules/investment/routes/investment.routes.js";
import cryptoRoutes from "#modules/currency/routes/crypto.routes.js";
import stockRoutes from "#modules/currency/routes/stock.routes.js";
import documentRoutes from "#modules/documents/routes/documents.routes.js";
import healthRoutes from "#modules/health/routes/health.routes.js";

dotenv.config({quiet: true});

const app = express();

app.use(morgan("dev"));
app.use(helmet());
app.use(cors({ credentials: true, origin: process.env.CLIENT_URL }));
app.use(cookieParser());
app.use(express.json());
scheduleWealthSnapshotJob();

app.use("/api/auth", authRoutes);
app.use("/api/admin", adminRoute);
app.use("/api/wealth", wealthRoutes);
app.use("/api/investment", investmentRoutes);
app.use("/api/currency", cryptoRoutes);
app.use("/api/currency", stockRoutes);
app.use("/api/documents", documentRoutes);
app.use("/api/health", healthRoutes);


const PORT = process.env.PORT || 5000;

async function start() {
  await connectDB();
  app.listen(PORT, () => {
    console.log(`Server running on port ${PORT}`);
  });
}

start();