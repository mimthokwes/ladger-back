use std::time::Instant;

use axum::{extract::Request, middleware::Next, response::Response};

pub async fn http_logger(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let path = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str().to_string())
        .unwrap_or_else(|| req.uri().path().to_string());

    let start = Instant::now();
    let response = next.run(req).await;
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    let status = response.status().as_u16();

    if status >= 500 {
        tracing::error!("{method} {path} -> {status} ({elapsed_ms:.2} ms)");
    } else if status >= 400 {
        tracing::warn!("{method} {path} -> {status} ({elapsed_ms:.2} ms)");
    } else {
        tracing::info!("{method} {path} -> {status} ({elapsed_ms:.2} ms)");
    }

    response
}
