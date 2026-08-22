import { sql, relations } from "drizzle-orm";
import {
  mysqlTable,
  int,
  varchar,
  text,
  decimal,
  date,
  datetime,
  boolean,
  mysqlEnum,
} from "drizzle-orm/mysql-core";

// =========================================
// ENUMS & CONSTANTS
// =========================================
export const Role = {
  user: "user",
  admin: "admin",
} as const;
export type Role = (typeof Role)[keyof typeof Role];

export const TxType = {
  buy: "buy",
  sell: "sell",
} as const;
export type TxType = (typeof TxType)[keyof typeof TxType];

export const DocumentCategory = {
  FINANCIAL: "FINANCIAL",
  PERSONAL: "PERSONAL",
  INVESTMENT: "INVESTMENT",
  OTHER: "OTHER",
} as const;
export type DocumentCategory = (typeof DocumentCategory)[keyof typeof DocumentCategory];

// =========================================
// 1. USERS
// =========================================
export const users = mysqlTable("users", {
  id: int("id").autoincrement().primaryKey(),
  name: varchar("name", { length: 255 }).notNull(),
  email: varchar("email", { length: 255 }).notNull().unique("users_email_key"),
  passwordHash: varchar("password_hash", { length: 255 }).notNull(),
  role: mysqlEnum("role", ["user", "admin"]).default("user").notNull(),
  createdAt: datetime("created_at", { mode: "date", fsp: 3 })
    .default(sql`CURRENT_TIMESTAMP(3)`)
    .notNull(),
  updatedAt: datetime("updated_at", { mode: "date", fsp: 3 })
    .default(sql`CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3)`)
    .notNull(),
});

export const usersRelations = relations(users, ({ one, many }) => ({
  wealthCategories: many(wealthCategories),
  wealthSnapshots: many(wealthSnapshots),
  monthlyCashflows: many(monthlyCashflows),
  instruments: many(instruments),
  documents: many(documents),
  healthProfile: one(healthProfiles, {
    fields: [users.id],
    references: [healthProfiles.userId],
  }),
  healthLogs: many(healthLogs),
  healthObligations: many(healthObligations),
}));

// =========================================
// 2. WEALTH CATEGORIES
// =========================================
export const wealthCategories = mysqlTable("wealth_categories", {
  id: int("id").autoincrement().primaryKey(),
  userId: int("user_id")
    .notNull()
    .references(() => users.id, { onDelete: "cascade", onUpdate: "cascade" }),
  name: varchar("name", { length: 100 }).notNull(),
  type: varchar("type", { length: 50 }).notNull(),
  sortOrder: int("sort_order").notNull(),
  currentAmount: decimal("current_amount", { precision: 15, scale: 2 })
    .default("0.00")
    .notNull(),
});

export const wealthCategoriesRelations = relations(wealthCategories, ({ one, many }) => ({
  user: one(users, {
    fields: [wealthCategories.userId],
    references: [users.id],
  }),
  items: many(snapshotItems),
}));

// =========================================
// 3. WEALTH SNAPSHOTS
// =========================================
export const wealthSnapshots = mysqlTable("wealth_snapshots", {
  id: int("id").autoincrement().primaryKey(),
  userId: int("user_id")
    .notNull()
    .references(() => users.id, { onDelete: "cascade", onUpdate: "cascade" }),
  period: date("period", { mode: "date" }).notNull(),
});

export const wealthSnapshotsRelations = relations(wealthSnapshots, ({ one, many }) => ({
  user: one(users, {
    fields: [wealthSnapshots.userId],
    references: [users.id],
  }),
  items: many(snapshotItems),
}));

// =========================================
// 4. SNAPSHOT ITEMS
// =========================================
export const snapshotItems = mysqlTable("snapshot_items", {
  id: int("id").autoincrement().primaryKey(),
  snapshotId: int("snapshot_id")
    .notNull()
    .references(() => wealthSnapshots.id, { onDelete: "cascade", onUpdate: "cascade" }),
  categoryId: int("category_id")
    .notNull()
    .references(() => wealthCategories.id, { onDelete: "cascade", onUpdate: "cascade" }),
  amount: decimal("amount", { precision: 15, scale: 2 }).notNull(),
});

export const snapshotItemsRelations = relations(snapshotItems, ({ one }) => ({
  snapshot: one(wealthSnapshots, {
    fields: [snapshotItems.snapshotId],
    references: [wealthSnapshots.id],
  }),
  category: one(wealthCategories, {
    fields: [snapshotItems.categoryId],
    references: [wealthCategories.id],
  }),
}));

