//! Persistence and active-dependency guards for the 64 simulated envelope business products.

use rusqlite::{Connection, params};
use x_upt_core::domain::FrontName;
use x_upt_core::error::AppError;
use x_upt_core::products::{
    ProductCategory, ProductStatusView, all_product_specs, find_product_spec, to_product_view,
};

use crate::dto::{ProductBatchUpdatePayload, ProductUpdatePayload};
use crate::queries::{
    count_enabled_products, load_fronts, load_products_map, load_profiles_map, u64_to_i64,
};
use crate::schema::db_err;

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
/// or [`AppError::Conflict`] if disabling the last active product while `envelope_token_plain` depends on it.
pub fn update_product(
    conn: &mut Connection,
    raw_id: &str,
    payload: ProductUpdatePayload,
) -> Result<ProductStatusView, AppError> {
    payload.latency.validate()?;
    let spec = find_product_spec(raw_id)
        .ok_or_else(|| AppError::NotFound(format!("未知信封业务产品 ID: {raw_id}")))?;

    let tx = conn.transaction().map_err(db_err)?;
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
