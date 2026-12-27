use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{error::AppError, state::AppState, utils::cache::get_or_set_cache};

const SUPPORTED_CURRENCIES: &[&str] = &["idr", "usd", "eur", "sgd"];
const PRICE_CACHE_TTL_SECS: u64 = 300; // 5 minutes
const SYMBOLS_CACHE_TTL_SECS: u64 = 86400; // 24 hours
const BINANCE_DATA_BASE_URL: &str = "https://data-api.binance.vision";

#[derive(Debug, Deserialize)]
struct ChartQuery {
    #[serde(rename = "type")]
    asset_type: Option<String>,
    interval: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OhlcvCandle {
    time: i64,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    volume: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MarketChartResult {
    symbol: String,
    resolved_symbol: String,
    asset_type: String,
    exchange: String,
    currency: String,
    range: String,
    interval: String,
    source: String,
    latest_price: f64,
    change: f64,
    change_percent: f64,
    period_high: f64,
    period_low: f64,
    candles: Vec<OhlcvCandle>,
    fetched_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
struct CryptoPriceQuery {
    currency: Option<String>,
}

#[derive(Debug, Deserialize)]
struct StockSearchQuery {
    q: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CryptoSymbolEntry {
    symbol: String,
    id: String,
    name: String,
    image: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CryptoPriceResult {
    symbol: String,
    price: f64,
    #[serde(rename = "change24h")]
    change_24h: Option<f64>,
    #[serde(rename = "changePercent24h")]
    change_percent_24h: Option<f64>,
    currency: String,
    source: String,
    fetched_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StockSearchMatch {
    symbol: String,
    name: String,
    exchange: String,
    #[serde(rename = "type")]
    quote_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StockPriceResult {
    symbol: String,
    resolved_ticker: String,
    price: f64,
    #[serde(rename = "change24h")]
    change_24h: Option<f64>,
    #[serde(rename = "changePercent24h")]
    change_percent_24h: Option<f64>,
    logo_url: Option<String>,
    currency: String,
    source: String,
    fetched_at: DateTime<Utc>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/rate", get(get_exchange_rate))
        .route("/chart/{symbol}", get(get_market_chart))
        .route("/crypto/symbols", get(get_crypto_symbols))
        .route("/crypto/{symbol}", get(get_crypto_price))
        .route("/stock/search", get(search_stock))
        .route("/stock/resolve", get(resolve_stock))
        .route("/stock/{symbol}", get(get_stock_price))
}

#[derive(Debug, Deserialize)]
struct RateQuery {
    from: Option<String>,
    to: Option<String>,
}

async fn get_exchange_rate(
    State(state): State<AppState>,
    Query(query): Query<RateQuery>,
) -> Result<impl IntoResponse, AppError> {
    let from = query.from.unwrap_or_else(|| "USD".to_string()).to_uppercase();
    let to = query.to.unwrap_or_else(|| "IDR".to_string()).to_uppercase();
    let pair = format!("{from}{to}=X");
    let cache_key = format!("currency:rate:{from}:{to}");

    let mut redis = state.redis.clone();
    let http = state.http.clone();

    let rate = get_or_set_cache(&mut redis, &cache_key, 3600, || async move {
        let quote = yahoo_quote(&http, &pair, None).await?;
        Ok(quote.price)
    })
    .await?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "from": from,
            "to": to,
            "rate": rate,
            "source": "yahoo"
        })),
    ))
}

async fn fetch_crypto_symbols_list(state: &AppState) -> Result<Vec<CryptoSymbolEntry>, AppError> {
    let mut redis = state.redis.clone();
    let http = state.http.clone();

    get_or_set_cache(
        &mut redis,
        "currency:crypto:symbols",
        SYMBOLS_CACHE_TTL_SECS,
        || async move {
            #[derive(Deserialize)]
            struct CgCoin {
                id: String,
                symbol: String,
                name: String,
                image: String,
            }

            let url = "https://api.coingecko.com/api/v3/coins/markets?vs_currency=usd&order=market_cap_desc&per_page=100&page=1";
            let coins: Vec<CgCoin> = http
                .get(url)
                .send()
                .await
                .map_err(|e| AppError::Internal(e.into()))?
                .json()
                .await
                .map_err(|e| AppError::Internal(e.into()))?;

            Ok(coins
                .into_iter()
                .map(|c| CryptoSymbolEntry {
                    symbol: c.symbol.to_uppercase(),
                    id: c.id,
                    name: c.name,
                    image: c.image,
                })
                .collect())
        },
    )
    .await
}

async fn get_crypto_symbols(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let symbols = fetch_crypto_symbols_list(&state).await?;
    Ok((StatusCode::OK, Json(json!({ "symbols": symbols }))))
}

async fn fetch_binance_fallback(
    http: &reqwest::Client,
    symbol: &str,
    currency: &str,
) -> Option<CryptoPriceResult> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct BinanceTicker {
        last_price: String,
        price_change_percent: String,
    }

    let pair = format!("{}USDT", symbol.to_uppercase());
    let url = format!("{BINANCE_DATA_BASE_URL}/api/v3/ticker/24hr?symbol={pair}");
    let resp = http.get(&url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let data = resp.json::<BinanceTicker>().await.ok()?;
    let usd_price: f64 = data.last_price.parse().ok()?;
    let change_pct: Option<f64> = data.price_change_percent.parse().ok();

    let final_price = match currency {
        "idr" => usd_price * 16250.0,
        "eur" => usd_price * 0.92,
        "sgd" => usd_price * 1.34,
        _ => usd_price,
    };

    Some(CryptoPriceResult {
        symbol: symbol.to_uppercase(),
        price: final_price,
        change_24h: change_pct,
        change_percent_24h: change_pct,
        currency: currency.to_uppercase(),
        source: "binance".to_string(),
        fetched_at: Utc::now(),
    })
}

async fn get_crypto_price(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
    Query(query): Query<CryptoPriceQuery>,
) -> Result<impl IntoResponse, AppError> {
    let currency = query
        .currency
        .unwrap_or_else(|| "usd".to_string())
        .to_lowercase();

    if !SUPPORTED_CURRENCIES.contains(&currency.as_str()) {
        return Err(AppError::BadRequest(format!(
            "Unsupported currency '{currency}'. Supported: {}",
            SUPPORTED_CURRENCIES.join(", ")
        )));
    }

    let sym_upper = symbol.to_uppercase();
    let cache_key = format!("price:crypto:{sym_upper}:{currency}");
    let mut redis = state.redis.clone();

    let symbols = fetch_crypto_symbols_list(&state).await.unwrap_or_default();
    let coin_id = symbols
        .iter()
        .find(|s| s.symbol == sym_upper)
        .map(|s| s.id.clone())
        .unwrap_or_else(|| symbol.to_lowercase());

    let http = state.http.clone();
    let cur_clone = currency.clone();

    let price = get_or_set_cache(&mut redis, &cache_key, PRICE_CACHE_TTL_SECS, || async move {
        let url = format!(
            "https://api.coingecko.com/api/v3/simple/price?ids={coin_id}&vs_currencies={cur_clone}&include_24hr_change=true"
        );
        if let Ok(resp) = http.get(&url).send().await
            && resp.status().is_success()
            && let Ok(map) = resp.json::<HashMap<String, HashMap<String, f64>>>().await
            && let Some(entry) = map.get(&coin_id)
            && let Some(&p) = entry.get(&cur_clone)
        {
            let change_key = format!("{cur_clone}_24h_change");
            let change = entry.get(&change_key).copied();
            return Ok(CryptoPriceResult {
                symbol: sym_upper.clone(),
                price: p,
                change_24h: change,
                change_percent_24h: change,
                currency: cur_clone.to_uppercase(),
                source: "coingecko".to_string(),
                fetched_at: Utc::now(),
            });
        }

        if let Some(fallback) = fetch_binance_fallback(&http, &sym_upper, &cur_clone).await {
            return Ok(fallback);
        }

        Err(AppError::BadRequest(
            "Failed to fetch price from CoinGecko".to_string(),
        ))
    })
    .await?;

    Ok((StatusCode::OK, Json(json!({ "price": price }))))
}

async fn yahoo_search(
    http: &reqwest::Client,
    query: &str,
) -> Result<Vec<StockSearchMatch>, AppError> {
    let url = format!(
        "https://query1.finance.yahoo.com/v1/finance/search?q={}&quotesCount=10&newsCount=0",
        urlencoding_simple(query)
    );
    let resp = http
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    let body: Value = resp.json().await.map_err(|e| AppError::Internal(e.into()))?;

    let quotes = body
        .get("quotes")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let matches = quotes
        .into_iter()
        .filter_map(|q| {
            let symbol = q.get("symbol")?.as_str()?.to_string();
            let name = q
                .get("shortname")
                .or_else(|| q.get("longname"))
                .and_then(|v| v.as_str())
                .unwrap_or(&symbol)
                .to_string();
            let exchange = q
                .get("exchange")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let quote_type = q
                .get("quoteType")
                .and_then(|v| v.as_str())
                .unwrap_or("EQUITY")
                .to_string();
            Some(StockSearchMatch {
                symbol,
                name,
                exchange,
                quote_type,
            })
        })
        .collect();

    Ok(matches)
}

async fn fetch_yahoo_cookie_crumb(http: &reqwest::Client) -> Option<(String, String)> {
    let fc_resp = http
        .get("https://fc.yahoo.com")
        .header("User-Agent", "Mozilla/5.0")
        .send()
        .await
        .ok()?;

    let cookie = fc_resp
        .headers()
        .get_all(reqwest::header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .filter_map(|s| s.split(';').next())
        .collect::<Vec<_>>()
        .join("; ");

    if cookie.is_empty() {
        return None;
    }

    let crumb = http
        .get("https://query1.finance.yahoo.com/v1/test/getcrumb")
        .header("User-Agent", "Mozilla/5.0")
        .header(reqwest::header::COOKIE, &cookie)
        .send()
        .await
        .ok()?
        .text()
        .await
        .ok()?;

    if crumb.trim().is_empty() {
        return None;
    }

    Some((cookie, crumb.trim().to_string()))
}

async fn fetch_stock_logo_url(
    http: &reqwest::Client,
    symbol: &str,
    logo_dev_key: Option<&str>,
) -> Option<String> {
    let token = logo_dev_key.filter(|s| !s.is_empty())?;
    let (cookie, crumb) = fetch_yahoo_cookie_crumb(http).await?;

    let summary_url = format!(
        "https://query1.finance.yahoo.com/v10/finance/quoteSummary/{}?modules=assetProfile&crumb={}",
        urlencoding_simple(symbol),
        urlencoding_simple(&crumb)
    );
    let resp = http
        .get(&summary_url)
        .header("User-Agent", "Mozilla/5.0")
        .header(reqwest::header::COOKIE, &cookie)
        .send()
        .await
        .ok()?;

    if !resp.status().is_success() {
        return None;
    }

    let body: Value = resp.json().await.ok()?;
    let website = body
        .pointer("/quoteSummary/result/0/assetProfile/website")
        .and_then(|v| v.as_str())?;

    let cleaned = website
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or("")
        .trim_start_matches("www.");

    if cleaned.is_empty() {
        return None;
    }

    Some(format!(
        "https://img.logo.dev/{cleaned}?token={token}&format=png&size=128"
    ))
}

async fn yahoo_quote(
    http: &reqwest::Client,
    symbol: &str,
    logo_dev_key: Option<&str>,
) -> Result<StockPriceResult, AppError> {
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{}?interval=1d&range=1d",
        urlencoding_simple(symbol)
    );
    let resp = http
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let body: Value = resp.json().await.map_err(|e| AppError::Internal(e.into()))?;
    let meta = body
        .pointer("/chart/result/0/meta")
        .ok_or_else(|| {
            AppError::BadRequest(format!(
                "Failed to fetch price for '{symbol}' from Yahoo Finance"
            ))
        })?;

    let price = meta
        .get("regularMarketPrice")
        .and_then(|v| v.as_f64())
        .ok_or_else(|| {
            AppError::BadRequest(format!(
                "Failed to fetch price for '{symbol}' from Yahoo Finance"
            ))
        })?;

    let prev_close = meta.get("chartPreviousClose").and_then(|v| v.as_f64());
    let (change, change_pct) = match prev_close {
        Some(prev) if prev > 0.0 => {
            let diff = price - prev;
            (Some(diff), Some((diff / prev) * 100.0))
        }
        _ => (None, None),
    };

    let currency = meta
        .get("currency")
        .and_then(|v| v.as_str())
        .unwrap_or("USD")
        .to_string();

    let logo_url = fetch_stock_logo_url(http, symbol, logo_dev_key).await;

    Ok(StockPriceResult {
        symbol: symbol.to_uppercase(),
        resolved_ticker: symbol.to_uppercase(),
        price,
        change_24h: change,
        change_percent_24h: change_pct,
        logo_url,
        currency,
        source: "yahoo".to_string(),
        fetched_at: Utc::now(),
    })
}

fn urlencoding_simple(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            b' ' => "%20".to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

async fn get_stock_price(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let sym = symbol.to_uppercase();
    let cache_key = format!("price:stock:{sym}");
    let mut redis = state.redis.clone();
    let http = state.http.clone();
    let logo_key = state.config.logo_dev_publishable_key.clone();

    let price = get_or_set_cache(&mut redis, &cache_key, PRICE_CACHE_TTL_SECS, || async move {
        yahoo_quote(&http, &sym, logo_key.as_deref()).await
    })
    .await?;

    Ok((StatusCode::OK, Json(json!({ "price": price }))))
}

async fn search_stock(
    State(state): State<AppState>,
    Query(query): Query<StockSearchQuery>,
) -> Result<impl IntoResponse, AppError> {
    let q = query
        .q
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| AppError::BadRequest("Query parameter 'q' is required".to_string()))?;

    let matches = yahoo_search(&state.http, &q).await?;
    Ok((StatusCode::OK, Json(json!({ "matches": matches }))))
}

async fn resolve_stock(
    State(state): State<AppState>,
    Query(query): Query<StockSearchQuery>,
) -> Result<impl IntoResponse, AppError> {
    let q = query
        .q
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| AppError::BadRequest("Query parameter 'q' is required".to_string()))?;

    let matches = yahoo_search(&state.http, &q).await?;
    if matches.is_empty() {
        return Err(AppError::NotFound("STOCK_NOT_FOUND".to_string()));
    }

    let result = if matches.len() == 1 {
        let ticker = matches[0].symbol.clone();
        yahoo_quote(
            &state.http,
            &ticker,
            state.config.logo_dev_publishable_key.as_deref(),
        )
        .await
        .ok()
    } else {
        None
    };

    Ok((
        StatusCode::OK,
        Json(json!({
            "matches": matches,
            "price": result
        })),
    ))
}

pub async fn get_live_price_idr(
    state: &AppState,
    symbol: &str,
    inst_type: &str,
) -> Option<f64> {
    let sym_upper = symbol.trim().to_uppercase();
    let ty = inst_type.trim().to_lowercase();

    if ty == "crypto" {
        let cache_key = format!("price:crypto:{sym_upper}:idr");
        let mut redis = state.redis.clone();
        let symbols = fetch_crypto_symbols_list(state).await.unwrap_or_default();
        let coin_id = symbols
            .iter()
            .find(|s| s.symbol == sym_upper)
            .map(|s| s.id.clone())
            .unwrap_or_else(|| symbol.to_lowercase());
        let http = state.http.clone();

        let res = get_or_set_cache(&mut redis, &cache_key, PRICE_CACHE_TTL_SECS, || async move {
            let url = format!(
                "https://api.coingecko.com/api/v3/simple/price?ids={coin_id}&vs_currencies=idr&include_24hr_change=true"
            );
            if let Ok(resp) = http.get(&url).send().await
                && resp.status().is_success()
                && let Ok(map) = resp.json::<HashMap<String, HashMap<String, f64>>>().await
                && let Some(entry) = map.get(&coin_id)
                && let Some(&p) = entry.get("idr")
            {
                let change = entry.get("idr_24h_change").copied();
                return Ok(CryptoPriceResult {
                    symbol: sym_upper.clone(),
                    price: p,
                    change_24h: change,
                    change_percent_24h: change,
                    currency: "IDR".to_string(),
                    source: "coingecko".to_string(),
                    fetched_at: Utc::now(),
                });
            }
            if let Some(fallback) = fetch_binance_fallback(&http, &sym_upper, "idr").await {
                return Ok(fallback);
            }
            Err(AppError::BadRequest("Failed to fetch crypto price".to_string()))
        })
        .await;

        return res.ok().map(|r| r.price);
    }

    if ty == "stock" {
        let cache_key = format!("price:stock:{sym_upper}");
        let mut redis = state.redis.clone();
        let http = state.http.clone();
        let logo_key = state.config.logo_dev_publishable_key.clone();
        let sym_clone = sym_upper.clone();

        let res = get_or_set_cache(&mut redis, &cache_key, PRICE_CACHE_TTL_SECS, || async move {
            yahoo_quote(&http, &sym_clone, logo_key.as_deref()).await
        })
        .await;

        if let Ok(quote) = res {
            if quote.currency.eq_ignore_ascii_case("IDR") {
                return Some(quote.price);
            }
            // Convert USD/other to IDR using cached exchange rate
            let rate_key = format!("currency:rate:{}:IDR", quote.currency.to_uppercase());
            let mut redis2 = state.redis.clone();
            let http2 = state.http.clone();
            let pair = format!("{}IDR=X", quote.currency.to_uppercase());
            if let Ok(rate) = get_or_set_cache(&mut redis2, &rate_key, 3600, || async move {
                let q = yahoo_quote(&http2, &pair, None).await?;
                Ok(q.price)
            })
            .await
            {
                return Some(quote.price * rate);
            }
            return Some(quote.price);
        }
    }

    None
}

/// Fetch live asset price in the requested target currency (`"USD"` or `"IDR"`),
/// using short-TTL Redis caching so background price alert watchers do not hit rate limits.
pub async fn get_live_price(
    state: &AppState,
    symbol: &str,
    inst_type: &str,
    target_currency: &str,
) -> Option<f64> {
    let cur = target_currency.trim().to_uppercase();
    if cur == "IDR" {
        return get_live_price_idr(state, symbol, inst_type).await;
    }

    let sym_upper = symbol.trim().to_uppercase();
    let ty = inst_type.trim().to_lowercase();

    if ty == "crypto" {
        let cur_lower = cur.to_lowercase();
        let cache_key = format!("price:alert:crypto:{sym_upper}:{cur_lower}");
        let mut redis = state.redis.clone();
        let http = state.http.clone();
        let sym_clone = sym_upper.clone();
        let cur_clone = cur_lower.clone();

        // Prefer Binance data-api for alert polling (higher rate limit), fallback to CoinGecko
        let symbols = fetch_crypto_symbols_list(state).await.unwrap_or_default();
        let coin_id = symbols
            .iter()
            .find(|s| s.symbol == sym_upper)
            .map(|s| s.id.clone())
            .unwrap_or_else(|| symbol.trim().to_lowercase());

        let res = get_or_set_cache(&mut redis, &cache_key, 30, || async move {
            if let Some(binance) = fetch_binance_fallback(&http, &sym_clone, &cur_clone).await {
                return Ok(binance);
            }
            let url = format!(
                "https://api.coingecko.com/api/v3/simple/price?ids={coin_id}&vs_currencies={cur_clone}&include_24hr_change=true"
            );
            if let Ok(resp) = http.get(&url).send().await
                && resp.status().is_success()
                && let Ok(map) = resp.json::<HashMap<String, HashMap<String, f64>>>().await
                && let Some(entry) = map.get(&coin_id)
                && let Some(&p) = entry.get(&cur_clone)
            {
                let change_key = format!("{cur_clone}_24h_change");
                let change = entry.get(&change_key).copied();
                return Ok(CryptoPriceResult {
                    symbol: sym_clone,
                    price: p,
                    change_24h: change,
                    change_percent_24h: change,
                    currency: cur_clone.to_uppercase(),
                    source: "coingecko".to_string(),
                    fetched_at: Utc::now(),
                });
            }
            Err(AppError::BadRequest("Failed to fetch crypto price".to_string()))
        })
        .await;

        return res.ok().map(|r| r.price);
    }

    if ty == "stock" {
        let cache_key = format!("price:stock:{sym_upper}");
        let mut redis = state.redis.clone();
        let http = state.http.clone();
        let logo_key = state.config.logo_dev_publishable_key.clone();
        let sym_clone = sym_upper.clone();

        let res = get_or_set_cache(&mut redis, &cache_key, PRICE_CACHE_TTL_SECS, || async move {
            yahoo_quote(&http, &sym_clone, logo_key.as_deref()).await
        })
        .await;

        if let Ok(quote) = res {
            if quote.currency.eq_ignore_ascii_case(&cur) {
                return Some(quote.price);
            }
            let rate_key = format!("currency:rate:{}:{cur}", quote.currency.to_uppercase());
            let mut redis2 = state.redis.clone();
            let http2 = state.http.clone();
            let pair = format!("{}{cur}=X", quote.currency.to_uppercase());
            if let Ok(rate) = get_or_set_cache(&mut redis2, &rate_key, 3600, || async move {
                let q = yahoo_quote(&http2, &pair, None).await?;
                Ok(q.price)
            })
            .await
            {
                return Some(quote.price * rate);
            }
            return Some(quote.price);
        }
    }

    None
}

fn normalize_chart_interval(raw: Option<&str>) -> &'static str {
    let trimmed = raw.unwrap_or("1d").trim();
    // Preserve case distinction: "1M" = 1 month, "1m" = 1 minute
    if trimmed == "1M" {
        return "1mo";
    }
    match trimmed.to_lowercase().as_str() {
        "1m" => "1m",
        "5m" => "5m",
        "15m" => "15m",
        "30m" => "30m",
        "1h" | "1j" | "60m" => "1h",
        "4h" | "4j" => "4h",
        "1d" => "1d",
        "1w" | "1wk" => "1w",
        "1mo" => "1mo",
        _ => "1d",
    }
}

