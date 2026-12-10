//! Simulated business envelope product catalog (64 interfaces across 6 categories, 50 samples each).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::LatencyPolicy;
use crate::products_enterprise::{build_async_report_sample, build_enterprise_sample};
use crate::products_identity::{build_identity_sample, build_location_sample};
use crate::products_vehicle::{build_insurance_sample, build_vehicle_sample};

/// Number of distinct realistic mock samples available per business product interface (`500`).
pub const SAMPLES_PER_PRODUCT: usize = 500;

/// Async report supplemental polling `productId` defined by the upstream specification.
pub const ASYNC_POLL_PRODUCT_ID: &str = "30000302";

/// Legacy alias `productId` for `车辆信息查询-V1` (`30000110`).
pub const LEGACY_VEHICLE_V1_PRODUCT_ID: &str = "30000296";

/// Six business domain categories grouping the 64 simulated envelope product interfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductCategory {
    /// Vehicle registration, maintenance, battery health, and valuation (17 interfaces).
    VehicleInfo,
    /// Insurance underwriting, policy consistency, claims, and anti-fraud (19 interfaces).
    InsuranceFraud,
    /// Personal identity, telecom 3-factor, and portrait comparison (11 interfaces).
    IdentityFace,
    /// Vehicle GPS trajectory, in-transit monitoring, and transport permits (7 interfaces).
    LocationTransport,
    /// Enterprise registration, 4-factor verification, and credit enforcement (7 interfaces).
    EnterpriseCredit,
    /// Asynchronous insurance report submission, callback push, and file download (3 interfaces).
    AsyncReport,
}

impl ProductCategory {
    /// Canonical snake_case identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::VehicleInfo => "vehicle_info",
            Self::InsuranceFraud => "insurance_fraud",
            Self::IdentityFace => "identity_face",
            Self::LocationTransport => "location_transport",
            Self::EnterpriseCredit => "enterprise_credit",
            Self::AsyncReport => "async_report",
        }
    }

    /// Concise Chinese category label for WebUI tabs and filters.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::VehicleInfo => "车辆基础与估值",
            Self::InsuranceFraud => "车险核保与反欺诈",
            Self::IdentityFace => "身份与人像核验",
            Self::LocationTransport => "定位轨迹与运政",
            Self::EnterpriseCredit => "企业工商与征信",
            Self::AsyncReport => "异步报告与下载",
        }
    }

    /// Parses a category from snake_case string.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "vehicle_info" => Some(Self::VehicleInfo),
            "insurance_fraud" => Some(Self::InsuranceFraud),
            "identity_face" => Some(Self::IdentityFace),
            "location_transport" => Some(Self::LocationTransport),
            "enterprise_credit" => Some(Self::EnterpriseCredit),
            "async_report" => Some(Self::AsyncReport),
            _ => None,
        }
    }
}

/// Static specification of one simulated upstream business product interface.
#[derive(Debug, Clone, Copy)]
pub struct ProductSpec {
    /// Canonical 8-digit `productId` string (`"30000101"`..=`"30000164"`).
    pub product_id: &'static str,
    /// Display name matching the interface specification.
    pub name: &'static str,
    /// Business domain category.
    pub category: ProductCategory,
    /// Canonical HTTP route path (`"/route.do"` or `"/zxIcInfoValidate"`).
    pub path: &'static str,
    /// Whether the interface initiates an asynchronous callback/report workflow.
    pub is_async: bool,
    /// Business `resultCode` returned on success (`1000`, `1143`, or `1174`).
    pub success_code: i32,
}

/// User-added custom response sample persisted in `SQLite` for a business product interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductCustomSample {
    /// Unique sample identifier (`UUIDv4` hex/string).
    pub id: String,
    /// Business `resultCode` returned when this sample is selected.
    pub result_code: i32,
    /// Simulated `resultBody` JSON value.
    pub result_body: Value,
    /// RFC 3339 creation timestamp.
    pub created_at: String,
}

/// Read-only view of one active preset or custom sample returned to the WebUI console.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductSampleView {
    /// Sample handle (`"builtin:0"`..`"builtin:499"` or `"custom:<id>"`).
    pub sample_id: String,
    /// `"builtin"` or `"custom"`.
    pub source: String,
    /// Business `resultCode`.
    pub result_code: i32,
    /// Simulated `resultBody` JSON value.
    pub result_body: Value,
    /// Synthetic contract-compliant `customBody` paired with this built-in sample (omitted for custom samples).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_custom_body: Option<serde_json::Map<String, Value>>,
}

