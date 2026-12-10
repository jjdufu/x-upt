//! Envelope business product gateway (`getToken.do`, `route.do`, `zxIcInfoValidate`, async reports & downloads).

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::response::{IntoResponse, Response};
use http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use rand::RngExt;
use serde_json::{Map, Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use url::Url;
use uuid::Uuid;
use x_upt_core::domain::secrets_equal;
use x_upt_core::products::{
    ASYNC_POLL_PRODUCT_ID, SAMPLES_PER_PRODUCT, find_product_spec, generate_product_sample,
    normalize_custom_body, pick_active_product_sample,
};
use x_upt_core::synthetic::validate_product_custom_body;
use x_upt_store::dto::RuntimeSnapshotData;

use crate::http_guard::{FrontCtx, attach_std_headers};
use crate::logger::{LogOutcome, ReqMeta, build_log_entry};
use crate::snapshot::simulate_for_custom_latency;

const MAX_CACHED_REPORTS: usize = 1000;

const MINIMAL_PDF: &[u8] = b"%PDF-1.4\n1 0 obj<< /Type /Catalog /Pages 2 0 R >>endobj\n2 0 obj<< /Type /Pages /Kids [3 0 R] /Count 1 >>endobj\n3 0 obj<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] >>endobj\nxref\n0 4\n0000000000 65535 f \n0000000009 00000 n \n0000000058 00000 n \n0000000115 00000 n \ntrailer<< /Size 4 /Root 1 0 R >>\nstartxref\n184\n%%EOF\n";

const MINIMAL_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x08, 0xD7, 0x63, 0xF8, 0xCF, 0xC0, 0x00,
    0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xDD, 0x8D, 0xB0, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E,
    0x44, 0xAE, 0x42, 0x60, 0x82,
];

#[derive(Debug, Default)]
struct ReportInner {
    by_access_id: HashMap<String, (String, Value)>,
    order: VecDeque<String>,
}

/// Bounded in-memory cache of generated asynchronous vehicle insurance reports for polling (`30000302`).
#[derive(Debug, Default)]
pub struct AsyncReportStore {
    inner: Mutex<ReportInner>,
}

impl AsyncReportStore {
    /// Stores `(transation_id, report_body)` indexed by caller `access_id`.
    pub fn insert(&self, access_id: String, tx_id: String, body: Value) {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        while guard.order.len() >= MAX_CACHED_REPORTS {
            let Some(oldest) = guard.order.pop_front() else {
                break;
            };
            guard.by_access_id.remove(&oldest);
        }
        guard.order.push_back(access_id.clone());
        guard.by_access_id.insert(access_id, (tx_id, body));
    }

    /// Retrieves a cached `(transation_id, report_body)` by `access_id`.
    #[must_use]
    pub fn get(&self, access_id: &str) -> Option<(String, Value)> {
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard.by_access_id.get(access_id).cloned()
    }
}

/// Checks whether `(method, path)` targets one of the business product gateway endpoints.
#[must_use]
pub fn is_product_gateway_route(method: &Method, path: &str) -> bool {
    if *method == Method::GET {
        return matches!(
            path,
            "/getToken.do" | "/mrcp/getToken.do" | "/mrcp/gateway-ct/route/getToken.do"
        ) || path.starts_with("/files/reports/");
    }
    *method == Method::POST
        && matches!(
            path,
            "/route.do"
                | "/mrcp/route.do"
                | "/mrcp/gateway-ct/route/route.do"
                | "/zxIcInfoValidate"
                | "/mrcp/zxIcInfoValidate"
        )
}

/// Inbound HTTP envelope tuple forwarded to [`handle_product_gateway`].
pub struct GatewayHttpReq<'a> {
    /// HTTP verb.
    pub method: &'a Method,
    /// Request path.
    pub path: &'a str,
    /// Raw query string.
    pub raw_query: Option<&'a str>,
    /// Request headers.
    pub headers: &'a HeaderMap,
    /// Request body bytes.
    pub body: &'a [u8],
}

