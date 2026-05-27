//! Installation and extraction logic for JDK packages
//!
//! Handles downloading JDK packages from remote servers and extracting them
//! to the local installation directory. Supports both `.tar.gz` (Unix) and `.zip` (Windows) archives.
//!
//! # Progress Indication
//!
//! Downloads show a progress bar using indicatif. Extraction progress is indicated with status messages.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use console::style;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use tokio::io::AsyncWriteExt;

use crate::api::Package;
use crate::config::{current_link, version_dir, versions_dir};


/// Download and extract a JDK package
///
/// Downloads the package from the provided URL and extracts it to `~/.jvm/versions/<major_version>/`.
/// Creates all necessary directories and shows a progress bar during download.
///
/// Supports `.tar.gz` and `.zip` archives automatically detected by file extension.
///
/// # Arguments
///
/// * `pkg` - Package information with download URL and filename
/// * `major_version` - Major version number (used for directory naming)
///
/// # Returns
///
/// The path to the installed JDK directory, or error if download/extraction fails.
///
/// # Errors
///
/// Returns error if:
/// - Download fails (network error, 404, etc.)
/// - Archive format is unknown
/// - Extraction fails (corrupted archive, etc.)
/// - Directory operations fail
pub async fn download_and_extract(
    pkg: &Package,
    major_version: &str,
) -> Result<PathBuf> {
    std::fs::create_dir_all(versions_dir())?;

    let dest_dir = version_dir(major_version);
    if dest_dir.exists() {
        return Ok(dest_dir);
    }

    let tmp_dir = tempfile::tempdir().context("Cannot create temp dir")?;
    let archive_path = tmp_dir.path().join(&pkg.name);

    let client = Client::builder()
        .user_agent(concat!("jvm/", env!("CARGO_PKG_VERSION")))
        .build()?;

    let resp = client
        .get(&pkg.link)
        .send()
        .await
        .with_context(|| format!("Download failed: {}", pkg.link))?;

    if !resp.status().is_success() {
        bail!("Download error {}", resp.status());
    }

    let total = pkg.size;
    let pb = build_download_bar(total, &pkg.name);

    {
        let mut file = tokio::fs::File::create(&archive_path)
            .await
            .context("Cannot create archive file")?;
        let mut stream = resp.bytes_stream();
        use futures_util::StreamExt;
        let mut downloaded: u64 = 0;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.context("Stream error")?;
            file.write_all(&chunk).await?;
            downloaded += chunk.len() as u64;
            pb.set_position(downloaded);
        }
        file.flush().await?;
    }
    pb.finish_with_message(format!("{} downloaded", style("✓").green()));

    eprintln!("{} Extracting…", style("→").cyan());
    let extract_to = tmp_dir.path().join("extract");
    std::fs::create_dir_all(&extract_to)?;

    if pkg.name.ends_with(".tar.gz") || pkg.name.ends_with(".tgz") {
        extract_tar_gz(&archive_path, &extract_to)?;
    } else if pkg.name.ends_with(".zip") {
        extract_zip(&archive_path, &extract_to)?;
    } else {
        bail!("Unknown archive format: {}", pkg.name);
    }

    let inner = find_single_dir(&extract_to)?;

    std::fs::rename(&inner, &dest_dir)
        .or_else(|_| fs_extra::dir::move_dir(
            &inner,
            &dest_dir,
            &fs_extra::dir::CopyOptions::new(),
        ).map(|_| ()))
        .with_context(|| format!("Cannot move JDK to {}", dest_dir.display()))?;

    Ok(dest_dir)
}

/// Set the current active JDK version via symlink or junction
///
/// Updates `~/.jvm/current` to point to the specified version directory.
/// Uses OS-specific linking: symlinks on Unix, junctions on Windows.
///
/// # Arguments
///
/// * `version_path` - Absolute path to the JDK installation directory
///
/// # Returns
///
/// `Ok(())` if the link was created successfully.
/// Returns error if the link creation fails.
///
/// # Platform Notes
///
/// - **Unix**: Creates a symbolic link using `symlink()`
/// - **Windows**: Creates a directory junction
pub fn set_current(version_path: &Path) -> Result<()> {
    let link = current_link();

    if link.exists() || link.symlink_metadata().is_ok() {
        #[cfg(unix)]
        std::fs::remove_file(&link)?;
        #[cfg(windows)]
        {
            if link.is_dir() {
                std::fs::remove_dir_all(&link)?;
            } else {
                std::fs::remove_file(&link)?;
            }
        }
    }

    #[cfg(unix)]
    std::os::unix::fs::symlink(version_path, &link)
        .with_context(|| format!("Cannot create symlink {}", link.display()))?;

    #[cfg(windows)]
    {
        junction::create(version_path, &link)
            .with_context(|| format!("Cannot create junction {}", link.display()))?;
    }

    Ok(())
}


fn build_download_bar(total: u64, name: &str) -> ProgressBar {
    let pb = ProgressBar::new(total);
    pb.set_style(
        ProgressStyle::with_template(
            "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}",
        )
        .unwrap()
        .progress_chars("█▉▊▋▌▍▎▏ "),
    );
    pb.set_message(name.to_string());
    pb
}

fn extract_tar_gz(archive: &Path, dest: &Path) -> Result<()> {
    use flate2::read::GzDecoder;
    use tar::Archive;

    let file = std::fs::File::open(archive)
        .with_context(|| format!("Cannot open archive {}", archive.display()))?;
    let gz = GzDecoder::new(file);
    let mut ar = Archive::new(gz);
    ar.unpack(dest)
        .with_context(|| format!("Cannot extract tar.gz to {}", dest.display()))
}

fn extract_zip(archive: &Path, dest: &Path) -> Result<()> {
    let file = std::fs::File::open(archive)
        .with_context(|| format!("Cannot open zip {}", archive.display()))?;
    let mut zip = zip::ZipArchive::new(file)?;
    zip.extract(dest)
        .with_context(|| format!("Cannot extract zip to {}", dest.display()))
}

fn find_single_dir(parent: &Path) -> Result<PathBuf> {
    let mut entries = std::fs::read_dir(parent)?.flatten().collect::<Vec<_>>();
    entries.retain(|e| {
        !e.file_name().to_string_lossy().starts_with("__MACOSX")
    });
    if entries.len() == 1 && entries[0].path().is_dir() {
        return Ok(entries[0].path());
    }
    Ok(parent.to_path_buf())
}