/// Persisted switch, latency, and active sample overrides for a single business product interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductStateRecord {
    /// Canonical `productId`.
    pub product_id: String,
    /// Whether this product interface is enabled.
    pub enabled: bool,
    /// Independent random latency policy for this product interface.
    pub latency: LatencyPolicy,
    /// Built-in sample indices (`0..50`) hidden/deleted by the operator.
    #[serde(default)]
    pub deleted_builtins: Vec<usize>,
    /// Operator-added custom samples appended to the random pool.
    #[serde(default)]
    pub custom_samples: Vec<ProductCustomSample>,
}

impl ProductStateRecord {
    /// Total active samples available for random selection (`(50 - deleted_builtins) + custom_samples`).
    #[must_use]
    pub fn active_sample_count(&self) -> usize {
        let builtin_kept = (0..SAMPLES_PER_PRODUCT)
            .filter(|idx| !self.deleted_builtins.contains(idx))
            .count();
        builtin_kept.saturating_add(self.custom_samples.len())
    }
}

/// Full status view returned to the WebUI console for one business product interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductStatusView {
    /// Canonical `productId`.
    pub product_id: String,
    /// Interface display name.
    pub name: String,
    /// Category slug.
    pub category: ProductCategory,
    /// Category display label.
    pub category_label: String,
    /// HTTP route path.
    pub path: String,
    /// Whether this product triggers async report generation.
    pub is_async: bool,
    /// Business `resultCode` on success.
    pub success_code: i32,
    /// Persisted enabled switch state.
    pub enabled: bool,
    /// Independent random latency override configuration.
    pub latency: LatencyPolicy,
    /// Available realistic mock sample count (`500`).
    pub sample_count: usize,
}

const fn sp(
    product_id: &'static str,
    name: &'static str,
    category: ProductCategory,
    path: &'static str,
    is_async: bool,
    success_code: i32,
) -> ProductSpec {
    ProductSpec {
        product_id,
        name,
        category,
        path,
        is_async,
        success_code,
    }
}

