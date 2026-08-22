import { defineConfig } from "drizzle-kit";
import dotenv from "dotenv";

dotenv.config({ quiet: true });

export default defineConfig({
  dialect: "mysql",
  schema: "./src/db/schema.ts",
  out: "./drizzle",
  dbCredentials: {
    url: process.env.DATABASE_URL || "",
  },
});