/// Dispatches `getToken.do`, `route.do`, `zxIcInfoValidate`, and `/files/reports/*` on `envelope_token_plain`.
pub async fn handle_product_gateway(
    ctx: &FrontCtx,
    snap: &RuntimeSnapshotData,
    req: GatewayHttpReq<'_>,
) -> Response {
    let meta = ReqMeta::from_http(
        req.method.as_str(),
        req.path,
        req.raw_query,
        req.headers,
        None,
        Some(req.body.len()),
    );
    let req_id = meta.request_id.clone();

    if *req.method == Method::GET && req.path.starts_with("/files/reports/") {
        return serve_report_file(ctx, meta, &req_id, req.path);
    }
    if *req.method == Method::GET {
        return handle_get_token_do(ctx, snap, meta, &req_id, req.raw_query).await;
    }
    handle_product_call(ctx, snap, meta, &req_id, req.path, req.headers, req.body).await
}

fn serve_report_file(ctx: &FrontCtx, meta: ReqMeta, req_id: &str, path: &str) -> Response {
    let (ct, payload) = if std::path::Path::new(path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
    {
        ("image/png", MINIMAL_PNG)
    } else {
        ("application/pdf", MINIMAL_PDF)
    };
    let mut resp = (StatusCode::OK, [(header::CONTENT_TYPE, ct)], payload).into_response();
    attach_std_headers(&mut resp, req_id, None);
    ctx.logger.record(build_log_entry(
        ctx.front,
        ctx.port,
        meta,
        LogOutcome {
            status: 200,
            bytes_out: Some(payload.len()),
            rpc: Some("report_download".to_string()),
            ..LogOutcome::default()
        },
    ));
    resp
}

async fn handle_get_token_do(
    ctx: &FrontCtx,
    snap: &RuntimeSnapshotData,
    meta: ReqMeta,
    req_id: &str,
    raw_query: Option<&str>,
) -> Response {
    let lat_ms = simulate_for_custom_latency(snap, ctx.front, None).await;
    let mut app_id = String::new();
    let mut app_secret = String::new();
    for (k, v) in url::form_urlencoded::parse(raw_query.unwrap_or("").as_bytes()) {
        match k.as_ref() {
            "appId" | "app_id" => app_id = v.into_owned(),
            "appSecret" | "app_secret" => app_secret = v.into_owned(),
            _ => {}
        }
    }

    let Some(app) = snap
        .apps
        .get(&app_id)
        .filter(|a| secrets_equal(&a.client_secret, &app_secret))
    else {
        return json_reply(
            ctx,
            meta,
            req_id,
            json!({ "code": 2002, "message": "appid或者appsecret不正确", "token": Value::Null }),
            ReplyLogMeta {
                lat_ms,
                core_ms: 0,
                client_id: None,
                rpc: Some("getToken.do"),
                err: Some("bad_credential"),
                code: json!(2002),
            },
            Value::Null,
        );
    };

    if !snap.products.values().any(|p| p.enabled) {
        return json_reply(
            ctx,
            meta,
            req_id,
            json!({ "code": 2003, "message": "此客户没有购买产品", "token": Value::Null }),
            ReplyLogMeta {
                lat_ms,
                core_ms: 0,
                client_id: Some(&app.client_id),
                rpc: Some("getToken.do"),
                err: Some("no_enabled_product"),
                code: json!(2003),
            },
            Value::Null,
        );
    }

    let (tok, _) = ctx.sec.envelope_tokens.issue();
    json_reply(
        ctx,
        meta,
        req_id,
        json!({ "code": 2000, "message": Value::Null, "token": tok }),
        ReplyLogMeta {
            lat_ms,
            core_ms: 0,
            client_id: Some(&app.client_id),
            rpc: Some("getToken.do"),
            err: None,
            code: json!(2000),
        },
        json!({ "appId": app.client_id }),
    )
}

async fn handle_product_call(
    ctx: &FrontCtx,
    snap: &RuntimeSnapshotData,
    meta: ReqMeta,
    req_id: &str,
    path: &str,
    headers: &HeaderMap,
    body: &[u8],
) -> Response {
    let tx_id = make_tx_id();
    let raw_in: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
    let access_id = extract_str_or_num(&raw_in, "accessId").unwrap_or_default();

    let Some(tok) = headers
        .get("token")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return product_err(
            ctx,
            meta,
            req_id,
            (9953, "token值不存在"),
            (&access_id, &tx_id),
            raw_in,
        );
    };
    if !ctx.sec.envelope_tokens.contains(tok) {
        return product_err(
            ctx,
            meta,
            req_id,
            (9954, "token不正确"),
            (&access_id, &tx_id),
            raw_in,
        );
    }
    let Some(obj) = raw_in.as_object() else {
        return product_err(
            ctx,
            meta,
            req_id,
            (9909, "参数错误"),
            (&access_id, &tx_id),
            raw_in,
        );
    };
    if access_id.is_empty() {
        return product_err(
            ctx,
            meta,
            req_id,
            (9951, "accessId值不存在"),
            ("", &tx_id),
            raw_in,
        );
    }
    let Some(product_id) = extract_str_or_num(&raw_in, "productId") else {
        return product_err(
            ctx,
            meta,
            req_id,
            (9950, "产品标识不存在"),
            (&access_id, &tx_id),
            raw_in,
        );
    };
    let Some(cb_raw) = obj.get("customBody") else {
        return product_err(
            ctx,
            meta,
            req_id,
            (9952, "customBody值不存在"),
            (&access_id, &tx_id),
            raw_in,
        );
    };
    let Some(custom_map) = normalize_custom_body(cb_raw) else {
        return product_err(
            ctx,
            meta,
            req_id,
            (9909, "参数错误"),
            (&access_id, &tx_id),
            raw_in,
        );
    };

    if product_id == ASYNC_POLL_PRODUCT_ID {
        return serve_async_poll(
            ctx,
            snap,
            meta,
            req_id,
            (&access_id, &tx_id),
            &custom_map,
            raw_in,
        )
        .await;
    }

    let call = ProductCallCtx {
        path,
        product_id: &product_id,
        access_id: &access_id,
        tx_id: &tx_id,
        custom_map,
        raw_in,
    };
    dispatch_registered_product(ctx, snap, meta, req_id, call).await
}

