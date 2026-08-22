CREATE TABLE `documents` (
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
	CONSTRAINT `documents_id` PRIMARY KEY(`id`)
);
--> statement-breakpoint
CREATE TABLE `health_logs` (
	`id` int AUTO_INCREMENT NOT NULL,
	`user_id` int NOT NULL,
	`logged_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
	`weight_kg` decimal(6,2) NOT NULL,
	`height_cm` decimal(6,2) NOT NULL,
	`bmi` decimal(5,2) NOT NULL,
	`blood_pressure` varchar(20),
	`heart_rate` int,
	`notes` text,
	CONSTRAINT `health_logs_id` PRIMARY KEY(`id`)
);
--> statement-breakpoint
CREATE TABLE `health_obligations` (
	`id` int AUTO_INCREMENT NOT NULL,
	`user_id` int NOT NULL,
	`title` varchar(255) NOT NULL,
	`category` varchar(50) NOT NULL DEFAULT 'routine',
	`frequency` varchar(50) NOT NULL DEFAULT 'once',
	`target_count` int NOT NULL DEFAULT 1,
	`completed_count` int NOT NULL DEFAULT 0,
	`due_date` date,
	`is_completed` boolean NOT NULL DEFAULT false,
	`completed_at` datetime(3),
	`notes` text,
	`created_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
	`updated_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
	CONSTRAINT `health_obligations_id` PRIMARY KEY(`id`)
);
--> statement-breakpoint
CREATE TABLE `health_profiles` (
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
	CONSTRAINT `health_profiles_id` PRIMARY KEY(`id`),
	CONSTRAINT `health_profiles_user_id_key` UNIQUE(`user_id`)
);
--> statement-breakpoint
CREATE TABLE `instrument_tx` (
	`id` int AUTO_INCREMENT NOT NULL,
	`instrument_id` int NOT NULL,
	`type` enum('buy','sell') NOT NULL,
	`quantity` decimal(20,8) NOT NULL,
	`price` decimal(15,2) NOT NULL,
	`fee` decimal(15,2) NOT NULL,
	`transaction_date` date NOT NULL,
	`notes` text,
	CONSTRAINT `instrument_tx_id` PRIMARY KEY(`id`)
);
--> statement-breakpoint
CREATE TABLE `instruments` (
	`id` int AUTO_INCREMENT NOT NULL,
	`user_id` int NOT NULL,
	`symbol` varchar(20) NOT NULL,
	`name` varchar(100) NOT NULL,
	`type` varchar(50) NOT NULL,
	CONSTRAINT `instruments_id` PRIMARY KEY(`id`)
);
--> statement-breakpoint
CREATE TABLE `monthly_cashflows` (
	`id` int AUTO_INCREMENT NOT NULL,
	`user_id` int NOT NULL,
	`period` date NOT NULL,
	`total_income` decimal(15,2) NOT NULL,
	`total_expense` decimal(15,2) NOT NULL,
	`notes` text,
	CONSTRAINT `monthly_cashflows_id` PRIMARY KEY(`id`)
);
--> statement-breakpoint
CREATE TABLE `snapshot_items` (
	`id` int AUTO_INCREMENT NOT NULL,
	`snapshot_id` int NOT NULL,
	`category_id` int NOT NULL,
	`amount` decimal(15,2) NOT NULL,
	CONSTRAINT `snapshot_items_id` PRIMARY KEY(`id`)
);
--> statement-breakpoint
CREATE TABLE `users` (
	`id` int AUTO_INCREMENT NOT NULL,
	`name` varchar(255) NOT NULL,
	`email` varchar(255) NOT NULL,
	`password_hash` varchar(255) NOT NULL,
	`role` enum('user','admin') NOT NULL DEFAULT 'user',
	`created_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
	`updated_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
	CONSTRAINT `users_id` PRIMARY KEY(`id`),
	CONSTRAINT `users_email_key` UNIQUE(`email`)
);
--> statement-breakpoint
CREATE TABLE `wealth_categories` (
	`id` int AUTO_INCREMENT NOT NULL,
	`user_id` int NOT NULL,
	`name` varchar(100) NOT NULL,
	`type` varchar(50) NOT NULL,
	`sort_order` int NOT NULL,
	`current_amount` decimal(15,2) NOT NULL DEFAULT '0.00',
	CONSTRAINT `wealth_categories_id` PRIMARY KEY(`id`)
);
--> statement-breakpoint
CREATE TABLE `wealth_snapshots` (
	`id` int AUTO_INCREMENT NOT NULL,
	`user_id` int NOT NULL,
	`period` date NOT NULL,
	CONSTRAINT `wealth_snapshots_id` PRIMARY KEY(`id`)
);
--> statement-breakpoint
ALTER TABLE `documents` ADD CONSTRAINT `documents_user_id_users_id_fk` FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE cascade ON UPDATE cascade;--> statement-breakpoint
ALTER TABLE `health_logs` ADD CONSTRAINT `health_logs_user_id_users_id_fk` FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE cascade ON UPDATE cascade;--> statement-breakpoint
ALTER TABLE `health_obligations` ADD CONSTRAINT `health_obligations_user_id_users_id_fk` FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE cascade ON UPDATE cascade;--> statement-breakpoint
ALTER TABLE `health_profiles` ADD CONSTRAINT `health_profiles_user_id_users_id_fk` FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE cascade ON UPDATE cascade;--> statement-breakpoint
ALTER TABLE `instrument_tx` ADD CONSTRAINT `instrument_tx_instrument_id_instruments_id_fk` FOREIGN KEY (`instrument_id`) REFERENCES `instruments`(`id`) ON DELETE cascade ON UPDATE cascade;--> statement-breakpoint
ALTER TABLE `instruments` ADD CONSTRAINT `instruments_user_id_users_id_fk` FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE cascade ON UPDATE cascade;--> statement-breakpoint
ALTER TABLE `monthly_cashflows` ADD CONSTRAINT `monthly_cashflows_user_id_users_id_fk` FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE cascade ON UPDATE cascade;--> statement-breakpoint
ALTER TABLE `snapshot_items` ADD CONSTRAINT `snapshot_items_snapshot_id_wealth_snapshots_id_fk` FOREIGN KEY (`snapshot_id`) REFERENCES `wealth_snapshots`(`id`) ON DELETE cascade ON UPDATE cascade;--> statement-breakpoint
ALTER TABLE `snapshot_items` ADD CONSTRAINT `snapshot_items_category_id_wealth_categories_id_fk` FOREIGN KEY (`category_id`) REFERENCES `wealth_categories`(`id`) ON DELETE cascade ON UPDATE cascade;--> statement-breakpoint
ALTER TABLE `wealth_categories` ADD CONSTRAINT `wealth_categories_user_id_users_id_fk` FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE cascade ON UPDATE cascade;--> statement-breakpoint
ALTER TABLE `wealth_snapshots` ADD CONSTRAINT `wealth_snapshots_user_id_users_id_fk` FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE cascade ON UPDATE cascade;