//! Streaming gzip compression, crash recovery, and retention sweep for rotated `x-upt.log` files.

use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use chrono::Utc;
use flate2::Compression;
use flate2::write::GzEncoder;

const COPY_BUF_BYTES: usize = 64 * 1024;
const ACTIVE_LOG_NAME: &str = "x-upt.log";
const ARCHIVE_PREFIX: &str = "x-upt.";
const ARCHIVE_LOG_SUFFIX: &str = ".log";
const ARCHIVE_GZ_SUFFIX: &str = ".log.gz";
const TEMP_GZ_SUFFIX: &str = ".gz.tmp";
const SECS_PER_HOUR: u64 = 3_600;

/// Returns the active log file path `<logs_dir>/x-upt.log`.
#[must_use]
pub(crate) fn active_log_path(logs_dir: &Path) -> PathBuf {
    logs_dir.join(ACTIVE_LOG_NAME)
}

/// Generates a non-colliding rotated log path under `logs_dir`.
#[must_use]
pub(crate) fn next_archive_path(logs_dir: &Path) -> PathBuf {
    let stamp = Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let base = logs_dir.join(format!("{ARCHIVE_PREFIX}{stamp}{ARCHIVE_LOG_SUFFIX}"));
    if !base.exists() {
        return base;
    }
    for seq in 1_u32..=9_999 {
        let candidate = logs_dir.join(format!("{ARCHIVE_PREFIX}{stamp}.{seq}{ARCHIVE_LOG_SUFFIX}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    base
}

/// Compresses `src_path` into `<src_path>.gz` via an atomic temporary file and removes `src_path`.
pub(crate) fn compress_file_to_gz(src_path: &Path) -> io::Result<PathBuf> {
    let meta = fs::metadata(src_path)?;
    if meta.len() == 0 {
        drop(fs::remove_file(src_path));
        return Ok(PathBuf::new());
    }

    let gz_path = with_appended_ext(src_path, ".gz");
    let tmp_path = with_appended_ext(src_path, TEMP_GZ_SUFFIX);

    let compress_res = stream_gzip(src_path, &tmp_path);
    if let Err(err) = compress_res {
        drop(fs::remove_file(&tmp_path));
        return Err(err);
    }

    fs::rename(&tmp_path, &gz_path)?;
    drop(fs::remove_file(src_path));
    Ok(gz_path)
}

fn stream_gzip(src_path: &Path, tmp_path: &Path) -> io::Result<()> {
    let mut reader = BufReader::with_capacity(COPY_BUF_BYTES, File::open(src_path)?);
    let tmp_file = File::create(tmp_path)?;
    let mut encoder = GzEncoder::new(
        BufWriter::with_capacity(COPY_BUF_BYTES, tmp_file),
        Compression::default(),
    );
    let mut buf = vec![0_u8; COPY_BUF_BYTES];
    loop {
        let read_n = reader.read(&mut buf)?;
        if read_n == 0 {
            break;
        }
        if let Some(chunk) = buf.get(..read_n) {
            encoder.write_all(chunk)?;
        }
    }
    let mut inner = encoder.finish()?;
    inner.flush()?;
    inner.get_ref().sync_all()
}

fn with_appended_ext(path: &Path, suffix: &str) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

/// Cleans leftover `.gz.tmp` files, finishes compressing leftover rotated `.log` files,
/// and removes `.log.gz` archives older than `retain_hours`.
pub(crate) fn recover_and_sweep(logs_dir: &Path, retain_hours: u64) {
    let Ok(entries) = fs::read_dir(logs_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.ends_with(TEMP_GZ_SUFFIX) {
            drop(fs::remove_file(&path));
        } else if is_uncompressed_archive(name) {
            drop(compress_file_to_gz(&path));
        }
    }
    cleanup_expired_gz(logs_dir, retain_hours);
}

/// Removes compressed `x-upt.*.log.gz` archives older than `retain_hours`.
pub(crate) fn cleanup_expired_gz(logs_dir: &Path, retain_hours: u64) {
    let cutoff_secs = retain_hours.max(1).saturating_mul(SECS_PER_HOUR);
    let Some(cutoff) = SystemTime::now().checked_sub(Duration::from_secs(cutoff_secs)) else {
        return;
    };
    let Ok(entries) = fs::read_dir(logs_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !is_compressed_archive(name) {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let Ok(modified) = meta.modified() else {
            continue;
        };
        if modified < cutoff {
            drop(fs::remove_file(&path));
        }
    }
}

fn is_uncompressed_archive(name: &str) -> bool {
    name != ACTIVE_LOG_NAME
        && name.starts_with(ARCHIVE_PREFIX)
        && name.ends_with(ARCHIVE_LOG_SUFFIX)
}

fn is_compressed_archive(name: &str) -> bool {
    name.starts_with(ARCHIVE_PREFIX) && name.ends_with(ARCHIVE_GZ_SUFFIX)
}
