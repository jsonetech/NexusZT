use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

mod arch;
mod tck;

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
        Command::Arch => arch::run_all(),
        Command::Tck {
            lanes,
            agent,
            tck_tag,
            auth_method,
            out_dir,
            filter,
            cache_lane_a,
        } => tck::run_tck(
            &lanes,
            &agent,
            tck::TckOptions {
                tck_tag,
                auth_method,
                out_dir,
                filter,
                cache_lane_a,
            },
        ),
    }
}
