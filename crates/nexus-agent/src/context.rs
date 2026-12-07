//! Maps the F1 [`nexus_core::config::ContextStrategy`] onto the real Strands 0.1.0
//! context-manager pipeline.
//!
//! The v5 roadmap (`docs/nexus-zt-gateway-rust.md`, lines 4030-4037) left two
//! `todo!()` placeholders for the offload and emergency-truncate strategies and
//! used TypeScript/Python names (`SummarizeStrategy`, `OffloadStrategy`,
//! `EmergencyTruncateStrategy`) that do not exist verbatim in the Rust preview
//! crate. The real `strands` 0.1.0 crate exposes the strategy builder
//! [`Offload`] (returning `SummarizeStrategy`, `TruncateStrategy`, `DropStrategy`)
//! plus a dedicated [`EmergencyTruncateStrategy`], all plugged into a
//! [`ContextManagerConfig`]. This module wires the three F1 strategies onto
//! those real types with no `todo!()`:
//!
//! - [`ContextStrategy::Summarize`] -> `Offload::summarize(..)` (`SummarizeStrategy`):
//!   condense the oldest messages into a model-written summary at 85% context
//!   utilization, preserving the four most recent messages.
//! - [`ContextStrategy::Offload`] -> `Offload::truncate(..)` (`TruncateStrategy`):
//!   offload oversized tool results to the archive (retrievable by the model),
//!   keeping a 750-token preview in context.
//! - [`ContextStrategy::EmergencyTruncate`] -> `Offload::drop(..)` (`DropStrategy`)
//!   followed by the real [`EmergencyTruncateStrategy`], which the context
//!   manager also always appends as a last-resort overflow guard.

use strands::context_manager::{
    ContextManagerConfig, ContextManagerStrategy, EmergencyTruncateStrategy, Offload,
    OffloadConditions, OffloadTarget, StrategyEntry, SummarizeConfig, TruncateConfig,
};

use crate::error::AgentError;

/// Build the Strands context-manager strategy for an F1 `strategy`.
///
/// Returns a [`ContextManagerStrategy::Config`] whose pipeline implements the
/// requested reduction behaviour using the real preview-crate strategy types.
///
/// # Errors
///
/// Propagates any [`strands::Error`] raised while constructing an offload
/// strategy (for example an invalid condition value).
pub fn context_manager_for(
    strategy: nexus_core::config::ContextStrategy,
) -> Result<ContextManagerStrategy, AgentError> {
    use nexus_core::config::ContextStrategy;

    let strategies: Vec<StrategyEntry> = match strategy {
        ContextStrategy::Summarize => {
            let summarize = Offload::summarize(OffloadTarget::All, SummarizeConfig::default())?
                .when(OffloadConditions {
                    context_utilization: Some("85%".into()),
                    preserve_recent: Some(4.into()),
                    ..OffloadConditions::default()
                })?;
            vec![StrategyEntry::from(summarize)]
        }
        ContextStrategy::Offload => {
            let truncate = Offload::truncate(
                OffloadTarget::ToolResults,
                TruncateConfig {
                    preview_tokens: Some(750.0),
                    ..TruncateConfig::default()
                },
            )?;
            vec![StrategyEntry::from(truncate)]
        }
        ContextStrategy::EmergencyTruncate => {
            let drop = Offload::drop(OffloadTarget::All)?.when(OffloadConditions {
                context_utilization: Some("100%".into()),
                preserve_recent: Some(4.into()),
                ..OffloadConditions::default()
            })?;
            vec![
                StrategyEntry::from(drop),
                StrategyEntry::from(EmergencyTruncateStrategy::new()),
            ]
        }
    };

    Ok(ContextManagerStrategy::Config(ContextManagerConfig {
        strategies: Some(strategies),
        ..ContextManagerConfig::default()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_core::config::ContextStrategy;

    #[test]
    fn summarize_builds_a_config_pipeline() {
        assert!(matches!(
            context_manager_for(ContextStrategy::Summarize),
            Ok(ContextManagerStrategy::Config(_))
        ));
    }

    #[test]
    fn offload_builds_a_config_pipeline() {
        assert!(matches!(
            context_manager_for(ContextStrategy::Offload),
            Ok(ContextManagerStrategy::Config(_))
        ));
    }

    #[test]
    fn emergency_truncate_builds_a_config_pipeline() {
        assert!(matches!(
            context_manager_for(ContextStrategy::EmergencyTruncate),
            Ok(ContextManagerStrategy::Config(_))
        ));
    }
}
