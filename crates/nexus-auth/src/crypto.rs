//! Authenticated symmetric encryption (`ChaCha20-Poly1305`) and master-key
//! resolution for `nexus-auth` (zero OpenSSL dependencies).

use std::path::Path;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use nexus_core::config::MasterKeySource;
use rand::RngExt as _;
use zeroize::Zeroizing;

use crate::AuthError;

const NONCE_LEN: usize = 12;

/// Starts every token this version writes. `.` is not in the base64url alphabet, so a token that
/// has it cannot be mistaken for one written before the marker existed.
const TOKEN_PREFIX: &str = "v2.";

/// First bytes of the authenticated data of every token. It names the scheme, so a token made
/// with the same key for some other purpose does not open here.
const AAD_LABEL: &[u8] = b"nexus-zt/auth/session/v2";

/// Authenticated symmetric cipher wrapping [`ChaCha20Poly1305`].
///
/// A token is bound to a *context* (see [`encrypt`](Self::encrypt)): the same text must be given
/// to open it, so a token moved to another place no longer opens. The key is wiped from memory
/// when the cipher, or a clone of it, is dropped.
#[derive(Clone)]
pub struct SessionCipher {
    key_bytes: Zeroizing<[u8; 32]>,
}

impl std::fmt::Debug for SessionCipher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionCipher").finish_non_exhaustive()
    }
}

impl SessionCipher {
    /// Construct a cipher from a 32-byte URL-safe base64 key.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::InvalidKey`] if `key` cannot be decoded to 32 bytes.
    pub fn from_key(key: &str) -> Result<Self, AuthError> {
        let decoded = Zeroizing::new(
            URL_SAFE_NO_PAD
                .decode(key.trim())
                .map_err(|_| AuthError::InvalidKey)?,
        );
        let key_bytes: [u8; 32] = decoded
            .as_slice()
            .try_into()
            .map_err(|_| AuthError::InvalidKey)?;
        Ok(Self {
            key_bytes: Zeroizing::new(key_bytes),
        })
    }

    /// Generate a fresh random 32-byte URL-safe base64 key.
    ///
    /// The returned text is the key itself: it is the caller's to store and to wipe.
    #[must_use]
    pub fn generate_key() -> String {
        let mut bytes = Zeroizing::new([0u8; 32]);
        rand::rng().fill(bytes.as_mut_slice());
        URL_SAFE_NO_PAD.encode(bytes.as_slice())
    }

    /// Encrypt `plaintext` into a `v2.` + base64 `nonce || ciphertext` token that is bound to
    /// `context`.
    ///
    /// The context is authenticated together with the plaintext but not stored in the token:
    /// [`decrypt`](Self::decrypt) must be given the same parts in the same order, or it fails.
    /// Use it for whatever gives the token its meaning (whose it is, what it is for, when it
    /// expires), so that moving the token to another place, or editing one of those values
    /// outside the cipher, makes it fail instead of opening as something else.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::Decryption`] if AEAD encryption fails.
    pub fn encrypt(&self, plaintext: &[u8], context: &[&str]) -> Result<String, AuthError> {
        let key: &Key = (&*self.key_bytes).into();
        let cipher = ChaCha20Poly1305::new(key);
        let mut nonce_bytes = [0u8; NONCE_LEN];
        rand::rng().fill(&mut nonce_bytes);
        let aad = associated_data(context);
        let ct = cipher
            .encrypt(
                &Nonce::from(nonce_bytes),
                Payload {
                    msg: plaintext,
                    aad: &aad,
                },
            )
            .map_err(|err| AuthError::Decryption(err.to_string()))?;
        let mut combined = Vec::with_capacity(NONCE_LEN + ct.len());
        combined.extend_from_slice(&nonce_bytes);
        combined.extend_from_slice(&ct);
        Ok(format!(
            "{TOKEN_PREFIX}{}",
            URL_SAFE_NO_PAD.encode(combined)
        ))
    }

