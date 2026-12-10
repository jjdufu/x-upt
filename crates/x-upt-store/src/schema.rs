//! Idempotent append-only `SQLite` schema migrations, default disabled switches, and built-in core assets seeding.

use std::path::Path;

use rusqlite::{Connection, params};
use x_upt_core::domain::{BusinessMethod, FrontName, FrontRecord, GlobalSettings};
use x_upt_core::error::AppError;
use x_upt_core::products::all_product_specs;

use crate::ops_assets::{insert_default_posts_in_tx, write_default_images_in_tx};

const MIGRATION_V1_SQL: &str = r"
CREATE TABLE IF NOT EXISTS global_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    latency_min_ms INTEGER NOT NULL,
    latency_max_ms INTEGER NOT NULL,
    token_expire_minutes INTEGER NOT NULL,
    token_cleanup_seconds INTEGER NOT NULL,
    token_max_per_client INTEGER NOT NULL,
    sign_window_seconds INTEGER NOT NULL,
    sign_nonce_ttl_seconds INTEGER NOT NULL,
    job_expire_seconds INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS business_methods (
    method TEXT PRIMARY KEY,
    enabled INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS fronts (
    name TEXT PRIMARY KEY,
    enabled INTEGER NOT NULL DEFAULT 0,
    host TEXT NOT NULL,
    port INTEGER NOT NULL,
    http2 INTEGER NOT NULL,
    h2c INTEGER NOT NULL,
    expire_minutes INTEGER NOT NULL,
    auth_json TEXT NOT NULL,
    tls_enabled INTEGER NOT NULL DEFAULT 0,
    tls_cert_pem TEXT,
    tls_key_pem TEXT,
    tls_client_ca_pem TEXT,
    ws_max_conn INTEGER NOT NULL,
    ws_ping_secs INTEGER NOT NULL,
    job_workers INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS images (
    id TEXT PRIMARY KEY,
    filename TEXT NOT NULL UNIQUE,
    scene TEXT NOT NULL,
    mime TEXT NOT NULL,
    width INTEGER NOT NULL,
    height INTEGER NOT NULL,
    size INTEGER NOT NULL,
    ahash TEXT NOT NULL,
    rel_path TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS posts (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL,
    title TEXT NOT NULL,
    body TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS apps (
    client_id TEXT PRIMARY KEY,
    client_secret TEXT NOT NULL,
    name TEXT NOT NULL,
    rsa_public_pem TEXT,
    methods_json TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS envelope_secrets (
    name TEXT PRIMARY KEY,
    secret_kind TEXT NOT NULL,
    raw_bytes BLOB NOT NULL,
    fingerprint TEXT NOT NULL,
    public_material TEXT,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS envelope_profiles (
    front TEXT NOT NULL,
    ord INTEGER NOT NULL,
    spec_json TEXT NOT NULL,
    PRIMARY KEY (front, ord)
);
";

/// Applies connection PRAGMAs, runs pending migrations, and ensures default disabled switch rows exist.
///
/// # Errors
/// Returns [`AppError::Internal`] if `SQLite` DDL or seeding fails.
pub fn init_database(
    conn: &mut Connection,
    data_dir: &Path,
    now_rfc3339: &str,
) -> Result<(), AppError> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;
         CREATE TABLE IF NOT EXISTS schema_migrations (
             version INTEGER PRIMARY KEY,
             name TEXT NOT NULL,
             applied_at TEXT NOT NULL
         );",
    )
    .map_err(db_err)?;

    let applied: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 1)",
            [],
            |row| row.get(0),
        )
        .map_err(db_err)?;

    if !applied {
        let tx = conn.transaction().map_err(db_err)?;
        tx.execute_batch(MIGRATION_V1_SQL).map_err(db_err)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, name, applied_at) VALUES (1, ?1, ?2)",
            params!["initial_stateful_schema", now_rfc3339],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
    }

    apply_migration_v2(conn, now_rfc3339)?;
    apply_migration_v3(conn, now_rfc3339)?;
    apply_migration_v4(conn, data_dir, now_rfc3339)?;
    apply_migration_v5(conn, now_rfc3339)?;
    apply_migration_v6(conn, now_rfc3339)?;
    seed_default_switches(conn)
}

fn apply_migration_v4(
    conn: &mut Connection,
    data_dir: &Path,
    now_rfc3339: &str,
) -> Result<(), AppError> {
    let applied: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 4)",
            [],
            |row| row.get(0),
        )
        .map_err(db_err)?;
    if applied {
        return Ok(());
    }

    let tx = conn.transaction().map_err(db_err)?;
    let post_count: i64 = tx
        .query_row("SELECT COUNT(*) FROM posts", [], |row| row.get(0))
        .map_err(db_err)?;
    if post_count == 0 {
        insert_default_posts_in_tx(&tx)?;
    }

    let image_count: i64 = tx
        .query_row("SELECT COUNT(*) FROM images", [], |row| row.get(0))
        .map_err(db_err)?;
    if image_count == 0 {
        write_default_images_in_tx(&tx, data_dir, now_rfc3339)?;
    }

    tx.execute(
        "INSERT INTO schema_migrations (version, name, applied_at) VALUES (4, ?1, ?2)",
        params!["seed_default_core_assets", now_rfc3339],
    )
    .map_err(db_err)?;
    tx.commit().map_err(db_err)
}

