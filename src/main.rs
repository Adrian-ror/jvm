//! jvm — Java Version Manager
//!
//! A fast, modern JDK version manager written in Rust, inspired by nvm.
//!
//! # Overview
//!
//! jvm helps you manage multiple Java Development Kit (JDK) installations on a single machine.
//! You can install, list, and switch between different JDK versions easily.
//!
//! # Usage
//!
//! ```sh
//! # Install a JDK version
//! jvm install 21
//!
//! # Switch to a version
//! jvm use 21
//!
//! # List installed versions
//! jvm ls
//!
//! # Show current version
//! jvm current
//! ```
//!
//! # Supported Vendors
//!
//! - **Adoptium/Temurin** (default) — Eclipse Foundation
//! - **AWS Corretto** — Amazon's distribution
//! - **Azul Zulu** — Azul's distribution
//!
//! # Installation Directory
//!
//! JDK versions are installed to `~/.jvm/versions/` by default.
//! The current active version is symlinked to `~/.jvm/current`.

mod api;
mod arch;
mod commands;
mod config;
mod i18n;
mod install;
mod shell;

use anyhow::Result;
use clap::{Parser, Subcommand};
use console::style;

use crate::i18n::I18n;

/// Command-line interface definition
///
/// Parses command-line arguments and routes them to appropriate handlers.
/// Supports subcommands like `install`, `use`, `ls`, `current`, etc.
#[derive(Parser)]
#[command(
    name = "jvm",
    about = "Java Version Manager — fast, modern JDK manager inspired by nvm",
    long_about = None,
    version,
    propagate_version = true,
)]
struct Cli {
    /// Subcommand to execute
    #[command(subcommand)]
    command: Option<Commands>,
}

/// Available CLI subcommands
#[derive(Subcommand)]
enum Commands {
    /// Install a JDK version
    Install {
        /// Version to install (e.g., "21", "17.0.1")
        version: String,
        /// JDK vendor: temurin, corretto, or zulu (default: temurin)
        #[arg(long, default_value = "temurin")]
        vendor: String,
    },
    /// Switch to an installed JDK version
    Use {
        /// Version to activate
        version: String,
    },
    /// Show currently active JDK version
    Current,
    /// List all installed JDK versions
    #[command(name = "ls")]
    List,
    /// List available JDK versions for download
    #[command(name = "ls-remote")]
    ListRemote {
        /// Show only LTS versions
        #[arg(long)]
        lts: bool,
        /// Filter by vendor: temurin, corretto, or zulu
        #[arg(long)]
        vendor: Option<String>,
    },
    /// Uninstall a JDK version
    Uninstall {
        /// Version to remove
        version: String,
    },
    /// Set default JDK version for new shells
    Default {
        /// Version to set as default
        version: String,
    },
    /// Show installation path of a JDK version
    Which {
        /// Version to locate
        version: String,
    },
    /// Generate shell integration script
    Init {
        /// Shell type: bash, zsh, fish, or powershell
        shell: String,
    },
}

/// Main entry point
///
/// Initializes the application, detects the user's language, parses CLI arguments,
/// and dispatches the appropriate command.
///
/// # Returns
///
/// `Ok(())` on success, or an error with context if something fails.
#[tokio::main]
async fn main() -> Result<()> {
    let i18n = I18n::detect();
    let cli = Cli::parse();

    match cli.command {
        None => {
            println!("{}", style("jvm — Java Version Manager").bold().cyan());
            println!("{}", i18n.t("run_help"));
            Ok(())
        }
        Some(cmd) => dispatch(cmd, &i18n).await,
    }
}

/// Dispatch a command to its handler
///
/// Routes the parsed CLI command to the appropriate command handler in the [`commands`] module.
///
/// # Arguments
///
/// * `cmd` - The parsed command to execute
/// * `i18n` - Internationalization context for translated strings
///
/// # Returns
///
/// `Ok(())` on success, or an error with context if the command fails.
async fn dispatch(cmd: Commands, i18n: &I18n) -> Result<()> {
    match cmd {
        Commands::Install { version, vendor } => {
            commands::install(&version, &vendor, i18n).await
        }
        Commands::Use { version } => commands::use_version(&version, i18n),
        Commands::Current => commands::current(i18n),
        Commands::List => commands::list(i18n),
        Commands::ListRemote { lts, vendor } => commands::list_remote(lts, vendor.as_deref(), i18n).await,
        Commands::Uninstall { version } => commands::uninstall(&version, i18n),
        Commands::Default { version } => commands::set_default(&version, i18n),
        Commands::Which { version } => commands::which(&version, i18n),
        Commands::Init { shell } => commands::init_shell(&shell, i18n),
    }
}
