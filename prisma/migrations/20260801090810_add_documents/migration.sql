/*
  Warnings:

  - Added the required column `category` to the `documents` table without a default value. This is not possible if the table is not empty.
  - Added the required column `mime_type` to the `documents` table without a default value. This is not possible if the table is not empty.
  - Added the required column `size` to the `documents` table without a default value. This is not possible if the table is not empty.

*/
-- AlterTable
ALTER TABLE `documents` ADD COLUMN `category` ENUM('FINANCIAL', 'PERSONAL', 'INVESTMENT', 'OTHER') NOT NULL,
    ADD COLUMN `mime_type` VARCHAR(100) NOT NULL,
    ADD COLUMN `size` INTEGER NOT NULL;
