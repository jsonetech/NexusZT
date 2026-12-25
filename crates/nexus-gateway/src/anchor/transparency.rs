//! External transparency repository publishers for signed MTC landmarks.
//!
//! Each adapter performs a real HTTP publication to its configured endpoint and
//! fails closed on transport or non-2xx errors. None of them synthesize success.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nexus_acp::mtc_leaf::Landmark;
use nexus_core::config::TransparencyConfig;
use serde::{Deserialize, Serialize};

use crate::anchor::worm::{sign_s3_request, S3SignParams};

/// Outcome of publishing one landmark to a transparency repository.
#[derive(Debug, Clone, Serialize, Deserialize)]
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

    #[tracing::instrument(
        name = "transparency.publish",
        skip_all,
        fields(target = "github_releases", tree_size = landmark.tree_size, outcome = tracing::field::Empty)
    )]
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
            .map_err(|err| {
                tracing::Span::current().record("outcome", "transport_error");
                err.to_string()
            })?;
        if !resp.status().is_success() {
            tracing::Span::current().record("outcome", "http_error");
            return Err(format!("GitHub Releases returned HTTP {}", resp.status()));
        }
        tracing::Span::current().record("outcome", "ok");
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

    #[tracing::instrument(
        name = "transparency.publish",
        skip_all,
        fields(target = "ct_log", tree_size = landmark.tree_size, outcome = tracing::field::Empty)
    )]
    fn publish_landmark(&self, landmark: &Landmark) -> Result<String, String> {
        let resp = self
            .client
            .post(&self.url)
            .json(landmark)
            .send()
            .map_err(|err| {
                tracing::Span::current().record("outcome", "transport_error");
                err.to_string()
            })?;
        if !resp.status().is_success() {
            tracing::Span::current().record("outcome", "http_error");
            return Err(format!("transparency log returned HTTP {}", resp.status()));
        }
        tracing::Span::current().record("outcome", "ok");
        Ok(format!("HTTP {}", resp.status()))
    }
}

/// Optional AWS Signature Version 4 credentials for S3/R2 compatible object stores.
#[derive(Debug, Clone)]
pub struct SigV4Credentials {
    pub region: String,
    pub access_key_id: String,
    pub secret_access_key: String,
}

fn current_amz_date() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    // Format `YYYY-MM-DDTHH:MM:SSZ` -> `YYYYMMDDTHHMMSSZ`.
    nexus_acp_wire::format_rfc3339_utc(secs).replace(['-', ':'], "")
}

/// Publishes an immutable landmark JSON object to an S3/R2/IPFS HTTP endpoint.
pub struct ObjectStorePublisher {
    url: String,
    bearer_token: Option<String>,
    sigv4: Option<SigV4Credentials>,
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
            sigv4: None,
            client,
        })
    }

    /// Creates a publisher signing `PUT` requests with AWS Signature Version 4.
    pub fn new_sigv4(
        url: String,
        creds: SigV4Credentials,
        timeout: Duration,
    ) -> Result<Self, String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|err| err.to_string())?;
        Ok(Self {
            url,
            bearer_token: None,
            sigv4: Some(creds),
            client,
        })
    }
}

impl TransparencyPublisher for ObjectStorePublisher {
    fn name(&self) -> &'static str {
        "object_store"
    }

    #[tracing::instrument(
        name = "transparency.publish",
        skip_all,
        fields(target = "object_store", tree_size = landmark.tree_size, outcome = tracing::field::Empty)
    )]
    fn publish_landmark(&self, landmark: &Landmark) -> Result<String, String> {
        let body = serde_json::to_vec(landmark).map_err(|err| err.to_string())?;
        let mut req = self
            .client
            .put(&self.url)
            .header("Content-Type", "application/json")
            .body(body.clone());
        if let Some(creds) = &self.sigv4 {
            let amz_date = current_amz_date();
            let signed = sign_s3_request(
                "PUT",
                &self.url,
                &[("content-type", "application/json")],
                &body,
                S3SignParams {
                    region: &creds.region,
                    access_key_id: &creds.access_key_id,
                    secret_access_key: &creds.secret_access_key,
                    amz_date: &amz_date,
                },
            );
            for (name, value) in signed.headers {
                if name == "host" {
                    continue;
                }
                req = req.header(name, value);
            }
        } else if let Some(token) = &self.bearer_token {
            req = req.bearer_auth(token);
        }
        let resp = req.send().map_err(|err| {
            tracing::Span::current().record("outcome", "transport_error");
            err.to_string()
        })?;
        if !resp.status().is_success() {
            tracing::Span::current().record("outcome", "http_error");
            return Err(format!("object store returned HTTP {}", resp.status()));
        }
        tracing::Span::current().record("outcome", "ok");
        Ok(format!("HTTP {}", resp.status()))
    }
}

