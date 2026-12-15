//! Progress reporting for xtask using clx (CLI components: progress jobs,
//! OSC integration, styling, diagnostics JSONL).
//!
//! This module provides a thin wrapper around clx's ProgressJobBuilder so
//! that `xtask arch` and `xtask tck` render rich terminal output with
//! nested progress jobs, OSC terminal progress bars, and optional JSONL
//! diagnostics for LLM-friendly verification.

use anyhow::Result;
use clx::progress::{set_output, ProgressJobBuilder, ProgressOutput, ProgressStatus};
use std::sync::{Arc, OnceLock};

/// Global progress context shared across xtask commands.
#[derive(Debug, Default)]
pub struct ProgressContext {
    /// Whether diagnostics are enabled (via CLX_TRACE_LOG env var).
    pub diagnostics: bool,
}

impl ProgressContext {
    /// Initialize clx output mode based on environment.
    pub fn init() -> Self {
        let diagnostics = std::env::var("CLX_TRACE_LOG").is_ok();
        if std::env::var("CI").is_ok() || !console::user_attended_stderr() {
            set_output(ProgressOutput::Text);
        }
        Self { diagnostics }
    }

    /// Create a new top-level progress job (returns Arc so it can be shared
    /// with child jobs via `add`).
    pub fn job(&self, message: &str) -> Arc<clx::progress::ProgressJob> {
        ProgressJobBuilder::new()
            .prop("message", message)
            .on_done(clx::progress::ProgressJobDoneBehavior::Keep)
            .start() // start() returns Arc<ProgressJob> in clx
    }

    /// Record a diagnostic frame (JSONL) if diagnostics are enabled.
    pub fn record_diagnostic(&self, event: &str, detail: &str) {
        if self.diagnostics {
            eprintln!(
                "[xtask-diagnostic] event={event} detail={detail}"
            );
        }
    }
}

/// Default progress context instance.
pub static PROGRESS: OnceLock<ProgressContext> = OnceLock::new();

/// Get or initialize the global progress context.
fn progress_ctx() -> &'static ProgressContext {
    PROGRESS.get_or_init(ProgressContext::init)
}

/// Run a closure with a progress job, updating status on completion.
pub fn with_job<F, R>(message: &str, f: F) -> Result<R>
where
    F: FnOnce() -> Result<R>,
{
    let job = progress_ctx().job(message);
    let result = f();
    match &result {
        Ok(_) => job.set_status(ProgressStatus::Done),
        Err(e) => {
            job.set_status(ProgressStatus::Failed);
            job.println(&format!("failed: {e}"));
        }
    }
    result
}

/// Run a sequence of named steps, each as a progress job under a parent.
/// (clx `ProgressJob::add` requires an owned `ProgressJob`, but `start()`
/// returns `Arc<ProgressJob>`; we track children independently instead.)
pub fn with_steps<F, R>(message: &str, steps: &[&str], f: F) -> Result<R>
where
    F: FnOnce(&[Arc<clx::progress::ProgressJob>]) -> Result<R>,
{
    let parent = progress_ctx().job(message);
    let children: Vec<Arc<clx::progress::ProgressJob>> = steps
        .iter()
        .copied()
        .map(|step| {
            ProgressJobBuilder::new()
                .prop("message", step)
                .on_done(clx::progress::ProgressJobDoneBehavior::Keep)
                .start()
        })
        .collect();
    let result = f(&children);
    match &result {
        Ok(_) => {
            for child in &children {
                child.set_status(ProgressStatus::Done);
            }
            parent.set_status(ProgressStatus::Done);
        }
        Err(e) => {
            for child in &children {
                child.set_status(ProgressStatus::Failed);
            }
            parent.set_status(ProgressStatus::Failed);
            parent.println(&format!("failed: {e}"));
        }
    }
    result
}

/// Print a diagnostic line to stderr when CLX_TRACE_LOG is set.
pub fn diagnostic(event: &str, detail: &str) {
    progress_ctx().record_diagnostic(event, detail);
}
