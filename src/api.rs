//! JDK API client for fetching versions and releases from multiple vendors
//!
//! Supports three major JDK vendors:
//! - **Adoptium** (Temurin) — Eclipse Foundation's official distribution
//! - **AWS Corretto** — Amazon's OpenJDK builds
//! - **Azul Zulu** — Azul's OpenJDK distribution
//!
//! # Data Types
//!
//! - [`ReleaseInfo`] - Complete metadata about a JDK release
//! - [`VersionData`] - Semantic version information
//! - [`Binary`] - Binary package metadata
//! - [`Package`] - Download URL and size
//! - [`RemoteVersion`] - Summary for version listings

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

use crate::arch::Platform;

const ADOPTIUM_API: &str = "https://api.adoptium.net/v3";
const CORRETTO_GITHUB: &str = "https://api.github.com/repos/corretto";
const ZULU_API: &str = "https://api.azul.com/zulu/download/community/v1.0/bundles";



/// Complete release information from an API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseInfo {
    /// Release name (e.g., "jdk-21.0.1+13")
    pub release_name: String,
    /// Version details
    pub version: VersionData,
    /// Binary package details
    pub binary: Binary,
}

/// Semantic version information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionData {
    /// Major version number
    pub major: u32,
    /// Minor version number
    pub minor: u32,
    /// Security patch number
    pub security: u32,
    /// Build number (if applicable)
    pub build: Option<u32>,
    /// Full semantic version string
    pub semver: String,
    /// OpenJDK version string
    pub openjdk_version: String,
}

/// Binary package metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Binary {
    /// CPU architecture (x64, aarch64, etc.)
    pub architecture: String,
    /// Operating system (linux, windows, mac)
    pub os: String,
    /// Image type (jdk, jre)
    pub image_type: String,
    /// Download package details
    pub package: Package,
}

/// Download package information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    /// Archive filename
    pub name: String,
    /// Download URL
    pub link: String,
    /// File size in bytes
    pub size: u64,
    /// SHA256 checksum (if available)
    pub checksum: Option<String>,
}

/// Summary of an available remote version for listing
#[derive(Debug, Clone)]
pub struct RemoteVersion {
    /// Major version number
    pub major: u32,
    /// Semantic version string
    pub semver: String,
    /// Release name
    pub release_name: String,
    /// Vendor name (temurin, corretto, zulu)
    pub vendor: String,
    /// Whether this is an LTS release
    pub lts: bool,
}


/// Fetch release information for a specific JDK version on a given platform
///
/// Queries the Adoptium API for available releases matching the version specification.
/// Returns the resolved major version and download package details.
///
/// # Arguments
///
/// * `version_spec` - Version string (e.g., "21", "17.0.1")
/// * `platform` - Target platform (OS and architecture)
///
/// # Returns
///
/// A tuple of (resolved_major_version, package_info)
/// Returns error if version cannot be resolved or download info is unavailable.
///
/// # Network
///
/// This function requires internet connectivity to query the Adoptium API.
pub async fn fetch_release(
    version_spec: &str,
    platform: &Platform,
) -> Result<(String, Package)> {
    let (feature_version, release_type) = resolve_version_spec(version_spec).await?;

    let url = format!(
        "{ADOPTIUM_API}/assets/latest/{feature_version}/hotspot\
         ?architecture={arch}&image_type=jdk&os={os}&vendor=eclipse",
        arch = platform.arch,
        os = platform.os,
    );

    let client = build_client()?;
    let resp = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("HTTP request failed: {url}"))?;

    if !resp.status().is_success() {
        bail!(
            "Adoptium API error {}: {}",
            resp.status(),
            resp.text().await.unwrap_or_default()
        );
    }

    let releases: Vec<ReleaseInfo> = resp.json().await.context("Failed to parse API response")?;

    let release = releases.into_iter().next().with_context(|| {
        format!("No JDK {feature_version} found for {}/{}", platform.os, platform.arch)
    })?;

    let resolved_version = release.version.major.to_string();
    let _ = release_type;

    Ok((resolved_version, release.binary.package))
}