fn apply_migration_v3(conn: &mut Connection, now_rfc3339: &str) -> Result<(), AppError> {
    let applied: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 3)",
            [],
            |row| row.get(0),
        )
        .map_err(db_err)?;
    if applied {
        return Ok(());
    }

    let tx = conn.transaction().map_err(db_err)?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS envelope_product_deleted_builtins (
            product_id TEXT NOT NULL,
            sample_idx INTEGER NOT NULL,
            PRIMARY KEY (product_id, sample_idx)
        );
        CREATE TABLE IF NOT EXISTS envelope_product_samples (
            id TEXT PRIMARY KEY,
            product_id TEXT NOT NULL,
            result_code INTEGER NOT NULL,
            result_body_json TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_product_samples_pid
            ON envelope_product_samples(product_id);",
    )
    .map_err(db_err)?;
    tx.execute(
        "INSERT INTO schema_migrations (version, name, applied_at) VALUES (3, ?1, ?2)",
        params!["envelope_product_samples_crud", now_rfc3339],
    )
    .map_err(db_err)?;
    tx.commit().map_err(db_err)
}

fn apply_migration_v2(conn: &mut Connection, now_rfc3339: &str) -> Result<(), AppError> {
    let applied: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 2)",
            [],
            |row| row.get(0),
        )
        .map_err(db_err)?;
    if applied {
        return Ok(());
    }

    let tx = conn.transaction().map_err(db_err)?;
    ensure_column(
        &tx,
        "business_methods",
        "latency_enabled",
        "INTEGER NOT NULL DEFAULT 0",
    )?;
    ensure_column(
        &tx,
        "business_methods",
        "latency_min_ms",
        "INTEGER NOT NULL DEFAULT 0",
    )?;
    ensure_column(
        &tx,
        "business_methods",
        "latency_max_ms",
        "INTEGER NOT NULL DEFAULT 0",
    )?;
    ensure_column(
        &tx,
        "fronts",
        "latency_enabled",
        "INTEGER NOT NULL DEFAULT 0",
    )?;
    ensure_column(
        &tx,
        "fronts",
        "latency_min_ms",
        "INTEGER NOT NULL DEFAULT 0",
    )?;
    ensure_column(
        &tx,
        "fronts",
        "latency_max_ms",
        "INTEGER NOT NULL DEFAULT 0",
    )?;

    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS envelope_products (
            product_id TEXT PRIMARY KEY,
            enabled INTEGER NOT NULL DEFAULT 0,
            latency_enabled INTEGER NOT NULL DEFAULT 0,
            latency_min_ms INTEGER NOT NULL DEFAULT 0,
            latency_max_ms INTEGER NOT NULL DEFAULT 0
        );",
    )
    .map_err(db_err)?;

    tx.execute(
        "INSERT INTO schema_migrations (version, name, applied_at) VALUES (2, ?1, ?2)",
        params!["per_interface_latency_and_envelope_products", now_rfc3339],
    )
    .map_err(db_err)?;
    tx.commit().map_err(db_err)
}

fn apply_migration_v5(conn: &mut Connection, now_rfc3339: &str) -> Result<(), AppError> {
    let applied: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 5)",
            [],
            |row| row.get(0),
        )
        .map_err(db_err)?;
    if applied {
        return Ok(());
    }

    let tx = conn.transaction().map_err(db_err)?;
    ensure_column(
        &tx,
        "global_settings",
        "log_rotate_hours",
        "INTEGER NOT NULL DEFAULT 3",
    )?;
    ensure_column(
        &tx,
        "global_settings",
        "log_retain_days",
        "INTEGER NOT NULL DEFAULT 15",
    )?;
    tx.execute(
        "INSERT INTO schema_migrations (version, name, applied_at) VALUES (5, ?1, ?2)",
        params!["log_rotation_and_retention_settings", now_rfc3339],
    )
    .map_err(db_err)?;
    tx.commit().map_err(db_err)
}

