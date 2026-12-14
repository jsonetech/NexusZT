#![forbid(unsafe_code)]

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ControlCharError {
    #[error("control character U+{code:04X} rejected in {field}")]
    ForbiddenControlChar { field: &'static str, code: u32 },
}

/// Rejects ASCII/Unicode control characters (category `Cc`) except `\t`, `\n`, `\r`.
/// Mitigates ACGS-class evasion attacks (e.g. `del<VT>ete`).
pub fn reject_control_chars(field: &'static str, s: &str) -> Result<(), ControlCharError> {
    for ch in s.chars() {
        if ch.is_control() && !matches!(ch, '\t' | '\n' | '\r') {
            return Err(ControlCharError::ForbiddenControlChar {
                field,
                code: ch as u32,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_vertical_tab_and_esc() {
        assert!(reject_control_chars("tool", "delete").is_ok());
        assert!(reject_control_chars("tool", "del\x0Bete").is_err());
        assert!(reject_control_chars("rawInput", "echo \x1B[31mhi").is_err());
    }
}