// =========================================
// 5. MONTHLY CASHFLOWS
// =========================================
export const monthlyCashflows = mysqlTable("monthly_cashflows", {
  id: int("id").autoincrement().primaryKey(),
  userId: int("user_id")
    .notNull()
    .references(() => users.id, { onDelete: "cascade", onUpdate: "cascade" }),
  period: date("period", { mode: "date" }).notNull(),
  totalIncome: decimal("total_income", { precision: 15, scale: 2 }).notNull(),
  totalExpense: decimal("total_expense", { precision: 15, scale: 2 }).notNull(),
  notes: text("notes"),
});

export const monthlyCashflowsRelations = relations(monthlyCashflows, ({ one }) => ({
  user: one(users, {
    fields: [monthlyCashflows.userId],
    references: [users.id],
  }),
}));

// =========================================
// 6. INSTRUMENTS
// =========================================
export const instruments = mysqlTable("instruments", {
  id: int("id").autoincrement().primaryKey(),
  userId: int("user_id")
    .notNull()
    .references(() => users.id, { onDelete: "cascade", onUpdate: "cascade" }),
  symbol: varchar("symbol", { length: 20 }).notNull(),
  name: varchar("name", { length: 100 }).notNull(),
  type: varchar("type", { length: 50 }).notNull(),
});

export const instrumentsRelations = relations(instruments, ({ one, many }) => ({
  user: one(users, {
    fields: [instruments.userId],
    references: [users.id],
  }),
  transactions: many(instrumentTx),
}));

// =========================================
// 7. INSTRUMENT TRANSACTIONS
// =========================================
export const instrumentTx = mysqlTable("instrument_tx", {
  id: int("id").autoincrement().primaryKey(),
  instrumentId: int("instrument_id")
    .notNull()
    .references(() => instruments.id, { onDelete: "cascade", onUpdate: "cascade" }),
  type: mysqlEnum("type", ["buy", "sell"]).notNull(),
  quantity: decimal("quantity", { precision: 20, scale: 8 }).notNull(),
  price: decimal("price", { precision: 15, scale: 2 }).notNull(),
  fee: decimal("fee", { precision: 15, scale: 2 }).notNull(),
  transactionDate: date("transaction_date", { mode: "date" }).notNull(),
  notes: text("notes"),
});

export const instrumentTxRelations = relations(instrumentTx, ({ one }) => ({
  instrument: one(instruments, {
    fields: [instrumentTx.instrumentId],
    references: [instruments.id],
  }),
}));

// =========================================
// 8. DOCUMENTS
// =========================================
export const documents = mysqlTable("documents", {
  id: int("id").autoincrement().primaryKey(),
  userId: int("user_id")
    .notNull()
    .references(() => users.id, { onDelete: "cascade", onUpdate: "cascade" }),
  title: varchar("title", { length: 255 }).notNull(),
  description: text("description"),
  category: mysqlEnum("category", [
    "FINANCIAL",
    "PERSONAL",
    "INVESTMENT",
    "OTHER",
  ]).notNull(),
  originalFilename: varchar("original_filename", { length: 255 }).notNull(),
  storedFilename: varchar("stored_filename", { length: 255 }).notNull(),
  filePath: varchar("file_path", { length: 500 }).notNull(),
  mimeType: varchar("mime_type", { length: 100 }).notNull(),
  size: int("size").notNull(),
  uploadedAt: datetime("uploaded_at", { mode: "date", fsp: 3 })
    .default(sql`CURRENT_TIMESTAMP(3)`)
    .notNull(),
});

export const documentsRelations = relations(documents, ({ one }) => ({
  user: one(users, {
    fields: [documents.userId],
    references: [users.id],
  }),
}));

// =========================================
// 9. HEALTH PROFILES
// =========================================
export const healthProfiles = mysqlTable("health_profiles", {
  id: int("id").autoincrement().primaryKey(),
  userId: int("user_id")
    .notNull()
    .unique("health_profiles_user_id_key")
    .references(() => users.id, { onDelete: "cascade", onUpdate: "cascade" }),
  birthDate: date("birth_date", { mode: "date" }),
  gender: varchar("gender", { length: 20 }),
  bloodType: varchar("blood_type", { length: 10 }),
  heightCm: decimal("height_cm", { precision: 6, scale: 2 })
    .default("170.00")
    .notNull(),
  weightKg: decimal("weight_kg", { precision: 6, scale: 2 })
    .default("65.00")
    .notNull(),
  targetWeightKg: decimal("target_weight_kg", { precision: 6, scale: 2 }),
  allergies: text("allergies"),
  notes: text("notes"),
  updatedAt: datetime("updated_at", { mode: "date", fsp: 3 })
    .default(sql`CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3)`)
    .notNull(),
});

