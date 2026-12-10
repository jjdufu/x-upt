//! Control-plane health, system status, settings, method switches, and front lifecycle handlers.

use axum::Json;
use axum::extract::{Path, State};
use x_upt_core::domain::{BusinessMethod, FrontName, GlobalSettings, LatencyPolicy};
use x_upt_core::error::AppError;
use x_upt_core::preconditions::MethodStatus;
use x_upt_core::products::{ProductSampleView, ProductStatusView};
use x_upt_fronts::supervisor::build_tls_acceptor;
use x_upt_store::dto::{
    FrontStatusView, FrontUpdatePayload, ProductBatchUpdatePayload, ProductSampleCreatePayload,
    ProductUpdatePayload, SystemStatusView,
};

use crate::state::{AdminState, ApiError};

/// `GET /health` readiness endpoint.
pub async fn get_health(State(state): State<AdminState>) -> Json<serde_json::Value> {
    let running = state.supervisor().running_set().len();
    Json(serde_json::json!({
        "status": "ok",
        "version": state.version(),
        "running_fronts": running,
    }))
}

/// `GET /api/v1/status` full console status endpoint.
///
/// # Errors
/// Returns [`ApiError`] on `SQLite` query failure.
pub async fn get_system_status(
    State(state): State<AdminState>,
) -> Result<Json<SystemStatusView>, ApiError> {
    let running = state.supervisor().running_set();
    let status = state.store().system_status(
        state.version(),
        state.admin_listen(),
        state.admin_port(),
        &running,
    )?;
    Ok(Json(status))
}

/// `GET /api/v1/settings` global simulation parameters.
///
/// # Errors
/// Returns [`ApiError`] on `SQLite` read failure.
pub async fn get_settings(
    State(state): State<AdminState>,
) -> Result<Json<GlobalSettings>, ApiError> {
    Ok(Json(state.store().get_settings()?))
}

/// `PUT /api/v1/settings` update global simulation parameters.
///
/// # Errors
/// Returns [`ApiError`] on validation or `SQLite` write failure.
pub async fn update_settings(
    State(state): State<AdminState>,
    Json(payload): Json<GlobalSettings>,
) -> Result<Json<GlobalSettings>, ApiError> {
    let saved = state.store().update_settings(payload)?;
    state
        .supervisor()
        .logger()
        .update_policy(saved.log_rotate_hours, saved.log_retain_hours);
    state.refresh_snapshot()?;
    Ok(Json(saved))
}

/// `POST /api/v1/methods/{method}/enable` handler.
///
/// # Errors
/// Returns `409 Conflict` if required images or posts are missing.
pub async fn enable_method(
    State(state): State<AdminState>,
    Path(raw_method): Path<String>,
) -> Result<Json<MethodStatus>, ApiError> {
    set_method_common(&state, &raw_method, true)
}

/// `POST /api/v1/methods/{method}/disable` handler.
///
/// # Errors
/// Returns `409 Conflict` if active core fronts depend on this method.
pub async fn disable_method(
    State(state): State<AdminState>,
    Path(raw_method): Path<String>,
) -> Result<Json<MethodStatus>, ApiError> {
    set_method_common(&state, &raw_method, false)
}

fn set_method_common(
    state: &AdminState,
    raw_method: &str,
    enable: bool,
) -> Result<Json<MethodStatus>, ApiError> {
    let method = BusinessMethod::parse(raw_method)
        .ok_or_else(|| AppError::NotFound(format!("未知业务子接口: {raw_method}")))?;
    let status = state.store().set_method(method, enable)?;
    state.refresh_snapshot()?;
    Ok(Json(status))
}

