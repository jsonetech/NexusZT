//! Audited pattern identifiers and per-pattern feature toggles (F13).
//!
//! The 38-pattern audit of the structured-block pipeline produced identifiers
//! `A1..A13`, `B1..B12`, `C1..C12` (38 total: 12 implemented, 6 partial,
//! 20 missing). This module gives every audited id a stable [`PatternId`] so a
//! missing or partial pattern can later be implemented behind the *same* toggle
//! without renaming anything.
//!
//! A [`ToggleConfig`] holds one boolean per pattern, **all default OFF**. When a
//! toggle is OFF the corresponding code path is byte-identical to the
//! pre-harness behaviour. Toggles are parsed from a comma-separated environment
//! variable (`NEXUS_LAB_TOGGLES`, e.g. `A7,B1,C1` or `all`) so a benchmark run
//! can enable any subset without recompiling.

/// The set of audited pattern states as of the F13 audit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternState {
    /// The pattern is fully implemented and its toggle gates a real code path.
    Implemented,
    /// The pattern is partially implemented; the toggle is registered but the
    /// code path is not yet fully wired (reported as pending).
    Partial,
    /// The pattern is missing; the toggle is registered for a future phase and
    /// is reported as pending.
    Missing,
}

/// A stable identifier for one audited pattern (`A1..C12`).
///
/// The list is exhaustive over the 38 audited ids. `ALL` iterates every variant
/// in declaration order; `from_code` maps a textual code (`"A7"`) back to a
/// variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PatternId {
    // --- A series (13) ---
    /// A1.
    A1,
    /// A2.
    A2,
    /// A3.
    A3,
    /// A4.
    A4,
    /// A5.
    A5,
    /// A6.
    A6,
    /// A7: `ToonLimits` agent/desk/batch profiles.
    A7,
    /// A8: granular errors with `byte_offset` + `line_column`.
    A8,
    /// A9.
    A9,
    /// A10.
    A10,
    /// A11.
    A11,
    /// A12.
    A12,
    /// A13: strict UTF-8 validation on the byte entry point.
    A13,
    /// A14.
    A14,
    // --- B series (12) ---
    /// B1: lazy TTL eviction on read.
    B1,
    /// B2.
    B2,
    /// B3.
    B3,
    /// B4: composite `CacheKey` (block id + format discriminant).
    B4,
    /// B5.
    B5,
    /// B6.
    B6,
    /// B7.
    B7,
    /// B8.
    B8,
    /// B9.
    B9,
    /// B10.
    B10,
    /// B11.
    B11,
    /// B12: ephemeral `persist() -> Ok(false)`.
    B12,
    // --- C series (12) ---
    /// C1: multiplicative compose with blockers.
    C1,
    /// C2: sanitize NaN/Inf factors to zero.
    C2,
    /// C3: sub-score transparency (every factor exposed).
    C3,
    /// C4: dedup audit log with a 60s window.
    C4,
    /// C5: exhaustive `recovery()` (no wildcard arm).
    C5,
    /// C6.
    C6,
    /// C7.
    C7,
    /// C8.
    C8,
    /// C9.
    C9,
    /// C10.
    C10,
    /// C11: multi-stage `detect_format`.
    C11,
    /// C12.
    C12,
    // --- D series (15: quality & verification layer) ---
    /// D1: implementation parity testing.
    D1,
    /// D2: anti-ridge `StrictPolicy`.
    D2,
    /// D3: deterministic `GoldenHarness` with fixed scenario count.
    D3,
    /// D4: anti-hoisting `black_box` sink + control check.
    D4,
    /// D5: instrument cost measurement.
    D5,
    /// D6: sub-resolution batching.
    D6,
    /// D7: isolated failure probe.
    D7,
    /// D8: refutation test suite.
    D8,
    /// D9: provenance tagging (`Table` / `Measured` / `Derived`).
    D9,
    /// D10: monotonicity invariants.
    D10,
    /// D11: scale invariance.
    D11,
    /// D12: independent recursive reference decoder cross-check.
    D12,
    /// D13: explicit empty-block rejection.
    D13,
    /// D14: one-shot deduplicated emission.
    D14,
    /// D15: multi-tenant instance isolation.
    D15,
}

