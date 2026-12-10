//! Structured 31-column `access_log` writer with non-blocking background buffered I/O and ring buffer.

use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use chrono::Utc;
use http::{HeaderMap, header};
use x_upt_core::domain::{DEFAULT_LOG_RETAIN_HOURS, DEFAULT_LOG_ROTATE_HOURS, FrontName};
use x_upt_core::error::AppError;
use x_upt_core::logger_types::{
    LogEntry, LogEvent, level_of, omit_logged_images, redact_query, resolve_request_id_raw,
};

use crate::log_archive::{
    active_log_path, cleanup_expired_gz, compress_file_to_gz, next_archive_path, recover_and_sweep,
};

const RING_CAPACITY: usize = 500;
const LOG_BUF_BYTES: usize = 64 * 1024;
const SECS_PER_HOUR: u64 = 3_600;
const BATCH_ROTATE_CHECK_LIMIT: usize = 256;

/// Filter criteria for `GET /api/v1/logs/recent`.
#[derive(Debug, Clone, Default)]
pub struct LogQuery {
    /// Exact front snake_case filter.
    pub front: Option<String>,
    /// Exact HTTP/protocol method filter (`GET`, `POST`, `gRPC`, `WS`).
    pub method: Option<String>,
    /// Status code or prefix filter (e.g. `"200"`, `"4"`).
    pub status: Option<String>,
    /// Substring match on `request_id`.
    pub request_id: Option<String>,
    /// Case-insensitive full-text keyword match across path, rpc, query, client_id, ip, error, and payloads.
    pub keyword: Option<String>,
    /// Maximum entries returned (`1`..=`500`).
    pub limit: usize,
}

#[derive(Debug)]
struct LogPolicyState {
    rotate_secs: AtomicU64,
    retain_hours: AtomicU64,
}

impl LogPolicyState {
    fn new(rotate_secs: u64, retain_hours: u64) -> Self {
        Self {
            rotate_secs: AtomicU64::new(rotate_secs.max(1)),
            retain_hours: AtomicU64::new(retain_hours.max(1)),
        }
    }

    fn rotate_duration(&self) -> Duration {
        Duration::from_secs(self.rotate_secs.load(Ordering::Relaxed).max(1))
    }

    fn retain_hours(&self) -> u64 {
        self.retain_hours.load(Ordering::Relaxed).max(1)
    }

    fn update_hours(&self, rotate_hours: u64, retain_hours: u64) {
        let secs = rotate_hours.max(1).saturating_mul(SECS_PER_HOUR);
        self.rotate_secs.store(secs, Ordering::Relaxed);
        self.retain_hours
            .store(retain_hours.max(1), Ordering::Relaxed);
    }
}

enum LogCmd {
    Line(String),
    PolicyUpdated,
    Shutdown,
}

enum CompressCmd {
    Archive(PathBuf),
    Sweep,
    Shutdown,
}

#[derive(Debug, Default)]
struct WorkerHandles {
    writer: Option<JoinHandle<()>>,
    compressor: Option<JoinHandle<()>>,
}

/// High-concurrency structured access logger backed by a dedicated buffered writer thread,
/// asynchronous gzip archiver, and 500-item ring buffer.
#[derive(Debug, Clone)]
pub struct AccessLogger {
    writer_tx: Option<Sender<LogCmd>>,
    policy: Arc<LogPolicyState>,
    handles: Arc<Mutex<WorkerHandles>>,
    ring: Arc<Mutex<VecDeque<LogEntry>>>,
    pid: u32,
}

impl AccessLogger {
    /// Opens `<data_dir>/logs/x-upt.log` with default rotation (`1h`) and retention (`3h`).
    ///
    /// # Errors
    /// Returns [`AppError::Internal`] if log directory/file creation or thread spawning fails.
    pub fn open(data_dir: &Path) -> Result<Self, AppError> {
        Self::open_with_policy(data_dir, DEFAULT_LOG_ROTATE_HOURS, DEFAULT_LOG_RETAIN_HOURS)
    }