fn chart_cache_ttl(interval: &str) -> u64 {
    match interval {
        "1m" | "5m" => 30,
        "15m" | "30m" => 60,
        "1h" => 180,
        _ => 600,
    }
}

/// Returns (binance_interval, limit_per_batch, max_batches) for full all-time history
fn binance_params_for_interval(interval: &str) -> (&'static str, usize, usize) {
    match interval {
        "1m" => ("1m", 1000, 1),
        "5m" => ("5m", 1000, 1),
        "15m" => ("15m", 1000, 1),
        "30m" => ("30m", 1000, 1),
        "1h" => ("1h", 1000, 2),   // ~83 days (24 bars/day)
        "4h" => ("4h", 1000, 2),   // ~333 days (6 bars/day)
        "1d" => ("1d", 1000, 5),   // up to 5000 days (~13.7 years, full Binance listing history)
        "1w" => ("1w", 1000, 1),   // up to ~19 years (full all-time)
        "1mo" => ("1M", 1000, 1),  // up to ~83 years (full all-time)
        _ => ("1d", 1000, 5),
    }
}

/// Returns (yahoo_api_interval, yahoo_api_range, display_interval, resample_4h)
/// Always uses maximum reliable Yahoo Finance lookback ("ALL") for each interval
fn yahoo_params_for_interval(interval: &str) -> (&'static str, &'static str, &'static str, bool) {
    match interval {
        "1m" => ("1m", "5d", "1m", false),
        "5m" => ("5m", "60d", "5m", false),
        "15m" => ("15m", "60d", "15m", false),
        "30m" => ("30m", "60d", "30m", false),
        "1h" => ("60m", "2y", "1h", false),
        "4h" => ("60m", "2y", "4h", true),
        "1d" => ("1d", "max", "1d", false),
        "1w" => ("1wk", "max", "1w", false),
        "1mo" => ("1mo", "max", "1mo", false),
        _ => ("1d", "max", "1d", false),
    }
}