    /// Open a token made by [`encrypt`](Self::encrypt) with the same `context`, verifying its
    /// Poly1305 tag. The plaintext is wiped from memory when the result is dropped.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::Decryption`] if the token is malformed, was altered, was made with
    /// another key or another context, or has no `v2.` marker (it was written by a version
    /// that did not bind tokens to a context, and is refused rather than opened unbound).
    pub fn decrypt(&self, token: &str, context: &[&str]) -> Result<Zeroizing<Vec<u8>>, AuthError> {
        let body = token.trim().strip_prefix(TOKEN_PREFIX).ok_or_else(|| {
            AuthError::Decryption(
                "token has no version marker: it was written by an older version that did not \
                 bind it to its context, and is not opened"
                    .to_owned(),
            )
        })?;
        let raw = URL_SAFE_NO_PAD
            .decode(body)
            .map_err(|err| AuthError::Decryption(err.to_string()))?;
        if raw.len() < NONCE_LEN {
            return Err(AuthError::Decryption("ciphertext too short".to_owned()));
        }
        let (nonce_bytes, ct) = raw.split_at(NONCE_LEN);
        let nonce: [u8; NONCE_LEN] = nonce_bytes
            .try_into()
            .map_err(|_| AuthError::Decryption("invalid nonce length".to_owned()))?;
        let key: &Key = (&*self.key_bytes).into();
        let cipher = ChaCha20Poly1305::new(key);
        let aad = associated_data(context);
        cipher
            .decrypt(
                &Nonce::from(nonce),
                Payload { msg: ct, aad: &aad },
            )
            .map(Zeroizing::new)
            .map_err(|_| {
                AuthError::Decryption(
                    "authentication failed: wrong key, altered token, or a token that belongs \
                     to another context"
                        .to_owned(),
                )
            })
    }
}

/// The authenticated data of a token: [`AAD_LABEL`], then every part of `context` behind its
/// length, so that the parts cannot be shifted into each other (`["ab", "c"]` and `["a", "bc"]`
/// give different data).
fn associated_data(context: &[&str]) -> Vec<u8> {
    let mut aad = Vec::from(AAD_LABEL);
    for part in context {
        let len = u64::try_from(part.len()).unwrap_or(u64::MAX);
        aad.extend_from_slice(&len.to_be_bytes());
        aad.extend_from_slice(part.as_bytes());
    }
    aad
}

/// Resolves the master encryption key from [`MasterKeySource`].
pub struct MasterKeyResolver;

impl MasterKeyResolver {
    /// Service name used when resolving from the OS keyring.
    pub const KEYRING_SERVICE: &'static str = "nexus-zt";
    /// Account name used when resolving from the OS keyring.
    pub const KEYRING_USER: &'static str = "auth-master-key";

    /// Resolve a [`SessionCipher`] from `source`.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::KeyUnavailable`] or [`AuthError::InvalidKey`].
    pub fn resolve(source: &MasterKeySource) -> Result<SessionCipher, AuthError> {
        let key = match source {
            MasterKeySource::File(path) => Self::read_file_key(path)?,
            MasterKeySource::Keyring => Self::read_keyring_key()?,
        };
        SessionCipher::from_key(&key)
    }

    fn read_file_key(path: &Path) -> Result<Zeroizing<String>, AuthError> {
        std::fs::read_to_string(path)
            .map(Zeroizing::new)
            .map_err(|err| {
                AuthError::KeyUnavailable(format!("cannot read key file {}: {err}", path.display()))
            })
    }

