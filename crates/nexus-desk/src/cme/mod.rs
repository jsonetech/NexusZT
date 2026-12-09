//! CME Group Developer REST API client (OAuth2 client-credentials).
//!
//! Covers key REST endpoints from CME Client Systems:
//! - CME Options Analytics (Greeks & Implied Volatility REST API)
//! - CME Reference Data API (Option Series & Trading Hours / Holiday Schedules)
//! - CME Margin Service API (SPAN 2 margin calculation)

use std::fmt;
use std::time::Duration;

use reqwest::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;
use tokio::sync::Mutex;
use tokio::time::Instant;

/// Default CME Group OAuth2 token URL.
pub const CME_TOKEN_URL: &str = "https://auth.cmegroup.com/as/token.oauth2";
/// Default CME Group API base URL.
pub const CME_API_BASE_URL: &str = "https://api.cmegroup.com";

const CME_TOKEN_REFRESH_AGE: Duration = Duration::from_secs(1200);
const CME_TIMEOUT: Duration = Duration::from_secs(15);

/// Errors returned by [`CmeClient`].
#[derive(Debug, Error)]
pub enum CmeError {
    /// Missing required CME environment variable.
    #[error("missing required CME environment variable: {0}")]
    MissingEnvVar(&'static str),
    /// CME OAuth2 token acquisition failed.
    #[error("CME OAuth2 error (HTTP {status}): {message}")]
    Auth {
        /// HTTP status code.
        status: u16,
        /// Sanitized error message.
        message: String,
    },
    /// CME REST API error.
    #[error("CME API error (HTTP {status}): {message}")]
    Api {
        /// HTTP status code.
        status: u16,
        /// Sanitized error message.
        message: String,
    },
    /// Transport error.
    #[error("CME HTTP transport error: {0}")]
    Transport(#[from] reqwest::Error),
    /// JSON parse error.
    #[error("CME JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Configuration for [`CmeClient`] loaded from environment variables.
#[derive(Clone)]
pub struct CmeConfig {
    /// CME API base URL (`CME_API_BASE_URL`, defaults to `https://api.cmegroup.com`).
    pub api_base_url: String,
    /// CME OAuth2 token URL (`CME_TOKEN_URL`).
    pub token_url: String,
    /// OAuth2 client ID (`CME_CLIENT_ID`).
    pub client_id: String,
    /// OAuth2 client secret (`CME_CLIENT_SECRET`).
    pub client_secret: String,
    /// User-Agent sent on every request.
    pub user_agent: String,
}

impl fmt::Debug for CmeConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CmeConfig")
            .field("api_base_url", &self.api_base_url)
            .field("token_url", &self.token_url)
            .field("client_id", &"[REDACTED]")
            .field("client_secret", &"[REDACTED]")
            .finish()
    }
}

impl CmeConfig {
    /// Load CME credentials from `CME_CLIENT_ID` and `CME_CLIENT_SECRET`.
    ///
    /// # Errors
    ///
    /// Returns [`CmeError::MissingEnvVar`] if either credential is missing.
    pub fn from_env() -> Result<Self, CmeError> {
        let client_id = std::env::var("CME_CLIENT_ID")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .ok_or(CmeError::MissingEnvVar("CME_CLIENT_ID"))?;
        let client_secret = std::env::var("CME_CLIENT_SECRET")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .ok_or(CmeError::MissingEnvVar("CME_CLIENT_SECRET"))?;
        let api_base_url = std::env::var("CME_API_BASE_URL")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| CME_API_BASE_URL.to_owned());
        let token_url = std::env::var("CME_TOKEN_URL")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| CME_TOKEN_URL.to_owned());
        Ok(Self {
            api_base_url,
            token_url,
            client_id,
            client_secret,
            user_agent: "nexus-desk/0.1".to_owned(),
        })
    }
}

#[derive(Debug, Clone)]
struct CachedToken {
    access_token: String,
    fetched_at: Instant,
}

#[derive(Debug, Deserialize)]
struct CmeTokenResp {
    access_token: String,
}

/// Request parameters for CME Options Analytics (Greeks & Implied Volatility).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CmeOptionsAnalyticsQuery {
    /// Product/commodity code (e.g. `ES`, `NQ`, `GC`, `CL`, `6E`).
    pub product_code: String,
    /// Optional contract month (`YYYYMM`).
    pub contract_month: Option<String>,
}

/// Async CME Group REST API client.
pub struct CmeClient {
    config: CmeConfig,
    http: Client,
    token_cache: Mutex<Option<CachedToken>>,
}

impl fmt::Debug for CmeClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CmeClient")
            .field("config", &self.config)
            .finish()
    }
}

impl CmeClient {
    /// Construct a new CME client.
    ///
    /// # Errors
    ///
    /// Returns [`CmeError::Transport`] if the HTTP client fails to build.
    pub fn new(config: CmeConfig) -> Result<Self, CmeError> {
        let http = Client::builder().timeout(CME_TIMEOUT).build()?;
        Ok(Self {
            config,
            http,
            token_cache: Mutex::new(None),
        })
    }

