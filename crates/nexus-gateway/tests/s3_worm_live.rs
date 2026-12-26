//! Live S3 Object Lock (COMPLIANCE) & off-site backup integration test against
//! a real S3-compatible server with Object Lock enabled (e.g. MinIO `--with-lock`).
//!
//! Run with:
//! ```sh
//! NEXUS_TEST_S3_ENDPOINT="http://127.0.0.1:9000" \
//! NEXUS_TEST_S3_BUCKET="nexus-worm-test" \
//! NEXUS_TEST_S3_ACCESS_KEY="minioadmin" \
//! NEXUS_TEST_S3_SECRET_KEY="minioadmin" \
//!   cargo test -p nexus-gateway --test s3_worm_live --locked -- --ignored --nocapture
//! ```

use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nexus_acp_wire::format_rfc3339_utc;
use nexus_gateway::anchor::worm::{
    put_worm_object, sign_s3_request, ReqwestS3Transport, S3SignParams, S3UploadConfig,
};
use nexus_gateway::backup::{create_backup, upload_backup_s3, BackupManifest, MANIFEST_FILE};

fn env_req(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} must be set for s3_worm_live"))
}

fn amz_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format_rfc3339_utc(secs).replace(['-', ':'], "")
}

fn signed_http(
    client: &reqwest::blocking::Client,
    method: &str,
    url: &str,
    cfg: &S3UploadConfig,
) -> reqwest::blocking::Response {
    let req = sign_s3_request(
        method,
        url,
        &[],
        &[],
        S3SignParams {
            region: &cfg.region,
            access_key_id: &cfg.access_key_id,
            secret_access_key: &cfg.secret_access_key,
            amz_date: &amz_now(),
        },
    );
    let mut builder = match method {
        "GET" => client.get(&req.url),
        "HEAD" => client.head(&req.url),
        "DELETE" => client.delete(&req.url),
        other => panic!("unsupported method {other}"),
    };
    for (name, value) in &req.headers {
        if name.eq_ignore_ascii_case("host") {
            continue;
        }
        builder = builder.header(name, value);
    }
    builder.send().expect("signed HTTP request")
}