fn resample_candles_4h(candles: Vec<OhlcvCandle>) -> Vec<OhlcvCandle> {
    const BUCKET_SECS: i64 = 4 * 3600;
    let mut out: Vec<OhlcvCandle> = Vec::new();
    for c in candles {
        let bucket = (c.time / BUCKET_SECS) * BUCKET_SECS;
        if let Some(last) = out.last_mut()
            && last.time == bucket
        {
            if c.high > last.high {
                last.high = c.high;
            }
            if c.low < last.low {
                last.low = c.low;
            }
            last.close = c.close;
            last.volume += c.volume;
        } else {
            out.push(OhlcvCandle {
                time: bucket,
                open: c.open,
                high: c.high,
                low: c.low,
                close: c.close,
                volume: c.volume,
            });
        }
    }
    out
}

fn normalize_binance_base(symbol: &str) -> String {
    let upper = symbol.trim().to_uppercase();
    if let Some(base) = upper.strip_suffix("-USD") {
        return base.to_string();
    }
    if let Some(base) = upper.strip_suffix("/USDT") {
        return base.to_string();
    }
    if let Some(base) = upper.strip_suffix("USDT")
        && !base.is_empty()
    {
        return base.to_string();
    }
    upper
}

fn format_exchange_label(raw: &str, symbol: &str) -> String {
    let up = raw.trim().to_uppercase();
    if up == "JKT" || symbol.to_uppercase().ends_with(".JK") {
        return "IDX".to_string();
    }
    match up.as_str() {
        "NMS" | "NGM" | "NCM" | "NASDAQGS" | "NASDAQGM" => "NASDAQ".to_string(),
        "NYQ" | "NYSE" => "NYSE".to_string(),
        "PCX" | "ASE" => "US ETF".to_string(),
        "CCC" => "CRYPTO".to_string(),
        "" => "MARKET".to_string(),
        other => other.to_string(),
    }
}