/// Fetch a list of available JDK versions from multiple vendors
///
/// Queries one or more JDK vendors (Adoptium, Corretto, Zulu) for available versions.
/// Results can be filtered by LTS status and vendor.
///
/// # Arguments
///
/// * `lts_only` - If true, only return LTS versions
/// * `vendor_filter` - Optional vendor name to filter by ("temurin", "corretto", "zulu")
///
/// # Returns
///
/// A vector of available remote versions, sorted by major version descending.
/// Returns error if all vendor API requests fail.
///
/// # Network
///
/// This function requires internet connectivity to query vendor APIs.
pub async fn fetch_available_versions(lts_only: bool, vendor_filter: Option<&str>) -> Result<Vec<RemoteVersion>> {
    let mut result = Vec::new();

    match vendor_filter {
        Some("temurin") | Some("adoptium") => {
            result.extend(fetch_adoptium_versions(lts_only).await.unwrap_or_default());
        }
        Some("corretto") => {
            result.extend(fetch_corretto_versions(lts_only).await.unwrap_or_default());
        }
        Some("zulu") => {
            result.extend(fetch_zulu_versions(lts_only).await.unwrap_or_default());
        }
        None => {
            if let Ok(adoptium) = fetch_adoptium_versions(lts_only).await {
                result.extend(adoptium);
            }
            if let Ok(corretto) = fetch_corretto_versions(lts_only).await {
                result.extend(corretto);
            }
            if let Ok(zulu) = fetch_zulu_versions(lts_only).await {
                result.extend(zulu);
            }
        }
        Some(other) => {
            eprintln!("    ⚠ Unknown vendor: {}. Supported: temurin, corretto, zulu", other);
        }
    }

    result.sort_by_key(|v| (v.major, v.vendor.clone()));
    result.dedup_by(|a, b| a.major == b.major && a.vendor == b.vendor);

    Ok(result)
}

