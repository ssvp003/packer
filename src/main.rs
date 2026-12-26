mod backends;
mod cli;
mod commands;
mod config;
mod models;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};

#[tokio::main]
async  fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Install { keyword } => {
            println!("[TODO] Install: {}", keyword);
        }

        Commands::Sync { non_interactive, prune } => {
            println!("[TODO] Sync (non_interactive: {}, prune: {})", non_interactive, prune);
        }

        Commands::Uninstall { app_name, local } => {
            println!("[TODO] Uninstall: {} (local: {})", app_name, local);
        }
    }

    Ok(())
}
