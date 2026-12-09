//! FINRA Developer API client (`https://api.finra.org`) for institutional
//! market structure data: Short Interest, RegSHO Daily Short Sale Volume, and
//! OTC/ATS Weekly Transparency (`https://otce.finra.org/otce/home`).

use std::fmt;
use std::time::Duration;

use reqwest::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use thiserror::Error;
use tokio::sync::Mutex;
use tokio::time::Instant;

/// Default FINRA OAuth2 token URL.
pub const FINRA_TOKEN_URL: &str =
    "https://ews.fip.finra.org/fip/rest/ews/oauth2/access_token?grant_type=client_credentials";
/// Default FINRA Data API base URL.
pub const FINRA_API_BASE_URL: &str = "https://api.finra.org";

const FINRA_TOKEN_REFRESH_AGE: Duration = Duration::from_secs(1200);
const FINRA_TIMEOUT: Duration = Duration::from_secs(15);

/// Errors returned by [`FinraClient`].
#[derive(Debug, Error)]
pub enum FinraError {
    /// Missing required FINRA credential environment variable.
    #[error("missing required FINRA environment variable: {0}")]
    MissingEnvVar(&'static str),
    /// FINRA OAuth2 token acquisition failed.
    #[error("FINRA OAuth2 error (HTTP {status}): {message}")]
    Auth {
        /// HTTP status code.
        status: u16,
        /// Sanitized error message.
        message: String,
    },
    /// FINRA Data API error.
    #[error("FINRA API error (HTTP {status}): {message}")]
    Api {
        /// HTTP status code.
        status: u16,
        /// Sanitized error message.
        message: String,
    },
    /// Transport error.
    #[error("FINRA HTTP transport error: {0}")]
    Transport(#[from] reqwest::Error),
    /// JSON parse error.
    #[error("FINRA JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Configuration for [`FinraClient`] loaded from environment variables.
#[derive(Clone)]
pub struct FinraConfig {
    /// FINRA Data API base URL (`FINRA_API_BASE_URL`, defaults to `https://api.finra.org`).
    pub api_base_url: String,
    /// FINRA OAuth2 token endpoint (`FINRA_TOKEN_URL`).
    pub token_url: String,
    /// OAuth2 client ID (`FINRA_CLIENT_ID`).
    pub client_id: String,
    /// OAuth2 client secret (`FINRA_CLIENT_SECRET`).
    pub client_secret: String,
    /// User-Agent sent on every request.
    pub user_agent: String,
}

impl fmt::Debug for FinraConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FinraConfig")
            .field("api_base_url", &self.api_base_url)
            .field("token_url", &self.token_url)
            .field("client_id", &"[REDACTED]")
            .field("client_secret", &"[REDACTED]")
            .finish()
    }
}

impl FinraConfig {
    /// Load FINRA credentials from `FINRA_CLIENT_ID` and `FINRA_CLIENT_SECRET`.
    ///
    /// # Errors
    ///
    /// Returns [`FinraError::MissingEnvVar`] if either credential is missing.
    pub fn from_env() -> Result<Self, FinraError> {
        let client_id = std::env::var("FINRA_CLIENT_ID")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .ok_or(FinraError::MissingEnvVar("FINRA_CLIENT_ID"))?;
        let client_secret = std::env::var("FINRA_CLIENT_SECRET")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .ok_or(FinraError::MissingEnvVar("FINRA_CLIENT_SECRET"))?;
        let api_base_url = std::env::var("FINRA_API_BASE_URL")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| FINRA_API_BASE_URL.to_owned());
        let token_url = std::env::var("FINRA_TOKEN_URL")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| FINRA_TOKEN_URL.to_owned());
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
struct FinraTokenResp {
    access_token: String,
}

/// Filter condition for FINRA `POST /data/group/{group}/name/{dataset}`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinraCompareFilter {
    /// Field name (e.g. `symbolCode` or `issueSymbolIdentifier`).
    pub field_name: String,
    /// Comparison value.
    pub field_value: String,
    /// `EQUAL`, `GREATER`, `LESSER`, etc.
    pub compare_type: String,
}

/// Async FINRA Developer API client.
pub struct FinraClient {
    config: FinraConfig,
    http: Client,
    token_cache: Mutex<Option<CachedToken>>,
}

impl fmt::Debug for FinraClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FinraClient")
            .field("config", &self.config)
            .finish()
    }
}

impl FinraClient {
    /// Construct a new FINRA client.
    ///
    /// # Errors
    ///
    /// Returns [`FinraError::Transport`] if the HTTP client fails to build.
    pub fn new(config: FinraConfig) -> Result<Self, FinraError> {
        let http = Client::builder().timeout(FINRA_TIMEOUT).build()?;
        Ok(Self {
            config,
            http,
            token_cache: Mutex::new(None),
        })
    }

