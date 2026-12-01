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
    let url = format!("https://api.binance.com/api/v3/ticker/24hr?symbol={pair}");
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