struct ProductCallCtx<'a> {
    path: &'a str,
    product_id: &'a str,
    access_id: &'a str,
    tx_id: &'a str,
    custom_map: Map<String, Value>,
    raw_in: Value,
}

async fn dispatch_registered_product(
    ctx: &FrontCtx,
    snap: &RuntimeSnapshotData,
    meta: ReqMeta,
    req_id: &str,
    call: ProductCallCtx<'_>,
) -> Response {
    let Some(spec) = find_product_spec(call.product_id) else {
        return product_err(
            ctx,
            meta,
            req_id,
            (9959, "产品不存在"),
            (call.access_id, call.tx_id),
            call.raw_in,
        );
    };
    if call.path.ends_with("zxIcInfoValidate") && spec.path != "/zxIcInfoValidate" {
        return product_err(
            ctx,
            meta,
            req_id,
            (9955, "没有对应接口"),
            (call.access_id, call.tx_id),
            call.raw_in,
        );
    }
    let prod_state = snap.products.get(spec.product_id);
    if !prod_state.is_some_and(|p| p.enabled) {
        return product_err(
            ctx,
            meta,
            req_id,
            (9960, "产品状态不正确"),
            (call.access_id, call.tx_id),
            call.raw_in,
        );
    }
    if let Err(reason) = validate_product_custom_body(spec.product_id, &call.custom_map) {
        return product_err(
            ctx,
            meta,
            req_id,
            (9909, &format!("参数错误: {reason}")),
            (call.access_id, call.tx_id),
            call.raw_in,
        );
    }

    let item_lat = prod_state.map(|p| p.latency);
    let lat_ms = simulate_for_custom_latency(snap, ctx.front, item_lat).await;

    let t_core = Instant::now();
    let rand_seed: usize = rand::rng().random_range(0..1_000_000);
    let base_url = front_base_url(snap, ctx);
    let (code, sample_body) = pick_active_product_sample(
        spec,
        prod_state,
        rand_seed,
        &call.custom_map,
        &base_url,
        call.tx_id,
    )
    .unwrap_or_else(|| {
        generate_product_sample(
            spec,
            rand_seed % SAMPLES_PER_PRODUCT,
            &call.custom_map,
            &base_url,
            call.tx_id,
        )
    });

    let out_body = if spec.is_async {
        ctx.sec.async_reports.insert(
            call.access_id.to_string(),
            call.tx_id.to_string(),
            sample_body.clone(),
        );
        if let Some(cb_url) = call
            .custom_map
            .get("callbackUrl")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|u| !u.is_empty())
        {
            spawn_callback_push(cb_url.to_string(), call.access_id, call.tx_id, sample_body);
        }
        json!("查询成功")
    } else {
        sample_body
    };
    let core_ms = u64::try_from(t_core.elapsed().as_millis()).unwrap_or(0);

    let out = json!({
        "resultCode": code,
        "resultBody": out_body,
        "accessId": call.access_id,
        "transationId": call.tx_id,
    });
    json_reply(
        ctx,
        meta,
        req_id,
        out,
        ReplyLogMeta {
            lat_ms,
            core_ms,
            client_id: None,
            rpc: Some(spec.product_id),
            err: None,
            code: json!(code),
        },
        call.raw_in,
    )
}

