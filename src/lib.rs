//! jvm — Java Version Manager library
//!
//! A fast, modern JDK version manager written in Rust, inspired by nvm.
//!
//! ## Features
//!
//! - Fast compilation and execution
//! - Multi-platform support (Windows, Linux, macOS)
//! - Support for multiple JDK vendors (Adoptium/Temurin, Corretto, Zulu)
//! - Automatic shell integration
//! - Version switching and management
//! - Internationalization (English, Spanish)
//!
//! ## Architecture
//!
//! The project is organized into the following modules:
//!
//! - [`api`] - JDK API client for fetching versions from vendors
//! - [`arch`] - Platform detection (OS and architecture)
//! - [`commands`] - CLI command implementations
//! - [`config`] - Configuration and directory management
//! - [`i18n`] - Internationalization support
//! - [`install`] - Installation and extraction logic
//! - [`shell`] - Shell integration scripts

pub mod api;
pub mod arch;
pub mod commands;
pub mod config;
pub mod i18n;
pub mod install;
pub mod shell;

/// Library version (automatically set from Cargo.toml)
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Get the library version string.
pub fn version() -> &'static str {
    VERSION
}