    /// Opens `<data_dir>/logs/x-upt.log` with custom rotation interval (hours) and retention (hours).
    ///
    /// # Errors
    /// Returns [`AppError::Internal`] if log directory/file creation or thread spawning fails.
    pub fn open_with_policy(
        data_dir: &Path,
        rotate_hours: u64,
        retain_hours: u64,
    ) -> Result<Self, AppError> {
        let rotate_secs = rotate_hours.max(1).saturating_mul(SECS_PER_HOUR);
        Self::open_with_interval_secs(data_dir, rotate_secs, retain_hours)
    }

    fn open_with_interval_secs(
        data_dir: &Path,
        rotate_secs: u64,
        retain_hours: u64,
    ) -> Result<Self, AppError> {
        let logs_dir = data_dir.join("logs");
        std::fs::create_dir_all(&logs_dir)
            .map_err(|e| AppError::Internal(format!("create logs dir failed: {e}")))?;
        let active_path = active_log_path(&logs_dir);
        let file = open_append_file(&active_path)
            .map_err(|e| AppError::Internal(format!("open access log failed: {e}")))?;
        let has_initial_data = file.metadata().is_ok_and(|m| m.len() > 0);

        let policy = Arc::new(LogPolicyState::new(rotate_secs, retain_hours));
        let (compress_tx, compress_rx) = mpsc::channel::<CompressCmd>();
        let compress_dir = logs_dir.clone();
        let compress_policy = Arc::clone(&policy);
        let compressor = std::thread::Builder::new()
            .name("x-upt-log-gz".to_string())
            .spawn(move || run_compress_worker(&compress_dir, &compress_policy, &compress_rx))
            .map_err(|e| AppError::Internal(format!("spawn log compressor failed: {e}")))?;

        let (writer_tx, writer_rx) = mpsc::channel::<LogCmd>();
        let writer_policy = Arc::clone(&policy);
        let writer = std::thread::Builder::new()
            .name("x-upt-access-log".to_string())
            .spawn(move || {
                let mut ctx = WriterLoopCtx {
                    logs_dir,
                    active_path,
                    writer: Some(BufWriter::with_capacity(LOG_BUF_BYTES, file)),
                    has_written: has_initial_data,
                    window_start: Instant::now(),
                    policy: writer_policy,
                    compress_tx,
                };
                ctx.run(&writer_rx);
            })
            .map_err(|e| AppError::Internal(format!("spawn log writer failed: {e}")))?;

        Ok(Self {
            writer_tx: Some(writer_tx),
            policy,
            handles: Arc::new(Mutex::new(WorkerHandles {
                writer: Some(writer),
                compressor: Some(compressor),
            })),
            ring: Arc::new(Mutex::new(VecDeque::with_capacity(RING_CAPACITY))),
            pid: std::process::id(),
        })
    }

    /// Creates an in-memory-only logger for unit tests.
    #[must_use]
    pub fn in_memory() -> Self {
        Self {
            writer_tx: None,
            policy: Arc::new(LogPolicyState::new(
                DEFAULT_LOG_ROTATE_HOURS.saturating_mul(SECS_PER_HOUR),
                DEFAULT_LOG_RETAIN_HOURS,
            )),
            handles: Arc::new(Mutex::new(WorkerHandles::default())),
            ring: Arc::new(Mutex::new(VecDeque::with_capacity(RING_CAPACITY))),
            pid: std::process::id(),
        }
    }

    /// Updates rotation interval (hours) and archive retention (hours) dynamically without restart.
    pub fn update_policy(&self, rotate_hours: u64, retain_hours: u64) {
        self.policy.update_hours(rotate_hours, retain_hours);
        if let Some(tx) = &self.writer_tx {
            drop(tx.send(LogCmd::PolicyUpdated));
        }
    }

