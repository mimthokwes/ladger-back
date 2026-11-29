-- Initial schema for Ladger (11 tables, idempotent for both fresh and existing DBs)

CREATE TABLE IF NOT EXISTS `users` (
    `id` int AUTO_INCREMENT NOT NULL,
    `name` varchar(255) NOT NULL,
    `email` varchar(255) NOT NULL,
    `password_hash` varchar(255) NOT NULL,
    `role` enum('user','admin') NOT NULL DEFAULT 'user',
    `created_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    `updated_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (`id`),
    UNIQUE KEY `users_email_key` (`email`)
) DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `wealth_categories` (
    `id` int AUTO_INCREMENT NOT NULL,
    `user_id` int NOT NULL,
    `name` varchar(100) NOT NULL,
    `type` varchar(50) NOT NULL,
    `sort_order` int NOT NULL,
    `current_amount` decimal(15,2) NOT NULL DEFAULT '0.00',
    PRIMARY KEY (`id`),
    CONSTRAINT `wealth_categories_user_id_users_id_fk`
        FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE CASCADE ON UPDATE CASCADE
) DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `wealth_snapshots` (
    `id` int AUTO_INCREMENT NOT NULL,
    `user_id` int NOT NULL,
    `period` date NOT NULL,
    PRIMARY KEY (`id`),
    CONSTRAINT `wealth_snapshots_user_id_users_id_fk`
        FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE CASCADE ON UPDATE CASCADE
) DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `snapshot_items` (
    `id` int AUTO_INCREMENT NOT NULL,
    `snapshot_id` int NOT NULL,
    `category_id` int NOT NULL,
    `amount` decimal(15,2) NOT NULL,
    PRIMARY KEY (`id`),
    CONSTRAINT `snapshot_items_snapshot_id_wealth_snapshots_id_fk`
        FOREIGN KEY (`snapshot_id`) REFERENCES `wealth_snapshots`(`id`) ON DELETE CASCADE ON UPDATE CASCADE,
    CONSTRAINT `snapshot_items_category_id_wealth_categories_id_fk`
        FOREIGN KEY (`category_id`) REFERENCES `wealth_categories`(`id`) ON DELETE CASCADE ON UPDATE CASCADE
) DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `monthly_cashflows` (
    `id` int AUTO_INCREMENT NOT NULL,
    `user_id` int NOT NULL,
    `period` date NOT NULL,
    `total_income` decimal(15,2) NOT NULL,
    `total_expense` decimal(15,2) NOT NULL,
    `notes` text,
    PRIMARY KEY (`id`),
    CONSTRAINT `monthly_cashflows_user_id_users_id_fk`
        FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE CASCADE ON UPDATE CASCADE
) DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `instruments` (
    `id` int AUTO_INCREMENT NOT NULL,
    `user_id` int NOT NULL,
    `symbol` varchar(20) NOT NULL,
    `name` varchar(100) NOT NULL,
    `type` varchar(50) NOT NULL,
    PRIMARY KEY (`id`),
    CONSTRAINT `instruments_user_id_users_id_fk`
        FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE CASCADE ON UPDATE CASCADE
) DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `instrument_tx` (
    `id` int AUTO_INCREMENT NOT NULL,
    `instrument_id` int NOT NULL,
    `type` enum('buy','sell') NOT NULL,
    `quantity` decimal(20,8) NOT NULL,
    `price` decimal(15,2) NOT NULL,
    `fee` decimal(15,2) NOT NULL,
    `transaction_date` date NOT NULL,
    `notes` text,
    PRIMARY KEY (`id`),
    CONSTRAINT `instrument_tx_instrument_id_instruments_id_fk`
        FOREIGN KEY (`instrument_id`) REFERENCES `instruments`(`id`) ON DELETE CASCADE ON UPDATE CASCADE
) DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `documents` (
    `id` int AUTO_INCREMENT NOT NULL,
    `user_id` int NOT NULL,
    `title` varchar(255) NOT NULL,
    `description` text,
    `category` enum('FINANCIAL','PERSONAL','INVESTMENT','OTHER') NOT NULL,
    `original_filename` varchar(255) NOT NULL,
    `stored_filename` varchar(255) NOT NULL,
    `file_path` varchar(500) NOT NULL,
    `mime_type` varchar(100) NOT NULL,
    `size` int NOT NULL,
    `uploaded_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    PRIMARY KEY (`id`),
    CONSTRAINT `documents_user_id_users_id_fk`
        FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE CASCADE ON UPDATE CASCADE
) DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `health_profiles` (
    `id` int AUTO_INCREMENT NOT NULL,
    `user_id` int NOT NULL,
    `birth_date` date,
    `gender` varchar(20),
    `blood_type` varchar(10),
    `height_cm` decimal(6,2) NOT NULL DEFAULT '170.00',
    `weight_kg` decimal(6,2) NOT NULL DEFAULT '65.00',
    `target_weight_kg` decimal(6,2),
    `allergies` text,
    `notes` text,
    `updated_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (`id`),
    UNIQUE KEY `health_profiles_user_id_key` (`user_id`),
    CONSTRAINT `health_profiles_user_id_users_id_fk`
        FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE CASCADE ON UPDATE CASCADE
) DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `health_logs` (
    `id` int AUTO_INCREMENT NOT NULL,
    `user_id` int NOT NULL,
    `logged_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    `weight_kg` decimal(6,2) NOT NULL,
    `height_cm` decimal(6,2) NOT NULL,
    `bmi` decimal(5,2) NOT NULL,
    `blood_pressure` varchar(20),
    `heart_rate` int,
    `notes` text,
    PRIMARY KEY (`id`),
    CONSTRAINT `health_logs_user_id_users_id_fk`
        FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE CASCADE ON UPDATE CASCADE
) DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `health_obligations` (
    `id` int AUTO_INCREMENT NOT NULL,
    `user_id` int NOT NULL,
    `title` varchar(255) NOT NULL,
    `category` varchar(50) NOT NULL DEFAULT 'routine',
    `frequency` varchar(50) NOT NULL DEFAULT 'once',
    `target_count` int NOT NULL DEFAULT 1,
    `completed_count` int NOT NULL DEFAULT 0,
    `due_date` date,
    `is_completed` tinyint(1) NOT NULL DEFAULT 0,
    `completed_at` datetime(3),
    `notes` text,
    `created_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    `updated_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (`id`),
    CONSTRAINT `health_obligations_user_id_users_id_fk`
        FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE CASCADE ON UPDATE CASCADE
) DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