const ALL_PRODUCTS: [ProductSpec; 64] = [
    // 1. VehicleInfo (17: 30000101..=30000117)
    sp(
        "30000101",
        "新车购置价",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000102",
        "电池健康档案",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000103",
        "维保里程查询",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000104",
        "营业车判定",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000105",
        "车五项查询",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000106",
        "车架号与车牌号是否一致",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000107",
        "车牌号归属地",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000108",
        "车辆信息(BX)",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000109",
        "车辆信息+保险信息",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000110",
        "车辆信息查询-V1",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000111",
        "车辆信息（新能源）",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000112",
        "车辆总价值",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000113",
        "车辆维修查询",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000114",
        "车辆过户次数查询",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000115",
        "车龄判定",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000116",
        "非营业车辆的风险价值",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000117",
        "额定载客人数判定",
        ProductCategory::VehicleInfo,
        "/route.do",
        false,
        1000,
    ),
    // 2. InsuranceFraud (19: 30000118..=30000136)
    sp(
        "30000118",
        "二手车报告-简版",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000119",
        "交强险有效性判定",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000120",
        "保单一致性校验服务（日期）",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000121",
        "保单一致性校验服务（机动车损失保险）",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000122",
        "保单一致性校验服务（机动车第三者责任保险）",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000123",
        "保单一致性校验服务（机动车车上人员责任保险-司机）",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000124",
        "保单一致性校验（机动车车上人员责任保险-乘客）",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000125",
        "保单号是否一致判定",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000126",
        "保单第一受益人判定",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000127",
        "保险信息",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000128",
        "反欺诈-车辆出险情况分布（区间模式）",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000129",
        "反欺诈风险识别数据服务-损失部位标志",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000130",
        "商业险有效性判定",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000131",
        "是否购买三者险",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000132",
        "是否购买盗抢险",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000133",
        "是否购买车损险",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000134",
        "被保险人证件号是否一致",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000135",
        "车辆出险次数查询",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000136",
        "车辆理赔情况查询",
        ProductCategory::InsuranceFraud,
        "/route.do",
        false,
        1000,
    ),
    // 3. IdentityFace (11: 30000137..=30000147)
    sp(
        "30000137",
        "人像比对（透传版）",
        ProductCategory::IdentityFace,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000138",
        "人像比对（DB原版-无分值）",
        ProductCategory::IdentityFace,
        "/route.do",
        false,
        1143,
    ),
    sp(
        "30000139",
        "人像比对（YS版-无分值）",
        ProductCategory::IdentityFace,
        "/route.do",
        false,
        1143,
    ),
    sp(
        "30000140",
        "人像比对（中心版）",
        ProductCategory::IdentityFace,
        "/route.do",
        false,
        1143,
    ),
    sp(
        "30000141",
        "身份证有效性核验",
        ProductCategory::IdentityFace,
        "/route.do",
        false,
        1174,
    ),
    sp(
        "30000142",
        "身份证简项接口规范（V1）",
        ProductCategory::IdentityFace,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000143",
        "身份证简项接口规范（V3）",
        ProductCategory::IdentityFace,
        "/route.do",
        false,
        1174,
    ),
    sp(
        "30000144",
        "车主姓名是否一致判定",
        ProductCategory::IdentityFace,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000145",
        "车主身份证号是否一致判定",
        ProductCategory::IdentityFace,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000146",
        "车辆一致性-三要素",
        ProductCategory::IdentityFace,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000147",
        "运营商三要素核验",
        ProductCategory::IdentityFace,
        "/route.do",
        false,
        1000,
    ),
    // 4. LocationTransport (7: 30000148..=30000154)
    sp(
        "30000148",
        "人员从业资格证查询",
        ProductCategory::LocationTransport,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000149",
        "车辆入网核验",
        ProductCategory::LocationTransport,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000150",
        "车辆历史轨迹",
        ProductCategory::LocationTransport,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000151",
        "车辆历史轨迹V2",
        ProductCategory::LocationTransport,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000152",
        "车辆在途管理",
        ProductCategory::LocationTransport,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000153",
        "车辆最新位置",
        ProductCategory::LocationTransport,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000154",
        "车辆运输许可证查询",
        ProductCategory::LocationTransport,
        "/route.do",
        false,
        1000,
    ),
    // 5. EnterpriseCredit (7: 30000155..=30000161)
    sp(
        "30000155",
        "企业信息查询",
        ProductCategory::EnterpriseCredit,
        "/zxIcInfoValidate",
        false,
        1000,
    ),
    sp(
        "30000156",
        "工商四要素核验",
        ProductCategory::EnterpriseCredit,
        "/zxIcInfoValidate",
        false,
        1000,
    ),
    sp(
        "30000157",
        "失信被执行人-个人",
        ProductCategory::EnterpriseCredit,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000158",
        "失信被执行人-企业",
        ProductCategory::EnterpriseCredit,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000159",
        "失信被执行人核验",
        ProductCategory::EnterpriseCredit,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000160",
        "客户名下车辆统计",
        ProductCategory::EnterpriseCredit,
        "/route.do",
        false,
        1000,
    ),
    sp(
        "30000161",
        "客户名下非营业车辆统计",
        ProductCategory::EnterpriseCredit,
        "/route.do",
        false,
        1000,
    ),
    // 6. AsyncReport (3: 30000162..=30000164)
    sp(
        "30000162",
        "二手车车辆保险信息（异步定制版）",
        ProductCategory::AsyncReport,
        "/route.do",
        true,
        1000,
    ),
    sp(
        "30000163",
        "二手车车辆保险信息（异步文件下载版）",
        ProductCategory::AsyncReport,
        "/route.do",
        true,
        1000,
    ),
    sp(
        "30000164",
        "车辆保险信息（异步简版）",
        ProductCategory::AsyncReport,
        "/route.do",
        true,
        1000,
    ),
];

/// Returns all 64 simulated business product specifications in canonical order.
#[must_use]
pub const fn all_product_specs() -> &'static [ProductSpec; 64] {
    &ALL_PRODUCTS
}

/// Resolves a `productId` (supporting legacy alias `"30000296"` -> `"30000110"`) to its [`ProductSpec`].
#[must_use]
pub fn find_product_spec(raw_id: &str) -> Option<&'static ProductSpec> {
    let trimmed = raw_id.trim();
    let canonical = if trimmed == LEGACY_VEHICLE_V1_PRODUCT_ID {
        "30000110"
    } else {
        trimmed
    };
    ALL_PRODUCTS.iter().find(|s| s.product_id == canonical)
}

/// Merges a [`ProductSpec`] with its persisted [`ProductStateRecord`] into a [`ProductStatusView`].
#[must_use]
pub fn to_product_view(
    spec: &ProductSpec,
    state: Option<&ProductStateRecord>,
) -> ProductStatusView {
    ProductStatusView {
        product_id: spec.product_id.to_string(),
        name: spec.name.to_string(),
        category: spec.category,
        category_label: spec.category.label().to_string(),
        path: spec.path.to_string(),
        is_async: spec.is_async,
        success_code: spec.success_code,
        enabled: state.is_some_and(|s| s.enabled),
        latency: state.map_or_else(LatencyPolicy::default, |s| s.latency),
        sample_count: state.map_or(SAMPLES_PER_PRODUCT, ProductStateRecord::active_sample_count),
    }
}

