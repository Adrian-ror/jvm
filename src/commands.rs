//! Command implementations for jvm
//!
//! This module implements all CLI commands that users can execute:
//! - `install` — Download and install a JDK
//! - `use` — Switch to a version
//! - `current` — Show active version
//! - `ls` — List installed versions
//! - `ls-remote` — List available versions
//! - `uninstall` — Remove a version
//! - `default` — Set default version
//! - `which` — Show installation path
//! - `init` — Generate shell integration

use anyhow::{bail, Context, Result};
use console::style;

use crate::api;
use crate::arch::Platform;
use crate::config::{self, version_dir, versions_dir, Config};
use crate::i18n::I18n;
use crate::install;
use crate::shell;

/// Resolve a version string to a semantic version
fn resolve_local(version: &str) -> Result<String> {
    let v = version.trim_start_matches('v').to_string();
    if v.is_empty() {
        bail!("Empty version string");
    }
    Ok(v)
}


/// Install a JDK version from a remote vendor
///
/// Downloads the specified JDK version from the chosen vendor (Adoptium, Corretto, or Zulu)
/// and extracts it to `~/.jvm/versions/<version>/`. Shows a progress bar during download.
///
/// If the version is already installed, displays a message and returns without re-downloading.
///
/// # Arguments
///
/// * `version_spec` - Version string (e.g., "21", "17.0.1")
/// * `_vendor` - JDK vendor: "temurin", "corretto", or "zulu"
/// * `i18n` - Internationalization context
///
/// # Returns
///
/// `Ok(())` if installation succeeds or version already exists.
/// Returns error if:
/// - Version cannot be resolved from API
/// - Download fails
/// - Extraction fails
///
/// # Examples
///
/// ```ignore
/// let i18n = I18n::detect();
/// install("21", "temurin", &i18n).await?
/// ```
pub async fn install(version_spec: &str, _vendor: &str, i18n: &I18n) -> Result<()> {
    let platform = Platform::detect();

    eprintln!(
        "{} {} {}…",
        style("→").cyan(),
        i18n.t("installing"),
        style(version_spec).bold()
    );

    let (major, pkg): (String, api::Package) = api::fetch_release(version_spec, &platform)
        .await
        .with_context(|| format!("Cannot resolve version '{version_spec}'"))?;

    let dest = version_dir(&major);
    if dest.exists() {
        eprintln!(
            "{} JDK {} — {}",
            style("✓").green(),
            style(&major).bold(),
            i18n.t("already_installed")
        );
        return Ok(());
    }

    eprintln!(
        "  {} {}  ({:.1} MB)",
        style("↓").blue(),
        pkg.name,
        pkg.size as f64 / 1_048_576.0
    );

    install::download_and_extract(&pkg, &major).await?;

    eprintln!(
        "{} {} JDK {}",
        style("✓").green().bold(),
        i18n.t("installed_ok"),
        style(&major).bold()
    );
    eprintln!(
        "  Run: {}",
        style(format!("jvm use {}", major)).yellow()
    );

    Ok(())
}

/// Switch to a specific installed JDK version
///
/// Updates the `~/.jvm/current` symlink to point to the specified version, making it the active JDK.
/// Sets the `JAVA_HOME` environment variable in the current shell session.
///
/// # Arguments
///
/// * `version` - Version to activate (must be already installed)
/// * `i18n` - Internationalization context
///
/// # Returns
///
/// `Ok(())` if successful.
/// Returns error if version is not installed.
///
/// # Note
///
/// Changes take effect in new terminal sessions or after running shell integration code.
/// Switch to a specific installed JDK version
///
/// Updates the `~/.jvm/current` symlink to point to the specified version, making it the active JDK.
/// Sets the `JAVA_HOME` environment variable in the current shell session.
///
/// # Arguments
///
/// * `version` - Version to activate (must be already installed)
/// * `i18n` - Internationalization context
///
/// # Returns
///
/// `Ok(())` if successful.
/// Returns error if version is not installed.
///
/// # Note
///
/// Changes take effect in new terminal sessions or after running shell integration code.
pub fn use_version(version: &str, i18n: &I18n) -> Result<()> {
    let resolved = resolve_local(version)?;
    let vdir = version_dir(&resolved);

    if !vdir.exists() {
        bail!(
            "{} {}. Run: jvm install {}",
            i18n.t("not_installed"),
            style(&resolved).bold(),
            resolved
        );
    }

    install::set_current(&vdir)?;

    eprintln!(
        "{} {} {} {}",
        style("✓").green(),
        i18n.t("switched"),
        style(&resolved).bold(),
        style(format!("(JAVA_HOME={})", vdir.display())).dim()
    );
    eprintln!(
        "  {}: {}",
        style("Note").yellow(),
        "Re-open your terminal or run the shell integration to apply changes."
    );

    Ok(())
}

