//! OAuth2 refresh-token HTTP client for tastytrade.
//!
//! Enforces:
//! - Sandbox-first default (`https://api.cert.tastyworks.com`).
//! - `User-Agent` and `Accept: application/json` on EVERY request (including `/oauth/token`).
//! - Monotonic 10-minute access-token cache (tokens expire in 15 min; refresh token never rotated).
//! - Single-retry on `401` JSON for non-order requests; zero retry loops on `/oauth/token`.
//! - Exponential backoff with jitter (up to 5 attempts) on `429`/`5xx` for `GET` only.
//! - Zero secret/token logging (`Debug` redacts `client_secret` and `refresh_token`).

use std::fmt;
use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
use reqwest::{Client, Method, StatusCode};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use thiserror::Error;
use tokio::sync::Mutex;
use tokio::time::Instant;

use super::types::{
    AccountBalances, AccountPosition, AccountTransaction, CustomerAccountItem, DryRunResult,
    OptionChainNested, PaginationMeta, TastytradeOrderRequest, TransactionsQuery,
};

/// Default sandbox base URL (`TASTYTRADE_BASE_URL` overrides this).
pub const SANDBOX_BASE_URL: &str = "https://api.cert.tastyworks.com";
/// Production base URL (must be opted into explicitly via `TASTYTRADE_BASE_URL`).
pub const PRODUCTION_BASE_URL: &str = "https://api.tastyworks.com";

const TOKEN_REFRESH_AGE: Duration = Duration::from_secs(600);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_GET_ATTEMPTS: usize = 5;

/// Errors returned by [`TastytradeClient`].
#[derive(Debug, Error)]
pub enum TastytradeError {
    /// Missing required environment variable.
    #[error("missing required environment variable: {0}")]
    MissingEnvVar(&'static str),
    /// OAuth2 token endpoint failed (never retried in a loop).
    #[error("tastytrade OAuth2 token error (HTTP {status}): {code}")]
    Auth {
        /// HTTP status code.
        status: u16,
        /// `error.code` returned by tastytrade.
        code: String,
    },
    /// Missing or malformed `User-Agent` (401 HTML response).
    #[error("tastytrade returned 401 HTML without error.code (check User-Agent header)")]
    MissingUserAgent,
    /// API returned a structured JSON error.
    #[error("tastytrade API error (HTTP {status}, code={code}): {message}")]
    Api {
        /// HTTP status code.
        status: u16,
        /// Machine-readable `error.code`.
        code: String,
        /// Human-readable `error.message`.
        message: String,
        /// Optional validation errors (`error.errors[]`).
        errors: Value,
    },
    /// Order preflight or submission rule violation.
    #[error("order guard rejected request: {0}")]
    OrderGuard(String),
    /// Underlying transport error.
    #[error("HTTP transport error: {0}")]
    Transport(#[from] reqwest::Error),
    /// JSON deserialization error.
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Configuration for [`TastytradeClient`].
#[derive(Clone)]
pub struct TastytradeConfig {
    /// API base URL (defaults to [`SANDBOX_BASE_URL`]).
    pub base_url: String,
    /// OAuth2 client secret (`TASTYTRADE_CLIENT_SECRET`).
    pub client_secret: String,
    /// OAuth2 refresh token (`TASTYTRADE_REFRESH_TOKEN`).
    pub refresh_token: String,
    /// Optional OAuth2 client ID (`TASTYTRADE_CLIENT_ID`).
    pub client_id: Option<String>,
    /// `User-Agent` header sent on every request (`product/version`).
    pub user_agent: String,
}

impl fmt::Debug for TastytradeConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TastytradeConfig")
            .field("base_url", &self.base_url)
            .field("client_secret", &"[REDACTED]")
            .field("refresh_token", &"[REDACTED]")
            .field("client_id", &self.client_id.as_ref().map(|_| "[REDACTED]"))
            .field("user_agent", &self.user_agent)
            .finish()
    }
}

impl TastytradeConfig {
    /// Load configuration exclusively from environment variables.
    ///
    /// Defaults `TASTYTRADE_BASE_URL` to [`SANDBOX_BASE_URL`].
    ///
    /// # Errors
    ///
    /// Returns [`TastytradeError::MissingEnvVar`] if `TASTYTRADE_CLIENT_SECRET`
    /// or `TASTYTRADE_REFRESH_TOKEN` is unset or empty.
    pub fn from_env() -> Result<Self, TastytradeError> {
        let base_url = std::env::var("TASTYTRADE_BASE_URL")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| SANDBOX_BASE_URL.to_owned());
        let client_secret = std::env::var("TASTYTRADE_CLIENT_SECRET")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .ok_or(TastytradeError::MissingEnvVar("TASTYTRADE_CLIENT_SECRET"))?;
        let refresh_token = std::env::var("TASTYTRADE_REFRESH_TOKEN")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .ok_or(TastytradeError::MissingEnvVar("TASTYTRADE_REFRESH_TOKEN"))?;
        let client_id = std::env::var("TASTYTRADE_CLIENT_ID")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        Ok(Self {
            base_url,
            client_secret,
            refresh_token,
            client_id,
            user_agent: "nexus-desk/0.1".to_owned(),
        })
    }

