#![doc(test(attr(deny(warnings), forbid(unsafe_code))))]
//! Dynamic protocol routers, same-source contracts, and `FrontSupervisor` for `x-upt`.

pub mod contracts;
pub mod envelope_products;
mod fronts_gateway;
mod fronts_graphql;
mod fronts_grpc;
mod fronts_rest_rpc;
mod fronts_soap;
mod fronts_ws_job_env;
pub mod http_guard;
pub mod jobstore;
mod log_archive;
pub mod logger;
pub mod snapshot;
pub mod supervisor;
pub mod token;

use axum::Router;
use x_upt_core::domain::{FrontName, FrontRecord};

use crate::http_guard::FrontCtx;

/// Builds the protocol-specific `axum::Router` for `record`.
pub fn build_front_router(record: &FrontRecord, ctx: FrontCtx) -> Router {
    match record.name {
        FrontName::OauthGateway => fronts_gateway::build_oauth_gateway_router(ctx),
        FrontName::SignGateway => fronts_gateway::build_sign_gateway_router(ctx),
        FrontName::Rest => fronts_rest_rpc::build_rest_router(ctx),
        FrontName::Jsonrpc => fronts_rest_rpc::build_jsonrpc_router(ctx),
        FrontName::Graphql => fronts_graphql::build_graphql_router(ctx),
        FrontName::Grpc => fronts_grpc::build_grpc_router(ctx),
        FrontName::Soap => fronts_soap::build_soap_router(ctx),
        FrontName::Ws => {
            fronts_ws_job_env::build_ws_router(ctx, record.ws_max_conn, record.ws_ping_secs)
        }
        FrontName::Job => fronts_ws_job_env::build_job_router(ctx),
        FrontName::EnvelopeTokenPlain
        | FrontName::EnvelopeTokenCrypt
        | FrontName::EnvelopeSignPlain
        | FrontName::EnvelopeSignCrypt
        | FrontName::EnvelopeCredPlain
        | FrontName::EnvelopeCredCrypt => fronts_ws_job_env::build_envelope_router(ctx),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use tower::ServiceExt;
    use x_upt_core::domain::{FrontName, FrontRecord};
    use x_upt_store::dto::RuntimeSnapshotData;

    use crate::build_front_router;
    use crate::contracts::{graphql_sdl, grpc_fds, grpc_proto, soap_wsdl};
    use crate::http_guard::FrontCtx;
    use crate::jobstore::JobStore;
    use crate::logger::AccessLogger;
    use crate::snapshot::SharedRuntime;
    use crate::token::FrontSecurityState;

    #[tokio::test]
    async fn upstream_fronts_do_not_expose_admin_or_health_and_contracts_render()
    -> Result<(), Box<dyn std::error::Error>> {
        assert!(grpc_proto().contains("service XUpt"));
        assert!(!grpc_fds().is_empty());
        let soap_rec = FrontRecord::default_for(FrontName::Soap);
        assert!(soap_wsdl(&soap_rec).contains("127.0.0.1:16006/soap"));
        assert!(graphql_sdl()?.contains("postsSearch"));

        let rest_rec = FrontRecord::default_for(FrontName::Rest);
        let ctx = FrontCtx {
            front: FrontName::Rest,
            port: rest_rec.port,
            runtime: SharedRuntime::new(RuntimeSnapshotData::default()),
            sec: FrontSecurityState::new(30, 600),
            logger: AccessLogger::in_memory(),
            jobs: Arc::new(JobStore::new()),
        };
        let router = build_front_router(&rest_rec, ctx);

        for forbidden_path in ["/health", "/api/v1/status"] {
            let req = http::Request::builder()
                .method("GET")
                .uri(forbidden_path)
                .body(axum::body::Body::empty())?;
            let resp = router.clone().oneshot(req).await?;
            assert_eq!(resp.status(), http::StatusCode::NOT_FOUND);
        }
        Ok(())
    }

    #[tokio::test]
    async fn envelope_product_gateway_token_switch_latency_and_async_report()
    -> Result<(), Box<dyn std::error::Error>> {
        use std::collections::HashMap;
        use std::time::Instant;

        use x_upt_core::domain::{AppRecord, AppRegistry, GlobalSettings, LatencyPolicy};
        use x_upt_core::products::ProductStateRecord;

        let mut products = HashMap::new();
        products.insert(
            "30000105".to_string(),
            ProductStateRecord {
                product_id: "30000105".to_string(),
                enabled: true,
                latency: LatencyPolicy {
                    enabled: true,
                    min_ms: 25,
                    max_ms: 35,
                },
                deleted_builtins: Vec::new(),
                custom_samples: Vec::new(),
            },
        );
        products.insert(
            "30000162".to_string(),
            ProductStateRecord {
                product_id: "30000162".to_string(),
                enabled: true,
                latency: LatencyPolicy::default(),
                deleted_builtins: Vec::new(),
                custom_samples: Vec::new(),
            },
        );
        let snap = RuntimeSnapshotData {
            settings: GlobalSettings {
                latency_min_ms: 0,
                latency_max_ms: 0,
                ..GlobalSettings::default()
            },
            apps: AppRegistry::from_records(vec![AppRecord {
                client_id: "test_app".into(),
                client_secret: "secret_12345".into(),
                name: "Test".into(),
                rsa_public_pem: None,
                methods: Vec::new(),
                created_at: "2026-01-01T00:00:00Z".into(),
            }]),
            products,
            ..RuntimeSnapshotData::default()
        };

        let tp_rec = FrontRecord::default_for(FrontName::EnvelopeTokenPlain);
        let ctx = FrontCtx {
            front: FrontName::EnvelopeTokenPlain,
            port: tp_rec.port,
            runtime: SharedRuntime::new(snap),
            sec: FrontSecurityState::new(30, 600),
            logger: AccessLogger::in_memory(),
            jobs: Arc::new(JobStore::new()),
        };
        let router = build_front_router(&tp_rec, ctx);

        // 1. Exchange token via getToken.do
        let tok_req = http::Request::builder()
            .method("GET")
            .uri("/getToken.do?appId=test_app&appSecret=secret_12345")
            .body(axum::body::Body::empty())?;
        let tok_resp = router.clone().oneshot(tok_req).await?;
        let tok_bytes = axum::body::to_bytes(tok_resp.into_body(), 65536).await?;
        let tok_json: serde_json::Value = serde_json::from_slice(&tok_bytes)?;
        assert_eq!(
            tok_json.get("code").and_then(serde_json::Value::as_i64),
            Some(2000)
        );
        let token = tok_json
            .get("token")
            .and_then(serde_json::Value::as_str)
            .ok_or("missing token")?;

        // 2. Call enabled product 30000105 and verify per-interface latency >= 20ms
        let t0 = Instant::now();
        let call_req = http::Request::builder()
            .method("POST")
            .uri("/route.do")
            .header("token", token)
            .header("content-type", "application/json")
            .body(axum::body::Body::from(
                r#"{"productId":"30000105","accessId":"a1","customBody":{"license":"京XM0101","licenseType":"02"}}"#,
            ))?;
        let call_resp = router.clone().oneshot(call_req).await?;
        assert!(t0.elapsed().as_millis() >= 20);
        let call_bytes = axum::body::to_bytes(call_resp.into_body(), 65536).await?;
        let call_json: serde_json::Value = serde_json::from_slice(&call_bytes)?;
        assert_eq!(
            call_json
                .get("resultCode")
                .and_then(serde_json::Value::as_i64),
            Some(1000)
        );

        // 3. Call disabled product 30000101 -> 9960
        let off_req = http::Request::builder()
            .method("POST")
            .uri("/route.do")
            .header("token", token)
            .header("content-type", "application/json")
            .body(axum::body::Body::from(
                r#"{"productId":"30000101","accessId":"a2","customBody":{"vin":"L9ZAB12C4M0100001"}}"#,
            ))?;
        let off_resp = router.clone().oneshot(off_req).await?;
        let off_bytes = axum::body::to_bytes(off_resp.into_body(), 65536).await?;
        let off_json: serde_json::Value = serde_json::from_slice(&off_bytes)?;
        assert_eq!(
            off_json
                .get("resultCode")
                .and_then(serde_json::Value::as_i64),
            Some(9960)
        );

        // 4. Async report submit (30000162) + poll (30000302) + PDF download
        let async_req = http::Request::builder()
            .method("POST")
            .uri("/route.do")
            .header("token", token)
            .header("content-type", "application/json")
            .body(axum::body::Body::from(
                r#"{"productId":"30000162","accessId":"async_01","customBody":{"vin":"L9ZAB12C4M0100001","style":"COMPLETE","adapt":"PC","photos":[{"type":"1","url":"https://mock-assets.invalid/v/1.jpg"},{"type":"3","url":"https://mock-assets.invalid/v/3.jpg"}]}}"#,
            ))?;
        let async_resp = router.clone().oneshot(async_req).await?;
        let async_bytes = axum::body::to_bytes(async_resp.into_body(), 65536).await?;
        let async_json: serde_json::Value = serde_json::from_slice(&async_bytes)?;
        assert_eq!(
            async_json
                .get("resultBody")
                .and_then(serde_json::Value::as_str),
            Some("查询成功")
        );

        let poll_req = http::Request::builder()
            .method("POST")
            .uri("/route.do")
            .header("token", token)
            .header("content-type", "application/json")
            .body(axum::body::Body::from(
                r#"{"productId":"30000302","accessId":"async_01","customBody":{"accessId":"async_01"}}"#,
            ))?;
        let poll_resp = router.clone().oneshot(poll_req).await?;
        let poll_bytes = axum::body::to_bytes(poll_resp.into_body(), 65536).await?;
        let poll_json: serde_json::Value = serde_json::from_slice(&poll_bytes)?;
        assert!(
            poll_json
                .get("resultBody")
                .and_then(|v| v.get("url"))
                .is_some()
        );

        let pdf_req = http::Request::builder()
            .method("GET")
            .uri("/files/reports/demo.pdf")
            .body(axum::body::Body::empty())?;
        let pdf_resp = router.oneshot(pdf_req).await?;
        assert_eq!(pdf_resp.status(), http::StatusCode::OK);
        Ok(())
    }
}