#[test]
#[ignore = "requires live S3/MinIO Object Lock endpoint via NEXUS_TEST_S3_ENDPOINT"]
fn live_minio_object_lock_compliance_and_offsite_backup_roundtrip() {
    let cfg = S3UploadConfig {
        endpoint: env_req("NEXUS_TEST_S3_ENDPOINT")
            .trim_end_matches('/')
            .to_owned(),
        region: std::env::var("NEXUS_TEST_S3_REGION").unwrap_or_else(|_| "us-east-1".to_owned()),
        access_key_id: env_req("NEXUS_TEST_S3_ACCESS_KEY"),
        secret_access_key: env_req("NEXUS_TEST_S3_SECRET_KEY"),
    };
    let bucket = env_req("NEXUS_TEST_S3_BUCKET");
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .expect("client");

    // 0. Ensure Object Lock bucket exists (idempotent on MinIO / RustFS / S3)
    let bucket_url = format!("{}/{bucket}", cfg.endpoint);
    let create_req = sign_s3_request(
        "PUT",
        &bucket_url,
        &[("x-amz-bucket-object-lock-enabled", "true")],
        &[],
        S3SignParams {
            region: &cfg.region,
            access_key_id: &cfg.access_key_id,
            secret_access_key: &cfg.secret_access_key,
            amz_date: &amz_now(),
        },
    );
    let mut create_builder = client.put(&create_req.url);
    for (name, value) in &create_req.headers {
        if name.eq_ignore_ascii_case("host") {
            continue;
        }
        create_builder = create_builder.header(name, value);
    }
    let create_resp = create_builder.send().expect("create Object Lock bucket");
    let cs = create_resp.status();
    if !cs.is_success() && cs.as_u16() != 409 {
        let body = create_resp.text().unwrap_or_default();
        panic!("failed to create Object Lock bucket {bucket}: HTTP {cs} {body}");
    }

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let retain_until = now + 86_400; // 24h COMPLIANCE lock

    let transport = ReqwestS3Transport::new(Duration::from_secs(15)).expect("transport");
    let key = format!("evidence/tenant-live/sys-1/{now}-pack.json");
    let payload = br#"{"schemaVersion":"1.0","retention":"COMPLIANCE"}"#;

    // 1. Upload with COMPLIANCE Object Lock + SHA-256 checksum + If-None-Match: *
    let receipt = put_worm_object(
        &transport,
        &cfg,
        &bucket,
        &key,
        "application/json",
        payload,
        Some(retain_until),
    )
    .expect("COMPLIANCE PUT must succeed on Object Lock bucket");
    assert_eq!(receipt.mode.as_deref(), Some("COMPLIANCE"));
    assert_eq!(receipt.size, payload.len() as u64);

    // 2. Verify byte-exact GET and COMPLIANCE retention metadata via GetObjectRetention
    //    (some S3 servers omit x-amz-object-lock-mode on plain GET and expose it on ?retention).
    let url = format!("{}/{}/{}", cfg.endpoint, bucket, key);
    let get_resp = signed_http(&client, "GET", &url, &cfg);
    assert!(
        get_resp.status().is_success(),
        "GET failed: {}",
        get_resp.status()
    );
    let mode_hdr = get_resp
        .headers()
        .get("x-amz-object-lock-mode")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let got_bytes = get_resp.bytes().expect("body");
    assert_eq!(got_bytes.as_ref(), payload);

    let retention_url = format!("{url}?retention");
    let ret_resp = signed_http(&client, "GET", &retention_url, &cfg);
    let ret_status = ret_resp.status();
    let ret_body = ret_resp.text().unwrap_or_default();
    assert!(
        mode_hdr == "COMPLIANCE" || (ret_status.is_success() && ret_body.contains("COMPLIANCE")),
        "expected COMPLIANCE retention on object (hdr={mode_hdr:?}, ?retention HTTP {ret_status}: {ret_body})"
    );

    // 3. Verify overwrite/retry with If-None-Match: * is rejected (412)
    let dup = put_worm_object(
        &transport,
        &cfg,
        &bucket,
        &key,
        "application/json",
        br#"{"tampered":true}"#,
        Some(retain_until),
    );
    assert!(
        dup.is_err(),
        "second PUT with If-None-Match: * must fail on existing object"
    );

    // 4. Verify DELETE of the locked object version is rejected by MinIO Object Lock
    let head_resp = signed_http(&client, "HEAD", &url, &cfg);
    let version_id = head_resp
        .headers()
        .get("x-amz-version-id")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let del_url = match version_id {
        Some(ref vid) => format!("{url}?versionId={vid}"),
        None => url.clone(),
    };
    let del_resp = signed_http(&client, "DELETE", &del_url, &cfg);
    assert!(
        !del_resp.status().is_success(),
        "COMPLIANCE Object Lock must reject DELETE (got HTTP {})",
        del_resp.status()
    );
    // Original object MUST still be intact
    let check_resp = signed_http(&client, "GET", &url, &cfg);
    assert!(check_resp.status().is_success());
    assert_eq!(check_resp.bytes().expect("bytes").as_ref(), payload);

    // 5. Real backup create -> upload_backup_s3 -> download -> manifest.verify()
    let tmp = tempfile::tempdir().expect("tempdir");
    let state_dir = tmp.path().join("state");
    let backup_dir = tmp.path().join("backup");
    let download_dir = tmp.path().join("downloaded");
    fs::create_dir_all(state_dir.join("tenants/acme")).expect("dirs");
    fs::write(
        state_dir.join("tenants/acme/acp-receipts.jsonl"),
        b"{\"seq\":0}\n",
    )
    .expect("log");
    fs::write(
        state_dir.join("tenants/acme/state.bin"),
        b"\x00\x01\x02\x03",
    )
    .expect("bin");
    create_backup(&state_dir, &backup_dir).expect("create_backup");

    let prefix = format!("backups/live-{now}");
    let report = upload_backup_s3(
        &backup_dir,
        &transport,
        &cfg,
        &bucket,
        &prefix,
        Some(retain_until),
    )
    .expect("upload_backup_s3");
    assert_eq!(report.files_uploaded, 2);

    let manifest_url = format!(
        "{}/{}/{}/{}",
        cfg.endpoint, bucket, report.prefix, MANIFEST_FILE
    );
    let manifest_bytes = signed_http(&client, "GET", &manifest_url, &cfg)
        .bytes()
        .expect("manifest bytes");
    let manifest: BackupManifest = serde_json::from_slice(&manifest_bytes).expect("manifest json");
    fs::create_dir_all(&download_dir).expect("dl dir");
    fs::write(download_dir.join(MANIFEST_FILE), &manifest_bytes).expect("write manifest");
    for entry in &manifest.entries {
        let obj_url = format!(
            "{}/{}/{}/{}",
            cfg.endpoint, bucket, report.prefix, entry.path
        );
        let obj_bytes = signed_http(&client, "GET", &obj_url, &cfg)
            .bytes()
            .expect("entry bytes");
        let dst = download_dir.join(&entry.path);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).expect("parent");
        }
        fs::write(dst, &obj_bytes).expect("write entry");
    }
    manifest
        .verify(&download_dir)
        .expect("downloaded off-site backup must pass SHA-256 manifest verification");
}