export const healthProfilesRelations = relations(healthProfiles, ({ one }) => ({
  user: one(users, {
    fields: [healthProfiles.userId],
    references: [users.id],
  }),
}));

// =========================================
// 10. HEALTH LOGS
// =========================================
export const healthLogs = mysqlTable("health_logs", {
  id: int("id").autoincrement().primaryKey(),
  userId: int("user_id")
    .notNull()
    .references(() => users.id, { onDelete: "cascade", onUpdate: "cascade" }),
  loggedAt: datetime("logged_at", { mode: "date", fsp: 3 })
    .default(sql`CURRENT_TIMESTAMP(3)`)
    .notNull(),
  weightKg: decimal("weight_kg", { precision: 6, scale: 2 }).notNull(),
  heightCm: decimal("height_cm", { precision: 6, scale: 2 }).notNull(),
  bmi: decimal("bmi", { precision: 5, scale: 2 }).notNull(),
  bloodPressure: varchar("blood_pressure", { length: 20 }),
  heartRate: int("heart_rate"),
  notes: text("notes"),
});

export const healthLogsRelations = relations(healthLogs, ({ one }) => ({
  user: one(users, {
    fields: [healthLogs.userId],
    references: [users.id],
  }),
}));

// =========================================
// 11. HEALTH OBLIGATIONS
// =========================================
export const healthObligations = mysqlTable("health_obligations", {
  id: int("id").autoincrement().primaryKey(),
  userId: int("user_id")
    .notNull()
    .references(() => users.id, { onDelete: "cascade", onUpdate: "cascade" }),
  title: varchar("title", { length: 255 }).notNull(),
  category: varchar("category", { length: 50 }).default("routine").notNull(),
  frequency: varchar("frequency", { length: 50 }).default("once").notNull(),
  targetCount: int("target_count").default(1).notNull(),
  completedCount: int("completed_count").default(0).notNull(),
  dueDate: date("due_date", { mode: "date" }),
  isCompleted: boolean("is_completed").default(false).notNull(),
  completedAt: datetime("completed_at", { mode: "date", fsp: 3 }),
  notes: text("notes"),
  createdAt: datetime("created_at", { mode: "date", fsp: 3 })
    .default(sql`CURRENT_TIMESTAMP(3)`)
    .notNull(),
  updatedAt: datetime("updated_at", { mode: "date", fsp: 3 })
    .default(sql`CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3)`)
    .notNull(),
});

export const healthObligationsRelations = relations(healthObligations, ({ one }) => ({
  user: one(users, {
    fields: [healthObligations.userId],
    references: [users.id],
  }),
}));

// =========================================
// TYPE INFERENCES
// =========================================
export type User = typeof users.$inferSelect;
export type NewUser = typeof users.$inferInsert;

export type WealthCategory = typeof wealthCategories.$inferSelect;
export type NewWealthCategory = typeof wealthCategories.$inferInsert;

export type WealthSnapshot = typeof wealthSnapshots.$inferSelect;
export type NewWealthSnapshot = typeof wealthSnapshots.$inferInsert;

export type SnapshotItem = typeof snapshotItems.$inferSelect;
export type NewSnapshotItem = typeof snapshotItems.$inferInsert;

export type MonthlyCashflow = typeof monthlyCashflows.$inferSelect;
export type NewMonthlyCashflow = typeof monthlyCashflows.$inferInsert;

export type Instrument = typeof instruments.$inferSelect;
export type NewInstrument = typeof instruments.$inferInsert;

export type InstrumentTx = typeof instrumentTx.$inferSelect;
export type NewInstrumentTx = typeof instrumentTx.$inferInsert;

export type Document = typeof documents.$inferSelect;
export type NewDocument = typeof documents.$inferInsert;

export type HealthProfile = typeof healthProfiles.$inferSelect;
export type NewHealthProfile = typeof healthProfiles.$inferInsert;

export type HealthLog = typeof healthLogs.$inferSelect;
export type NewHealthLog = typeof healthLogs.$inferInsert;

export type HealthObligation = typeof healthObligations.$inferSelect;
export type NewHealthObligation = typeof healthObligations.$inferInsert;
