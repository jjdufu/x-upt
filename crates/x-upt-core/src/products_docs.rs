//! Structured documentation generator for all 64 simulated business product interfaces.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::{Value, json};

use crate::domain::FrontRecord;
use crate::products::{
    ProductCategory, ProductSpec, ProductStateRecord, all_product_specs, generate_product_sample,
};
use crate::products_docs_data::PRODUCT_DOC_SPECS;

pub(crate) struct RawFieldSpec {
    pub(crate) name: &'static str,
    pub(crate) required: bool,
    pub(crate) field_type: &'static str,
    pub(crate) description: &'static str,
}

pub(crate) struct RawProductDocSpec {
    pub(crate) product_id: &'static str,
    pub(crate) sample_custom_body_json: &'static str,
    pub(crate) request_fields: &'static [RawFieldSpec],
    pub(crate) response_fields: &'static [RawFieldSpec],
}

/// Single request or response parameter specification row for WebUI documentation tables.
#[derive(Debug, Clone, Serialize)]
pub struct ProductFieldDoc {
    /// Field key name.
    pub name: String,
    /// Whether this field is mandatory.
    pub required: bool,
    /// Data type label (`String`, `int`, `Array`, `Object`).
    pub field_type: String,
    /// Chinese field description.
    pub description: String,
}

/// Gateway or business status code documentation row.
#[derive(Debug, Clone, Serialize)]
pub struct ProductCodeDoc {
    /// Numeric or string code (`"2000"`, `"1000"`, `"9960"`, etc.).
    pub code: String,
    /// Meaning and trigger condition.
    pub description: String,
}

/// Complete live port-aware documentation view for one simulated business product interface.
#[derive(Debug, Clone, Serialize)]
pub struct ProductDocView {
    /// Canonical 8-digit `productId`.
    pub product_id: String,
    /// Interface Chinese display name.
    pub name: String,
    /// Business category slug.
    pub category: ProductCategory,
    /// Business category Chinese label.
    pub category_label: String,
    /// Current switch state.
    pub enabled: bool,
    /// Current active sample count.
    pub sample_count: usize,
    /// Whether this product uses asynchronous callback/polling report mode.
    pub is_async: bool,
    /// HTTP verb (`"POST"`).
    pub method: String,
    /// Route path (`"/route.do"` or `"/zxIcInfoValidate"`).
    pub path: String,
    /// Concise functional summary.
    pub summary: String,
    /// Live token-exchange URL template.
    pub token_endpoint: String,
    /// Live business call URL.
    pub call_endpoint: String,
    /// `customBody` business input parameter table.
    pub request_fields: Vec<ProductFieldDoc>,
    /// `resultBody` business output parameter table.
    pub response_fields: Vec<ProductFieldDoc>,
    /// Gateway & business status code reference table.
    pub status_codes: Vec<ProductCodeDoc>,
    /// Pretty-printed JSON request payload example.
    pub request_example: String,
    /// Pretty-printed JSON response payload example.
    pub response_example: String,
    /// Multi-line runnable `curl` CLI example.
    pub curl_example: String,
}

/// Builds live port-aware embedded documentation for all 64 business product interfaces.
#[must_use]
pub fn build_product_docs(
    envelope_front: &FrontRecord,
    products_state: &HashMap<String, ProductStateRecord>,
) -> Vec<ProductDocView> {
    let scheme = if envelope_front.tls.enabled {
        "https"
    } else {
        "http"
    };
    let host_trimmed = envelope_front.host.trim();
    let host = if host_trimmed.is_empty() || host_trimmed == "0.0.0.0" || host_trimmed == "::" {
        "127.0.0.1"
    } else {
        host_trimmed
    };
    let base = format!("{scheme}://{host}:{}", envelope_front.port);

    all_product_specs()
        .iter()
        .map(|spec| build_one_product_doc(spec, &base, products_state.get(spec.product_id)))
        .collect()
}

