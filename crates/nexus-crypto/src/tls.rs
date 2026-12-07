//! Process-wide rustls crypto provider installation and post-quantum TLS
//! configuration builders backed by `aws-lc-rs`.

use std::sync::Arc;

use rustls::crypto::aws_lc_rs::default_provider;
use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::{ClientConfig, RootCertStore, ServerConfig};

use crate::CryptoError;

/// Returns a fresh portable `aws-lc-rs` crypto provider.
///
/// The default build uses portable `aws-lc-rs` (no `fips` feature). When the
/// crate is built with `--features fips`, the returned provider is backed by
/// the FIPS-validated AWS-LC module.
#[must_use]
pub fn crypto_provider() -> Arc<CryptoProvider> {
    Arc::new(default_provider())
}

/// Installs the process-wide rustls crypto provider exactly once.
///
/// Must be called before any TLS configuration is built. A second call is
/// handled gracefully and returns [`CryptoError::ProviderAlreadyInstalled`]
/// instead of panicking.
///
/// When `fips_enabled` is `true`, the build must have been compiled with the
/// `fips` feature (which requires `cmake` and a C toolchain); otherwise this
/// returns [`CryptoError::FipsNotEnabled`]. The default build uses portable
/// `aws-lc-rs`.
///
/// # Errors
///
/// - [`CryptoError::FipsNotEnabled`] if `fips_enabled` is `true` but the
///   `fips` feature is not compiled in.
/// - [`CryptoError::ProviderAlreadyInstalled`] if a provider is already
///   installed for this process.
pub fn install_crypto_provider(fips_enabled: bool) -> Result<(), CryptoError> {
    if fips_enabled && !cfg!(feature = "fips") {
        return Err(CryptoError::FipsNotEnabled);
    }

    let provider = default_provider();
    match CryptoProvider::install_default(provider) {
        Ok(()) => Ok(()),
        Err(_) => Err(CryptoError::ProviderAlreadyInstalled),
    }
}

/// Returns the name of the post-quantum key-exchange group offered by
/// `provider`, if any.
fn pqc_kx_group(provider: &CryptoProvider) -> Option<&'static str> {
    provider
        .kx_groups
        .iter()
        .filter_map(|group| group.name().as_str())
        .find(|name| name.contains("MLKEM"))
}

/// Loads the platform-native trust anchors into a fresh [`RootCertStore`].
///
/// The platform store is read via `rustls-native-certs` (schannel on Windows,
/// the system keychain on macOS, the OpenSSL-discovered bundle on Unix). Loading
/// never panics: certificates that fail to parse are ignored, and when no anchor
/// can be loaded at all a typed [`CryptoError::NoTrustAnchors`] is returned
/// rather than handing back a store that trusts nothing.
///
/// # Errors
///
/// Returns [`CryptoError::NoTrustAnchors`] when the platform store yields zero
/// usable root certificates.
fn native_root_store() -> Result<RootCertStore, CryptoError> {
    let result = rustls_native_certs::load_native_certs();
    let mut roots = RootCertStore::empty();
    let (added, _ignored) = roots.add_parsable_certificates(result.certs);
    if added == 0 {
        return Err(CryptoError::NoTrustAnchors);
    }
    Ok(roots)
}

/// Builds a rustls client configuration that prefers post-quantum key exchange
/// using the portable `aws-lc-rs` provider.
///
/// The returned configuration trusts the platform-native root certificates (see
/// [`native_root_store`]); it never ships an empty root store or hardcoded
/// certificate bytes.
///
/// # Errors
///
/// - [`CryptoError::PqcUnsupported`] if the provider does not offer a
///   post-quantum key-exchange group.
/// - [`CryptoError::NoTrustAnchors`] if no platform trust anchors can be loaded.
pub fn build_pqc_client_config() -> Result<ClientConfig, CryptoError> {
    build_pqc_client_config_with(crypto_provider())
}

