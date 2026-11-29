use chrono::{Datelike, Duration, NaiveDate, Utc};
use sqlx::MySqlPool;
use tokio_cron_scheduler::{Job, JobScheduler};

use crate::db::models::WealthCategory;

pub async fn run_monthly_snapshot_for_all_users(
    db: &MySqlPool,
    period_date: NaiveDate,
) -> anyhow::Result<()> {
    let user_ids: Vec<(i32,)> = sqlx::query_as("SELECT DISTINCT user_id FROM wealth_categories")
        .fetch_all(db)
        .await?;

    for (user_id,) in user_ids {
        let categories: Vec<WealthCategory> =
            sqlx::query_as("SELECT * FROM wealth_categories WHERE user_id = ?")
                .bind(user_id)
                .fetch_all(db)
                .await?;

        if categories.is_empty() {
            continue;
        }

        let mut tx = db.begin().await?;
        let res = sqlx::query("INSERT INTO wealth_snapshots (user_id, period) VALUES (?, ?)")
            .bind(user_id)
            .bind(period_date)
            .execute(&mut *tx)
            .await?;

        let snapshot_id = res.last_insert_id() as i32;
        for cat in categories {
            sqlx::query(
                "INSERT INTO snapshot_items (snapshot_id, category_id, amount) VALUES (?, ?, ?)",
            )
            .bind(snapshot_id)
            .bind(cat.id)
            .bind(cat.current_amount.to_string())
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
    }

    Ok(())
}

pub async fn schedule_wealth_snapshot_job(db: MySqlPool) -> anyhow::Result<()> {
    let sched = JobScheduler::new().await?;

    // Run daily at 23:59:00; execute only if tomorrow is day 1 (last day of month)
    let job = Job::new_async("0 59 23 * * *", move |_uuid, _lock| {
        let db = db.clone();
        Box::pin(async move {
            let today = Utc::now().date_naive();
            let tomorrow = today + Duration::days(1);
            if tomorrow.day() != 1 {
                return;
            }

            tracing::info!("[cron] Running monthly wealth snapshot for period {today}");
            if let Err(err) = run_monthly_snapshot_for_all_users(&db, today).await {
                tracing::error!("[cron] Monthly wealth snapshot failed: {err:?}");
            } else {
                tracing::info!("[cron] Monthly wealth snapshot completed");
            }
        })
    })?;

    sched.add(job).await?;
    sched.start().await?;
    tracing::info!("Wealth snapshot cron job scheduled (daily 23:59)");
    Ok(())
}
