mod arch;
mod tck;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "xtask", about = "NEXUS-SENTINEL workspace automation")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Run architectural purity and dependency boundary assertions
    Arch,
    /// Run ACP TCK lanes with QuadPin enforcement
    Tck {
        #[arg(long, default_value = "A,B,C")]
        lanes: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Cmd::Arch => arch::run_all(),
        Cmd::Tck { lanes } => tck::run_tck(&lanes),
    }
}