async fn serve_async_poll(
    ctx: &FrontCtx,
    snap: &RuntimeSnapshotData,
    meta: ReqMeta,
    req_id: &str,
    ids: (&str, &str),
    custom_map: &Map<String, Value>,
    raw_in: Value,
) -> Response {
    let (access_id, tx_id) = ids;
    let lat_ms = simulate_for_custom_latency(snap, ctx.front, None).await;
    let target_aid = custom_map
        .get("accessId")
        .and_then(Value::as_str)
        .unwrap_or(access_id);
    let (final_tx, body) = ctx.sec.async_reports.get(target_aid).unwrap_or_else(|| {
        let base = front_base_url(snap, ctx);
        if let Some(spec) = find_product_spec("30000162") {
            let idx = rand::rng().random_range(0..SAMPLES_PER_PRODUCT);
            let (_, sample) = generate_product_sample(spec, idx, custom_map, &base, tx_id);
            (tx_id.to_string(), sample)
        } else {
            (tx_id.to_string(), json!({}))
        }
    });
    let out = json!({
        "resultCode": 1000,
        "resultBody": body,
        "accessId": access_id,
        "transationId": final_tx,
    });
    json_reply(
        ctx,
        meta,
        req_id,
        out,
        ReplyLogMeta {
            lat_ms,
            core_ms: 0,
            client_id: None,
            rpc: Some(ASYNC_POLL_PRODUCT_ID),
            err: None,
            code: json!(1000),
        },
        raw_in,
    )
}