/// Display the currently active JDK version
///
/// Shows the version that will be used when you run `java`, `javac`, etc.
/// Checks first for local `.java-version` file, then falls back to global `~/.jvm/current` symlink.
///
/// # Arguments
///
/// * `i18n` - Internationalization context
///
/// # Returns
///
/// `Ok(())` after printing the version.
/// Returns Ok even if no active version is found (prints a message instead).
pub fn current(i18n: &I18n) -> Result<()> {
    if let Some(local) = config::local_version() {
        println!(
            "{} (from {})",
            style(&local).bold().green(),
            style(".java-version").dim()
        );
        return Ok(());
    }

    let link = config::current_link();
    if link.exists() {
        let target = std::fs::read_link(&link)
            .unwrap_or_else(|_| link.clone());
        let name = target
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| target.display().to_string());
        println!("{}", style(name).bold().green());
    } else {
        eprintln!("{}", style(i18n.t("current_none")).yellow());
    }

    Ok(())
}

/// List all installed JDK versions
///
/// Displays all JDK versions in `~/.jvm/versions/`, with the current active version marked.
/// Versions are sorted in descending order (newest first).
///
/// # Arguments
///
/// * `i18n` - Internationalization context
///
/// # Returns
///
/// `Ok(())` after printing the list.
/// Returns Ok even if no versions are installed (prints a message instead).
pub fn list(i18n: &I18n) -> Result<()> {
    let dir = versions_dir();
    if !dir.exists() {
        eprintln!("{}", style(i18n.t("no_versions")).yellow());
        return Ok(());
    }

    let current_target = config::current_link();
    let current_name = if current_target.exists() {
        std::fs::read_link(&current_target)
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
    } else {
        None
    };

    let mut entries: Vec<String> = std::fs::read_dir(&dir)?
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();

    if entries.is_empty() {
        eprintln!("{}", style(i18n.t("no_versions")).yellow());
        return Ok(());
    }

    entries.sort_by(|a, b| {
        let an: u32 = a.parse().unwrap_or(u32::MAX);
        let bn: u32 = b.parse().unwrap_or(u32::MAX);
        an.cmp(&bn)
    });

    for entry in &entries {
        let is_current = current_name.as_deref() == Some(entry.as_str());
        if is_current {
            println!(
                "{} {} {}",
                style("→").green(),
                style(entry).bold().green(),
                style("(current)").dim()
            );
        } else {
            println!("  {}", entry);
        }
    }

    Ok(())
}

/// List available JDK versions from remote vendors
///
/// Queries one or more JDK vendors (Adoptium, Corretto, Zulu) for available versions.
/// Can filter by LTS versions only and by specific vendor.
///
/// # Arguments
///
/// * `lts_only` - If true, show only LTS (Long Term Support) versions
/// * `vendor` - Optional vendor filter: "temurin", "corretto", or "zulu". If None, queries all vendors.
/// * `i18n` - Internationalization context
///
/// # Returns
///
/// `Ok(())` after printing available versions.
/// Returns error if all API requests fail.
///
/// # Network
///
/// This command requires internet connectivity to query vendor APIs.
pub async fn list_remote(lts_only: bool, vendor: Option<&str>, i18n: &I18n) -> Result<()> {
    eprintln!("{}", style(i18n.t("fetching")).dim());
    let versions = api::fetch_available_versions(lts_only, vendor).await?;

    println!(
        "\n{:<8} {:<20} {:<32} {:<12} {}",
        style("Major").bold(),
        style("Semver").bold(),
        style("Release").bold(),
        style("Vendor").bold(),
        style("Tag").bold()
    );
    println!("{}", "─".repeat(85));

    for v in &versions {
        let tag = if v.lts {
            style(i18n.t("lts_label")).green().bold().to_string()
        } else {
            String::new()
        };
        println!(
            "{:<8} {:<20} {:<32} {:<12} {}",
            v.major, v.semver, v.release_name, v.vendor, tag
        );
    }

    Ok(())
}

