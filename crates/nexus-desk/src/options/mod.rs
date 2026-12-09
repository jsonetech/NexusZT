//! Options domain models, multi-strategy builders, and Greeks aggregation.

pub mod strategies;

pub use strategies::{
    build_iron_condor, build_vertical_credit_spread, OptionAction, OptionLegProposal,
    OptionStrategyKind, OptionStrategyProposal, OptionType,
};
