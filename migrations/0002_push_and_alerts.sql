-- Web Push Subscriptions & Asset Price Alerts

CREATE TABLE IF NOT EXISTS `push_subscriptions` (
    `id` int AUTO_INCREMENT NOT NULL,
    `user_id` int NOT NULL,
    `endpoint` text NOT NULL,
    `endpoint_hash` char(64) NOT NULL,
    `p256dh` varchar(255) NOT NULL,
    `auth` varchar(255) NOT NULL,
    `user_agent` varchar(255) NULL,
    `created_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    `last_used_at` datetime(3) NULL,
    PRIMARY KEY (`id`),
    UNIQUE KEY `push_subscriptions_endpoint_hash_key` (`endpoint_hash`),
    KEY `push_subscriptions_user_id_idx` (`user_id`),
    CONSTRAINT `push_subscriptions_user_id_users_id_fk`
        FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE CASCADE ON UPDATE CASCADE
) DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `price_alerts` (
    `id` int AUTO_INCREMENT NOT NULL,
    `user_id` int NOT NULL,
    `asset_type` varchar(20) NOT NULL DEFAULT 'crypto',
    `symbol` varchar(32) NOT NULL,
    `currency` varchar(10) NOT NULL DEFAULT 'USD',
    `condition_type` varchar(20) NOT NULL,
    `target_price` decimal(20,8) NOT NULL,
    `last_checked_price` decimal(20,8) NULL,
    `repeat_mode` varchar(20) NOT NULL DEFAULT 'once',
    `cooldown_minutes` int NOT NULL DEFAULT 60,
    `is_active` boolean NOT NULL DEFAULT true,
    `triggered_at` datetime(3) NULL,
    `created_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    `updated_at` datetime(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (`id`),
    KEY `price_alerts_active_idx` (`is_active`),
    KEY `price_alerts_user_id_idx` (`user_id`),
    CONSTRAINT `price_alerts_user_id_users_id_fk`
        FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE CASCADE ON UPDATE CASCADE
) DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