    /// Whether this config targets the sandbox environment.
    #[must_use]
    pub fn is_sandbox(&self) -> bool {
        self.base_url.contains("cert.tastyworks.com")
            || self.base_url.starts_with("http://127.0.0.1")
    }
}

#[derive(Debug, Clone)]
struct CachedToken {
    access_token: String,
    fetched_at: Instant,
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
}

#[derive(Debug, Deserialize)]
struct ItemsEnvelope<T> {
    data: ItemsData<T>,
    #[serde(default)]
    pagination: Option<PaginationMeta>,
}

#[derive(Debug, Deserialize)]
struct ItemsData<T> {
    items: Vec<T>,
}

#[derive(Debug, Deserialize)]
struct SingleEnvelope<T> {
    data: T,
}

/// Async OAuth2 client for tastytrade.
pub struct TastytradeClient {
    config: TastytradeConfig,
    http: Client,
    token_cache: Mutex<Option<CachedToken>>,
}

impl fmt::Debug for TastytradeClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TastytradeClient")
            .field("config", &self.config)
            .finish()
    }
}

impl TastytradeClient {
    /// Construct a new client and log the active environment (without secrets).
    ///
    /// # Errors
    ///
    /// Returns [`TastytradeError::Transport`] if the HTTP client cannot be built.
    pub fn new(config: TastytradeConfig) -> Result<Self, TastytradeError> {
        let mut default_headers = HeaderMap::new();
        let ua = HeaderValue::from_str(&config.user_agent)
            .unwrap_or_else(|_| HeaderValue::from_static("nexus-desk/0.1"));
        default_headers.insert(USER_AGENT, ua);
        default_headers.insert(ACCEPT, HeaderValue::from_static("application/json"));

        let http = Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .default_headers(default_headers)
            .build()?;

        tracing::info!(
            base_url = %config.base_url,
            sandbox = config.is_sandbox(),
            "Initialized TastytradeClient"
        );

        Ok(Self {
            config,
            http,
            token_cache: Mutex::new(None),
        })
    }

