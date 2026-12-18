//! Authority precedence and conflict resolution (§P00.1).
//!
//! Precedence answers "who wins" between two claims, never "who is right":
//! equal layers are reported side by side instead of being resolved silently.

use std::cmp::Ordering;

/// Precedence layers of §P00.1.1, declared highest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AuthorityLayer {
    /// Signed project contract: brief, scope, jurisdiction.
    SignedContract,
    /// Applicable law: accessibility, privacy, tax, AI.
    ApplicableLaw,
    /// Temporal registry and Baseline (§P00.2).
    TemporalRegistryBaseline,
    /// Absolute rules RA-01..RA-24.
    AbsoluteRules,
    /// Technical contracts RC-01..RC-12 and surface rules RS-01..RS-24.
    TechnicalContractsAndSurfaceRules,
    /// Phase specification P01..P15.
    PhaseSpecification,
    /// Conservative defaults (§P00.10.2).
    ConservativeDefaults,
    /// Operator preference.
    OperatorPreference,
}

impl AuthorityLayer {
    /// All layers from highest to lowest precedence.
    pub const ORDERED_HIGHEST_FIRST: [Self; 8] = [
        Self::SignedContract,
        Self::ApplicableLaw,
        Self::TemporalRegistryBaseline,
        Self::AbsoluteRules,
        Self::TechnicalContractsAndSurfaceRules,
        Self::PhaseSpecification,
        Self::ConservativeDefaults,
        Self::OperatorPreference,
    ];

    /// 8 is the highest precedence, 1 the lowest.
    pub fn precedence(self) -> u8 {
        match self {
            Self::SignedContract => 8,
            Self::ApplicableLaw => 7,
            Self::TemporalRegistryBaseline => 6,
            Self::AbsoluteRules => 5,
            Self::TechnicalContractsAndSurfaceRules => 4,
            Self::PhaseSpecification => 3,
            Self::ConservativeDefaults => 2,
            Self::OperatorPreference => 1,
        }
    }
}

/// Outcome of comparing two authority claims.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthorityResolution {
    /// One layer prevails. `notice_required` is set when the winner is the
    /// temporal registry, because RA-17 demands an explicit notice.
    Wins {
        winner: AuthorityLayer,
        loser: AuthorityLayer,
        notice_required: bool,
    },
    /// Same precedence: both claims are reported, never resolved silently.
    Equal { layer: AuthorityLayer },
}

/// Resolves a conflict between two authority claims.
pub fn resolve_authority(left: AuthorityLayer, right: AuthorityLayer) -> AuthorityResolution {
    match left.precedence().cmp(&right.precedence()) {
        Ordering::Greater => AuthorityResolution::Wins {
            winner: left,
            loser: right,
            notice_required: left == AuthorityLayer::TemporalRegistryBaseline,
        },
        Ordering::Less => AuthorityResolution::Wins {
            winner: right,
            loser: left,
            notice_required: right == AuthorityLayer::TemporalRegistryBaseline,
        },
        Ordering::Equal => AuthorityResolution::Equal { layer: left },
    }
}

#[cfg(test)]
mod tests {
    use super::AuthorityLayer::*;
    use super::*;

    #[test]
    fn precedence_chain_matches_the_playbook() {
        let ordered = AuthorityLayer::ORDERED_HIGHEST_FIRST;
        for pair in ordered.windows(2) {
            let resolution = resolve_authority(pair[0], pair[1]);
            assert_eq!(
                resolution,
                AuthorityResolution::Wins {
                    winner: pair[0],
                    loser: pair[1],
                    notice_required: pair[0] == TemporalRegistryBaseline,
                },
                "{:?} must outrank {:?}",
                pair[0],
                pair[1]
            );
        }
    }

    #[test]
    fn registry_conflict_requires_a_notice() {
        assert_eq!(
            resolve_authority(TemporalRegistryBaseline, AbsoluteRules),
            AuthorityResolution::Wins {
                winner: TemporalRegistryBaseline,
                loser: AbsoluteRules,
                notice_required: true,
            }
        );
    }

    #[test]
    fn equal_layers_are_reported_not_silently_resolved() {
        assert_eq!(
            resolve_authority(ApplicableLaw, ApplicableLaw),
            AuthorityResolution::Equal {
                layer: ApplicableLaw
            }
        );
    }

    #[test]
    fn operator_preference_never_overrides_earlier_layers() {
        for layer in AuthorityLayer::ORDERED_HIGHEST_FIRST {
            if layer == OperatorPreference {
                continue;
            }
            let resolution = resolve_authority(OperatorPreference, layer);
            assert_eq!(
                resolution,
                AuthorityResolution::Wins {
                    winner: layer,
                    loser: OperatorPreference,
                    notice_required: layer == TemporalRegistryBaseline,
                }
            );
        }
    }
}