    fn read_keyring_key() -> Result<Zeroizing<String>, AuthError> {
        let entry = keyring::Entry::new(Self::KEYRING_SERVICE, Self::KEYRING_USER)
            .map_err(|err| AuthError::KeyUnavailable(err.to_string()))?;
        entry
            .get_password()
            .map(Zeroizing::new)
            .map_err(|err| AuthError::KeyUnavailable(err.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cipher() -> SessionCipher {
        SessionCipher::from_key(&SessionCipher::generate_key()).expect("a generated key is valid")
    }

    fn opens(cipher: &SessionCipher, token: &str, context: &[&str]) -> Option<Vec<u8>> {
        cipher
            .decrypt(token, context)
            .ok()
            .map(|bytes| bytes.to_vec())
    }

    #[test]
    fn a_token_opens_with_its_own_context_and_only_with_it() {
        let cipher = cipher();
        let context = ["alice", "deepseek-web", "1900000000"];
        let token = cipher
            .encrypt(b"session payload", &context)
            .expect("encrypts");

        assert_eq!(
            opens(&cipher, &token, &context),
            Some(b"session payload".to_vec())
        );

        let elsewhere: [&[&str]; 7] = [
            &["bob", "deepseek-web", "1900000000"],
            &["alice", "kimi-web", "1900000000"],
            &["alice", "deepseek-web", "never"],
            &["deepseek-web", "alice", "1900000000"],
            &["alice", "deepseek-web"],
            &["alice", "deepseek-web", "1900000000", ""],
            &[],
        ];
        for other in elsewhere {
            assert_eq!(opens(&cipher, &token, other), None, "{other:?}");
        }
    }

    #[test]
    fn context_parts_cannot_be_shifted_into_each_other() {
        let cipher = cipher();
        let token = cipher.encrypt(b"x", &["ab", "c"]).expect("encrypts");
        assert!(opens(&cipher, &token, &["ab", "c"]).is_some());
        for other in [
            &["a", "bc"][..],
            &["abc"],
            &["abc", ""],
            &["", "abc"],
            &["ab", "c", ""],
        ] {
            assert_eq!(opens(&cipher, &token, other), None, "{other:?}");
        }
    }

    #[test]
    fn an_empty_payload_and_an_empty_context_round_trip() {
        let cipher = cipher();
        let token = cipher.encrypt(b"", &[]).expect("encrypts");
        assert_eq!(opens(&cipher, &token, &[]), Some(Vec::new()));
        let token = cipher.encrypt(b"x", &[""]).expect("encrypts");
        assert_eq!(opens(&cipher, &token, &[""]), Some(b"x".to_vec()));
        assert_eq!(opens(&cipher, &token, &[]), None);
    }

    #[test]
    fn a_token_made_with_another_key_does_not_open() {
        let token = cipher().encrypt(b"x", &["a"]).expect("encrypts");
        assert_eq!(opens(&cipher(), &token, &["a"]), None);
    }

    #[test]
    fn every_kind_of_damage_to_a_token_is_detected() {
        let cipher = cipher();
        let token = cipher
            .encrypt(b"session payload", &["a"])
            .expect("encrypts");
        let (marker, body) = token.split_at(TOKEN_PREFIX.len());

        // Flip one character at a time through the nonce, the ciphertext and the tag.
        for index in 0..body.len() {
            let mut chars: Vec<char> = body.chars().collect();
            chars[index] = if chars[index] == 'A' { 'B' } else { 'A' };
            let damaged: String = chars.into_iter().collect();
            assert_eq!(
                opens(&cipher, &format!("{marker}{damaged}"), &["a"]),
                None,
                "character {index}"
            );
        }
        // Truncated, extended, empty and not base64.
        for damaged in [
            &token[..token.len() - 1],
            &token[..TOKEN_PREFIX.len() + 8],
            &format!("{token}A"),
            TOKEN_PREFIX,
            "",
            "v2.!!!!",
            "v2",
        ] {
            assert_eq!(opens(&cipher, damaged, &["a"]), None, "{damaged:?}");
        }
        // Surrounding whitespace (a value read back from a file or a column) is fine.
        assert!(opens(&cipher, &format!(" {token}\n"), &["a"]).is_some());
    }

    #[test]
    fn tokens_carry_the_marker_and_never_repeat() {
        let cipher = cipher();
        let first = cipher.encrypt(b"same", &["a"]).expect("encrypts");
        let second = cipher.encrypt(b"same", &["a"]).expect("encrypts");
        assert!(first.starts_with(TOKEN_PREFIX), "{first}");
        assert_ne!(first, second, "a fresh nonce for every token");
        assert!(first[TOKEN_PREFIX.len()..]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    }

    #[test]
    fn a_token_written_before_the_binding_existed_is_refused_not_opened_unbound() {
        let cipher = cipher();
        // The previous format: base64url(nonce || ciphertext), no authenticated data.
        let old_token = {
            let raw_cipher = ChaCha20Poly1305::new((&*cipher.key_bytes).into());
            let nonce = [7u8; NONCE_LEN];
            let ct = raw_cipher
                .encrypt(&Nonce::from(nonce), &b"old payload"[..])
                .expect("encrypts");
            let mut combined = nonce.to_vec();
            combined.extend_from_slice(&ct);
            URL_SAFE_NO_PAD.encode(combined)
        };
        let err = cipher
            .decrypt(&old_token, &["a"])
            .expect_err("must be refused");
        assert!(err.to_string().contains("no version marker"), "{err}");
        // Not even with the empty context that the old format corresponded to.
        assert!(cipher.decrypt(&old_token, &[]).is_err());
    }

    #[test]
    fn a_token_cannot_be_passed_off_with_the_marker_added() {
        let cipher = cipher();
        let old_token = {
            let raw_cipher = ChaCha20Poly1305::new((&*cipher.key_bytes).into());
            let nonce = [9u8; NONCE_LEN];
            let ct = raw_cipher
                .encrypt(&Nonce::from(nonce), &b"old payload"[..])
                .expect("encrypts");
            let mut combined = nonce.to_vec();
            combined.extend_from_slice(&ct);
            URL_SAFE_NO_PAD.encode(combined)
        };
        // Authentic under the key, but made without the authenticated data this version adds.
        assert_eq!(
            opens(&cipher, &format!("{TOKEN_PREFIX}{old_token}"), &[]),
            None
        );
    }

    #[test]
    fn the_token_layout_is_the_documented_one() {
        // Pinned byte for byte, with the AEAD driven directly: stored tokens have to stay
        // readable by later versions, so a change to the marker, to where the nonce sits or to
        // the authenticated data must be a deliberate act that fails here first.
        let cipher = cipher();
        let token = cipher
            .encrypt(b"payload", &["alice", "kimi-web"])
            .expect("encrypts");
        let body = token.strip_prefix("v2.").expect("the v2. marker");
        let raw = URL_SAFE_NO_PAD.decode(body).expect("base64url, no padding");
        let (nonce, sealed) = raw.split_at(12);
        assert_eq!(
            sealed.len(),
            b"payload".len() + 16,
            "ciphertext, then a 16-byte tag"
        );

        let mut aad = b"nexus-zt/auth/session/v2".to_vec();
        for part in ["alice", "kimi-web"] {
            let len = u64::try_from(part.len()).expect("fits");
            aad.extend_from_slice(&len.to_be_bytes());
            aad.extend_from_slice(part.as_bytes());
        }
        let raw_cipher = ChaCha20Poly1305::new((&*cipher.key_bytes).into());
        let opened = raw_cipher
            .decrypt(
                &Nonce::try_from(nonce).expect("12-byte nonce"),
                Payload {
                    msg: sealed,
                    aad: &aad,
                },
            )
            .expect("opens with the documented authenticated data");
        assert_eq!(opened, b"payload");
    }

    /// A path in the temp directory that no other test (or run) uses; removed on drop.
    struct TempKeyFile(std::path::PathBuf);

    impl TempKeyFile {
        fn with(contents: &str) -> Self {
            static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let path = std::env::temp_dir().join(format!(
                "nexus-auth-key-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            std::fs::write(&path, contents).expect("temp file is writable");
            Self(path)
        }
    }

    impl Drop for TempKeyFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    #[test]
    fn a_key_file_resolves_to_a_working_cipher() {
        let key = SessionCipher::generate_key();
        // Editors add a final newline; it must not make the key invalid.
        let file = TempKeyFile::with(&format!("{key}\n"));
        let from_file = MasterKeyResolver::resolve(&MasterKeySource::File(file.0.clone()))
            .expect("the key file resolves");
        let direct = SessionCipher::from_key(&key).expect("valid");

        let token = direct.encrypt(b"x", &["a"]).expect("encrypts");
        assert_eq!(opens(&from_file, &token, &["a"]), Some(b"x".to_vec()));
    }

    #[test]
    fn a_missing_or_unusable_key_file_is_reported_as_such() {
        let missing = std::env::temp_dir().join("nexus-auth-no-such-key-file");
        let err = MasterKeyResolver::resolve(&MasterKeySource::File(missing.clone()))
            .expect_err("a missing file is an error");
        assert!(
            matches!(&err, AuthError::KeyUnavailable(text) if text.contains("no-such-key-file")),
            "{err}"
        );

        for contents in ["", "not a key", "AAAA"] {
            let file = TempKeyFile::with(contents);
            let err = MasterKeyResolver::resolve(&MasterKeySource::File(file.0.clone()))
                .expect_err("not a 32-byte key");
            assert!(matches!(err, AuthError::InvalidKey), "{contents:?}: {err}");
        }
    }

    #[test]
    fn the_key_must_be_32_bytes_of_url_safe_base64() {
        for bad in [
            "",
            "   ",
            "not base64!",
            "AAAA",
            &URL_SAFE_NO_PAD.encode([1u8; 31]),
            &URL_SAFE_NO_PAD.encode([1u8; 33]),
        ] {
            assert!(
                matches!(SessionCipher::from_key(bad), Err(AuthError::InvalidKey)),
                "{bad:?}"
            );
        }
        let key = URL_SAFE_NO_PAD.encode([1u8; 32]);
        assert!(SessionCipher::from_key(&key).is_ok());
        assert!(
            SessionCipher::from_key(&format!("  {key}\n")).is_ok(),
            "whitespace is trimmed"
        );
    }

    #[test]
    fn generated_keys_are_valid_and_different() {
        let (a, b) = (SessionCipher::generate_key(), SessionCipher::generate_key());
        assert_ne!(a, b);
        assert_eq!(URL_SAFE_NO_PAD.decode(&a).expect("base64url").len(), 32);
        assert!(SessionCipher::from_key(&a).is_ok());
    }

    #[test]
    fn debug_does_not_show_the_key() {
        let key = SessionCipher::generate_key();
        let shown = format!("{:?}", SessionCipher::from_key(&key).expect("valid"));
        assert!(!shown.contains(&key), "{shown}");
        assert_eq!(shown, "SessionCipher { .. }");
    }

    #[test]
    fn a_clone_opens_what_the_original_sealed() {
        let original = cipher();
        let clone = original.clone();
        let token = original.encrypt(b"x", &["a"]).expect("encrypts");
        assert_eq!(opens(&clone, &token, &["a"]), Some(b"x".to_vec()));
    }
}
