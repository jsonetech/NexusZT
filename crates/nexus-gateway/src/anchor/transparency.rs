//! External transparency repository publishers for signed MTC landmarks.
//!
//! Each adapter performs a real HTTP publication to its configured endpoint and
//! fails closed on transport or non-2xx errors. None of them synthesize success.

use std::time::Duration;

use nexus_acp::mtc_leaf::Landmark;
use nexus_core::config::TransparencyConfig;
use serde::Serialize;

/// Outcome of publishing one landmark to a transparency repository.
#[derive(Debug, Clone, Serialize)]
pub struct TransparencyTargetStatus {
    /// Logical target name (`"github_releases"`, `"ct_log"`, `"object_store"`).
    pub target: String,
    /// Whether the most recent publication succeeded.
    pub ok: bool,
    /// Optional detail or error message.
    pub detail: String,
    /// Unix timestamp in seconds of the attempt.
    pub attempted_at: u64,
}

/// Port implemented by external transparency repositories.
pub trait TransparencyPublisher: Send + Sync {
    /// Logical target name.
    fn name(&self) -> &'static str;
    /// Publishes `landmark` to the external repository.
    fn publish_landmark(&self, landmark: &Landmark) -> Result<String, String>;
}

/// Publishes a landmark JSON asset to a configured GitHub Releases upload URL.
pub struct GitHubReleasePublisher {
    url: String,
    bearer_token: String,
    client: reqwest::blocking::Client,
}

impl GitHubReleasePublisher {
    /// Creates a publisher using `url` and a bearer token.
    pub fn new(url: String, bearer_token: String, timeout: Duration) -> Result<Self, String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|err| err.to_string())?;
        Ok(Self {
            url,
            bearer_token,
            client,
        })
    }
}

impl TransparencyPublisher for GitHubReleasePublisher {
    fn name(&self) -> &'static str {
        "github_releases"
    }

    fn publish_landmark(&self, landmark: &Landmark) -> Result<String, String> {
        let body = serde_json::to_vec(landmark).map_err(|err| err.to_string())?;
        let resp = self
            .client
            .post(&self.url)
            .bearer_auth(&self.bearer_token)
            .header("Content-Type", "application/json")
            .header("User-Agent", "NexusZT-LandmarkPublisher/1.0")
            .body(body)
            .send()
            .map_err(|err| err.to_string())?;
        if !resp.status().is_success() {
            return Err(format!("GitHub Releases returned HTTP {}", resp.status()));
        }
        Ok(format!("HTTP {}", resp.status()))
    }
}

/// Publishes a signed landmark to a CT-style HTTP transparency log endpoint.
pub struct HttpTransparencyLogPublisher {
    url: String,
    client: reqwest::blocking::Client,
}

impl HttpTransparencyLogPublisher {
    /// Creates a publisher targeting `url`.
    pub fn new(url: String, timeout: Duration) -> Result<Self, String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|err| err.to_string())?;
        Ok(Self { url, client })
    }
}

impl TransparencyPublisher for HttpTransparencyLogPublisher {
    fn name(&self) -> &'static str {
        "ct_log"
    }

    fn publish_landmark(&self, landmark: &Landmark) -> Result<String, String> {
        let resp = self
            .client
            .post(&self.url)
            .json(landmark)
            .send()
            .map_err(|err| err.to_string())?;
        if !resp.status().is_success() {
            return Err(format!("transparency log returned HTTP {}", resp.status()));
        }
        Ok(format!("HTTP {}", resp.status()))
    }
}

/// Publishes an immutable landmark JSON object to an S3/R2/IPFS HTTP endpoint.
pub struct ObjectStorePublisher {
    url: String,
    bearer_token: Option<String>,
    client: reqwest::blocking::Client,
}

impl ObjectStorePublisher {
    /// Creates a publisher targeting `url` with an optional bearer token.
    pub fn new(
        url: String,
        bearer_token: Option<String>,
        timeout: Duration,
    ) -> Result<Self, String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|err| err.to_string())?;
        Ok(Self {
            url,
            bearer_token,
            client,
        })
    }
}

impl TransparencyPublisher for ObjectStorePublisher {
    fn name(&self) -> &'static str {
        "object_store"
    }

    fn publish_landmark(&self, landmark: &Landmark) -> Result<String, String> {
        let mut req = self.client.put(&self.url).json(landmark);
        if let Some(token) = &self.bearer_token {
            req = req.bearer_auth(token);
        }
        let resp = req.send().map_err(|err| err.to_string())?;
        if !resp.status().is_success() {
            return Err(format!("object store returned HTTP {}", resp.status()));
        }
        Ok(format!("HTTP {}", resp.status()))
    }
}

/// Builds all configured transparency publishers from `[transparency]`.
pub fn build_publishers(
    config: &TransparencyConfig,
    timeout: Duration,
) -> Vec<Box<dyn TransparencyPublisher>> {
    let mut out: Vec<Box<dyn TransparencyPublisher>> = Vec::new();
    if let Some(url) = &config.github_release_url {
        let token = config
            .github_token_env
            .as_deref()
            .and_then(|var| std::env::var(var).ok())
            .unwrap_or_default();
        if !token.is_empty() {
            if let Ok(pub_gh) = GitHubReleasePublisher::new(url.clone(), token, timeout) {
                out.push(Box::new(pub_gh));
            }
        }
    }
    if let Some(url) = &config.ct_log_url {
        if let Ok(pub_ct) = HttpTransparencyLogPublisher::new(url.clone(), timeout) {
            out.push(Box::new(pub_ct));
        }
    }
    if let Some(url) = &config.object_store_url {
        let token = config
            .object_store_token_env
            .as_deref()
            .and_then(|var| std::env::var(var).ok());
        if let Ok(pub_obj) = ObjectStorePublisher::new(url.clone(), token, timeout) {
            out.push(Box::new(pub_obj));
        }
    }
    out
}