    /// Return the configured CME API base URL.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.config.api_base_url
    }

    async fn get_access_token(&self) -> Result<String, CmeError> {
        let mut guard = self.token_cache.lock().await;
        if let Some(cached) = guard.as_ref() {
            if cached.fetched_at.elapsed() < CME_TOKEN_REFRESH_AGE {
                return Ok(cached.access_token.clone());
            }
        }

        let resp = self
            .http
            .post(&self.config.token_url)
            .header(USER_AGENT, &self.config.user_agent)
            .header(ACCEPT, "application/json")
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .basic_auth(&self.config.client_id, Some(&self.config.client_secret))
            .body("grant_type=client_credentials")
            .send()
            .await?;

        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(CmeError::Auth {
                status: status.as_u16(),
                message: format!("CME token request failed with HTTP {}", status.as_u16()),
            });
        }
        let parsed: CmeTokenResp = serde_json::from_str(&text)?;
        let token = parsed.access_token.clone();
        *guard = Some(CachedToken {
            access_token: parsed.access_token,
            fetched_at: Instant::now(),
        });
        Ok(token)
    }

    async fn get_json(&self, path: &str) -> Result<Value, CmeError> {
        let token = self.get_access_token().await?;
        let url = format!("{}{}", self.config.api_base_url, path);
        let resp = self
            .http
            .get(&url)
            .header(USER_AGENT, &self.config.user_agent)
            .header(ACCEPT, "application/json")
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .send()
            .await?;

        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(CmeError::Api {
                status: status.as_u16(),
                message: text,
            });
        }
        Ok(serde_json::from_str(&text)?)
    }

    /// Query CME Options Analytics — Greeks and Implied Volatility REST API.
    pub async fn get_options_analytics(
        &self,
        query: &CmeOptionsAnalyticsQuery,
    ) -> Result<Value, CmeError> {
        let mut path = format!(
            "/options/analytics/v1/greeks?productCode={}",
            query.product_code.trim().to_ascii_uppercase()
        );
        if let Some(cm) = &query.contract_month {
            path.push_str(&format!("&contractMonth={}", cm.trim()));
        }
        self.get_json(&path).await
    }

    /// Query CME Reference Data API — Option Series endpoint.
    pub async fn get_option_series(&self, product_code: &str) -> Result<Value, CmeError> {
        let path = format!(
            "/refdata/v1/optionSeries?productCode={}",
            product_code.trim().to_ascii_uppercase()
        );
        self.get_json(&path).await
    }

    /// Query CME Reference Data API — Globex Trading Hours & Holiday Schedules.
    pub async fn get_trading_hours(&self, exchange: &str) -> Result<Value, CmeError> {
        let path = format!(
            "/refdata/v1/tradingHours?exchange={}",
            exchange.trim().to_ascii_uppercase()
        );
        self.get_json(&path).await
    }

    /// Query CME Settlements & Valuations REST API (for Futures & Options EOD/intraday marks).
    pub async fn get_settlements(
        &self,
        product_code: &str,
        trade_date: Option<&str>,
    ) -> Result<Value, CmeError> {
        let mut path = format!(
            "/settlements/v1/products?productCode={}",
            product_code.trim().to_ascii_uppercase()
        );
        if let Some(dt) = trade_date.filter(|s| !s.trim().is_empty()) {
            path.push_str(&format!("&tradeDate={}", dt.trim()));
        }
        self.get_json(&path).await
    }

    /// Query CME Volume & Open Interest REST API (for OI Profile, Max Pain & Gamma Exposure).
    pub async fn get_volume_open_interest(
        &self,
        product_code: &str,
        trade_date: Option<&str>,
    ) -> Result<Value, CmeError> {
        let mut path = format!(
            "/marketdata/v1/volumeOpenInterest?productCode={}",
            product_code.trim().to_ascii_uppercase()
        );
        if let Some(dt) = trade_date.filter(|s| !s.trim().is_empty()) {
            path.push_str(&format!("&tradeDate={}", dt.trim()));
        }
        self.get_json(&path).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn cme_client_authenticates_and_fetches_options_analytics() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");

        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                tokio::spawn(async move {
                    let mut buf = [0u8; 4096];
                    let n = sock.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let first = req.lines().next().unwrap_or("");
                    let (status, body) = if first.starts_with("POST /token") {
                        ("200 OK", r#"{"access_token":"cme-mock-tok"}"#.to_owned())
                    } else if first.starts_with("GET /options/analytics/v1/greeks") {
                        (
                            "200 OK",
                            r#"{"productCode":"ES","impliedVolatility":18.4,"delta":0.25}"#
                                .to_owned(),
                        )
                    } else {
                        ("404 Not Found", "{}".to_owned())
                    };
                    let resp = format!(
                        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                });
            }
        });

        let cfg = CmeConfig {
            api_base_url: format!("http://{addr}"),
            token_url: format!("http://{addr}/token"),
            client_id: "fake-cme-id".into(),
            client_secret: "fake-cme-sec".into(),
            user_agent: "nexus-desk/0.1".into(),
        };
        assert!(format!("{cfg:?}").contains("[REDACTED]"));
        let client = CmeClient::new(cfg).expect("client");
        let res = client
            .get_options_analytics(&CmeOptionsAnalyticsQuery {
                product_code: "ES".into(),
                contract_month: None,
            })
            .await
            .expect("analytics");
        assert_eq!(res["productCode"], "ES");
        assert_eq!(res["impliedVolatility"], 18.4);
    }
}