    /// Flushes queued logs and waits for background writer and gzip threads to finish.
    pub fn shutdown(&self) {
        if let Some(tx) = &self.writer_tx {
            drop(tx.send(LogCmd::Shutdown));
        }
        let (writer, compressor) = {
            let mut guard = self.handles.lock().unwrap_or_else(PoisonError::into_inner);
            (guard.writer.take(), guard.compressor.take())
        };
        if let Some(handle) = writer {
            drop(handle.join());
        }
        if let Some(handle) = compressor {
            drop(handle.join());
        }
    }

    /// Redacts image Base64 literals, enqueues disk write non-blockingly, and updates the in-memory ring buffer.
    pub fn record(&self, mut entry: LogEntry) {
        omit_logged_images(&mut entry.input);
        omit_logged_images(&mut entry.out);
        entry.pid = self.pid;

        if let Some(tx) = &self.writer_tx
            && let Ok(line) = serde_json::to_string(&entry)
        {
            drop(tx.send(LogCmd::Line(line)));
        }

        let mut ring = self.ring.lock().unwrap_or_else(PoisonError::into_inner);
        if ring.len() >= RING_CAPACITY {
            ring.pop_back();
        }
        ring.push_front(entry);
    }

    /// Queries recent log entries newest-first.
    #[must_use]
    pub fn query_recent(&self, q: &LogQuery) -> Vec<LogEntry> {
        let limit = q.limit.clamp(1, RING_CAPACITY);
        let front_f = q.front.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let method_f = q.method.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let status_f = q.status.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let req_f = q
            .request_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let kw_lower = q
            .keyword
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_lowercase);

        let ring = self.ring.lock().unwrap_or_else(PoisonError::into_inner);
        ring.iter()
            .filter(|e| front_f.is_none_or(|f| e.front == f))
            .filter(|e| method_f.is_none_or(|m| e.method.eq_ignore_ascii_case(m)))
            .filter(|e| {
                status_f.is_none_or(|sf| {
                    let code_s = e.status.to_string();
                    code_s == sf || code_s.starts_with(sf)
                })
            })
            .filter(|e| req_f.is_none_or(|rf| e.request_id.contains(rf)))
            .filter(|e| {
                kw_lower
                    .as_deref()
                    .is_none_or(|kw| entry_matches_keyword(e, kw))
            })
            .take(limit)
            .cloned()
            .collect()
    }
}

fn entry_matches_keyword(e: &LogEntry, kw_lower: &str) -> bool {
    let opt_match = |opt: Option<&str>| opt.is_some_and(|s| s.to_lowercase().contains(kw_lower));
    e.request_id.to_lowercase().contains(kw_lower)
        || e.path.to_lowercase().contains(kw_lower)
        || e.front.to_lowercase().contains(kw_lower)
        || e.method.to_lowercase().contains(kw_lower)
        || opt_match(e.rpc.as_deref())
        || opt_match(e.query.as_deref())
        || opt_match(e.client_id.as_deref())
        || opt_match(e.ip.as_deref())
        || opt_match(e.auth.as_deref())
        || opt_match(e.error.as_deref())
        || e.input.to_string().to_lowercase().contains(kw_lower)
        || e.out.to_string().to_lowercase().contains(kw_lower)
}

fn open_append_file(path: &Path) -> std::io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

struct WriterLoopCtx {
    logs_dir: PathBuf,
    active_path: PathBuf,
    writer: Option<BufWriter<File>>,
    has_written: bool,
    window_start: Instant,
    policy: Arc<LogPolicyState>,
    compress_tx: Sender<CompressCmd>,
}

