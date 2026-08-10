// src/utils/crypto.util.ts
import crypto from "crypto";
import fs from "fs/promises";

// Magic header to identify encrypted files safely and ensure backward compatibility
const MAGIC_HEADER = Buffer.from("LADGER_ENC_V1", "utf-8"); // 13 bytes
const ALGORITHM = "aes-256-gcm";
const IV_LENGTH = 12; // 12 bytes standard for GCM
const TAG_LENGTH = 16; // 16 bytes auth tag

/**
 * Derives a consistent 32-byte key from STORAGE_ENCRYPTION_KEY or JWT_SECRET
 */
function getMasterKey(): Buffer {
  const secret =
    process.env.STORAGE_ENCRYPTION_KEY ||
    process.env.JWT_SECRET ||
    "ladger_master_encryption_vault_key_2026";
  return crypto.createHash("sha256").update(secret).digest();
}

/**
 * Encrypts a file on disk in-place using AES-256-GCM
 */
export async function encryptFileInPlace(filePath: string): Promise<void> {
  const masterKey = getMasterKey();
  const fileBuffer = await fs.readFile(filePath);

  // If already encrypted, skip
  if (
    fileBuffer.length > MAGIC_HEADER.length &&
    fileBuffer.subarray(0, MAGIC_HEADER.length).equals(MAGIC_HEADER)
  ) {
    return;
  }

  const iv = crypto.randomBytes(IV_LENGTH);
  const cipher = crypto.createCipheriv(ALGORITHM, masterKey, iv);

  const encryptedContent = Buffer.concat([
    cipher.update(fileBuffer),
    cipher.final(),
  ]);
  const authTag = cipher.getAuthTag();

  // Format: [MAGIC_HEADER (13B)] + [IV (12B)] + [AUTH_TAG (16B)] + [CIPHERTEXT]
  const finalEncryptedFile = Buffer.concat([
    MAGIC_HEADER,
    iv,
    authTag,
    encryptedContent,
  ]);

  await fs.writeFile(filePath, finalEncryptedFile);
}

/**
 * Decrypts a file from disk into a buffer.
 * If the file is not encrypted (e.g. legacy file), returns it as-is.
 */
export async function readDecryptedFile(filePath: string): Promise<Buffer> {
  const masterKey = getMasterKey();
  const fileBuffer = await fs.readFile(filePath);

  // Check if file is encrypted with Ladger header
  if (
    fileBuffer.length <= MAGIC_HEADER.length + IV_LENGTH + TAG_LENGTH ||
    !fileBuffer.subarray(0, MAGIC_HEADER.length).equals(MAGIC_HEADER)
  ) {
    // Unencrypted legacy file - return as-is
    return fileBuffer;
  }

  let offset = MAGIC_HEADER.length;
  const iv = fileBuffer.subarray(offset, offset + IV_LENGTH);
  offset += IV_LENGTH;

  const authTag = fileBuffer.subarray(offset, offset + TAG_LENGTH);
  offset += TAG_LENGTH;

  const ciphertext = fileBuffer.subarray(offset);

  const decipher = crypto.createDecipheriv(ALGORITHM, masterKey, iv);
  decipher.setAuthTag(authTag);

  const decryptedContent = Buffer.concat([
    decipher.update(ciphertext),
    decipher.final(),
  ]);

  return decryptedContent;
}
