import { Role } from "#db/schema.js";

declare global {
  namespace Express {
    interface Request {
      userId?: number;
      role?: Role;
    }
  }
}

export {};