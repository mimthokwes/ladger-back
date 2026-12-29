use std::{collections::{HashMap, HashSet}, time::Duration};

use chrono::Utc;
use rust_decimal::prelude::ToPrimitive;

use crate::{
    modules::{currency::get_live_price, notifications::PriceAlertRow},
    state::AppState,
    utils::web_push::{WebPushPayload, send_push_to_user},
};

fn format_alert_price(price: f64, currency: &str) -> String {
    if currency.eq_ignore_ascii_case("IDR") {
        let rounded = price.round() as i64;
        let s = rounded.abs().to_string();
        let mut out = String::new();
        for (i, ch) in s.chars().rev().enumerate() {
            if i > 0 && i % 3 == 0 {
                out.push('.');
            }
            out.push(ch);
        }
        let formatted: String = out.chars().rev().collect();
        if rounded < 0 {
            format!("-Rp {formatted}")
        } else {
            format!("Rp {formatted}")
        }
    } else if price >= 100.0 {
        format!("${:.2}", price)
    } else if price >= 1.0 {
        format!("${:.4}", price)
    } else {
        format!("${:.6}", price)
    }
}

pub async fn run_price_alert_cycle(state: &AppState) -> anyhow::Result<()> {
    let alerts: Vec<PriceAlertRow> = sqlx::query_as(
        "SELECT id, user_id, asset_type, symbol, currency, condition_type,
                target_price, last_checked_price, repeat_mode, cooldown_minutes,
                is_active, triggered_at, created_at, updated_at
         FROM price_alerts
         WHERE is_active = true",
    )
    .fetch_all(&state.db)
    .await?;

    if alerts.is_empty() {
        return Ok(());
    }

    // Deduplicate unique (asset_type, symbol, currency) pairs
    let unique_assets: HashSet<(String, String, String)> = alerts
        .iter()
        .map(|a| {
            (
                a.asset_type.to_lowercase(),
                a.symbol.to_uppercase(),
                a.currency.to_uppercase(),
            )
        })
        .collect();

    let mut price_map: HashMap<(String, String, String), f64> = HashMap::new();
    for (asset_type, symbol, currency) in unique_assets {
        if let Some(price) = get_live_price(state, &symbol, &asset_type, &currency).await {
            price_map.insert((asset_type, symbol, currency), price);
        }
    }

    let now = Utc::now();

    for alert in alerts {
        let key = (
            alert.asset_type.to_lowercase(),
            alert.symbol.to_uppercase(),
            alert.currency.to_uppercase(),
        );
        let Some(&current_price) = price_map.get(&key) else {
            continue;
        };

        let Some(target_price) = alert.target_price.to_f64() else {
            continue;
        };

        let prev_price = alert.last_checked_price.and_then(|d| d.to_f64());

        // Always persist latest observed price
        let current_str = format!("{current_price:.8}");
        let _ = sqlx::query("UPDATE price_alerts SET last_checked_price = ? WHERE id = ?")
            .bind(&current_str)
            .bind(alert.id)
            .execute(&state.db)
            .await;

        let Some(prev) = prev_price else {
            // First price observation; wait for next cycle to detect crossing
            continue;
        };

        let crossed = match alert.condition_type.as_str() {
            "cross_above" => prev < target_price && current_price >= target_price,
            "cross_below" => prev > target_price && current_price <= target_price,
            "cross" => {
                (prev < target_price && current_price >= target_price)
                    || (prev > target_price && current_price <= target_price)
            }
            _ => false,
        };

        if !crossed {
            continue;
        }

        if alert.repeat_mode == "cooldown"
            && let Some(last_triggered) = alert.triggered_at
        {
            let elapsed = now.signed_duration_since(last_triggered);
            if elapsed.num_minutes() < alert.cooldown_minutes as i64 {
                continue;
            }
        }

        let target_fmt = format_alert_price(target_price, &alert.currency);
        let current_fmt = format_alert_price(current_price, &alert.currency);
        let direction_label = match alert.condition_type.as_str() {
            "cross_above" => "rose above",
            "cross_below" => "dropped below",
            _ => "crossed",
        };

        let payload = WebPushPayload {
            title: format!("{} {} {}", alert.symbol, direction_label, target_fmt),
            body: format!(
                "Harga {} saat ini {} (target: {})",
                alert.symbol, current_fmt, target_fmt
            ),
            url: "/investment".to_string(),
            tag: Some(format!("price-alert-{}", alert.id)),
        };

        match send_push_to_user(state, alert.user_id, &payload).await {
            Ok(sent) => {
                tracing::info!(
                    "[alerts] Triggered alert id={} ({} {} {}) -> notified {} device(s)",
                    alert.id,
                    alert.symbol,
                    alert.condition_type,
                    target_fmt,
                    sent
                );
            }
            Err(err) => {
                tracing::warn!("[alerts] Failed to send push for alert id={}: {err:?}", alert.id);
            }
        }

        if alert.repeat_mode == "once" {
            let _ = sqlx::query(
                "UPDATE price_alerts SET is_active = false, triggered_at = NOW(3) WHERE id = ?",
            )
            .bind(alert.id)
            .execute(&state.db)
            .await;
        } else {
            let _ = sqlx::query("UPDATE price_alerts SET triggered_at = NOW(3) WHERE id = ?")
                .bind(alert.id)
                .execute(&state.db)
                .await;
        }
    }

    Ok(())
}

pub fn spawn_price_alert_watcher(state: AppState) {
    tokio::spawn(async move {
        // Brief startup delay so DB & Redis settle
        tokio::time::sleep(Duration::from_secs(15)).await;
        let mut ticker = tokio::time::interval(Duration::from_secs(60));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            ticker.tick().await;
            if let Err(err) = run_price_alert_cycle(&state).await {
                tracing::error!("[alerts] Price alert watcher cycle error: {err:?}");
            }
        }
    });
    tracing::info!("Price alert watcher started (interval: 60s)");
}
