//! Platform detection (OS and architecture)
//!
//! Automatically detects the current system's operating system and CPU architecture
//! at compile time using Rust's `cfg!` macros. This information is used to select
//! the correct JDK distribution from vendors.
//!
//! # Supported Platforms
//!
//! - **OS**: Linux, macOS, Windows
//! - **Architecture**: x64 (x86_64), aarch64 (ARM64), x32 (x86)

/// Detected platform information
#[derive(Debug, Clone, Copy)]
pub struct Platform {
    /// Operating system: "linux", "mac", or "windows"
    pub os: &'static str,
    /// CPU architecture: "x64", "aarch64", or "x32"
    pub arch: &'static str,
    /// Archive file extension for this platform: "tar.gz" or "zip"
    #[allow(dead_code)]
    pub archive_ext: &'static str,
}

impl Platform {
    /// Detect the current platform at runtime
    ///
    /// Uses compile-time `cfg!` macros to determine OS and architecture.
    /// These values are statically known and cannot change at runtime.
    ///
    /// # Returns
    ///
    /// A `Platform` struct containing the detected OS, architecture, and archive format.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let platform = Platform::detect();
    /// // On Linux x64: Platform { os: "linux", arch: "x64", archive_ext: "tar.gz" }
    /// // On Windows: Platform { os: "windows", arch: "x64", archive_ext: "zip" }
    /// ```
    pub fn detect() -> Self {
        let os = detect_os();
        let arch = detect_arch();
        let archive_ext = if os == "windows" { "zip" } else { "tar.gz" };
        Self { os, arch, archive_ext }
    }
}

/// Detect the operating system
///
/// Uses compile-time OS detection. Default fallback is "linux".
///
/// # Returns
///
/// Operating system identifier: "linux", "mac", or "windows"
fn detect_os() -> &'static str {
    if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "macos") {
        "mac"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    }
}

/// Detect the CPU architecture
///
/// Uses compile-time architecture detection. Default fallback is "x64".
///
/// # Returns
///
/// Architecture identifier: "x64" (x86_64), "aarch64" (ARM64), or "x32" (x86)
fn detect_arch() -> &'static str {
    if cfg!(target_arch = "x86_64") {
        "x64"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else if cfg!(target_arch = "x86") {
        "x32"
    } else {
        "x64"
    }
}
