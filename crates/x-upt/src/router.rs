//! Control-plane `axum::Router` wiring all 36 OpenAPI paths (48 operations), security guards, and embedded SPA.

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{delete, get, post, put};

use crate::api_assets::{
    clear_images, clear_posts, create_app, create_post, delete_app, delete_envelope_secret,
    delete_image, delete_post, download_contract, get_envelope_profiles, get_front_docs,
    get_image_raw, get_product_docs, get_recent_logs, import_images, import_posts, list_apps,
    list_envelope_secrets, list_images, list_jobs, list_posts, replace_envelope_profiles,
    reset_images, reset_posts, update_app, update_post, upsert_envelope_secret,
};
use crate::api_control::{
    batch_update_envelope_products, create_envelope_product_sample, delete_envelope_product_sample,
    disable_front, disable_method, enable_front, enable_method, get_health, get_settings,
    get_system_status, list_envelope_product_samples, list_envelope_products, list_fronts,
    reset_envelope_product_samples, update_envelope_product, update_front, update_method_latency,
    update_settings,
};
use crate::security::{
    admin_auth_guard, get_auth_session, login_admin, logout_admin, origin_and_host_guard,
};
use crate::state::AdminState;
use crate::static_files::spa_or_not_found;

/// Builds the complete control-plane router with CSRF/Host guards, optional token auth, and SPA assets.
pub fn build_admin_router(state: AdminState) -> Router {
    Router::new()
        .route("/health", get(get_health))
        .route("/api/v1/auth/session", get(get_auth_session))
        .route("/api/v1/auth/login", post(login_admin))
        .route("/api/v1/auth/logout", post(logout_admin))
        .route("/api/v1/status", get(get_system_status))
        .route("/api/v1/settings", get(get_settings).put(update_settings))
        .route("/api/v1/methods/{method}/enable", post(enable_method))
        .route("/api/v1/methods/{method}/disable", post(disable_method))
        .route(
            "/api/v1/methods/{method}/latency",
            put(update_method_latency),
        )
        .route("/api/v1/envelope-products", get(list_envelope_products))
        .route(
            "/api/v1/envelope-products/batch",
            put(batch_update_envelope_products),
        )
        .route(
            "/api/v1/envelope-products/{product_id}",
            put(update_envelope_product),
        )
        .route(
            "/api/v1/envelope-products/{product_id}/samples",
            get(list_envelope_product_samples).post(create_envelope_product_sample),
        )
        .route(
            "/api/v1/envelope-products/{product_id}/samples/reset",
            post(reset_envelope_product_samples),
        )
        .route(
            "/api/v1/envelope-products/{product_id}/samples/{sample_id}",
            delete(delete_envelope_product_sample),
        )
        .route("/api/v1/fronts", get(list_fronts))
        .route("/api/v1/fronts/{front}", put(update_front))
        .route("/api/v1/fronts/{front}/enable", post(enable_front))
        .route("/api/v1/fronts/{front}/disable", post(disable_front))
        .route(
            "/api/v1/images",
            get(list_images).post(import_images).delete(clear_images),
        )
        .route("/api/v1/images/reset", post(reset_images))
        .route("/api/v1/images/{id}/raw", get(get_image_raw))
        .route("/api/v1/images/{id}", delete(delete_image))
        .route(
            "/api/v1/posts",
            get(list_posts).post(create_post).delete(clear_posts),
        )
        .route("/api/v1/posts/import", post(import_posts))
        .route("/api/v1/posts/reset", post(reset_posts))
        .route("/api/v1/posts/{id}", put(update_post).delete(delete_post))
        .route("/api/v1/apps", get(list_apps).post(create_app))
        .route(
            "/api/v1/apps/{client_id}",
            put(update_app).delete(delete_app),
        )
        .route(
            "/api/v1/envelopes/secrets",
            get(list_envelope_secrets).post(upsert_envelope_secret),
        )
        .route(
            "/api/v1/envelopes/secrets/{name}",
            delete(delete_envelope_secret),
        )
        .route(
            "/api/v1/envelopes/{front}/profiles",
            get(get_envelope_profiles).put(replace_envelope_profiles),
        )
        .route("/api/v1/docs/fronts", get(get_front_docs))
        .route("/api/v1/docs/products", get(get_product_docs))
        .route("/api/v1/contracts/{name}", get(download_contract))
        .route("/api/v1/logs/recent", get(get_recent_logs))
        .route("/api/v1/jobs", get(list_jobs))
        .fallback(spa_or_not_found)
        .layer(DefaultBodyLimit::max(32 * 1024 * 1024))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            admin_auth_guard,
        ))
        .layer(middleware::from_fn(origin_and_host_guard))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use http::{Request, StatusCode, header};
    use tokio_util::sync::CancellationToken;
    use tower::ServiceExt;
    use x_upt_fronts::jobstore::JobStore;
    use x_upt_fronts::logger::AccessLogger;
    use x_upt_fronts::snapshot::SharedRuntime;
    use x_upt_fronts::supervisor::FrontSupervisor;
    use x_upt_store::Store;

    use crate::router::build_admin_router;
    use crate::state::AdminState;

    fn test_router(
        admin_token: Option<String>,
    ) -> Result<(axum::Router, std::path::PathBuf), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("x-upt-admin-test-{}", uuid::Uuid::new_v4()));
        let store = Arc::new(Store::open(&dir)?);
        let snap = store.build_snapshot()?;
        let runtime = SharedRuntime::new(snap);
        let logger = AccessLogger::in_memory();
        let jobs = Arc::new(JobStore::new());
        let sup = FrontSupervisor::new(runtime, logger, jobs, CancellationToken::new());
        let state = AdminState::new("127.0.0.1:18768".into(), 18768, admin_token, store, sup);
        Ok((build_admin_router(state), dir))
    }

    #[tokio::test]
    async fn api_404_isolation_and_blank_precondition_conflict()
    -> Result<(), Box<dyn std::error::Error>> {
        let (app, dir) = test_router(None)?;

        // Unknown /api/* route MUST return 404 JSON, never HTML.
        let req_404 = Request::builder()
            .method("GET")
            .uri("/api/v1/does-not-exist")
            .header(header::HOST, "127.0.0.1:18768")
            .body(axum::body::Body::empty())?;
        let resp_404 = app.clone().oneshot(req_404).await?;
        assert_eq!(resp_404.status(), StatusCode::NOT_FOUND);
        let ct = resp_404
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        assert!(ct.contains("application/json"));

        // Missing /assets/* MUST return 404.
        let req_asset = Request::builder()
            .method("GET")
            .uri("/assets/nonexistent-hash.js")
            .header(header::HOST, "127.0.0.1:18768")
            .body(axum::body::Body::empty())?;
        let resp_asset = app.clone().oneshot(req_asset).await?;
        assert_eq!(resp_asset.status(), StatusCode::NOT_FOUND);

        // Clear default images (pure cURL-style request without Origin header), then enabling photos.render MUST return 409 Conflict.
        let req_clear = Request::builder()
            .method("DELETE")
            .uri("/api/v1/images")
            .header(header::HOST, "127.0.0.1:18768")
            .body(axum::body::Body::empty())?;
        let resp_clear = app.clone().oneshot(req_clear).await?;
        assert_eq!(resp_clear.status(), StatusCode::OK);

        let req_enable = Request::builder()
            .method("POST")
            .uri("/api/v1/methods/x_upt.photos.render/enable")
            .header(header::HOST, "127.0.0.1:18768")
            .header(header::ORIGIN, "http://127.0.0.1:18768")
            .body(axum::body::Body::empty())?;
        let resp_enable = app.clone().oneshot(req_enable).await?;
        assert_eq!(resp_enable.status(), StatusCode::CONFLICT);

        // Reset default images via cURL-style request restores readiness.
        let req_reset = Request::builder()
            .method("POST")
            .uri("/api/v1/images/reset")
            .header(header::HOST, "127.0.0.1:18768")
            .body(axum::body::Body::empty())?;
        let resp_reset = app.clone().oneshot(req_reset).await?;
        assert_eq!(resp_reset.status(), StatusCode::OK);

        let req_enable_ok = Request::builder()
            .method("POST")
            .uri("/api/v1/methods/x_upt.photos.render/enable")
            .header(header::HOST, "127.0.0.1:18768")
            .body(axum::body::Body::empty())?;
        let resp_enable_ok = app.clone().oneshot(req_enable_ok).await?;
        assert_eq!(resp_enable_ok.status(), StatusCode::OK);

        // Cross-origin mutation MUST return 403 Forbidden.
        let req_csrf = Request::builder()
            .method("POST")
            .uri("/api/v1/methods/x_upt.photos.render/enable")
            .header(header::HOST, "127.0.0.1:18768")
            .header(header::ORIGIN, "http://evil.example.com")
            .body(axum::body::Body::empty())?;
        let resp_csrf = app.oneshot(req_csrf).await?;
        assert_eq!(resp_csrf.status(), StatusCode::FORBIDDEN);

        drop(std::fs::remove_dir_all(&dir));
        Ok(())
    }

    #[tokio::test]
    async fn latency_and_envelope_products_admin_routes_work()
    -> Result<(), Box<dyn std::error::Error>> {
        let (app, dir) = test_router(None)?;

        // 1. Update per-method latency
        let req_lat = Request::builder()
            .method("PUT")
            .uri("/api/v1/methods/x_upt.posts.search/latency")
            .header(header::HOST, "127.0.0.1:18768")
            .header(header::ORIGIN, "http://127.0.0.1:18768")
            .header(header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(
                r#"{"enabled":true,"min_ms":35,"max_ms":95}"#,
            ))?;
        let resp_lat = app.clone().oneshot(req_lat).await?;
        assert_eq!(resp_lat.status(), StatusCode::OK);
        let bytes_lat = axum::body::to_bytes(resp_lat.into_body(), 65536).await?;
        let json_lat: serde_json::Value = serde_json::from_slice(&bytes_lat)?;
        assert_eq!(
            json_lat
                .pointer("/latency/enabled")
                .and_then(serde_json::Value::as_bool),
            Some(true)
        );
        assert_eq!(
            json_lat
                .pointer("/latency/min_ms")
                .and_then(serde_json::Value::as_u64),
            Some(35)
        );
        assert_eq!(
            json_lat
                .pointer("/latency/max_ms")
                .and_then(serde_json::Value::as_u64),
            Some(95)
        );

        // 2. List 64 simulated envelope business products
        let req_list = Request::builder()
            .method("GET")
            .uri("/api/v1/envelope-products")
            .header(header::HOST, "127.0.0.1:18768")
            .body(axum::body::Body::empty())?;
        let resp_list = app.clone().oneshot(req_list).await?;
        assert_eq!(resp_list.status(), StatusCode::OK);
        let bytes_list = axum::body::to_bytes(resp_list.into_body(), 262_144).await?;
        let json_list: serde_json::Value = serde_json::from_slice(&bytes_list)?;
        let count = json_list
            .get("items")
            .and_then(serde_json::Value::as_array)
            .map_or(0, Vec::len);
        assert_eq!(count, 64);

        // 3. Single product update + batch category update
        let req_upd = Request::builder()
            .method("PUT")
            .uri("/api/v1/envelope-products/30000105")
            .header(header::HOST, "127.0.0.1:18768")
            .header(header::ORIGIN, "http://127.0.0.1:18768")
            .header(header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(
                r#"{"enabled":true,"latency":{"enabled":true,"min_ms":10,"max_ms":40}}"#,
            ))?;
        let resp_upd = app.clone().oneshot(req_upd).await?;
        assert_eq!(resp_upd.status(), StatusCode::OK);

        let req_batch = Request::builder()
            .method("PUT")
            .uri("/api/v1/envelope-products/batch")
            .header(header::HOST, "127.0.0.1:18768")
            .header(header::ORIGIN, "http://127.0.0.1:18768")
            .header(header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(
                r#"{"category":"async_report","enabled":true,"latency":{"enabled":true,"min_ms":25,"max_ms":75}}"#,
            ))?;
        let resp_batch = app.oneshot(req_batch).await?;
        assert_eq!(resp_batch.status(), StatusCode::OK);

        drop(std::fs::remove_dir_all(&dir));
        Ok(())
    }

    #[tokio::test]
    async fn product_samples_crud_and_embedded_docs_routes_work()
    -> Result<(), Box<dyn std::error::Error>> {
        let (app, dir) = test_router(None)?;

        let req_docs = Request::builder()
            .method("GET")
            .uri("/api/v1/docs/products")
            .header(header::HOST, "127.0.0.1:18768")
            .body(axum::body::Body::empty())?;
        let resp_docs = app.clone().oneshot(req_docs).await?;
        assert_eq!(resp_docs.status(), StatusCode::OK);
        let bytes_docs = axum::body::to_bytes(resp_docs.into_body(), 1_048_576).await?;
        let json_docs: serde_json::Value = serde_json::from_slice(&bytes_docs)?;
        assert_eq!(
            json_docs
                .get("items")
                .and_then(serde_json::Value::as_array)
                .map_or(0, Vec::len),
            64
        );

        let req_add = Request::builder()
            .method("POST")
            .uri("/api/v1/envelope-products/30000105/samples")
            .header(header::HOST, "127.0.0.1:18768")
            .header(header::ORIGIN, "http://127.0.0.1:18768")
            .header(header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(
                r#"{"result_code":1000,"result_body":{"carName":"测试自定义品牌","vin":"L9Z00000000000001"}}"#,
            ))?;
        let resp_add = app.clone().oneshot(req_add).await?;
        assert_eq!(resp_add.status(), StatusCode::OK);

        let req_del = Request::builder()
            .method("DELETE")
            .uri("/api/v1/envelope-products/30000105/samples/builtin:0")
            .header(header::HOST, "127.0.0.1:18768")
            .header(header::ORIGIN, "http://127.0.0.1:18768")
            .body(axum::body::Body::empty())?;
        let resp_del = app.clone().oneshot(req_del).await?;
        assert_eq!(resp_del.status(), StatusCode::OK);

        let req_list = Request::builder()
            .method("GET")
            .uri("/api/v1/envelope-products/30000105/samples")
            .header(header::HOST, "127.0.0.1:18768")
            .body(axum::body::Body::empty())?;
        let resp_list = app.clone().oneshot(req_list).await?;
        assert_eq!(resp_list.status(), StatusCode::OK);
        let bytes_list = axum::body::to_bytes(resp_list.into_body(), 4 * 1024 * 1024).await?;
        let json_list: serde_json::Value = serde_json::from_slice(&bytes_list)?;
        assert_eq!(
            json_list
                .get("items")
                .and_then(serde_json::Value::as_array)
                .map_or(0, Vec::len),
            500
        );

        let req_rst = Request::builder()
            .method("POST")
            .uri("/api/v1/envelope-products/30000105/samples/reset")
            .header(header::HOST, "127.0.0.1:18768")
            .header(header::ORIGIN, "http://127.0.0.1:18768")
            .body(axum::body::Body::empty())?;
        let resp_rst = app.oneshot(req_rst).await?;
        assert_eq!(resp_rst.status(), StatusCode::OK);

        drop(std::fs::remove_dir_all(&dir));
        Ok(())
    }
}