/// Builds all configured transparency publishers from `[transparency]`,
/// reporting explicit errors for any misconfigured target instead of silently
/// dropping it.
pub fn build_publishers_checked(
    config: &TransparencyConfig,
    timeout: Duration,
) -> (Vec<Box<dyn TransparencyPublisher>>, Vec<String>) {
    let mut out: Vec<Box<dyn TransparencyPublisher>> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    if let Some(url) = &config.github_release_url {
        match config.github_token_env.as_deref() {
            None => errors.push(
                "github_releases configured without github_token_env; target disabled".to_owned(),
            ),
            Some(var) => match std::env::var(var) {
                Ok(token) if !token.trim().is_empty() => {
                    match GitHubReleasePublisher::new(url.clone(), token, timeout) {
                        Ok(pub_gh) => out.push(Box::new(pub_gh)),
                        Err(err) => errors.push(format!("github_releases init failed: {err}")),
                    }
                }
                _ => errors.push(format!(
                    "github_releases configured but env var '{var}' is unset or empty; target disabled"
                )),
            },
        }
    }
    if let Some(url) = &config.ct_log_url {
        match HttpTransparencyLogPublisher::new(url.clone(), timeout) {
            Ok(pub_ct) => out.push(Box::new(pub_ct)),
            Err(err) => errors.push(format!("ct_log init failed: {err}")),
        }
    }
    if let Some(url) = &config.object_store_url {
        let sigv4 = match (
            std::env::var("AWS_ACCESS_KEY_ID"),
            std::env::var("AWS_SECRET_ACCESS_KEY"),
            std::env::var("AWS_REGION"),
        ) {
            (Ok(ak), Ok(sk), Ok(region))
                if !ak.is_empty() && !sk.is_empty() && !region.is_empty() =>
            {
                Some(SigV4Credentials {
                    region,
                    access_key_id: ak,
                    secret_access_key: sk,
                })
            }
            _ => None,
        };
        if let Some(creds) = sigv4 {
            match ObjectStorePublisher::new_sigv4(url.clone(), creds, timeout) {
                Ok(pub_obj) => out.push(Box::new(pub_obj)),
                Err(err) => errors.push(format!("object_store SigV4 init failed: {err}")),
            }
        } else {
            let token = config
                .object_store_token_env
                .as_deref()
                .and_then(|var| std::env::var(var).ok());
            if config.object_store_token_env.is_some() && token.is_none() {
                errors.push(
                    "object_store_token_env is set but env var is missing; sending unauthenticated PUT"
                        .to_owned(),
                );
            }
            match ObjectStorePublisher::new(url.clone(), token, timeout) {
                Ok(pub_obj) => out.push(Box::new(pub_obj)),
                Err(err) => errors.push(format!("object_store init failed: {err}")),
            }
        }
    }
    (out, errors)
}

/// Builds all configured transparency publishers from `[transparency]`.
pub fn build_publishers(
    config: &TransparencyConfig,
    timeout: Duration,
) -> Vec<Box<dyn TransparencyPublisher>> {
    build_publishers_checked(config, timeout).0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    use nexus_acp::verify_policy::{AlgorithmId, SignatureSlot};

    fn sample_landmark() -> Landmark {
        Landmark {
            tree_size: 7,
            root: [0x5A; 32],
            fetched_at: 1_735_140_000,
            signatures: vec![SignatureSlot {
                alg: AlgorithmId::Ed25519.code(),
                key_id: [1u8; 32],
                signed_at: 1_735_140_000,
                bytes: vec![2u8; 64],
            }],
        }
    }

    fn spawn_one_shot(status_line: &'static str) -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = vec![0u8; 8192];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).into_owned();
            let resp = format!(
                "HTTP/1.1 {status_line}\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
            req
        });
        (format!("http://127.0.0.1:{}/landmark", addr.port()), handle)
    }

    #[test]
    fn ct_log_publisher_posts_json_and_fails_closed_on_500() {
        let (ok_url, ok_srv) = spawn_one_shot("200 OK");
        let pub_ok = HttpTransparencyLogPublisher::new(ok_url, Duration::from_secs(3)).unwrap();
        let detail = pub_ok.publish_landmark(&sample_landmark()).expect("200 ok");
        assert!(detail.contains("200"));
        let req = ok_srv.join().expect("join");
        assert!(req.starts_with("POST /landmark HTTP/1.1"));

        let (err_url, err_srv) = spawn_one_shot("500 Internal Server Error");
        let pub_err = HttpTransparencyLogPublisher::new(err_url, Duration::from_secs(3)).unwrap();
        assert!(pub_err.publish_landmark(&sample_landmark()).is_err());
        let _ = err_srv.join();
    }

    #[test]
    fn object_store_publisher_signs_with_sigv4_headers() {
        let (url, srv) = spawn_one_shot("200 OK");
        let publisher = ObjectStorePublisher::new_sigv4(
            url,
            SigV4Credentials {
                region: "eu-west-1".to_owned(),
                access_key_id: "AKIAEXAMPLE".to_owned(),
                secret_access_key: "SECRETEXAMPLE".to_owned(),
            },
            Duration::from_secs(3),
        )
        .unwrap();
        publisher
            .publish_landmark(&sample_landmark())
            .expect("sigv4 put");
        let req = srv.join().expect("join").to_ascii_lowercase();
        assert!(req.starts_with("put /landmark http/1.1"));
        assert!(req.contains("authorization: aws4-hmac-sha256 credential=akiaexample/"));
        assert!(req.contains("x-amz-date:"));
        assert!(req.contains("x-amz-content-sha256:"));
    }

    #[test]
    fn build_publishers_checked_reports_missing_github_token() {
        let cfg = TransparencyConfig {
            github_release_url: Some("https://example.invalid/upload".to_owned()),
            github_token_env: Some("NEXUS_TEST_MISSING_GH_TOKEN_PHASE1A".to_owned()),
            ct_log_url: Some("https://example.invalid/ct".to_owned()),
            object_store_url: None,
            object_store_token_env: None,
        };
        let (pubs, errors) = build_publishers_checked(&cfg, Duration::from_secs(2));
        assert_eq!(pubs.len(), 1);
        assert_eq!(pubs[0].name(), "ct_log");
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("NEXUS_TEST_MISSING_GH_TOKEN_PHASE1A"));
    }
}