impl WriterLoopCtx {
    fn run(&mut self, rx: &Receiver<LogCmd>) {
        loop {
            let rotate_dur = self.policy.rotate_duration();
            let elapsed = self.window_start.elapsed();
            if elapsed >= rotate_dur {
                self.maybe_rotate();
                continue;
            }
            let remaining = rotate_dur.saturating_sub(elapsed);
            match rx.recv_timeout(remaining) {
                Ok(LogCmd::Line(first)) => {
                    if self.handle_line_batch(&first, rx) {
                        break;
                    }
                }
                Ok(LogCmd::PolicyUpdated) => {
                    drop(self.compress_tx.send(CompressCmd::Sweep));
                    if self.window_start.elapsed() >= self.policy.rotate_duration() {
                        self.maybe_rotate();
                    }
                }
                Ok(LogCmd::Shutdown) | Err(RecvTimeoutError::Disconnected) => {
                    self.drain_remaining_lines(rx);
                    break;
                }
                Err(RecvTimeoutError::Timeout) => {
                    self.maybe_rotate();
                }
            }
        }
        self.flush_active();
        drop(self.compress_tx.send(CompressCmd::Shutdown));
    }

    fn handle_line_batch(&mut self, first: &str, rx: &Receiver<LogCmd>) -> bool {
        self.write_line(first);
        let mut count = 1_usize;
        let mut shutdown_requested = false;
        while count < BATCH_ROTATE_CHECK_LIMIT {
            match rx.try_recv() {
                Ok(LogCmd::Line(line)) => {
                    self.write_line(&line);
                    count = count.saturating_add(1);
                }
                Ok(LogCmd::PolicyUpdated) => {
                    drop(self.compress_tx.send(CompressCmd::Sweep));
                }
                Ok(LogCmd::Shutdown) => {
                    shutdown_requested = true;
                    break;
                }
                Err(_) => break,
            }
        }
        self.flush_active();
        if shutdown_requested {
            self.drain_remaining_lines(rx);
            return true;
        }
        if self.window_start.elapsed() >= self.policy.rotate_duration() {
            self.maybe_rotate();
        }
        false
    }

    fn drain_remaining_lines(&mut self, rx: &Receiver<LogCmd>) {
        while let Ok(cmd) = rx.try_recv() {
            if let LogCmd::Line(line) = cmd {
                self.write_line(&line);
            }
        }
        self.flush_active();
    }

    fn write_line(&mut self, line: &str) {
        if let Some(writer) = &mut self.writer {
            drop(writeln!(writer, "{line}"));
            self.has_written = true;
        }
    }

    fn flush_active(&mut self) {
        if let Some(writer) = &mut self.writer {
            drop(writer.flush());
        }
    }

    fn maybe_rotate(&mut self) {
        self.window_start = Instant::now();
        if !self.has_written {
            drop(self.compress_tx.send(CompressCmd::Sweep));
            return;
        }
        self.flush_active();
        let has_bytes = std::fs::metadata(&self.active_path).is_ok_and(|m| m.len() > 0);
        if !has_bytes {
            self.has_written = false;
            drop(self.compress_tx.send(CompressCmd::Sweep));
            return;
        }

        drop(self.writer.take());
        let archive_path = next_archive_path(&self.logs_dir);
        let renamed = std::fs::rename(&self.active_path, &archive_path).is_ok();
        if let Ok(fresh) = open_append_file(&self.active_path) {
            self.writer = Some(BufWriter::with_capacity(LOG_BUF_BYTES, fresh));
        }
        if renamed {
            self.has_written = false;
            drop(self.compress_tx.send(CompressCmd::Archive(archive_path)));
        } else {
            drop(self.compress_tx.send(CompressCmd::Sweep));
        }
    }
}

fn run_compress_worker(logs_dir: &Path, policy: &Arc<LogPolicyState>, rx: &Receiver<CompressCmd>) {
    recover_and_sweep(logs_dir, policy.retain_hours());
    while let Ok(cmd) = rx.recv() {
        match cmd {
            CompressCmd::Archive(path) => {
                drop(compress_file_to_gz(&path));
                cleanup_expired_gz(logs_dir, policy.retain_hours());
            }
            CompressCmd::Sweep => {
                cleanup_expired_gz(logs_dir, policy.retain_hours());
            }
            CompressCmd::Shutdown => break,
        }
    }
}