    /// Return the active base URL.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.config.base_url
    }

    /// Whether the client is configured for sandbox.
    #[must_use]
    pub fn is_sandbox(&self) -> bool {
        self.config.is_sandbox()
    }

    /// Obtain a valid access token from memory or refresh via `/oauth/token`
    /// when missing or older than 10 minutes.
    async fn get_access_token(&self, force_refresh: bool) -> Result<String, TastytradeError> {
        let mut guard = self.token_cache.lock().await;
        if !force_refresh {
            if let Some(cached) = guard.as_ref() {
                if cached.fetched_at.elapsed() < TOKEN_REFRESH_AGE {
                    return Ok(cached.access_token.clone());
                }
            }
        }

        let mut body = json!({
            "grant_type": "refresh_token",
            "refresh_token": self.config.refresh_token,
            "client_secret": self.config.client_secret,
        });
        if let Some(cid) = &self.config.client_id {
            body["client_id"] = json!(cid);
        }

        let url = format!("{}/oauth/token", self.config.base_url);
        let resp = self
            .http
            .post(&url)
            .header(CONTENT_TYPE, "application/json")
            .header(USER_AGENT, &self.config.user_agent)
            .header(ACCEPT, "application/json")
            .json(&body)
            .send()
            .await?;

        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            let code = serde_json::from_str::<Value>(&text)
                .ok()
                .and_then(|v| v["error"]["code"].as_str().map(str::to_owned))
                .unwrap_or_else(|| "token_request_failed".to_owned());
            return Err(TastytradeError::Auth {
                status: status.as_u16(),
                code,
            });
        }

        let parsed: TokenResponse = serde_json::from_str(&text)?;
        let token = parsed.access_token.clone();
        *guard = Some(CachedToken {
            access_token: parsed.access_token,
            fetched_at: Instant::now(),
        });
        Ok(token)
    }

    fn parse_api_error(status: StatusCode, text: &str) -> TastytradeError {
        if let Ok(v) = serde_json::from_str::<Value>(text) {
            if let Some(err_obj) = v.get("error") {
                let code = err_obj["code"].as_str().unwrap_or("unknown").to_owned();
                let message = err_obj["message"]
                    .as_str()
                    .unwrap_or("API error")
                    .to_owned();
                let errors = err_obj.get("errors").cloned().unwrap_or(Value::Null);
                return TastytradeError::Api {
                    status: status.as_u16(),
                    code,
                    message,
                    errors,
                };
            }
        }
        if status == StatusCode::UNAUTHORIZED {
            return TastytradeError::MissingUserAgent;
        }
        TastytradeError::Api {
            status: status.as_u16(),
            code: "http_error".to_owned(),
            message: format!("HTTP {}", status.as_u16()),
            errors: Value::Null,
        }
    }

    fn backoff_delay(attempt: usize) -> Duration {
        let base_ms = 1000_u64.saturating_mul(1_u64 << attempt.min(3));
        let jitter_ms = u64::from(uuid::Uuid::new_v4().as_bytes()[0]) * 2;
        Duration::from_millis(base_ms + jitter_ms)
    }

    async fn send_json<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        query: Option<&[(String, String)]>,
        body: Option<&Value>,
        is_order: bool,
    ) -> Result<T, TastytradeError> {
        let url = if let Some(q) = query {
            reqwest::Url::parse_with_params(&format!("{}{}", self.config.base_url, path), q)
                .map_or_else(
                    |_| format!("{}{}", self.config.base_url, path),
                    |u| u.into(),
                )
        } else {
            format!("{}{}", self.config.base_url, path)
        };
        let mut refreshed_on_401 = false;
        let max_attempts = if method == Method::GET {
            MAX_GET_ATTEMPTS
        } else {
            1
        };

        for attempt in 0..max_attempts {
            let token = self.get_access_token(false).await?;
            let mut req = self
                .http
                .request(method.clone(), &url)
                .header(USER_AGENT, &self.config.user_agent)
                .header(ACCEPT, "application/json")
                .header(AUTHORIZATION, format!("Bearer {token}"));

            if let Some(b) = body {
                req = req.header(CONTENT_TYPE, "application/json").json(b);
            }

            let resp = match req.send().await {
                Ok(r) => r,
                Err(err) if method == Method::GET && attempt + 1 < max_attempts => {
                    tracing::warn!(attempt, error = %err, "GET transport error, backing off");
                    tokio::time::sleep(Self::backoff_delay(attempt)).await;
                    continue;
                }
                Err(err) => return Err(TastytradeError::Transport(err)),
            };

            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();

            if status.is_success() {
                return Ok(serde_json::from_str::<T>(&text)?);
            }

            if status == StatusCode::UNAUTHORIZED {
                let is_json = serde_json::from_str::<Value>(&text).is_ok();
                if is_json && !is_order && !refreshed_on_401 {
                    refreshed_on_401 = true;
                    let _ = self.get_access_token(true).await?;
                    continue;
                }
                return Err(Self::parse_api_error(status, &text));
            }

            if (status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error())
                && method == Method::GET
                && attempt + 1 < max_attempts
            {
                tokio::time::sleep(Self::backoff_delay(attempt)).await;
                continue;
            }

            return Err(Self::parse_api_error(status, &text));
        }

        Err(TastytradeError::Api {
            status: 503,
            code: "max_retries_exceeded".to_owned(),
            message: "Exhausted GET retry budget".to_owned(),
            errors: Value::Null,
        })
    }

    /// `GET /customers/me/accounts`
    pub async fn list_accounts(&self) -> Result<Vec<CustomerAccountItem>, TastytradeError> {
        let env: ItemsEnvelope<CustomerAccountItem> = self
            .send_json(Method::GET, "/customers/me/accounts", None, None, false)
            .await?;
        Ok(env.data.items)
    }

    /// `GET /accounts/{account_number}/balances`
    pub async fn get_balances(
        &self,
        account_number: &str,
    ) -> Result<AccountBalances, TastytradeError> {
        let path = format!("/accounts/{account_number}/balances");
        let env: SingleEnvelope<AccountBalances> = self
            .send_json(Method::GET, &path, None, None, false)
            .await?;
        Ok(env.data)
    }

    /// `GET /accounts/{account_number}/positions`
    pub async fn get_positions(
        &self,
        account_number: &str,
        include_marks: bool,
    ) -> Result<Vec<AccountPosition>, TastytradeError> {
        let path = format!("/accounts/{account_number}/positions");
        let query = if include_marks {
            vec![("include-marks".to_owned(), "true".to_owned())]
        } else {
            Vec::new()
        };
        let env: ItemsEnvelope<AccountPosition> = self
            .send_json(
                Method::GET,
                &path,
                if query.is_empty() { None } else { Some(&query) },
                None,
                false,
            )
            .await?;
        Ok(env.data.items)
    }

    /// `GET /accounts/{account_number}/transactions` with full pagination.
    pub async fn list_transactions(
        &self,
        account_number: &str,
        query: &TransactionsQuery,
    ) -> Result<Vec<AccountTransaction>, TastytradeError> {
        let path = format!("/accounts/{account_number}/transactions");
        let per_page = query.per_page.unwrap_or(250).clamp(1, 250);
        let mut page_offset = 0usize;
        let mut all = Vec::new();

        loop {
            let mut params = vec![
                ("page-offset".to_owned(), page_offset.to_string()),
                ("per-page".to_owned(), per_page.to_string()),
                (
                    "sort".to_owned(),
                    query.sort.clone().unwrap_or_else(|| "Desc".to_owned()),
                ),
            ];
            if let Some(sd) = &query.start_date {
                params.push(("start-date".to_owned(), sd.clone()));
            }
            if let Some(ed) = &query.end_date {
                params.push(("end-date".to_owned(), ed.clone()));
            }
            if let Some(sym) = &query.symbol {
                params.push(("symbol".to_owned(), sym.clone()));
            }
            if let Some(it) = &query.instrument_type {
                params.push(("instrument-type".to_owned(), it.clone()));
            }
            for t in &query.types {
                params.push(("types[]".to_owned(), t.clone()));
            }

            let env: ItemsEnvelope<AccountTransaction> = self
                .send_json(Method::GET, &path, Some(&params), None, false)
                .await?;
            let count = env.data.items.len();
            all.extend(env.data.items);

            if let Some(pag) = env.pagination {
                if page_offset + 1 >= pag.total_pages {
                    break;
                }
            } else if count == 0 || count < per_page {
                break;
            }
            page_offset += 1;
            tokio::time::sleep(Duration::from_millis(50)).await;
        }

        Ok(all)
    }

    /// `GET /option-chains/{symbol}/nested` — fetches exact OCC option symbols.
    pub async fn get_option_chain_nested(
        &self,
        symbol: &str,
    ) -> Result<OptionChainNested, TastytradeError> {
        let path = format!("/option-chains/{symbol}/nested");
        let env: ItemsEnvelope<OptionChainNested> = self
            .send_json(Method::GET, &path, None, None, false)
            .await?;
        env.data
            .items
            .into_iter()
            .next()
            .ok_or_else(|| TastytradeError::Api {
                status: 404,
                code: "option_chain_not_found".to_owned(),
                message: format!("No nested option chain returned for {symbol}"),
                errors: Value::Null,
            })
    }

    /// `POST /accounts/{account_number}/orders/dry-run` — mandatory preflight.
    pub async fn dry_run_order(
        &self,
        account_number: &str,
        order: &TastytradeOrderRequest,
    ) -> Result<DryRunResult, TastytradeError> {
        if order.external_identifier.trim().is_empty() {
            return Err(TastytradeError::OrderGuard(
                "external-identifier is required before dry-run".to_owned(),
            ));
        }
        let path = format!("/accounts/{account_number}/orders/dry-run");
        let body = serde_json::to_value(order)?;
        let env: SingleEnvelope<DryRunResult> = self
            .send_json(Method::POST, &path, None, Some(&body), true)
            .await?;
        Ok(env.data)
    }

    /// `POST /accounts/{account_number}/orders` — submits a pre-validated order.
    ///
    /// Never retries automatically. On timeout/5xx, inspect live orders via
    /// [`Self::find_order_by_external_id`] before any manual action.
    pub async fn submit_order(
        &self,
        account_number: &str,
        order: &TastytradeOrderRequest,
    ) -> Result<Value, TastytradeError> {
        if order.external_identifier.trim().is_empty() {
            return Err(TastytradeError::OrderGuard(
                "external-identifier is required before order submission".to_owned(),
            ));
        }
        let path = format!("/accounts/{account_number}/orders");
        let body = serde_json::to_value(order)?;
        self.send_json(Method::POST, &path, None, Some(&body), true)
            .await
    }

    /// `GET /accounts/{account_number}/orders/live` — lookup by `external-identifier`.
    pub async fn find_order_by_external_id(
        &self,
        account_number: &str,
        external_identifier: &str,
    ) -> Result<Option<Value>, TastytradeError> {
        let path = format!("/accounts/{account_number}/orders/live");
        let env: ItemsEnvelope<Value> = self
            .send_json(Method::GET, &path, None, None, false)
            .await?;
        Ok(env.data.items.into_iter().find(|item| {
            item.get("external-identifier")
                .and_then(Value::as_str)
                .is_some_and(|id| id == external_identifier)
        }))
    }

    /// `GET /accounts/{account_number}/orders` — order history (check before retrying uncertain submits).
    pub async fn list_orders(
        &self,
        account_number: &str,
        start_date: Option<&str>,
    ) -> Result<Vec<Value>, TastytradeError> {
        let path = format!("/accounts/{account_number}/orders");
        let query = start_date.map(|sd| vec![("start-date".to_owned(), sd.to_owned())]);
        let env: ItemsEnvelope<Value> = self
            .send_json(Method::GET, &path, query.as_deref(), None, false)
            .await?;
        Ok(env.data.items)
    }

    /// `GET /market-data/by-type` — pull REST quotes (note: returns 502 in sandbox).
    pub async fn get_market_data_by_type(
        &self,
        equity: Option<&str>,
        equity_option: Option<&str>,
    ) -> Result<Vec<Value>, TastytradeError> {
        let mut query = Vec::new();
        if let Some(eq) = equity.filter(|s| !s.trim().is_empty()) {
            query.push(("equity".to_owned(), eq.trim().to_owned()));
        }
        if let Some(opt) = equity_option.filter(|s| !s.trim().is_empty()) {
            query.push(("equity-option".to_owned(), opt.trim().to_owned()));
        }
        let env: ItemsEnvelope<Value> = self
            .send_json(
                Method::GET,
                "/market-data/by-type",
                if query.is_empty() { None } else { Some(&query) },
                None,
                false,
            )
            .await?;
        Ok(env.data.items)
    }

    /// `GET /api-quote-tokens` — 24h DXLink WebSocket quote token.
    pub async fn get_api_quote_token(&self) -> Result<Value, TastytradeError> {
        let env: SingleEnvelope<Value> = self
            .send_json(Method::GET, "/api-quote-tokens", None, None, false)
            .await?;
        Ok(env.data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn spawn_mock_server() -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let token_calls = Arc::new(AtomicUsize::new(0));
        let token_calls_bg = Arc::clone(&token_calls);

        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let tc = Arc::clone(&token_calls_bg);
                tokio::spawn(async move {
                    let mut buf = [0u8; 4096];
                    let n = sock.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let first_line = req.lines().next().unwrap_or("");
                    let has_ua = req.to_ascii_lowercase().contains("user-agent: nexus-desk/");
                    let (status, body) = if !has_ua {
                        (
                            "401 Unauthorized",
                            "<html>Missing User-Agent</html>".to_owned(),
                        )
                    } else if first_line.starts_with("POST /oauth/token") {
                        tc.fetch_add(1, Ordering::SeqCst);
                        (
                            "200 OK",
                            r#"{"access_token":"mock-access-token"}"#.to_owned(),
                        )
                    } else if first_line.starts_with("GET /customers/me/accounts") {
                        (
                            "200 OK",
                            r#"{"data":{"items":[{"account":{"account-number":"5WV00001","nickname":"Sandbox","account-type-name":"Individual","margin-or-cash":"Margin","is-closed":false},"authority-level":"owner"}]}}"#.to_owned(),
                        )
                    } else if first_line.starts_with("GET /accounts/5WV00001/balances") {
                        (
                            "200 OK",
                            r#"{"data":{"cash-balance":"10000.50","net-liquidating-value":"12500.75","equity-buying-power":"20000.00","derivative-buying-power":"10000.50","maintenance-requirement":"2500.00","cash-available-to-withdraw":"7500.50","pending-cash":"0.00"}}"#.to_owned(),
                        )
                    } else if first_line.starts_with("POST /accounts/5WV00001/orders/dry-run") {
                        (
                            "201 Created",
                            r#"{"data":{"buying-power-effect":{"change-in-buying-power":"-165.00"},"fee-calculation":{"total-fees":"1.30"},"warnings":[],"order":{"id":"dry-1"}}}"#.to_owned(),
                        )
                    } else {
                        (
                            "404 Not Found",
                            r#"{"error":{"code":"not_found","message":"missing"}}"#.to_owned(),
                        )
                    };
                    let resp = format!(
                        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                });
            }
        });

        (format!("http://{addr}"), token_calls)
    }

    #[tokio::test]
    async fn oauth_caches_token_parses_decimal_balances_and_dry_runs() {
        let (base_url, token_calls) = spawn_mock_server().await;
        let cfg = TastytradeConfig {
            base_url,
            client_secret: "fake-secret".into(),
            refresh_token: "fake-refresh".into(),
            client_id: None,
            user_agent: "nexus-desk/0.1".into(),
        };
        assert!(format!("{cfg:?}").contains("[REDACTED]"));
        assert!(!format!("{cfg:?}").contains("fake-secret"));

        let client = TastytradeClient::new(cfg).expect("client");
        let accounts = client.list_accounts().await.expect("accounts");
        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].account.account_number, "5WV00001");

        let bal = client.get_balances("5WV00001").await.expect("balances");
        assert_eq!(bal.net_liquidating_value.to_string(), "12500.75");
        // Token must be cached in memory (only 1 /oauth/token call).
        assert_eq!(token_calls.load(Ordering::SeqCst), 1);

        let dry = client
            .dry_run_order(
                "5WV00001",
                &TastytradeOrderRequest {
                    time_in_force: "Day".into(),
                    order_type: "Limit".into(),
                    price: Some("0.85".into()),
                    price_effect: Some(super::super::types::AmountEffect::Credit),
                    source: Some("nexus-desk".into()),
                    external_identifier: "test-dry-run-001".into(),
                    legs: vec![],
                },
            )
            .await
            .expect("dry run");
        assert!(dry.warnings.is_empty());
        assert_eq!(token_calls.load(Ordering::SeqCst), 1);
    }
}