    async fn get_access_token(&self) -> Result<String, FinraError> {
        let mut guard = self.token_cache.lock().await;
        if let Some(cached) = guard.as_ref() {
            if cached.fetched_at.elapsed() < FINRA_TOKEN_REFRESH_AGE {
                return Ok(cached.access_token.clone());
            }
        }

        let resp = self
            .http
            .post(&self.config.token_url)
            .header(USER_AGENT, &self.config.user_agent)
            .header(ACCEPT, "application/json")
            .basic_auth(&self.config.client_id, Some(&self.config.client_secret))
            .send()
            .await?;

        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(FinraError::Auth {
                status: status.as_u16(),
                message: format!("FINRA token request failed with HTTP {}", status.as_u16()),
            });
        }
        let parsed: FinraTokenResp = serde_json::from_str(&text)?;
        let token = parsed.access_token.clone();
        *guard = Some(CachedToken {
            access_token: parsed.access_token,
            fetched_at: Instant::now(),
        });
        Ok(token)
    }

    /// Query any FINRA dataset (`POST /data/group/{group}/name/{dataset}`).
    pub async fn query_dataset(
        &self,
        group: &str,
        dataset: &str,
        limit: usize,
        compare_filters: Vec<FinraCompareFilter>,
    ) -> Result<Vec<Value>, FinraError> {
        let token = self.get_access_token().await?;
        let url = format!(
            "{}/data/group/{}/name/{}",
            self.config.api_base_url, group, dataset
        );
        let body = json!({
            "limit": limit.clamp(1, 5000),
            "compareFilters": compare_filters,
        });
        let resp = self
            .http
            .post(&url)
            .header(USER_AGENT, &self.config.user_agent)
            .header(ACCEPT, "application/json")
            .header(CONTENT_TYPE, "application/json")
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .json(&body)
            .send()
            .await?;

        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(FinraError::Api {
                status: status.as_u16(),
                message: text,
            });
        }
        if text.trim().is_empty() {
            return Ok(Vec::new());
        }
        Ok(serde_json::from_str::<Vec<Value>>(&text)?)
    }

    /// Fetch FINRA Equity Short Interest (`otcMarket` / `equityShortInterest`).
    pub async fn fetch_short_interest(
        &self,
        symbol: &str,
        limit: usize,
    ) -> Result<Vec<Value>, FinraError> {
        self.query_dataset(
            "otcMarket",
            "equityShortInterest",
            limit,
            vec![FinraCompareFilter {
                field_name: "symbolCode".to_owned(),
                field_value: symbol.trim().to_ascii_uppercase(),
                compare_type: "EQUAL".to_owned(),
            }],
        )
        .await
    }

    /// Fetch FINRA RegSHO Daily Short Sale Volume (`otcMarket` / `regShoDaily`).
    pub async fn fetch_reg_sho_daily(
        &self,
        symbol: &str,
        limit: usize,
    ) -> Result<Vec<Value>, FinraError> {
        self.query_dataset(
            "otcMarket",
            "regShoDaily",
            limit,
            vec![FinraCompareFilter {
                field_name: "securitiesInformationProcessorSymbolIdentifier".to_owned(),
                field_value: symbol.trim().to_ascii_uppercase(),
                compare_type: "EQUAL".to_owned(),
            }],
        )
        .await
    }

    /// Fetch FINRA OTC/ATS Weekly Transparency (`otcMarket` / `weeklySummary`).
    pub async fn fetch_otc_weekly(
        &self,
        symbol: &str,
        limit: usize,
    ) -> Result<Vec<Value>, FinraError> {
        self.query_dataset(
            "otcMarket",
            "weeklySummary",
            limit,
            vec![FinraCompareFilter {
                field_name: "issueSymbolIdentifier".to_owned(),
                field_value: symbol.trim().to_ascii_uppercase(),
                compare_type: "EQUAL".to_owned(),
            }],
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn finra_client_authenticates_and_queries_short_interest() {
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
                        ("200 OK", r#"{"access_token":"finra-mock-tok"}"#.to_owned())
                    } else if first
                        .starts_with("POST /data/group/otcMarket/name/equityShortInterest")
                    {
                        (
                            "200 OK",
                            r#"[{"symbolCode":"SPY","currentShortPositionQuantity":12500000}]"#
                                .to_owned(),
                        )
                    } else {
                        ("404 Not Found", "[]".to_owned())
                    };
                    let resp = format!(
                        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                });
            }
        });

        let cfg = FinraConfig {
            api_base_url: format!("http://{addr}"),
            token_url: format!("http://{addr}/token"),
            client_id: "fake-id".into(),
            client_secret: "fake-sec".into(),
            user_agent: "nexus-desk/0.1".into(),
        };
        assert!(format!("{cfg:?}").contains("[REDACTED]"));
        let client = FinraClient::new(cfg).expect("client");
        let rows = client.fetch_short_interest("spy", 10).await.expect("rows");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["symbolCode"], "SPY");
    }
}