/// `PUT /api/v1/methods/{method}/latency` handler.
///
/// # Errors
/// Returns [`ApiError`] on unknown method or invalid latency bounds.
pub async fn update_method_latency(
    State(state): State<AdminState>,
    Path(raw_method): Path<String>,
    Json(latency): Json<LatencyPolicy>,
) -> Result<Json<MethodStatus>, ApiError> {
    let method = BusinessMethod::parse(&raw_method)
        .ok_or_else(|| AppError::NotFound(format!("未知业务子接口: {raw_method}")))?;
    let status = state.store().set_method_latency(method, latency)?;
    state.refresh_snapshot()?;
    Ok(Json(status))
}

/// `GET /api/v1/envelope-products` handler.
///
/// # Errors
/// Returns [`ApiError`] on `SQLite` read failure.
pub async fn list_envelope_products(
    State(state): State<AdminState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let items = state.store().list_products()?;
    Ok(Json(serde_json::json!({ "items": items })))
}

/// `PUT /api/v1/envelope-products/batch` handler.
///
/// # Errors
/// Returns [`ApiError`] on invalid category, invalid latency bounds, or active front dependency conflict.
pub async fn batch_update_envelope_products(
    State(state): State<AdminState>,
    Json(payload): Json<ProductBatchUpdatePayload>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let items = state.store().batch_update_products(payload)?;
    state.refresh_snapshot()?;
    Ok(Json(serde_json::json!({ "items": items })))
}

/// `PUT /api/v1/envelope-products/{product_id}` handler.
///
/// # Errors
/// Returns [`ApiError`] on unknown ID, invalid latency bounds, or active front dependency conflict.
pub async fn update_envelope_product(
    State(state): State<AdminState>,
    Path(product_id): Path<String>,
    Json(payload): Json<ProductUpdatePayload>,
) -> Result<Json<ProductStatusView>, ApiError> {
    let updated = state.store().update_product(&product_id, payload)?;
    state.refresh_snapshot()?;
    Ok(Json(updated))
}

