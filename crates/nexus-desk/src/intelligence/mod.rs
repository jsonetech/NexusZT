//! Pure-Rust rewrite of `FOREX-DOCS-INTELLIGENCE-AGENT` fundamental &
//! quantitative intelligence modules.

pub mod contrarian_check;
pub mod corpus;
pub mod currency_ranking;
pub mod macro_surprise;
pub mod options_macro;
pub mod position_sizing;

pub use contrarian_check::{check_contrarian, ContrarianCheck};
pub use corpus::{CorpusDoc, CorpusStore, IngestOutcome};
pub use currency_ranking::{pair_bias, rank_currencies, CurrencyRank, CurrencyScore, PairBias};
pub use macro_surprise::{calculate_surprise, MacroSurprise};
pub use options_macro::{
    analyze_options_macro, DirectionalBias, OptionsMacroAnalysis, OptionsMacroInput,
    StrategyRecommendation, TermStructure, VolRegime,
};
pub use position_sizing::{calculate_position_size, PositionSizeResult, SizingMethod};
