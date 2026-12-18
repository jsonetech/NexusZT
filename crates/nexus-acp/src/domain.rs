// SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
#![allow(missing_docs)]

/// Closed `ToolKind` enum without `#[non_exhaustive]` so `decide()` must be exhaustive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StrictToolKind {
    Read,
    Edit,
    Delete,
    Move,
    Search,
    Execute,
    Think,
    Fetch,
    SwitchMode,
    Other,
    Extension,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdemClass {
    ReadOnly,
    Natural,
    Keyed,
    NonIdem,
}

impl StrictToolKind {
    pub fn parse(s: &str) -> Self {
        match s {
            "read" => Self::Read,
            "edit" => Self::Edit,
            "delete" => Self::Delete,
            "move" => Self::Move,
            "search" => Self::Search,
            "execute" => Self::Execute,
            "think" => Self::Think,
            "fetch" => Self::Fetch,
            "switch_mode" => Self::SwitchMode,
            "other" => Self::Other,
            _ if s.starts_with('_') => Self::Extension,
            _ => Self::Other,
        }
    }

    pub fn idem_class(self) -> IdemClass {
        match self {
            Self::Read | Self::Search | Self::Think => IdemClass::ReadOnly,
            Self::Delete | Self::Edit | Self::Move => IdemClass::Natural,
            Self::Execute | Self::Fetch | Self::SwitchMode | Self::Other | Self::Extension => {
                IdemClass::NonIdem
            }
        }
    }
}

/// Integer-only payment amount in minimal asset units (never `f64`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AmountMin {
    units: u64,
    decimals: u8,
}

impl AmountMin {
    pub fn parse(units: u64, decimals: u8) -> Result<Self, &'static str> {
        if decimals > 18 {
            return Err("decimals out of range");
        }
        Ok(Self { units, decimals })
    }

    pub fn units(self) -> u64 {
        self.units
    }

    pub fn decimals(self) -> u8 {
        self.decimals
    }
}

/// Decision option view exposed to the policy engine: `name` and `title` are structurally absent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionOption {
    pub id: String,
    pub kind: &'static str,
}

/// Non-empty options by construction.
pub struct NonEmptyOptions {
    first: DecisionOption,
    rest: Vec<DecisionOption>,
}

impl NonEmptyOptions {
    pub fn parse(v: Vec<DecisionOption>) -> Result<Self, &'static str> {
        let mut it = v.into_iter();
        let first = it.next().ok_or("options must not be empty")?;
        Ok(Self {
            first,
            rest: it.collect(),
        })
    }

    pub fn first(&self) -> &DecisionOption {
        &self.first
    }

    pub fn iter(&self) -> impl Iterator<Item = &DecisionOption> {
        std::iter::once(&self.first).chain(self.rest.iter())
    }
}
