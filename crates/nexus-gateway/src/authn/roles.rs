//! Typed tenant roles.
//!
//! The lowercase labels of [`Role`] are exactly the values the `users.role`
//! CHECK constraint admits, so the database and the code cannot drift: a row
//! outside the list fails the constraint, and a string outside the list fails
//! [`Role::from_str`] instead of defaulting to some role.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// A user's role inside a tenant (closed set in v1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Administers the tenant: users, keys, billing.
    Owner,
    /// Captures and seals receipts.
    Operator,
    /// Verifies bundles; read-only.
    Verifier,
    /// Read-only inspection and export, for an external regulator or
    /// inspector.
    Auditor,
}

impl Role {
    /// Every role, in the order of the `users.role` CHECK constraint.
    pub const ALL: [Self; 4] = [Self::Owner, Self::Operator, Self::Verifier, Self::Auditor];

    /// Stable lowercase label, exactly the value stored in `users.role`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Operator => "operator",
            Self::Verifier => "verifier",
            Self::Auditor => "auditor",
        }
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a stored role string was rejected.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown role: {0:?}")]
pub struct ParseRoleError(pub String);

impl FromStr for Role {
    type Err = ParseRoleError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|role| role.as_str() == value)
            .ok_or_else(|| ParseRoleError(value.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_role_round_trips_through_its_lowercase_label() {
        for role in Role::ALL {
            assert_eq!(role.as_str().parse::<Role>(), Ok(role));
            assert_eq!(role.to_string(), role.as_str());
            assert_eq!(role.as_str(), role.as_str().to_lowercase());
        }
    }

    #[test]
    fn all_covers_the_check_constraint_values() {
        let labels: Vec<&str> = Role::ALL.iter().map(|role| role.as_str()).collect();
        assert_eq!(labels, ["owner", "operator", "verifier", "auditor"]);
    }

    #[test]
    fn unknown_role_strings_are_rejected() {
        for bad in ["", "Owner", "root", "admin", " owner"] {
            let error = bad.parse::<Role>().expect_err(bad);
            assert_eq!(error, ParseRoleError(bad.to_owned()));
        }
    }

    #[test]
    fn roles_serialize_as_their_lowercase_labels() {
        assert_eq!(
            serde_json::to_string(&Role::Auditor).expect("serialize"),
            "\"auditor\""
        );
        assert_eq!(
            serde_json::from_str::<Role>("\"auditor\"").expect("deserialize"),
            Role::Auditor
        );
        assert!(
            serde_json::from_str::<Role>("\"root\"").is_err(),
            "serde rejects an unknown role too"
        );
    }
}
