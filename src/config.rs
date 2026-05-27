//! Configuration and directory management
//!
//! This module handles:
//! - Determining and managing the jvm installation directory
//! - Loading and saving configuration to `config.json`
//! - Finding and reading local `.java-version` files
//! - Resolving JDK installation paths

use anyhow::{Context, Result};
use dirs::home_dir;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Get the root jvm installation directory
///
/// Returns `~/.jvm` on Unix or `%USERPROFILE%\.jvm` on Windows.
///
/// # Panics
///
/// Panics if the home directory cannot be determined.
pub fn jvm_dir() -> PathBuf {
    home_dir()
        .expect("Cannot determine home directory")
        .join(".jvm")
}

/// Get the directory where JDK versions are installed
///
/// Returns `~/.jvm/versions/`
pub fn versions_dir() -> PathBuf {
    jvm_dir().join("versions")
}

/// Get the path to the current active version symlink
///
/// Returns `~/.jvm/current`
pub fn current_link() -> PathBuf {
    jvm_dir().join("current")
}

/// Get the path to the configuration file
///
/// Returns `~/.jvm/config.json`
pub fn config_file() -> PathBuf {
    jvm_dir().join("config.json")
}

/// Persistent user configuration
///
/// Stored in `~/.jvm/config.json`. Survives across sessions.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    /// Default JDK version to use in new shell sessions
    pub default_version: Option<String>,
    /// Default JDK vendor: "temurin", "corretto", or "zulu"
    pub default_vendor: Option<String>,
}

impl Config {
    /// Load configuration from `~/.jvm/config.json`
    ///
    /// If the file doesn't exist, returns a default (empty) configuration.
    ///
    /// # Returns
    ///
    /// Loaded configuration, or error if file exists but is malformed.
    pub fn load() -> Result<Self> {
        let path = config_file();
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(&path)
            .with_context(|| format!("Cannot read config file: {}", path.display()))?;
        serde_json::from_str(&raw).with_context(|| "Malformed config.json")
    }

    /// Save configuration to `~/.jvm/config.json`
    ///
    /// Creates parent directories if needed. Overwrites existing file.
    ///
    /// # Returns
    ///
    /// `Ok(())` if successful, error if write fails.
    pub fn save(&self) -> Result<()> {
        let path = config_file();
        std::fs::create_dir_all(path.parent().unwrap())?;
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, json)
            .with_context(|| format!("Cannot write config file: {}", path.display()))
    }
}

/// Get the local JDK version specified in `.java-version` file
///
/// Searches for `.java-version` starting from the current directory and walking up
/// to parent directories until the home directory is reached.
///
/// # Returns
///
/// The version string from `.java-version`, or `None` if no file found.
///
/// # Format
///
/// The `.java-version` file should contain a single line with a version string.
pub fn local_version() -> Option<String> {
    let mut dir = std::env::current_dir().ok()?;
    loop {
        let candidate = dir.join(".java-version");
        if candidate.exists() {
            let version = std::fs::read_to_string(&candidate)
                .ok()?
                .trim()
                .to_string();
            if !version.is_empty() {
                return Some(version);
            }
        }
        if !dir.pop() {
            return None;
        }
    }
}

pub fn version_dir(resolved: &str) -> PathBuf {
    versions_dir().join(resolved)
}
