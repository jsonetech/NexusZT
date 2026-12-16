//! Domain model ported from the Atelier Angular TypeScript models.
//!
//! Each module mirrors a slice of `studio.models.ts` or
//! `freelancer.models.ts`. Every exported TypeScript type has exactly one Rust
//! counterpart, and all types are re-exported here so callers can use
//! `atelier_core::<Type>` without knowing the module layout.
//!
//! Numeric mapping: TypeScript `number` is a JavaScript double, so it becomes
//! [`f64`] unless a field documents something narrower. The only exception is
//! `Record<string, number>` on [`growth::GrowthReportSummary::event_counts`],
//! which is a map of event counts and therefore `BTreeMap<String, u32>`.

pub mod catalog;
pub mod freelancer;
pub mod growth;
pub mod resource;
pub mod studio;
pub mod vector;

pub use catalog::*;
pub use freelancer::*;
pub use growth::*;
pub use resource::*;
pub use studio::*;
pub use vector::*;

/// Serde adapter for TypeScript fields typed `field?: T | null`.
///
/// A plain `Option<T>` collapses two distinct states: serde maps both an
/// absent key and a present `null` to `None`. The double option preserves all
/// three states of the source type:
///
/// - absent key: outer `None`, provided by the field's `#[serde(default)]`;
/// - present `null`: `Some(None)`;
/// - present value: `Some(Some(value))`.
///
/// On serialization the outer `None` is skipped by
/// `skip_serializing_if = "Option::is_none"`, `Some(None)` is written as
/// `null`, and `Some(Some(value))` is written as the value.
pub mod double_option {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    /// Serializes `Option<Option<T>>` back into `absent | null | value`.
    pub fn serialize<S, T>(value: &Option<Option<T>>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
        T: Serialize,
    {
        match value {
            Some(inner) => inner.serialize(serializer),
            None => serializer.serialize_none(),
        }
    }

    /// Deserializes a present key into `Some(None)` for `null` or
    /// `Some(Some(value))` otherwise. Absent keys never reach this function.
    pub fn deserialize<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
    where
        D: Deserializer<'de>,
        T: Deserialize<'de>,
    {
        Option::<T>::deserialize(deserializer).map(Some)
    }
}