/// Builds the full list of active preset + custom samples for WebUI inspection and management.
#[must_use]
pub fn build_product_samples_view(
    spec: &ProductSpec,
    state: Option<&ProductStateRecord>,
    base_url: &str,
) -> Vec<ProductSampleView> {
    let deleted = state.map_or(&[][..], |s| s.deleted_builtins.as_slice());
    let mut out = Vec::with_capacity(SAMPLES_PER_PRODUCT);
    for idx in 0..SAMPLES_PER_PRODUCT {
        if deleted.contains(&idx) {
            continue;
        }
        let tx_demo = format!("tx_preset_{idx:03}");
        let req_cb = crate::synthetic::generate_product_custom_body(spec.product_id, idx);
        let (code, body) = generate_product_sample(spec, idx, &req_cb, base_url, &tx_demo);
        out.push(ProductSampleView {
            sample_id: format!("builtin:{idx}"),
            source: "builtin".to_string(),
            result_code: code,
            result_body: body,
            request_custom_body: Some(req_cb),
        });
    }
    if let Some(st) = state {
        for custom in &st.custom_samples {
            out.push(ProductSampleView {
                sample_id: format!("custom:{}", custom.id),
                source: "custom".to_string(),
                result_code: custom.result_code,
                result_body: custom.result_body.clone(),
                request_custom_body: None,
            });
        }
    }
    out
}

/// Picks one sample uniformly using `random_seed` across all active built-in and custom samples for `spec`.
#[must_use]
pub fn pick_active_product_sample(
    spec: &ProductSpec,
    state: Option<&ProductStateRecord>,
    random_seed: usize,
    custom_body: &serde_json::Map<String, Value>,
    base_url: &str,
    tx_id: &str,
) -> Option<(i32, Value)> {
    let deleted = state.map_or(&[][..], |s| s.deleted_builtins.as_slice());
    let customs = state.map_or(&[][..], |s| s.custom_samples.as_slice());
    let active_builtins: Vec<usize> = (0..SAMPLES_PER_PRODUCT)
        .filter(|i| !deleted.contains(i))
        .collect();
    let total = active_builtins.len().saturating_add(customs.len());
    if total == 0 {
        return None;
    }
    let pick_pos = random_seed % total;
    if let Some(&builtin_idx) = active_builtins.get(pick_pos) {
        return Some(generate_product_sample(
            spec,
            builtin_idx,
            custom_body,
            base_url,
            tx_id,
        ));
    }
    let custom_pos = pick_pos.saturating_sub(active_builtins.len());
    customs
        .get(custom_pos)
        .map(|c| (c.result_code, c.result_body.clone()))
}

/// Normalizes `customBody` from either a JSON object or a JSON-serialized string into an object map.
#[must_use]
pub fn normalize_custom_body(raw: &Value) -> Option<serde_json::Map<String, Value>> {
    match raw {
        Value::Object(map) => Some(map.clone()),
        Value::String(s) => serde_json::from_str::<Value>(s.trim())
            .ok()
            .and_then(|v| v.as_object().cloned()),
        _ => None,
    }
}

/// Generates one of the 50 realistic business `resultBody` samples (`idx` in `0..50`) for synchronous products,
/// or the asynchronous callback/report payload for async products (`30000162`..=`30000164`).
#[must_use]
pub fn generate_product_sample(
    spec: &ProductSpec,
    sample_idx: usize,
    custom_body: &serde_json::Map<String, Value>,
    base_url: &str,
    tx_id: &str,
) -> (i32, Value) {
    let idx = sample_idx % SAMPLES_PER_PRODUCT;
    let body = match spec.category {
        ProductCategory::VehicleInfo => build_vehicle_sample(spec.product_id, idx, custom_body),
        ProductCategory::InsuranceFraud => {
            build_insurance_sample(spec.product_id, idx, custom_body)
        }
        ProductCategory::IdentityFace => build_identity_sample(spec.product_id, idx, custom_body),
        ProductCategory::LocationTransport => {
            build_location_sample(spec.product_id, idx, custom_body)
        }
        ProductCategory::EnterpriseCredit => {
            build_enterprise_sample(spec.product_id, idx, custom_body)
        }
        ProductCategory::AsyncReport => {
            build_async_report_sample(spec.product_id, idx, custom_body, base_url, tx_id)
        }
    };
    (spec.success_code, body)
}

pub(crate) fn pick<T: Copy>(items: &[T], idx: usize, fallback: T) -> T {
    if items.is_empty() {
        return fallback;
    }
    items.get(idx % items.len()).copied().unwrap_or(fallback)
}

pub(crate) fn str_field<'a>(
    map: &'a serde_json::Map<String, Value>,
    keys: &[&str],
) -> Option<&'a str> {
    for k in keys {
        if let Some(s) = map.get(*k).and_then(Value::as_str) {
            let trimmed = s.trim();
            if !trimmed.is_empty() && !trimmed.contains('*') {
                return Some(trimmed);
            }
        }
    }
    None
}