/// `GET /api/v1/envelope-products/{product_id}/samples` handler.
///
/// # Errors
/// Returns [`ApiError`] on unknown `product_id` or `SQLite` read failure.
pub async fn list_envelope_product_samples(
    State(state): State<AdminState>,
    Path(product_id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let snap = state.supervisor().runtime().load();
    let base = snap.fronts.get(&FrontName::EnvelopeTokenPlain).map_or_else(
        || "http://127.0.0.1:16010".to_string(),
        |f| {
            let scheme = if f.tls.enabled { "https" } else { "http" };
            let h = f.host.trim();
            let host = if h.is_empty() || h == "0.0.0.0" || h == "::" {
                "127.0.0.1"
            } else {
                h
            };
            format!("{scheme}://{host}:{}", f.port)
        },
    );
    let items = state.store().list_product_samples(&product_id, &base)?;
    Ok(Json(serde_json::json!({ "items": items })))
}

/// `POST /api/v1/envelope-products/{product_id}/samples` handler.
///
/// # Errors
/// Returns [`ApiError`] on unknown `product_id` or validation failure.
pub async fn create_envelope_product_sample(
    State(state): State<AdminState>,
    Path(product_id): Path<String>,
    Json(payload): Json<ProductSampleCreatePayload>,
) -> Result<Json<ProductSampleView>, ApiError> {
    let created = state.store().add_product_sample(&product_id, payload)?;
    state.refresh_snapshot()?;
    Ok(Json(created))
}

/// `DELETE /api/v1/envelope-products/{product_id}/samples/{sample_id}` handler.
///
/// # Errors
/// Returns [`ApiError`] on unknown sample or active product dependency conflict.
pub async fn delete_envelope_product_sample(
    State(state): State<AdminState>,
    Path((product_id, sample_id)): Path<(String, String)>,
) -> Result<Json<ProductStatusView>, ApiError> {
    let status = state
        .store()
        .delete_product_sample(&product_id, &sample_id)?;
    state.refresh_snapshot()?;
    Ok(Json(status))
}

/// `POST /api/v1/envelope-products/{product_id}/samples/reset` handler.
///
/// # Errors
/// Returns [`ApiError`] on unknown `product_id` or `SQLite` error.
pub async fn reset_envelope_product_samples(
    State(state): State<AdminState>,
    Path(product_id): Path<String>,
) -> Result<Json<ProductStatusView>, ApiError> {
    let status = state.store().reset_product_samples(&product_id)?;
    state.refresh_snapshot()?;
    Ok(Json(status))
}

/// `GET /api/v1/fronts` handler.
///
/// # Errors
/// Returns [`ApiError`] on `SQLite` read failure.
pub async fn list_fronts(
    State(state): State<AdminState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let running = state.supervisor().running_set();
    let items = state.store().list_fronts(
        state.version(),
        state.admin_listen(),
        state.admin_port(),
        &running,
    )?;
    Ok(Json(serde_json::json!({ "items": items })))
}

/// `PUT /api/v1/fronts/{front}` handler.
///
/// # Errors
/// Returns [`ApiError`] on invalid parameters, invalid TLS PEM, or port conflict.
pub async fn update_front(
    State(state): State<AdminState>,
    Path(raw_front): Path<String>,
    Json(payload): Json<FrontUpdatePayload>,
) -> Result<Json<FrontStatusView>, ApiError> {
    let front = parse_front_name(&raw_front)?;
    let updated = state
        .store()
        .update_front(state.admin_port(), front, payload)?;
    if updated.tls.enabled {
        drop(build_tls_acceptor(&updated)?);
    }
    state.refresh_snapshot()?;
    if updated.enabled {
        state.supervisor().rebind_if_needed(updated).await?;
    }
    let running = state.supervisor().running_set();
    Ok(Json(state.store().front_status(
        front,
        state.version(),
        state.admin_listen(),
        state.admin_port(),
        &running,
    )?))
}

/// `POST /api/v1/fronts/{front}/enable` handler.
///
/// # Errors
/// Returns `409 Conflict` when preconditions are missing or listener bind fails.
pub async fn enable_front(
    State(state): State<AdminState>,
    Path(raw_front): Path<String>,
) -> Result<Json<FrontStatusView>, ApiError> {
    let front = parse_front_name(&raw_front)?;
    let mut rec = state
        .store()
        .check_front_can_enable(state.admin_port(), front)?;
    if rec.tls.enabled {
        drop(build_tls_acceptor(&rec).map_err(|e| {
            AppError::precondition(
                format!("接入面 {} TLS 证书校验未通过", front.as_str()),
                vec![e.to_string()],
            )
        })?);
    }

    rec.enabled = true;
    state.store().set_front_enabled(front, true)?;
    state.refresh_snapshot()?;

    if let Err(bind_err) = state.supervisor().start_front(rec).await {
        drop(state.store().set_front_enabled(front, false));
        drop(state.refresh_snapshot());
        return Err(ApiError(bind_err));
    }

    let running = state.supervisor().running_set();
    Ok(Json(state.store().front_status(
        front,
        state.version(),
        state.admin_listen(),
        state.admin_port(),
        &running,
    )?))
}

/// `POST /api/v1/fronts/{front}/disable` handler.
///
/// # Errors
/// Returns [`ApiError`] if `front` is unknown or `SQLite` write fails.
pub async fn disable_front(
    State(state): State<AdminState>,
    Path(raw_front): Path<String>,
) -> Result<Json<FrontStatusView>, ApiError> {
    let front = parse_front_name(&raw_front)?;
    state.supervisor().stop_front(front).await;
    state.store().set_front_enabled(front, false)?;
    state.refresh_snapshot()?;
    let running = state.supervisor().running_set();
    Ok(Json(state.store().front_status(
        front,
        state.version(),
        state.admin_listen(),
        state.admin_port(),
        &running,
    )?))
}

pub(crate) fn parse_front_name(raw: &str) -> Result<FrontName, AppError> {
    FrontName::parse(raw).ok_or_else(|| AppError::NotFound(format!("未知接入面: {raw}")))
}
