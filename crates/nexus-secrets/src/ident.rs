//! What may stand in a secret id.
//!
//! A secret id is assembled from parts somebody else chose: the user is whatever
//! the caller of the gateway wrote in `user`, and the provider is chosen by the
//! model when it calls the session tool. An id such as
//! `provider-tokens/{provider}/{user}` must stay one id per `(provider, user)`
//! pair, so a part may not carry the separator or step out of its place with
//! `..`. Nothing here decides *who* may read a secret; that is the broker's job.

/// Longest user id accepted, in bytes.
const MAX_USER_ID_BYTES: usize = 128;

/// Longest provider name accepted, in bytes.
const MAX_PROVIDER_BYTES: usize = 64;

/// Checks a user id: what the caller of the gateway called itself.
///
/// A user id is a single non-empty name of at most 128 bytes with no control
/// characters (they would forge log lines and the gateway's internal keys), no
/// `/` or `\`, and not `.` or `..`. Anything else, such as e-mail addresses,
/// UUIDs, `auth0|123` or names in other scripts, is fine.
///
/// # Errors
///
/// Returns what is wrong with `user_id`, ready to follow the words "the user id".
pub fn validate_user_id(user_id: &str) -> Result<(), &'static str> {
    if user_id.is_empty() {
        return Err("is empty");
    }
    if user_id.len() > MAX_USER_ID_BYTES {
        return Err("is longer than 128 bytes");
    }
    if user_id.chars().any(char::is_control) {
        return Err("contains a control character");
    }
    if user_id.contains(['/', '\\']) {
        return Err("contains a path separator");
    }
    if user_id == "." || user_id == ".." {
        return Err("is a path segment, not a name");
    }
    Ok(())
}

/// Checks a provider name: `deepseek`, `claude-web`, `kimi_2.5`.
///
/// A provider name is 1 to 64 bytes of ASCII letters, digits, `-`, `_` and `.`,
/// and not `.` or `..`. The model picks it, so it is held to a stricter rule than
/// a user id.
///
/// # Errors
///
/// Returns what is wrong with `provider`, ready to follow the words "the provider".
pub fn validate_provider(provider: &str) -> Result<(), &'static str> {
    if provider.is_empty() {
        return Err("is empty");
    }
    if provider.len() > MAX_PROVIDER_BYTES {
        return Err("is longer than 64 bytes");
    }
    if !provider
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err("may only contain letters, digits, '-', '_' and '.'");
    }
    if provider == "." || provider == ".." {
        return Err("is a path segment, not a name");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_user_ids_are_accepted() {
        for id in [
            "default",
            "alice",
            "a",
            "alice@example.com",
            "a.b+c@example.com",
            "7d9f3c3e-5f64-4a21-9d9c-0f3a5b1c2d3e",
            "auth0|64b1c0",
            "google-oauth2|1234567890",
            "team:platform:alice",
            "ユーザー",
            "Ünal Çelik",
            "..hidden",
            "a..b",
            "...",
            " padded ",
            &"x".repeat(128),
        ] {
            assert_eq!(validate_user_id(id), Ok(()), "{id:?}");
        }
    }

    #[test]
    fn user_ids_that_could_change_what_they_name_are_refused() {
        for (id, reason) in [
            ("", "is empty"),
            ("a/b", "contains a path separator"),
            ("/", "contains a path separator"),
            ("../other", "contains a path separator"),
            ("a/../b", "contains a path separator"),
            ("a\\b", "contains a path separator"),
            ("..\\other", "contains a path separator"),
            (".", "is a path segment, not a name"),
            ("..", "is a path segment, not a name"),
            ("a\nb", "contains a control character"),
            ("a\rb", "contains a control character"),
            ("a\0b", "contains a control character"),
            ("a\tb", "contains a control character"),
            ("a\u{1f}b", "contains a control character"),
            ("a\u{7f}b", "contains a control character"),
            ("a\u{85}b", "contains a control character"),
        ] {
            assert_eq!(validate_user_id(id), Err(reason), "{id:?}");
        }
    }

    #[test]
    fn the_length_limit_counts_bytes() {
        assert_eq!(
            validate_user_id(&"x".repeat(129)),
            Err("is longer than 128 bytes")
        );
        // 43 three-byte characters are 129 bytes.
        assert_eq!(
            validate_user_id(&"あ".repeat(43)),
            Err("is longer than 128 bytes")
        );
        assert_eq!(validate_user_id(&"あ".repeat(42)), Ok(()));
    }

    #[test]
    fn provider_names_are_a_small_ascii_alphabet() {
        for name in [
            "deepseek",
            "claude-web",
            "kimi_2.5",
            "A1",
            "a.b-c_d",
            &"p".repeat(64),
        ] {
            assert_eq!(validate_provider(name), Ok(()), "{name:?}");
        }
    }

    #[test]
    fn provider_names_cannot_smuggle_a_path_or_extra_text() {
        let alphabet = "may only contain letters, digits, '-', '_' and '.'";
        for (name, reason) in [
            ("", "is empty"),
            ("a/b", alphabet),
            ("deepseek/alice", alphabet),
            ("../x", alphabet),
            ("a\\b", alphabet),
            ("a b", alphabet),
            ("a\nb", alphabet),
            ("a:b", alphabet),
            ("a|b", alphabet),
            ("ünal", alphabet),
            ("%2e%2e", alphabet),
            (".", "is a path segment, not a name"),
            ("..", "is a path segment, not a name"),
        ] {
            assert_eq!(validate_provider(name), Err(reason), "{name:?}");
        }
        assert_eq!(
            validate_provider(&"p".repeat(65)),
            Err("is longer than 64 bytes")
        );
    }

    #[test]
    fn the_reasons_read_after_the_thing_they_describe() {
        // The error messages are "the user id {reason}" and "the provider {reason}".
        for reason in [
            validate_user_id("").unwrap_err(),
            validate_user_id("a/b").unwrap_err(),
            validate_provider("a b").unwrap_err(),
        ] {
            assert!(!reason.ends_with('.') && !reason.starts_with(char::is_uppercase));
        }
    }
}