/// Builds a rustls client configuration that prefers post-quantum key exchange
/// using the supplied `provider`.
///
/// The returned configuration trusts the platform-native root certificates (see
/// [`native_root_store`]); it never ships an empty root store or hardcoded
/// certificate bytes.
///
/// # Errors
///
/// - [`CryptoError::PqcUnsupported`] if `provider` does not offer a
///   post-quantum key-exchange group.
/// - [`CryptoError::NoTrustAnchors`] if no platform trust anchors can be loaded.
pub fn build_pqc_client_config_with(
    provider: Arc<CryptoProvider>,
) -> Result<ClientConfig, CryptoError> {
    if pqc_kx_group(&provider).is_none() {
        return Err(CryptoError::PqcUnsupported);
    }

    let roots = native_root_store()?;
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|_| CryptoError::Configuration)?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(config)
}

/// Builds a rustls server configuration that prefers post-quantum key exchange
/// using the supplied `provider`, `cert_chain`, and `key`.
///
/// # Errors
///
/// - [`CryptoError::PqcUnsupported`] if `provider` does not offer a
///   post-quantum key-exchange group.
/// - [`CryptoError::CertificateRejected`] if the certificate chain and private
///   key cannot be paired.
pub fn build_pqc_server_config_with(
    provider: Arc<CryptoProvider>,
    cert_chain: Vec<CertificateDer<'static>>,
    key: PrivateKeyDer<'static>,
) -> Result<ServerConfig, CryptoError> {
    if pqc_kx_group(&provider).is_none() {
        return Err(CryptoError::PqcUnsupported);
    }

    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|_| CryptoError::Configuration)?
        .with_no_client_auth()
        .with_single_cert(cert_chain, key)
        .map_err(|_| CryptoError::CertificateRejected)?;
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_provider_offers_post_quantum() {
        let provider = crypto_provider();
        assert_eq!(pqc_kx_group(&provider), Some("X25519MLKEM768"));
    }

    #[test]
    fn client_config_builds_with_post_quantum() {
        // On a host with a populated native certificate store this builds a
        // verifying config; on a host with no anchors it returns the typed
        // `NoTrustAnchors` error. Neither path panics.
        match build_pqc_client_config() {
            Ok(_config) => {}
            Err(CryptoError::NoTrustAnchors) => {}
            Err(other) => panic!("unexpected error: {other}"),
        }
    }

    #[test]
    fn client_config_has_trust_anchors_or_typed_error() {
        // The built config must carry real trust anchors loaded from the
        // platform store, or surface a typed error when the environment has no
        // certificates. An empty-but-Ok store is never acceptable.
        match native_root_store() {
            Ok(roots) => assert!(!roots.is_empty(), "root store must be non-empty"),
            Err(error) => assert!(matches!(error, CryptoError::NoTrustAnchors)),
        }
    }

    #[test]
    fn client_config_rejects_provider_without_post_quantum() {
        let mut provider = default_provider();
        // Strip all key-exchange groups to simulate a provider without PQC.
        provider.kx_groups = Vec::new();

        let result = build_pqc_client_config_with(Arc::new(provider));
        assert!(matches!(result, Err(CryptoError::PqcUnsupported)));
    }

    #[test]
    fn install_is_reported_once_without_panicking() {
        // The provider is a process singleton. Exactly one of the calls below
        // installs it; the other reports `ProviderAlreadyInstalled`. Neither
        // panics. Order does not matter for the assertion.
        let first = install_crypto_provider(false);
        let second = install_crypto_provider(false);

        let installed = matches!(first, Ok(())) || matches!(second, Ok(()));
        let already = matches!(first, Err(CryptoError::ProviderAlreadyInstalled))
            || matches!(second, Err(CryptoError::ProviderAlreadyInstalled));
        assert!(installed, "one call should install the provider");
        assert!(already, "the other call should report already-installed");
    }

    #[test]
    fn fips_request_without_feature_is_typed_error() {
        // The default build has no `fips` feature, so requesting FIPS yields a
        // typed error rather than a panic. When built with `--features fips`
        // this returns Ok or ProviderAlreadyInstalled, never FipsNotEnabled.
        let result = install_crypto_provider(true);
        if cfg!(feature = "fips") {
            assert!(!matches!(result, Err(CryptoError::FipsNotEnabled)));
        } else {
            assert!(matches!(result, Err(CryptoError::FipsNotEnabled)));
        }
    }
}