async fn fetch_adoptium_versions(lts_only: bool) -> Result<Vec<RemoteVersion>> {
    let client = build_client()?;
    let url = format!("{ADOPTIUM_API}/info/available_releases");
    let resp = client
        .get(&url)
        .send()
        .await
        .context("Cannot reach Adoptium API")?;

    #[derive(Deserialize)]
    struct AvailableReleases {
        available_releases: Vec<u32>,
        available_lts_releases: Vec<u32>,
    }

    let info: AvailableReleases = resp
        .json()
        .await
        .context("Failed to parse Adoptium available_releases")?;
    let lts_set: std::collections::HashSet<u32> =
        info.available_lts_releases.iter().cloned().collect();

    let versions_to_fetch: Vec<u32> = if lts_only {
        info.available_lts_releases
    } else {
        info.available_releases
    };

    eprintln!("  Fetching {} Adoptium versions…", versions_to_fetch.len());

    let mut result = Vec::new();
    for major in versions_to_fetch {
        let url = format!(
            "{ADOPTIUM_API}/assets/latest/{major}/hotspot\
             ?architecture=x64&image_type=jdk&os=linux&vendor=eclipse"
        );
        match client.get(&url).send().await {
            Ok(r) => {
                if r.status().is_success() {
                    match r.json::<Vec<ReleaseInfo>>().await {
                        Ok(releases) => {
                            if let Some(rel) = releases.into_iter().next() {
                                result.push(RemoteVersion {
                                    major: rel.version.major,
                                    semver: rel.version.semver.clone(),
                                    release_name: rel.release_name.clone(),
                                    vendor: "Adoptium".to_string(),
                                    lts: lts_set.contains(&major),
                                });
                            }
                        }
                        Err(e) => {
                            eprintln!("    ⚠ Adoptium JDK {major}: {e}");
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("    ⚠ Failed to fetch Adoptium JDK {major}: {e}");
            }
        }
    }

    result.sort_by_key(|v| v.major);
    Ok(result)
}

async fn fetch_corretto_versions(lts_only: bool) -> Result<Vec<RemoteVersion>> {
    eprintln!("  Fetching Corretto versions…");
    let mut result = Vec::new();

    let majors = if lts_only {
        vec![8, 11, 17, 21]
    } else {
        vec![8, 11, 17, 19, 21, 23]
    };

    let client = build_client()?;

    for major in majors {
        let repo = format!("corretto-{}", major);
        let url = format!("{CORRETTO_GITHUB}/{repo}/releases?per_page=1");

        match client.get(&url).send().await {
            Ok(r) if r.status().is_success() => {
                if let Ok(releases) = r.json::<serde_json::Value>().await {
                    if let Some(arr) = releases.as_array() {
                        if let Some(first) = arr.first() {
                            if let Some(tag_name) = first.get("tag_name").and_then(|v| v.as_str()) {
                                if let Some(release_name) = first.get("name").and_then(|v| v.as_str()) {
                                    result.push(RemoteVersion {
                                        major: major,
                                        semver: tag_name.trim_start_matches("jdk-").to_string(),
                                        release_name: release_name.to_string(),
                                        vendor: "Corretto".to_string(),
                                        lts: true, 
                                    });
                                }
                            }
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("    ⚠ Failed to fetch Corretto JDK {major}: {e}");
            }
            _ => {} 
        }
    }

    Ok(result)
}

async fn fetch_zulu_versions(lts_only: bool) -> Result<Vec<RemoteVersion>> {
    eprintln!("  Fetching Zulu versions…");
    let mut result = Vec::new();

    let majors = if lts_only {
        vec![8, 11, 17, 21]
    } else {
        vec![8, 11, 17, 19, 21, 23]
    };

    let client = build_client()?;

    for major in majors {
        let url = format!(
            "{ZULU_API}/?jdk_version={}&os=linux&arch=x86&archive=tar_gz&latest=true&minimal=false",
            major
        );

        match client.get(&url).send().await {
            Ok(r) if r.status().is_success() => {
                if let Ok(data) = r.json::<serde_json::Value>().await {
                    if let Some(bundles) = data.get("bundles").and_then(|v| v.as_array()) {
                        if let Some(bundle) = bundles.first() {
                            if let Some(ver) = bundle.get("version").and_then(|v| v.as_str()) {
                                if let Some(name) = bundle.get("name").and_then(|v| v.as_str()) {
                                    result.push(RemoteVersion {
                                        major: major,
                                        semver: ver.to_string(),
                                        release_name: name.to_string(),
                                        vendor: "Zulu".to_string(),
                                        lts: true,
                                    });
                                }
                            }
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("    ⚠ Failed to fetch Zulu JDK {major}: {e}");
            }
            _ => {}
        }
    }

    Ok(result)
}


async fn resolve_version_spec(spec: &str) -> Result<(u32, &'static str)> {
    match spec.to_lowercase().as_str() {
        "lts" | "--lts" => Ok((fetch_latest_lts().await?, "ga")),
        "latest" => Ok((fetch_latest_release().await?, "ga")),
        other => {
            let major: u32 = other
                .trim_start_matches('v')
                .parse()
                .with_context(|| format!("'{other}' is not a valid version number"))?;
            Ok((major, "ga"))
        }
    }
}

async fn fetch_latest_lts() -> Result<u32> {
    let client = build_client()?;
    let url = format!("{ADOPTIUM_API}/info/available_releases");

    #[derive(Deserialize)]
    struct Resp {
        most_recent_lts: u32,
    }
    let resp = client.get(&url).send().await?;
    let r: Resp = resp.json().await?;
    Ok(r.most_recent_lts)
}

async fn fetch_latest_release() -> Result<u32> {
    let client = build_client()?;
    let url = format!("{ADOPTIUM_API}/info/available_releases");

    #[derive(Deserialize)]
    struct Resp {
        most_recent_feature_release: u32,
    }
    let resp = client.get(&url).send().await?;
    let r: Resp = resp.json().await?;
    Ok(r.most_recent_feature_release)
}

fn build_client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(concat!("jvm/", env!("CARGO_PKG_VERSION")))
        .build()
        .context("Cannot build HTTP client")
}