/// Request metadata captured on arrival before protocol dispatch.
#[derive(Debug, Clone)]
pub struct ReqMeta {
    /// Validated or generated request ID.
    pub request_id: String,
    /// HTTP/protocol method.
    pub method: String,
    /// Request path.
    pub path: String,
    /// Redacted query string.
    pub query: Option<String>,
    /// Peer IP string.
    pub ip: Option<String>,
    /// `User-Agent` header.
    pub user_agent: Option<String>,
    /// `Referer` header.
    pub referer: Option<String>,
    /// `Content-Type` header.
    pub content_type: Option<String>,
    /// `Host` header.
    pub host: Option<String>,
    /// Inbound body byte count.
    pub bytes_in: Option<u64>,
    /// Request start instant.
    pub started: Instant,
}

impl ReqMeta {
    /// Extracts request metadata from HTTP method, URI, headers, peer address, and body length.
    #[must_use]
    pub fn from_http(
        method: &str,
        path: &str,
        raw_query: Option<&str>,
        headers: &HeaderMap,
        peer: Option<SocketAddr>,
        bytes_in: Option<usize>,
    ) -> Self {
        let req_hdr = headers.get("x-request-id").and_then(|v| v.to_str().ok());
        Self {
            request_id: resolve_request_id_raw(req_hdr),
            method: method.to_string(),
            path: path.to_string(),
            query: redact_query(raw_query),
            ip: peer.map(|p| p.ip().to_string()),
            user_agent: hdr_str(headers, header::USER_AGENT.as_str()),
            referer: hdr_str(headers, header::REFERER.as_str()),
            content_type: hdr_str(headers, header::CONTENT_TYPE.as_str()),
            host: hdr_str(headers, header::HOST.as_str()),
            bytes_in: bytes_in.and_then(|n| u64::try_from(n).ok()),
            started: Instant::now(),
        }
    }
}

fn hdr_str(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(ToString::to_string)
}

/// Outcome fields merged with [`ReqMeta`] to emit a 31-column [`LogEntry`].
#[derive(Debug, Default)]
pub struct LogOutcome {
    /// Event kind (`Access`, `JobDone`, `JobExpired`).
    pub event: Option<LogEvent>,
    /// HTTP/protocol status code.
    pub status: u16,
    /// Protocol business code.
    pub code: Option<serde_json::Value>,
    /// Auth duration in ms.
    pub duration_auth: Option<u64>,
    /// Core execution duration in ms.
    pub duration_core: Option<u64>,
    /// Simulated latency sleep in ms.
    pub duration_latency: Option<u64>,
    /// Verified client ID.
    pub client_id: Option<String>,
    /// Outbound payload byte count.
    pub bytes_out: Option<usize>,
    /// Error description.
    pub error: Option<String>,
    /// Error category slug.
    pub error_kind: Option<String>,
    /// Inbound business object.
    pub input: serde_json::Value,
    /// Outbound business object.
    pub out: serde_json::Value,
    /// Invoked RPC/method wire name.
    pub rpc: Option<String>,
    /// Async job ID if applicable.
    pub job_id: Option<String>,
    /// Authentication mode name.
    pub auth: Option<String>,
}