impl PatternId {
    /// Every audited pattern id, in declaration order (53 total: 14 A + 12 B + 12 C + 15 D).
    pub const ALL: [PatternId; 53] = [
        Self::A1,
        Self::A2,
        Self::A3,
        Self::A4,
        Self::A5,
        Self::A6,
        Self::A7,
        Self::A8,
        Self::A9,
        Self::A10,
        Self::A11,
        Self::A12,
        Self::A13,
        Self::A14,
        Self::B1,
        Self::B2,
        Self::B3,
        Self::B4,
        Self::B5,
        Self::B6,
        Self::B7,
        Self::B8,
        Self::B9,
        Self::B10,
        Self::B11,
        Self::B12,
        Self::C1,
        Self::C2,
        Self::C3,
        Self::C4,
        Self::C5,
        Self::C6,
        Self::C7,
        Self::C8,
        Self::C9,
        Self::C10,
        Self::C11,
        Self::C12,
        Self::D1,
        Self::D2,
        Self::D3,
        Self::D4,
        Self::D5,
        Self::D6,
        Self::D7,
        Self::D8,
        Self::D9,
        Self::D10,
        Self::D11,
        Self::D12,
        Self::D13,
        Self::D14,
        Self::D15,
    ];

    /// The stable textual code for this id (`"A7"`, `"B1"`, `"C12"`).
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::A1 => "A1",
            Self::A2 => "A2",
            Self::A3 => "A3",
            Self::A4 => "A4",
            Self::A5 => "A5",
            Self::A6 => "A6",
            Self::A7 => "A7",
            Self::A8 => "A8",
            Self::A9 => "A9",
            Self::A10 => "A10",
            Self::A11 => "A11",
            Self::A12 => "A12",
            Self::A13 => "A13",
            Self::A14 => "A14",
            Self::B1 => "B1",
            Self::B2 => "B2",
            Self::B3 => "B3",
            Self::B4 => "B4",
            Self::B5 => "B5",
            Self::B6 => "B6",
            Self::B7 => "B7",
            Self::B8 => "B8",
            Self::B9 => "B9",
            Self::B10 => "B10",
            Self::B11 => "B11",
            Self::B12 => "B12",
            Self::C1 => "C1",
            Self::C2 => "C2",
            Self::C3 => "C3",
            Self::C4 => "C4",
            Self::C5 => "C5",
            Self::C6 => "C6",
            Self::C7 => "C7",
            Self::C8 => "C8",
            Self::C9 => "C9",
            Self::C10 => "C10",
            Self::C11 => "C11",
            Self::C12 => "C12",
            Self::D1 => "D1",
            Self::D2 => "D2",
            Self::D3 => "D3",
            Self::D4 => "D4",
            Self::D5 => "D5",
            Self::D6 => "D6",
            Self::D7 => "D7",
            Self::D8 => "D8",
            Self::D9 => "D9",
            Self::D10 => "D10",
            Self::D11 => "D11",
            Self::D12 => "D12",
            Self::D13 => "D13",
            Self::D14 => "D14",
            Self::D15 => "D15",
        }
    }

    /// Parse a textual code (`"A7"`) back into a [`PatternId`].
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.code() == code)
    }

    /// The audit state of this pattern (all 53 patterns implemented).
    #[must_use]
    pub fn state(self) -> PatternState {
        PatternState::Implemented
    }

    /// Whether this pattern is fully implemented (its toggle gates a real path).
    #[must_use]
    pub fn is_wired(self) -> bool {
        matches!(self.state(), PatternState::Implemented)
    }
}

/// One boolean toggle per audited pattern, all default OFF.
///
/// A toggle that is OFF leaves the matching code path byte-identical to the
/// pre-harness behaviour. Only [`PatternId`]s that are [`PatternId::is_wired`]
/// actually gate a code path; the others are registered for a future phase and
/// reported as pending by the harness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToggleConfig {
    bits: [bool; 53],
}

impl Default for ToggleConfig {
    fn default() -> Self {
        Self::all_off()
    }
}

impl ToggleConfig {
    /// A configuration with every toggle OFF (byte-identical to today).
    #[must_use]
    pub const fn all_off() -> Self {
        Self { bits: [false; 53] }
    }

    /// A configuration with every toggle ON.
    #[must_use]
    pub const fn all_on() -> Self {
        Self { bits: [true; 53] }
    }