fn finalize_chart_result(
    symbol: String,
    resolved_symbol: String,
    asset_type: String,
    exchange: String,
    currency: String,
    interval: String,
    source: String,
    mut candles: Vec<OhlcvCandle>,
) -> Result<MarketChartResult, AppError> {
    candles.sort_by_key(|c| c.time);
    candles.dedup_by_key(|c| c.time);

    if candles.is_empty() {
        return Err(AppError::NotFound(format!(
            "No chart candles available for '{symbol}'"
        )));
    }

    let last = &candles[candles.len() - 1];
    let latest_price = last.close;
    let baseline = if candles.len() >= 2 {
        candles[candles.len() - 2].close
    } else {
        last.open
    };
    let change = latest_price - baseline;
    let change_percent = if baseline > 0.0 {
        (change / baseline) * 100.0
    } else {
        0.0
    };

    let mut period_high = f64::NEG_INFINITY;
    let mut period_low = f64::INFINITY;
    for c in &candles {
        if c.high > period_high {
            period_high = c.high;
        }
        if c.low < period_low {
            period_low = c.low;
        }
    }

    Ok(MarketChartResult {
        symbol,
        resolved_symbol,
        asset_type,
        exchange,
        currency,
        range: "ALL".to_string(),
        interval,
        source,
        latest_price,
        change,
        change_percent,
        period_high,
        period_low,
        candles,
        fetched_at: Utc::now(),
    })
}