/// Builds a [`LogEntry`] from [`ReqMeta`], front info, and [`LogOutcome`].
#[must_use]
pub fn build_log_entry(
    front: FrontName,
    port: u16,
    meta: ReqMeta,
    outcome: LogOutcome,
) -> LogEntry {
    let elapsed_ms = u64::try_from(meta.started.elapsed().as_millis()).unwrap_or(0);
    let level = level_of(outcome.status, outcome.error.as_deref()).to_string();
    LogEntry {
        request_id: meta.request_id,
        ts: Utc::now().to_rfc3339(),
        level,
        event: outcome.event.unwrap_or(LogEvent::Access),
        method: meta.method,
        path: meta.path,
        query: meta.query,
        status: outcome.status,
        code: outcome.code,
        duration: elapsed_ms,
        duration_auth: outcome.duration_auth,
        duration_core: outcome.duration_core,
        duration_latency: outcome.duration_latency,
        ip: meta.ip,
        client_id: outcome.client_id,
        bytes_in: meta.bytes_in,
        bytes_out: outcome.bytes_out.and_then(|n| u64::try_from(n).ok()),
        error: outcome.error,
        error_kind: outcome.error_kind,
        input: outcome.input,
        out: outcome.out,
        front: front.as_str().to_string(),
        port,
        rpc: outcome.rpc,
        job_id: outcome.job_id,
        user_agent: meta.user_agent,
        referer: meta.referer,
        content_type: meta.content_type,
        auth: outcome.auth,
        pid: 0,
        host: meta.host,
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};
    use std::thread;
    use std::time::Duration;

    use flate2::read::GzDecoder;

    use super::*;

    fn temp_dir(tag: &str) -> std::io::Result<PathBuf> {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let n = SEQ.fetch_add(1, AtomicOrdering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("x-upt-logger-{}-{n}-{tag}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    fn sample_entry(req_id: &str) -> LogEntry {
        LogEntry {
            request_id: req_id.to_string(),
            ts: Utc::now().to_rfc3339(),
            level: "info".to_string(),
            event: LogEvent::Access,
            method: "POST".to_string(),
            path: "/test".to_string(),
            query: None,
            status: 200,
            code: None,
            duration: 1,
            duration_auth: None,
            duration_core: None,
            duration_latency: None,
            ip: None,
            client_id: None,
            bytes_in: None,
            bytes_out: None,
            error: None,
            error_kind: None,
            input: serde_json::json!({}),
            out: serde_json::json!({}),
            front: "rest".to_string(),
            port: 16002,
            rpc: None,
            job_id: None,
            user_agent: None,
            referer: None,
            content_type: None,
            auth: None,
            pid: 0,
            host: None,
        }
    }

    #[test]
    fn rotates_and_compresses_without_dropping_lines() -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_dir("rotate")?;
        let logger = AccessLogger::open_with_interval_secs(&dir, 1, 15)?;
        for idx in 0_u32..40 {
            logger.record(sample_entry(&format!("req-{idx:03}")));
        }
        thread::sleep(Duration::from_millis(1_300));
        for idx in 40_u32..60 {
            logger.record(sample_entry(&format!("req-{idx:03}")));
        }
        logger.shutdown();

        let logs_dir = dir.join("logs");
        let mut gz_lines = Vec::new();
        let mut gz_count = 0_usize;
        for entry in std::fs::read_dir(&logs_dir)? {
            let path = entry?.path();
            if path.extension().and_then(|e| e.to_str()) == Some("gz") {
                gz_count = gz_count.saturating_add(1);
                let mut decoder = GzDecoder::new(File::open(&path)?);
                let mut text = String::new();
                decoder.read_to_string(&mut text)?;
                for line in text.lines() {
                    gz_lines.push(line.to_string());
                }
            }
        }
        assert!(gz_count >= 1, "expected at least one .gz archive");

        let active_text = std::fs::read_to_string(active_log_path(&logs_dir)).unwrap_or_default();
        let total = gz_lines.len().saturating_add(active_text.lines().count());
        assert_eq!(
            total, 60,
            "all 60 logged lines must be preserved across rotation"
        );
        drop(std::fs::remove_dir_all(&dir));
        Ok(())
    }

    #[test]
    fn skips_empty_rotation_window() -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_dir("empty")?;
        let logger = AccessLogger::open_with_interval_secs(&dir, 1, 15)?;
        thread::sleep(Duration::from_millis(1_300));
        logger.shutdown();

        let logs_dir = dir.join("logs");
        let mut gz_count = 0_usize;
        for entry in std::fs::read_dir(&logs_dir)? {
            let path = entry?.path();
            if path.extension().and_then(|e| e.to_str()) == Some("gz") {
                gz_count = gz_count.saturating_add(1);
            }
        }
        assert_eq!(gz_count, 0, "empty window must not generate .gz archives");
        drop(std::fs::remove_dir_all(&dir));
        Ok(())
    }
}