fn build_one_product_doc(
    spec: &ProductSpec,
    base: &str,
    state: Option<&ProductStateRecord>,
) -> ProductDocView {
    let raw_doc = PRODUCT_DOC_SPECS
        .iter()
        .find(|d| d.product_id == spec.product_id);
    let sample_cb: Value = raw_doc
        .and_then(|d| serde_json::from_str(d.sample_custom_body_json).ok())
        .unwrap_or_else(|| json!({}));
    let cb_map = sample_cb.as_object().cloned().unwrap_or_default();

    let req_payload = json!({
        "productId": spec.product_id,
        "accessId": "req_20260001",
        "customBody": sample_cb,
    });
    let (res_code, sample_body) = generate_product_sample(spec, 0, &cb_map, base, "tx_demo_0001");
    let resp_payload = if spec.is_async {
        json!({
            "syncAccept": {
                "resultCode": 1000,
                "resultBody": "查询成功",
                "accessId": "req_20260001",
                "transationId": "tx_demo_0001"
            },
            "asyncCallbackOrPoll30000302": {
                "resultCode": res_code,
                "resultBody": sample_body,
                "accessId": "req_20260001",
                "transationId": "tx_demo_0001"
            }
        })
    } else {
        json!({
            "resultCode": res_code,
            "resultBody": sample_body,
            "accessId": "req_20260001",
            "transationId": "tx_demo_0001"
        })
    };

    let req_pretty = serde_json::to_string_pretty(&req_payload).unwrap_or_default();
    let resp_pretty = serde_json::to_string_pretty(&resp_payload).unwrap_or_default();
    let req_compact = serde_json::to_string(&req_payload).unwrap_or_default();
    let call_url = format!("{base}{}", spec.path);
    let token_url = format!("{base}/getToken.do?appId=<APP_ID>&appSecret=<APP_SECRET>");
    let curl_example = format!(
        "# 1. 获取网关访问令牌（有效期 30 分钟）\nTOKEN=$(curl -sS '{token_url}' | jq -r '.token')\n\n# 2. 调用 {name}（productId={pid}）\ncurl -X POST '{call_url}' \\\n  -H \"token: ${{TOKEN}}\" \\\n  -H 'Content-Type: application/json; charset=utf-8' \\\n  -d '{req_compact}'",
        name = spec.name,
        pid = spec.product_id
    );

    ProductDocView {
        product_id: spec.product_id.to_string(),
        name: spec.name.to_string(),
        category: spec.category,
        category_label: spec.category.label().to_string(),
        enabled: state.is_some_and(|s| s.enabled),
        sample_count: state.map_or(50, ProductStateRecord::active_sample_count),
        is_async: spec.is_async,
        method: "POST".to_string(),
        path: spec.path.to_string(),
        summary: build_summary_text(spec),
        token_endpoint: format!("GET {token_url}"),
        call_endpoint: format!("POST {call_url}"),
        request_fields: raw_doc.map_or_else(Vec::new, |d| map_fields(d.request_fields)),
        response_fields: raw_doc.map_or_else(Vec::new, |d| map_fields(d.response_fields)),
        status_codes: build_status_codes(spec),
        request_example: req_pretty,
        response_example: resp_pretty,
        curl_example,
    }
}

fn build_summary_text(spec: &ProductSpec) -> String {
    if spec.is_async {
        format!(
            "{}（{}）：先通过 GET /getToken.do 换取令牌，再向 POST {} 提交异步任务；支持传入 callbackUrl 接收回调推送，或调用 productId=30000302 轮询结果并通过 /files/reports/<transationId>.pdf 下载报告。",
            spec.name,
            spec.category.label(),
            spec.path
        )
    } else {
        format!(
            "{}（{}）：先通过 GET /getToken.do 换取令牌，再携带请求头 token 向 POST {} 发送 JSON 请求（productId={}），从当前配置的真实业务样本池中随机抽取响应并按单接口时延策略返回。",
            spec.name,
            spec.category.label(),
            spec.path,
            spec.product_id
        )
    }
}

fn map_fields(raw: &[RawFieldSpec]) -> Vec<ProductFieldDoc> {
    raw.iter()
        .map(|f| ProductFieldDoc {
            name: f.name.to_string(),
            required: f.required,
            field_type: f.field_type.to_string(),
            description: f.description.to_string(),
        })
        .collect()
}

fn build_status_codes(spec: &ProductSpec) -> Vec<ProductCodeDoc> {
    vec![
        ProductCodeDoc {
            code: "2000".to_string(),
            description: "换票成功（GET /getToken.do 返回有效 token）".to_string(),
        },
        ProductCodeDoc {
            code: "2002".to_string(),
            description: "换票失败：appId 或 appSecret 不正确".to_string(),
        },
        ProductCodeDoc {
            code: "2003".to_string(),
            description: "换票失败：当前未启用任何信封业务产品接口".to_string(),
        },
        ProductCodeDoc {
            code: spec.success_code.to_string(),
            description: "业务调用成功，返回模拟真实业务数据 resultBody".to_string(),
        },
        ProductCodeDoc {
            code: "9909".to_string(),
            description: "请求体 JSON 格式或参数类型错误".to_string(),
        },
        ProductCodeDoc {
            code: "9950 / 9951 / 9952".to_string(),
            description: "缺少必填顶层字段 productId / accessId / customBody".to_string(),
        },
        ProductCodeDoc {
            code: "9953 / 9954".to_string(),
            description: "HTTP 请求头缺少 token 或 token 已失效".to_string(),
        },
        ProductCodeDoc {
            code: "9960".to_string(),
            description: "当前 productId 独立开关处于停用状态".to_string(),
        },
    ]
}