fn apply_migration_v6(conn: &mut Connection, now_rfc3339: &str) -> Result<(), AppError> {
    let applied: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 6)",
            [],
            |row| row.get(0),
        )
        .map_err(db_err)?;
    if applied {
        return Ok(());
    }

    let tx = conn.transaction().map_err(db_err)?;
    ensure_column(
        &tx,
        "global_settings",
        "log_retain_hours",
        "INTEGER NOT NULL DEFAULT 3",
    )?;
    tx.execute(
        "INSERT INTO schema_migrations (version, name, applied_at) VALUES (6, ?1, ?2)",
        params!["log_retention_hours", now_rfc3339],
    )
    .map_err(db_err)?;
    tx.commit().map_err(db_err)
}

fn ensure_column(conn: &Connection, table: &str, col: &str, col_def: &str) -> Result<(), AppError> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({table})"))
        .map_err(db_err)?;
    let cols = stmt
        .query_map([], |r| r.get::<_, String>(1))
        .map_err(db_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_err)?;
    if !cols.iter().any(|c| c == col) {
        conn.execute(
            &format!("ALTER TABLE {table} ADD COLUMN {col} {col_def}"),
            [],
        )
        .map_err(db_err)?;
    }
    Ok(())
}

fn seed_default_switches(conn: &mut Connection) -> Result<(), AppError> {
    let tx = conn.transaction().map_err(db_err)?;
    let def = GlobalSettings::default();
    tx.execute(
        "INSERT OR IGNORE INTO global_settings (
            id, latency_min_ms, latency_max_ms, token_expire_minutes,
            token_cleanup_seconds, token_max_per_client, sign_window_seconds,
            sign_nonce_ttl_seconds, job_expire_seconds,
            log_rotate_hours, log_retain_hours
        ) VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            i64::try_from(def.latency_min_ms).unwrap_or(20),
            i64::try_from(def.latency_max_ms).unwrap_or(100),
            i64::try_from(def.token_expire_minutes).unwrap_or(30),
            i64::try_from(def.token_cleanup_seconds).unwrap_or(300),
            i64::try_from(def.token_max_per_client).unwrap_or(0),
            i64::try_from(def.sign_window_seconds).unwrap_or(300),
            i64::try_from(def.sign_nonce_ttl_seconds).unwrap_or(600),
            i64::try_from(def.job_expire_seconds).unwrap_or(600),
            i64::try_from(def.log_rotate_hours).unwrap_or(1),
            i64::try_from(def.log_retain_hours).unwrap_or(3),
        ],
    )
    .map_err(db_err)?;

    for method in BusinessMethod::all() {
        tx.execute(
            "INSERT OR IGNORE INTO business_methods (method, enabled) VALUES (?1, 0)",
            params![method.as_str()],
        )
        .map_err(db_err)?;
    }

    for front_name in FrontName::all() {
        let rec = FrontRecord::default_for(front_name);
        let auth_json = serde_json::to_string(&rec.auth).map_err(json_err)?;
        tx.execute(
            "INSERT OR IGNORE INTO fronts (
                name, enabled, host, port, http2, h2c, expire_minutes,
                auth_json, tls_enabled, tls_cert_pem, tls_key_pem, tls_client_ca_pem,
                ws_max_conn, ws_ping_secs, job_workers,
                latency_enabled, latency_min_ms, latency_max_ms
            ) VALUES (?1, 0, ?2, ?3, ?4, ?5, ?6, ?7, 0, NULL, NULL, NULL, ?8, ?9, ?10, 0, 0, 0)",
            params![
                rec.name.as_str(),
                rec.host,
                i64::from(rec.port),
                i64::from(rec.proto.http2),
                i64::from(rec.proto.h2c),
                i64::try_from(rec.expire_minutes).unwrap_or(30),
                auth_json,
                i64::try_from(rec.ws_max_conn).unwrap_or(1024),
                i64::try_from(rec.ws_ping_secs).unwrap_or(30),
                i64::try_from(rec.job_workers).unwrap_or(4),
            ],
        )
        .map_err(db_err)?;
    }

    for spec in all_product_specs() {
        tx.execute(
            "INSERT OR IGNORE INTO envelope_products (
                product_id, enabled, latency_enabled, latency_min_ms, latency_max_ms
            ) VALUES (?1, 0, 0, 0, 0)",
            params![spec.product_id],
        )
        .map_err(db_err)?;
    }

    tx.commit().map_err(db_err)
}

pub(crate) fn db_err(err: rusqlite::Error) -> AppError {
    AppError::Internal(format!("sqlite error: {err}"))
}

pub(crate) fn json_err(err: serde_json::Error) -> AppError {
    AppError::Internal(format!("json serialization error: {err}"))
}