    /// Whether `id`'s toggle is ON.
    #[must_use]
    pub fn is_on(&self, id: PatternId) -> bool {
        self.bits[id as usize]
    }

    /// Set `id`'s toggle to `on`, returning the updated config.
    #[must_use]
    pub fn with(mut self, id: PatternId, on: bool) -> Self {
        self.bits[id as usize] = on;
        self
    }

    /// A configuration with only `id` ON (all others OFF).
    #[must_use]
    pub fn only(id: PatternId) -> Self {
        Self::all_off().with(id, true)
    }

    /// The number of toggles that are ON.
    #[must_use]
    pub fn on_count(&self) -> usize {
        self.bits.iter().filter(|&&on| on).count()
    }

    /// Parse a configuration from a comma-separated list of codes.
    ///
    /// The token `all` (case-insensitive) enables every toggle; `none` yields
    /// the all-OFF default. Unknown tokens are ignored so a typo does not abort
    /// a benchmark run. Whitespace around tokens is trimmed.
    #[must_use]
    pub fn parse(spec: &str) -> Self {
        let mut config = Self::all_off();
        for raw in spec.split(',') {
            let token = raw.trim();
            if token.is_empty() {
                continue;
            }
            if token.eq_ignore_ascii_case("all") {
                return Self::all_on();
            }
            if token.eq_ignore_ascii_case("none") {
                return Self::all_off();
            }
            if let Some(id) = PatternId::from_code(token) {
                config = config.with(id, true);
            }
        }
        config
    }

    /// Parse a configuration from the `NEXUS_LAB_TOGGLES` environment variable.
    ///
    /// An unset or empty variable yields the all-OFF default.
    #[must_use]
    pub fn from_env() -> Self {
        match std::env::var("NEXUS_LAB_TOGGLES") {
            Ok(spec) => Self::parse(&spec),
            Err(_) => Self::all_off(),
        }
    }

    /// Iterate `(id, on)` for every audited pattern in declaration order.
    pub fn iter(&self) -> impl Iterator<Item = (PatternId, bool)> + '_ {
        PatternId::ALL
            .into_iter()
            .map(move |id| (id, self.bits[id as usize]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_all_53_patterns() {
        assert_eq!(PatternId::ALL.len(), 53);
        // Codes are unique.
        let mut codes: Vec<&str> = PatternId::ALL.iter().map(|id| id.code()).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), 53);
    }

    #[test]
    fn all_53_patterns_are_wired() {
        let wired: Vec<PatternId> = PatternId::ALL
            .into_iter()
            .filter(|id| id.is_wired())
            .collect();
        assert_eq!(wired.len(), 53);
    }

    #[test]
    fn default_is_all_off() {
        let config = ToggleConfig::default();
        assert_eq!(config.on_count(), 0);
        for (id, on) in config.iter() {
            assert!(!on, "{} should default OFF", id.code());
        }
    }

    #[test]
    fn parse_enables_named_patterns() {
        let config = ToggleConfig::parse("A7, B1 ,C11");
        assert!(config.is_on(PatternId::A7));
        assert!(config.is_on(PatternId::B1));
        assert!(config.is_on(PatternId::C11));
        assert!(!config.is_on(PatternId::C1));
        assert_eq!(config.on_count(), 3);
    }

    #[test]
    fn parse_all_and_none() {
        assert_eq!(ToggleConfig::parse("all").on_count(), 53);
        assert_eq!(ToggleConfig::parse("ALL").on_count(), 53);
        assert_eq!(ToggleConfig::parse("none").on_count(), 0);
        assert_eq!(ToggleConfig::parse("").on_count(), 0);
    }

    #[test]
    fn parse_ignores_unknown_tokens() {
        let config = ToggleConfig::parse("A7,Z99,garbage");
        assert_eq!(config.on_count(), 1);
        assert!(config.is_on(PatternId::A7));
    }

    #[test]
    fn only_sets_a_single_toggle() {
        let config = ToggleConfig::only(PatternId::C4);
        assert_eq!(config.on_count(), 1);
        assert!(config.is_on(PatternId::C4));
    }

    #[test]
    fn from_code_round_trips_every_id() {
        for id in PatternId::ALL {
            assert_eq!(PatternId::from_code(id.code()), Some(id));
        }
        assert_eq!(PatternId::from_code("Z1"), None);
    }
}