/// Uninstall a JDK version
///
/// Removes the installation directory `~/.jvm/versions/<version>/` and any related symlinks.
/// If this was the active version, updates symlinks accordingly.
///
/// # Arguments
///
/// * `version` - Version to remove
/// * `i18n` - Internationalization context
///
/// # Returns
///
/// `Ok(())` if successful.
/// Returns error if version is not found or deletion fails.
/// 
/// # Caution
///
/// This operation cannot be undone. The JDK version will be permanently deleted.
/// Uninstall a JDK version
///
/// Removes the installation directory `~/.jvm/versions/<version>/` and any related symlinks.
/// If this was the active version, updates symlinks accordingly.
///
/// # Arguments
///
/// * `version` - Version to remove
/// * `i18n` - Internationalization context
///
/// # Returns
///
/// `Ok(())` if successful.
/// Returns error if version is not found or deletion fails.
///
/// # Caution
///
/// This operation cannot be undone. The JDK version will be permanently deleted.
pub fn uninstall(version: &str, i18n: &I18n) -> Result<()> {
    let resolved = resolve_local(version)?;
    let vdir = version_dir(&resolved);

    if !vdir.exists() {
        bail!("{} {}", i18n.t("not_found"), style(&resolved).bold());
    }

    std::fs::remove_dir_all(&vdir)
        .with_context(|| format!("Cannot remove {}", vdir.display()))?;

    eprintln!(
        "{} {} JDK {}",
        style("✓").green(),
        i18n.t("removed"),
        style(&resolved).bold()
    );

    let link = config::current_link();
    if link.exists() {
        if let Ok(target) = std::fs::read_link(&link) {
            if target == vdir {
                let _ = std::fs::remove_file(&link);
                eprintln!("  {}", style("Active symlink cleared.").dim());
            }
        }
    }

    Ok(())
}

/// Set default JDK version
///
/// Saves a default version to `~/.jvm/config.json`. This version will be used in new shell sessions
/// if no local `.java-version` file or shell integration script specifies otherwise.
///
/// # Arguments
///
/// * `version` - Version to set as default (must be installed)
/// * `i18n` - Internationalization context
///
/// # Returns
///
/// `Ok(())` if successful.
/// Returns error if version is not installed or config file cannot be written.
/// Set default JDK version
///
/// Saves a default version to `~/.jvm/config.json`. This version will be used in new shell sessions
/// if no local `.java-version` file or shell integration script specifies otherwise.
///
/// # Arguments
///
/// * `version` - Version to set as default (must be installed)
/// * `i18n` - Internationalization context
///
/// # Returns
///
/// `Ok(())` if successful.
/// Returns error if version is not installed or config file cannot be written.
pub fn set_default(version: &str, i18n: &I18n) -> Result<()> {
    let resolved = resolve_local(version)?;
    let vdir = version_dir(&resolved);

    if !vdir.exists() {
        bail!(
            "{} {}. Run: jvm install {}",
            i18n.t("not_installed"),
            style(&resolved).bold(),
            resolved
        );
    }

    let mut cfg = Config::load()?;
    cfg.default_version = Some(resolved.clone());
    cfg.save()?;

    install::set_current(&vdir)?;

    eprintln!(
        "{} {} JDK {}",
        style("✓").green(),
        i18n.t("default_set"),
        style(&resolved).bold()
    );

    Ok(())
}

/// Show the installation path of a JDK version
///
/// Prints the absolute file system path where the specified JDK version is installed.
///
/// # Arguments
///
/// * `version` - Version to locate
/// * `i18n` - Internationalization context
///
/// # Returns
///
/// `Ok(())` after printing the path.
/// Returns error if version is not installed.
/// Show the installation path of a JDK version
///
/// Prints the absolute file system path where the specified JDK version is installed.
///
/// # Arguments
///
/// * `version` - Version to locate
/// * `i18n` - Internationalization context
///
/// # Returns
///
/// `Ok(())` after printing the path.
/// Returns error if version is not installed.
pub fn which(version: &str, i18n: &I18n) -> Result<()> {
    let resolved = resolve_local(version)?;
    let vdir = version_dir(&resolved);

    if !vdir.exists() {
        bail!("{} {}", i18n.t("not_found"), style(&resolved).bold());
    }

    println!("{}", vdir.display());
    Ok(())
}


pub fn init_shell(sh: &str, i18n: &I18n) -> Result<()> {
    match sh.to_lowercase().as_str() {
        "bash" | "zsh" => eprintln!("{}", style(i18n.t("shell_hint_bash_zsh")).dim()),
        "fish" => eprintln!("{}", style(i18n.t("shell_hint_fish")).dim()),
        "powershell" | "pwsh" => eprintln!("{}", style(i18n.t("shell_hint_ps")).dim()),
        _ => bail!("{}", i18n.t("unknown_shell")),
    }

    match shell::integration_script(sh) {
        Some(script) => print!("{script}"),
        None => bail!("{}", i18n.t("unknown_shell")),
    }

    Ok(())
}

