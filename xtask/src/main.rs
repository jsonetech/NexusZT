use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

mod arch;
mod progress;
mod tck;

use crate::progress::{diagnostic, with_job, with_steps};

#[derive(Parser)]
#[command(name = "xtask", about = "NEXUS-ZT workspace tasks")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Architecture assertions (purity, isolation, no_std, BINSEC eligibility).
    Arch,
    /// Run ACP TCK lanes A (agent), B (conductor), C (conductor+NEXUS proxy) and diff B->C.
    Tck {
        /// Comma-separated lanes to run: A, B, C.
        #[arg(long, default_value = "A,B,C")]
        lanes: String,
        /// Agent command passed after `--` (required).
        #[arg(long)]
        agent: String,
        /// acp-tck git tag installed via uv.
        #[arg(long, default_value = "v0.5.0")]
        tck_tag: String,
        /// Optional auth method forwarded to acp-tck.
        #[arg(long)]
        auth_method: Option<String>,
        /// Directory for lane reports and cache.
        #[arg(long, default_value = "target/tck-reports")]
        out_dir: PathBuf,
        /// Optional test filter forwarded as `-k`.
        #[arg(long)]
        filter: Option<String>,
        /// Reuse a cached lane A report when the agent/cache key is unchanged.
        #[arg(long)]
        cache_lane_a: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Arch => with_steps(
            "xtask arch",
            &[
                "assert_workspace_acyclic",
                "assert_sentinel_binary_linkage",
                "assert_no_deps (nexus-acp)",
                "assert_libs_isolated",
                "assert_single_platform_crate",
                "assert_no_platform_mechanism_claims",
                "assert_binsec_eligible (nx-crypto-ct)",
                "assert_no_std (nx-crypto-ct, nx-assurance)",
                "assert_no_artex_license_contamination",
            ],
            |_| arch::run_all(),
        ),
        Command::Tck {
            lanes,
            agent,
            tck_tag,
            auth_method,
            out_dir,
            filter,
            cache_lane_a,
        } => with_job("xtask tck", || {
            diagnostic("tck.cli", &format!("lanes={lanes} agent={agent}"));
            tck::run_tck(
                &lanes,
                &agent,
                tck::TckOptions {
                    tck_tag,
                    auth_method,
                    out_dir,
                    filter,
                    cache_lane_a,
                },
            )
        }),
    }
}