async fn fetch_binance_klines(
    http: &reqwest::Client,
    symbol: &str,
    interval: &str,
) -> Result<MarketChartResult, AppError> {
    let base = normalize_binance_base(symbol);
    let pair = format!("{base}USDT");
    let (binance_iv, limit, max_batches) = binance_params_for_interval(interval);

    let mut candles: Vec<OhlcvCandle> = Vec::with_capacity(limit * max_batches);
    let mut end_time_ms: Option<i64> = None;

    for batch_idx in 0..max_batches {
        let url = match end_time_ms {
            Some(et) => format!(
                "{BINANCE_DATA_BASE_URL}/api/v3/klines?symbol={}&interval={binance_iv}&limit={limit}&endTime={et}",
                urlencoding_simple(&pair)
            ),
            None => format!(
                "{BINANCE_DATA_BASE_URL}/api/v3/klines?symbol={}&interval={binance_iv}&limit={limit}",
                urlencoding_simple(&pair)
            ),
        };

        let resp = http
            .get(&url)
            .send()
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

        if !resp.status().is_success() {
            if batch_idx == 0 {
                return Err(AppError::BadRequest(format!(
                    "Binance returned status {} for '{pair}'",
                    resp.status()
                )));
            }
            break;
        }

        let rows: Vec<Vec<Value>> = resp.json().await.map_err(|e| AppError::Internal(e.into()))?;
        let row_count = rows.len();
        if row_count == 0 {
            break;
        }

        let mut earliest_open_ms: Option<i64> = None;
        for row in rows {
            if row.len() < 6 {
                continue;
            }
            let Some(open_ms) = row[0].as_i64() else {
                continue;
            };
            earliest_open_ms = Some(match earliest_open_ms {
                Some(prev) => prev.min(open_ms),
                None => open_ms,
            });

            let parse_f64 = |v: &Value| -> Option<f64> {
                v.as_str()
                    .and_then(|s| s.parse::<f64>().ok())
                    .or_else(|| v.as_f64())
            };

            let (Some(open), Some(high), Some(low), Some(close)) = (
                parse_f64(&row[1]),
                parse_f64(&row[2]),
                parse_f64(&row[3]),
                parse_f64(&row[4]),
            ) else {
                continue;
            };
            let volume = parse_f64(&row[5]).unwrap_or(0.0);

            if open.is_finite() && high.is_finite() && low.is_finite() && close.is_finite() {
                candles.push(OhlcvCandle {
                    time: open_ms / 1000,
                    open,
                    high,
                    low,
                    close,
                    volume,
                });
            }
        }

        if row_count < limit {
            break;
        }
        match earliest_open_ms {
            Some(first_ms) if first_ms > 0 => end_time_ms = Some(first_ms - 1),
            _ => break,
        }
    }

    finalize_chart_result(
        base,
        pair,
        "crypto".to_string(),
        "BINANCE".to_string(),
        "USD".to_string(),
        interval.to_string(),
        "binance".to_string(),
        candles,
    )
}

