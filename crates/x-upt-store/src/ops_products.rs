//! Persistence, sample CRUD, and active-dependency guards for the 64 simulated envelope business products.

use rusqlite::{Connection, params};
use uuid::Uuid;
use x_upt_core::domain::FrontName;
use x_upt_core::error::AppError;
use x_upt_core::products::{
    ProductCategory, ProductSampleView, ProductStatusView, SAMPLES_PER_PRODUCT, all_product_specs,
    build_product_samples_view, find_product_spec, to_product_view,
};

use crate::dto::{ProductBatchUpdatePayload, ProductSampleCreatePayload, ProductUpdatePayload};
use crate::queries::{
    count_enabled_products, load_fronts, load_products_map, load_profiles_map, u64_to_i64,
    usize_to_i64,
};
use crate::schema::{db_err, json_err};

/// Lists all 64 business product status views in canonical order.
///
/// # Errors
/// Returns [`AppError::Internal`] on `SQLite` query failure.
pub fn list_products(conn: &Connection) -> Result<Vec<ProductStatusView>, AppError> {
    let map = load_products_map(conn)?;
    Ok(all_product_specs()
        .iter()
        .map(|spec| to_product_view(spec, map.get(spec.product_id)))
        .collect())
}

/// Updates switch and random latency policy for a single business product interface.
///
/// # Errors
/// Returns [`AppError::NotFound`] on unknown `product_id`, [`AppError::InvalidInput`] on invalid latency bounds,
/// or [`AppError::Conflict`] if preconditions or active-front locks are violated.
pub fn update_product(
    conn: &mut Connection,
    raw_id: &str,
    payload: ProductUpdatePayload,
) -> Result<ProductStatusView, AppError> {
    payload.latency.validate()?;
    let spec = find_product_spec(raw_id)
        .ok_or_else(|| AppError::NotFound(format!("未知信封业务产品标识: {raw_id}")))?;

    let tx = conn.transaction().map_err(db_err)?;
    let before = load_products_map(&tx)?;
    if payload.enabled
        && before
            .get(spec.product_id)
            .is_some_and(|st| st.active_sample_count() == 0)
    {
        return Err(AppError::precondition(
            format!(
                "产品 {} 当前无可用返回样本，请先新增或恢复默认样本",
                spec.name
            ),
            vec![spec.product_id.to_string()],
        ));
    }

    tx.execute(
        "UPDATE envelope_products SET
            enabled = ?1, latency_enabled = ?2, latency_min_ms = ?3, latency_max_ms = ?4
         WHERE product_id = ?5",
        params![
            i64::from(payload.enabled),
            i64::from(payload.latency.enabled),
            u64_to_i64(payload.latency.min_ms),
            u64_to_i64(payload.latency.max_ms),
            spec.product_id,
        ],
    )
    .map_err(db_err)?;

    verify_active_token_plain_products(&tx)?;
    tx.commit().map_err(db_err)?;

    let map = load_products_map(conn)?;
    Ok(to_product_view(spec, map.get(spec.product_id)))
}

/// Batch updates switch state and/or random latency policy across all or category-filtered products.
///
/// # Errors
/// Returns [`AppError`] on invalid category, invalid latency bounds, or active-front dependency conflict.
pub fn batch_update_products(
    conn: &mut Connection,
    payload: ProductBatchUpdatePayload,
) -> Result<Vec<ProductStatusView>, AppError> {
    if let Some(lat) = payload.latency {
        lat.validate()?;
    }
    let cat_filter = match payload
        .category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(raw) => Some(
            ProductCategory::parse(raw)
                .ok_or_else(|| AppError::InvalidInput(format!("未知产品分类: {raw}")))?,
        ),
        None => None,
    };

    let tx = conn.transaction().map_err(db_err)?;
    let current = load_products_map(&tx)?;
    for spec in all_product_specs() {
        if cat_filter.is_some_and(|c| c != spec.category) {
            continue;
        }
        let prev = current.get(spec.product_id);
        let next_en = payload
            .enabled
            .unwrap_or_else(|| prev.is_some_and(|p| p.enabled));
        if next_en && prev.is_some_and(|p| p.active_sample_count() == 0) {
            continue;
        }
        let next_lat = payload
            .latency
            .unwrap_or_else(|| prev.map_or_else(Default::default, |p| p.latency));
        tx.execute(
            "UPDATE envelope_products SET
                enabled = ?1, latency_enabled = ?2, latency_min_ms = ?3, latency_max_ms = ?4
             WHERE product_id = ?5",
            params![
                i64::from(next_en),
                i64::from(next_lat.enabled),
                u64_to_i64(next_lat.min_ms),
                u64_to_i64(next_lat.max_ms),
                spec.product_id,
            ],
        )
        .map_err(db_err)?;
    }

    verify_active_token_plain_products(&tx)?;
    tx.commit().map_err(db_err)?;
    list_products(conn)
}

/// Lists all active preset and custom samples for `raw_id`.
///
/// # Errors
/// Returns [`AppError::NotFound`] on unknown `product_id` or [`AppError::Internal`] on `SQLite` error.
pub fn list_product_samples(
    conn: &Connection,
    raw_id: &str,
    base_url: &str,
) -> Result<Vec<ProductSampleView>, AppError> {
    let spec = find_product_spec(raw_id)
        .ok_or_else(|| AppError::NotFound(format!("未知信封业务产品标识: {raw_id}")))?;
    let map = load_products_map(conn)?;
    Ok(build_product_samples_view(
        spec,
        map.get(spec.product_id),
        base_url,
    ))
}