fn spawn_callback_push(cb_url: String, access_id: &str, tx_id: &str, report: Value) {
    let payload = json!({
        "accessId": access_id,
        "resultCode": 1000,
        "resultBody": report,
        "transationId": tx_id,
    })
    .to_string();
    tokio::spawn(async move {
        let Ok(parsed) = Url::parse(&cb_url) else {
            return;
        };
        if parsed.scheme() != "http" {
            return;
        }
        let Some(host) = parsed.host_str() else {
            return;
        };
        let port = parsed.port_or_known_default().unwrap_or(80);
        let path_q = match parsed.query() {
            Some(q) => format!("{}?{q}", parsed.path()),
            None => parsed.path().to_string(),
        };
        let addr = format!("{host}:{port}");
        let Ok(Ok(mut stream)) =
            tokio::time::timeout(Duration::from_secs(3), TcpStream::connect(&addr)).await
        else {
            return;
        };
        let http_req = format!(
            "POST {path_q} HTTP/1.1\r\nHost: {host}:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
            payload.len()
        );
        if stream.write_all(http_req.as_bytes()).await.is_ok() {
            let mut sink = [0u8; 256];
            drop(tokio::time::timeout(Duration::from_secs(2), stream.read(&mut sink)).await);
        }
    });
}

struct ReplyLogMeta<'a> {
    lat_ms: u64,
    core_ms: u64,
    client_id: Option<&'a str>,
    rpc: Option<&'a str>,
    err: Option<&'a str>,
    code: Value,
}

fn json_reply(
    ctx: &FrontCtx,
    meta: ReqMeta,
    req_id: &str,
    out: Value,
    log_meta: ReplyLogMeta<'_>,
    raw_in: Value,
) -> Response {
    let bytes = serde_json::to_vec(&out).unwrap_or_default();
    let mut resp = StatusCode::OK.into_response();
    *resp.body_mut() = axum::body::Body::from(bytes.clone());
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=utf-8"),
    );
    attach_std_headers(&mut resp, req_id, None);
    ctx.logger.record(build_log_entry(
        ctx.front,
        ctx.port,
        meta,
        LogOutcome {
            status: 200,
            code: Some(log_meta.code),
            duration_core: Some(log_meta.core_ms),
            duration_latency: Some(log_meta.lat_ms),
            client_id: log_meta.client_id.map(ToString::to_string),
            bytes_out: Some(bytes.len()),
            auth: Some("envelope_token".to_string()),
            rpc: log_meta.rpc.map(ToString::to_string),
            error: log_meta.err.map(ToString::to_string),
            error_kind: log_meta.err.map(ToString::to_string),
            input: raw_in,
            out,
            ..LogOutcome::default()
        },
    ));
    resp
}

fn product_err(
    ctx: &FrontCtx,
    meta: ReqMeta,
    req_id: &str,
    err: (i32, &str),
    ids: (&str, &str),
    raw_in: Value,
) -> Response {
    let (code, msg) = err;
    let (access_id, tx_id) = ids;
    let out = json!({
        "resultCode": code,
        "resultBody": msg,
        "accessId": access_id,
        "transationId": tx_id,
    });
    json_reply(
        ctx,
        meta,
        req_id,
        out,
        ReplyLogMeta {
            lat_ms: 0,
            core_ms: 0,
            client_id: None,
            rpc: None,
            err: Some(msg),
            code: json!(code),
        },
        raw_in,
    )
}

fn extract_str_or_num(val: &Value, key: &str) -> Option<String> {
    match val.get(key)? {
        Value::String(s) => {
            let t = s.trim();
            (!t.is_empty()).then(|| t.to_string())
        }
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn make_tx_id() -> String {
    let simple = Uuid::new_v4().simple().to_string();
    simple.get(..16).unwrap_or(&simple).to_string()
}

fn front_base_url(snap: &RuntimeSnapshotData, ctx: &FrontCtx) -> String {
    let (scheme, host) = snap
        .fronts
        .get(&ctx.front)
        .map_or(("http", "127.0.0.1"), |f| {
            let sc = if f.tls.enabled { "https" } else { "http" };
            let h = f.host.trim();
            let disp = if h.is_empty() || h == "0.0.0.0" || h == "::" {
                "127.0.0.1"
            } else {
                h
            };
            (sc, disp)
        });
    format!("{scheme}://{host}:{}", ctx.port)
}