async fn fetch_yahoo_chart_once(
    http: &reqwest::Client,
    display_symbol: &str,
    yahoo_symbol: &str,
    asset_type: &str,
    yahoo_interval: &str,
    yahoo_range: &str,
    display_interval: &str,
    resample_4h: bool,
) -> Result<MarketChartResult, AppError> {
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{}?interval={yahoo_interval}&range={yahoo_range}",
        urlencoding_simple(yahoo_symbol)
    );

    let resp = http
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    if !resp.status().is_success() {
        return Err(AppError::BadRequest(format!(
            "Yahoo Finance returned status {} for '{yahoo_symbol}'",
            resp.status()
        )));
    }

    let body: Value = resp.json().await.map_err(|e| AppError::Internal(e.into()))?;
    let result = body.pointer("/chart/result/0").ok_or_else(|| {
        AppError::NotFound(format!(
            "Failed to fetch chart for '{yahoo_symbol}' from Yahoo Finance"
        ))
    })?;

    let meta = result.get("meta");
    let currency = meta
        .and_then(|m| m.get("currency"))
        .and_then(|v| v.as_str())
        .unwrap_or("USD")
        .to_uppercase();
    let raw_exchange = meta
        .and_then(|m| m.get("exchangeName"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let exchange = format_exchange_label(raw_exchange, yahoo_symbol);

    let timestamps = result
        .get("timestamp")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let quote = result.pointer("/indicators/quote/0");
    let opens = quote.and_then(|q| q.get("open")).and_then(|v| v.as_array());
    let highs = quote.and_then(|q| q.get("high")).and_then(|v| v.as_array());
    let lows = quote.and_then(|q| q.get("low")).and_then(|v| v.as_array());
    let closes = quote.and_then(|q| q.get("close")).and_then(|v| v.as_array());
    let volumes = quote
        .and_then(|q| q.get("volume"))
        .and_then(|v| v.as_array());

    let mut candles = Vec::with_capacity(timestamps.len());
    for (idx, ts_val) in timestamps.iter().enumerate() {
        let Some(ts) = ts_val.as_i64() else {
            continue;
        };
        let get_f64 = |arr: Option<&Vec<Value>>| -> Option<f64> {
            arr.and_then(|a| a.get(idx)).and_then(|v| v.as_f64())
        };

        let Some(close) = get_f64(closes) else {
            continue;
        };
        let open = get_f64(opens).unwrap_or(close);
        let high = get_f64(highs).unwrap_or(open.max(close));
        let low = get_f64(lows).unwrap_or(open.min(close));
        let volume = get_f64(volumes).unwrap_or(0.0);

        if open.is_finite() && high.is_finite() && low.is_finite() && close.is_finite() {
            candles.push(OhlcvCandle {
                time: ts,
                open,
                high,
                low,
                close,
                volume,
            });
        }
    }

    if resample_4h {
        candles.sort_by_key(|c| c.time);
        candles.dedup_by_key(|c| c.time);
        candles = resample_candles_4h(candles);
    }

    finalize_chart_result(
        display_symbol.to_uppercase(),
        yahoo_symbol.to_uppercase(),
        asset_type.to_string(),
        exchange,
        currency,
        display_interval.to_string(),
        "yahoo".to_string(),
        candles,
    )
}

async fn fetch_market_chart_uncached(
    http: &reqwest::Client,
    symbol: &str,
    asset_type: &str,
    interval: &str,
) -> Result<MarketChartResult, AppError> {
    let sym_upper = symbol.trim().to_uppercase();
    let ty = asset_type.trim().to_lowercase();

    if ty == "crypto" {
        if let Ok(chart) = fetch_binance_klines(http, &sym_upper, interval).await {
            return Ok(chart);
        }

        let base = normalize_binance_base(&sym_upper);
        let yahoo_sym = format!("{base}-USD");
        let (yahoo_iv, yahoo_range, display_iv, resample_4h) = yahoo_params_for_interval(interval);
        return fetch_yahoo_chart_once(
            http,
            &base,
            &yahoo_sym,
            "crypto",
            yahoo_iv,
            yahoo_range,
            display_iv,
            resample_4h,
        )
        .await;
    }

    let (yahoo_iv, yahoo_range, display_iv, resample_4h) = yahoo_params_for_interval(interval);
    fetch_yahoo_chart_once(
        http,
        &sym_upper,
        &sym_upper,
        "stock",
        yahoo_iv,
        yahoo_range,
        display_iv,
        resample_4h,
    )
    .await
}

async fn get_market_chart(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
    Query(query): Query<ChartQuery>,
) -> Result<impl IntoResponse, AppError> {
    let sym_clean = symbol.trim().to_uppercase();
    if sym_clean.is_empty() {
        return Err(AppError::BadRequest("Symbol is required".to_string()));
    }

    let asset_type = query
        .asset_type
        .as_deref()
        .unwrap_or("stock")
        .trim()
        .to_lowercase();
    let normalized_type = if asset_type == "crypto" {
        "crypto".to_string()
    } else {
        "stock".to_string()
    };

    let interval = normalize_chart_interval(query.interval.as_deref());
    let ttl = chart_cache_ttl(interval);
    let cache_key = format!("chart:v4:{normalized_type}:{sym_clean}:{interval}");

    let mut redis = state.redis.clone();
    let http = state.http.clone();
    let sym_clone = sym_clean.clone();
    let ty_clone = normalized_type.clone();

    let chart = get_or_set_cache(&mut redis, &cache_key, ttl, || async move {
        fetch_market_chart_uncached(&http, &sym_clone, &ty_clone, interval).await
    })
    .await?;

    Ok((StatusCode::OK, Json(json!({ "chart": chart }))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_http() -> reqwest::Client {
        reqwest::Client::builder()
            .user_agent("backend-ledger-rs/0.1")
            .build()
            .expect("client")
    }

    #[test]
    fn test_symbol_and_exchange_normalization() {
        assert_eq!(normalize_binance_base("btc"), "BTC");
        assert_eq!(normalize_binance_base("BTCUSDT"), "BTC");
        assert_eq!(normalize_binance_base("eth-usd"), "ETH");
        assert_eq!(format_exchange_label("JKT", "BBCA.JK"), "IDX");
        assert_eq!(format_exchange_label("NMS", "AAPL"), "NASDAQ");
        assert_eq!(normalize_chart_interval(Some("1m")), "1m");
        assert_eq!(normalize_chart_interval(Some("1M")), "1mo");
        assert_eq!(normalize_chart_interval(Some("1mo")), "1mo");
        assert_eq!(normalize_chart_interval(Some("1j")), "1h");
        assert_eq!(normalize_chart_interval(Some("4j")), "4h");
        assert_eq!(normalize_chart_interval(Some("1D")), "1d");
        assert_eq!(normalize_chart_interval(Some("1W")), "1w");
    }

    #[tokio::test]
    async fn live_test_binance_btc_chart() {
        let http = test_http();
        // Daily (1D) full history
        let chart_1d = fetch_market_chart_uncached(&http, "BTC", "crypto", "1d")
            .await
            .expect("Binance BTC 1d chart should succeed");
        assert_eq!(chart_1d.source, "binance");
        assert_eq!(chart_1d.exchange, "BINANCE");
        assert_eq!(chart_1d.range, "ALL");
        assert_eq!(chart_1d.interval, "1d");
        assert!(chart_1d.candles.len() >= 365);

        // Monthly (1M / 1mo) full history
        let chart_1mo = fetch_market_chart_uncached(&http, "BTC", "crypto", "1mo")
            .await
            .expect("Binance BTC 1mo chart should succeed");
        assert_eq!(chart_1mo.interval, "1mo");
        assert!(chart_1mo.candles.len() >= 24);
    }

    #[tokio::test]
    async fn live_test_idx_bbca_chart() {
        let http = test_http();
        // Daily max history + Monthly max history + Resampled 4h
        let chart_1d = fetch_market_chart_uncached(&http, "BBCA.JK", "stock", "1d")
            .await
            .expect("IDX BBCA.JK 1d max chart should succeed");
        assert_eq!(chart_1d.source, "yahoo");
        assert_eq!(chart_1d.exchange, "IDX");
        assert_eq!(chart_1d.currency, "IDR");
        assert!(chart_1d.candles.len() >= 200);

        let chart_1mo = fetch_market_chart_uncached(&http, "BBCA.JK", "stock", "1mo")
            .await
            .expect("IDX BBCA.JK 1mo max chart should succeed");
        assert_eq!(chart_1mo.interval, "1mo");
        assert!(chart_1mo.candles.len() >= 24);

        let chart_4h = fetch_market_chart_uncached(&http, "BBCA.JK", "stock", "4h")
            .await
            .expect("IDX BBCA.JK 4h chart should succeed");
        assert_eq!(chart_4h.interval, "4h");
        assert!(chart_4h.candles.len() >= 10);
    }

    #[tokio::test]
    async fn live_test_us_aapl_chart() {
        let http = test_http();
        let chart_1h = fetch_market_chart_uncached(&http, "AAPL", "stock", "1h")
            .await
            .expect("US AAPL 1h chart should succeed");
        assert_eq!(chart_1h.source, "yahoo");
        assert_eq!(chart_1h.exchange, "NASDAQ");
        assert_eq!(chart_1h.currency, "USD");
        assert_eq!(chart_1h.interval, "1h");
        assert!(chart_1h.candles.len() >= 100);

        let chart_1m = fetch_market_chart_uncached(&http, "AAPL", "stock", "1m")
            .await
            .expect("US AAPL 1m chart should succeed");
        assert_eq!(chart_1m.interval, "1m");
        assert!(chart_1m.candles.len() >= 10);
    }
}