/// Appends a custom sample to `raw_id`.
///
/// # Errors
/// Returns [`AppError::NotFound`] on unknown `product_id` or [`AppError::InvalidInput`] on invalid `result_code`.
pub fn add_product_sample(
    conn: &mut Connection,
    raw_id: &str,
    payload: ProductSampleCreatePayload,
    now_rfc3339: &str,
) -> Result<ProductSampleView, AppError> {
    let spec = find_product_spec(raw_id)
        .ok_or_else(|| AppError::NotFound(format!("未知信封业务产品标识: {raw_id}")))?;
    let code = payload.result_code.unwrap_or(spec.success_code);
    if !(100..=99999).contains(&code) {
        return Err(AppError::InvalidInput(
            "resultCode 取值须在 100 至 99999 之间".to_string(),
        ));
    }
    let body_json = serde_json::to_string(&payload.result_body).map_err(json_err)?;
    if body_json.len() > 262_144 {
        return Err(AppError::InvalidInput(
            "单条模拟样本大小不能超过 256 KB".to_string(),
        ));
    }
    let id = Uuid::new_v4().simple().to_string();
    conn.execute(
        "INSERT INTO envelope_product_samples (id, product_id, result_code, result_body_json, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, spec.product_id, code, body_json, now_rfc3339],
    )
    .map_err(db_err)?;

    Ok(ProductSampleView {
        sample_id: format!("custom:{id}"),
        source: "custom".to_string(),
        result_code: code,
        result_body: payload.result_body,
        request_custom_body: None,
    })
}

/// Deletes a single built-in (`builtin:<idx>`) or custom (`custom:<id>`) sample from `raw_id`.
///
/// # Errors
/// Returns [`AppError::NotFound`] if the product or sample is missing, or [`AppError::Conflict`] if deleting
/// the last remaining sample of an enabled product.
pub fn delete_product_sample(
    conn: &mut Connection,
    raw_id: &str,
    sample_id: &str,
) -> Result<ProductStatusView, AppError> {
    let spec = find_product_spec(raw_id)
        .ok_or_else(|| AppError::NotFound(format!("未知信封业务产品标识: {raw_id}")))?;

    let tx = conn.transaction().map_err(db_err)?;
    let before = load_products_map(&tx)?;
    if let Some(st) = before.get(spec.product_id)
        && st.enabled
        && st.active_sample_count() <= 1
    {
        return Err(AppError::in_use(
            format!("产品 {} 处于运行状态，至少须保留 1 条模拟样本", spec.name),
            vec![spec.product_id.to_string()],
        ));
    }

    let trimmed = sample_id.trim();
    if let Some(idx_str) = trimmed.strip_prefix("builtin:") {
        let idx = idx_str
            .parse::<usize>()
            .ok()
            .filter(|&i| i < SAMPLES_PER_PRODUCT)
            .ok_or_else(|| AppError::NotFound(format!("未知内置样本编号: {trimmed}")))?;
        tx.execute(
            "INSERT OR IGNORE INTO envelope_product_deleted_builtins (product_id, sample_idx)
             VALUES (?1, ?2)",
            params![spec.product_id, usize_to_i64(idx)],
        )
        .map_err(db_err)?;
    } else {
        let cid = trimmed.strip_prefix("custom:").unwrap_or(trimmed);
        let affected = tx
            .execute(
                "DELETE FROM envelope_product_samples WHERE product_id = ?1 AND id = ?2",
                params![spec.product_id, cid],
            )
            .map_err(db_err)?;
        if affected == 0 {
            return Err(AppError::NotFound(format!("未找到样本: {trimmed}")));
        }
    }
    tx.commit().map_err(db_err)?;

    let after = load_products_map(conn)?;
    Ok(to_product_view(spec, after.get(spec.product_id)))
}

/// Restores the default 50 built-in realistic samples and clears custom overrides for `raw_id`.
///
/// # Errors
/// Returns [`AppError::NotFound`] on unknown `product_id` or [`AppError::Internal`] on `SQLite` error.
pub fn reset_product_samples(
    conn: &mut Connection,
    raw_id: &str,
) -> Result<ProductStatusView, AppError> {
    let spec = find_product_spec(raw_id)
        .ok_or_else(|| AppError::NotFound(format!("未知信封业务产品标识: {raw_id}")))?;
    let tx = conn.transaction().map_err(db_err)?;
    tx.execute(
        "DELETE FROM envelope_product_deleted_builtins WHERE product_id = ?1",
        params![spec.product_id],
    )
    .map_err(db_err)?;
    tx.execute(
        "DELETE FROM envelope_product_samples WHERE product_id = ?1",
        params![spec.product_id],
    )
    .map_err(db_err)?;
    tx.commit().map_err(db_err)?;

    let after = load_products_map(conn)?;
    Ok(to_product_view(spec, after.get(spec.product_id)))
}

pub(crate) fn verify_active_token_plain_products(conn: &Connection) -> Result<(), AppError> {
    let fronts = load_fronts(conn)?;
    let active_tp = fronts
        .iter()
        .any(|f| f.name == FrontName::EnvelopeTokenPlain && f.enabled);
    if !active_tp {
        return Ok(());
    }
    let profiles = load_profiles_map(conn)?;
    let has_custom = profiles
        .get(&FrontName::EnvelopeTokenPlain)
        .is_some_and(|v| !v.is_empty());
    if !has_custom && count_enabled_products(conn)? == 0 {
        return Err(AppError::in_use(
            "接入面 envelope_token_plain 启用中，至少须保留 1 个开启的信封业务产品接口",
            vec!["envelope_token_plain".to_string()],
        ));
    }
    Ok(())
}
