//! Format-preserving, asterisk-free synthetic business identifiers, 500-item realistic request
//! generators, and strict `customBody` contract validators for all 64 business products.
//!
//! All generated identifiers strictly use non-allocated / reserved virtual prefixes so they can
//! never collide with real individuals, vehicles, or enterprises while passing standard checksum
//! and format validators without `*` masking.

use base64::Engine;
use image::RgbImage;
use image::codecs::jpeg::JpegEncoder;
use serde_json::{Map, Value, json};

use crate::imgs::load_image_bytes;
use crate::products_docs_data::PRODUCT_DOC_SPECS;

const VIRTUAL_REGIONS: [&str; 6] = ["990101", "990102", "990201", "880101", "880102", "880201"];
const VIRTUAL_MOBILE_PREFIXES: [&str; 4] = ["142", "143", "154", "160"];
const VIRTUAL_WMI: [&str; 4] = ["L9Z", "L0X", "L9X", "Z9X"];
const VIRTUAL_PLATE_PREFIXES: [&str; 8] = ["京X", "沪X", "浙X", "苏Y", "鲁X", "粤X", "川X", "鄂X"];
const VIN_CHARS: &[u8] = b"0123456789ABCDEFGHJKLMNPRSTUVWXYZ";
const USCC_CHARS: &[u8] = b"0123456789ABCDEFGHJKLMNPQRTUWXY";
const VIN_YEARS: &[u8] = b"KLMNPRST";

const SURNAMES: [&str; 32] = [
    "林", "沈", "周", "陆", "顾", "苏", "江", "许", "程", "宋", "韩", "唐", "谢", "梁", "魏", "秦",
    "姜", "崔", "石", "姚", "潘", "袁", "叶", "傅", "丁", "任", "卢", "蔡", "田", "董", "杜", "夏",
];
const GIVEN_FIRST: [&str; 24] = [
    "栖", "景", "清", "明", "知", "云", "远", "安", "泽", "书", "沐", "星", "致", "嘉", "承", "慕",
    "言", "若", "怀", "予", "朗", "熙", "辰", "弈",
];
const GIVEN_SECOND: [&str; 20] = [
    "梧", "行", "晏", "远", "珩", "舟", "澜", "川", "宁", "宇", "谦", "然", "尘", "阳", "铭", "峰",
    "泽", "凡", "序", "尧",
];
const COMPANY_BRANDS: [&str; 24] = [
    "星澜智联",
    "云屿数科",
    "清禾远通",
    "沧溟物联",
    "栖梧云网",
    "景行智造",
    "苍穹数链",
    "明渊航运",
    "青岚供应链",
    "浮光数据",
    "瀚海智运",
    "南星科技",
    "长风精密",
    "玄微算法",
    "北辰云储",
    "松涛物流",
    "临渊动力",
    "鹤鸣电子",
    "晨曦智行",
    "归帆贸易",
    "望舒信息",
    "凌云传感",
    "知行装备",
    "揽月能源",
];
const COMPANY_CITIES: [&str; 12] = [
    "星城", "云港", "清州", "澜海", "苍梧", "景安", "明川", "青岚", "南屿", "长宁", "北辰", "望舒",
];
const VEHICLE_BRANDS: [&str; 10] = [
    "星澜", "云屿", "清禾", "景行", "明川", "苍梧", "长风", "北辰", "凌云", "望舒",
];

const PLACEHOLDER_TOKENS: [&str; 5] = [
    "示例参数值",
    "<BASE64_PORTRAIT_JPEG>",
    "<BASE64>",
    "TODO",
    "PLACEHOLDER",
];

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn pick_str<'a>(items: &'a [&'a str], seed: u64, fallback: &'a str) -> &'a str {
    let len = u64::try_from(items.len()).unwrap_or(1);
    let idx = usize::try_from(seed % len).unwrap_or(0);
    items.get(idx).copied().unwrap_or(fallback)
}

fn pick_byte(bytes: &[u8], seed: u64, fallback: u8) -> u8 {
    let len = u64::try_from(bytes.len()).unwrap_or(1);
    let idx = usize::try_from(seed % len).unwrap_or(0);
    bytes.get(idx).copied().unwrap_or(fallback)
}

/// Generates an asterisk-free 18-digit synthetic ID card number using reserved virtual regions
/// (`99xxxx`/`88xxxx`) and a valid GB 11643 check digit.
#[must_use]
pub fn synthetic_id_card(idx: usize) -> String {
    let s = splitmix64(u64::try_from(idx).unwrap_or(0) ^ 0x1101);
    let region = pick_str(&VIRTUAL_REGIONS, s, "990101");
    let year = 1975 + (s >> 8) % 28;
    let month = 1 + (s >> 16) % 12;
    let day = 1 + (s >> 24) % 28;
    let seq = 100 + (s >> 32) % 899;
    let body = format!("{region}{year:04}{month:02}{day:02}{seq:03}");
    let check = gb11643_check_digit(&body);
    format!("{body}{check}")
}

fn gb11643_check_digit(body17: &str) -> char {
    const WEIGHTS: [u32; 17] = [7, 9, 10, 5, 8, 4, 2, 1, 6, 3, 7, 9, 10, 5, 8, 4, 2];
    const TABLE: [char; 11] = ['1', '0', 'X', '9', '8', '7', '6', '5', '4', '3', '2'];
    let mut sum = 0u32;
    for (ch, &w) in body17.chars().zip(WEIGHTS.iter()) {
        let digit = ch.to_digit(10).unwrap_or(0);
        sum += digit * w;
    }
    let pos = usize::try_from(sum % 11).unwrap_or(0);
    TABLE.get(pos).copied().unwrap_or('X')
}

/// Generates an asterisk-free 11-digit synthetic mobile number in unallocated reserved prefixes.
#[must_use]
pub fn synthetic_mobile(idx: usize) -> String {
    let s = splitmix64(u64::try_from(idx).unwrap_or(0) ^ 0x2202);
    let prefix = pick_str(&VIRTUAL_MOBILE_PREFIXES, s, "160");
    let tail = (s >> 8) % 100_000_000;
    format!("{prefix}{tail:08}")
}

/// Generates an asterisk-free 17-character synthetic VIN with an unregistered virtual WMI prefix
/// and a valid ISO 3779 check digit at position 9.
#[must_use]
pub fn synthetic_vin(idx: usize) -> String {
    let base = u64::try_from(idx).unwrap_or(0);
    let s1 = splitmix64(base ^ 0x3303);
    let s2 = splitmix64(base ^ 0x3304);
    let wmi = pick_str(&VIRTUAL_WMI, s1, "L9Z");
    let mut chars = [b'0'; 17];
    for (dst, &b) in chars.iter_mut().zip(wmi.as_bytes().iter()) {
        *dst = b;
    }
    for (offset, dst) in chars.iter_mut().skip(3).take(5).enumerate() {
        let shift = u32::try_from(offset * 8).unwrap_or(0);
        *dst = pick_byte(VIN_CHARS, s1.rotate_right(shift), b'A');
    }
    if let Some(year_slot) = chars.get_mut(9) {
        *year_slot = pick_byte(VIN_YEARS, s2, b'M');
    }
    if let Some(plant_slot) = chars.get_mut(10) {
        *plant_slot = pick_byte(VIN_CHARS, s2 >> 8, b'A');
    }
    let serial = format!("{:06}", 100_000 + (s2 >> 16) % 899_999);
    for (dst, &b) in chars.iter_mut().skip(11).zip(serial.as_bytes().iter()) {
        *dst = b;
    }
    let check = iso3779_check_digit(&chars);
    if let Some(check_slot) = chars.get_mut(8) {
        *check_slot = check;
    }
    String::from_utf8(chars.to_vec()).unwrap_or_else(|_| "L9ZAB12C4M0100001".to_string())
}

fn vin_transliterate(b: u8) -> u32 {
    match b {
        b'0'..=b'9' => u32::from(b - b'0'),
        b'A' | b'J' => 1,
        b'B' | b'K' | b'S' => 2,
        b'C' | b'L' | b'T' => 3,
        b'D' | b'M' | b'U' => 4,
        b'E' | b'N' | b'V' => 5,
        b'F' | b'W' => 6,
        b'G' | b'P' | b'X' => 7,
        b'H' | b'Y' => 8,
        b'R' | b'Z' => 9,
        _ => 0,
    }
}

fn iso3779_check_digit(chars: &[u8; 17]) -> u8 {
    const WEIGHTS: [u32; 17] = [8, 7, 6, 5, 4, 3, 2, 10, 0, 9, 8, 7, 6, 5, 4, 3, 2];
    let mut sum = 0u32;
    for (&c, &w) in chars.iter().zip(WEIGHTS.iter()) {
        sum += vin_transliterate(c) * w;
    }
    match sum % 11 {
        10 => b'X',
        rem => b'0' + u8::try_from(rem).unwrap_or(0),
    }
}

/// Generates an asterisk-free synthetic license plate using unallocated city letters (`京X`/`沪X`...).
#[must_use]
pub fn synthetic_plate(idx: usize, new_energy: bool) -> String {
    let s = splitmix64(u64::try_from(idx).unwrap_or(0) ^ 0x4404);
    let prefix = pick_str(&VIRTUAL_PLATE_PREFIXES, s, "京X");
    let c1 = char::from(pick_byte(b"ABCDEFGHJKLMNPQRSTUVWXYZ", s >> 8, b'M'));
    let num = (s >> 16) % 10_000;
    if new_energy {
        let ev = if (s >> 32).is_multiple_of(2) {
            'D'
        } else {
            'F'
        };
        format!("{prefix}{ev}{c1}{num:04}")
    } else {
        format!("{prefix}{c1}{num:04}")
    }
}

/// Generates an asterisk-free 18-character Unified Social Credit Code (GB 32100) using virtual region `990101`/`880101`.
#[must_use]
pub fn synthetic_credit_code(idx: usize) -> String {
    let base = u64::try_from(idx).unwrap_or(0);
    let s1 = splitmix64(base ^ 0x5505);
    let s2 = splitmix64(base ^ 0x5506);
    let region = pick_str(&VIRTUAL_REGIONS, s1, "990101");
    let mut code = Vec::with_capacity(18);
    code.extend_from_slice(b"91");
    code.extend_from_slice(region.as_bytes());
    code.extend_from_slice(b"MA");
    for i in 0..7u32 {
        code.push(pick_byte(USCC_CHARS, s2.rotate_right(i * 7), b'7'));
    }
    let check = gb32100_check_char(&code);
    code.push(check);
    String::from_utf8(code).unwrap_or_else(|_| "91990101MA7X00018E".to_string())
}

fn gb32100_check_char(prefix17: &[u8]) -> u8 {
    const WEIGHTS: [u32; 17] = [
        1, 3, 9, 27, 19, 26, 16, 17, 20, 29, 25, 13, 8, 24, 10, 30, 28,
    ];
    let mut sum = 0u32;
    for (&b, &w) in prefix17.iter().zip(WEIGHTS.iter()) {
        let val = USCC_CHARS
            .iter()
            .position(|&c| c == b)
            .and_then(|p| u32::try_from(p).ok())
            .unwrap_or(0);
        sum += val * w;
    }
    let rem = (31 - (sum % 31)) % 31;
    let pos = usize::try_from(rem).unwrap_or(0);
    USCC_CHARS.get(pos).copied().unwrap_or(b'0')
}

/// Generates an asterisk-free synthetic personal name.
#[must_use]
pub fn synthetic_person_name(idx: usize) -> String {
    let s = splitmix64(u64::try_from(idx).unwrap_or(0) ^ 0x6606);
    let sn = pick_str(&SURNAMES, s, "林");
    let g1 = pick_str(&GIVEN_FIRST, s >> 8, "栖");
    let g2 = pick_str(&GIVEN_SECOND, s >> 16, "梧");
    format!("{sn}{g1}{g2}")
}

/// Generates an asterisk-free synthetic enterprise name.
#[must_use]
pub fn synthetic_company_name(idx: usize) -> String {
    let s = splitmix64(u64::try_from(idx).unwrap_or(0) ^ 0x7707);
    let city = pick_str(&COMPANY_CITIES, s, "星城");
    let brand = pick_str(&COMPANY_BRANDS, s >> 8, "星澜智联");
    let suffix = match (s >> 16) % 3 {
        0 => "有限公司",
        1 => "科技有限公司",
        _ => "股份有限公司",
    };
    format!("{city}{brand}{suffix}")
}

/// Generates an asterisk-free synthetic engine number.
#[must_use]
pub fn synthetic_engine_no(idx: usize) -> String {
    let s = splitmix64(u64::try_from(idx).unwrap_or(0) ^ 0x8808);
    let series = char::from(pick_byte(b"ABCDEFGHJKLMNPRSTUVWXYZ", s, b'E'));
    format!("SYN{series}{:07}", 1_000_000 + (s >> 8) % 8_999_999)
}

/// Generates an asterisk-free synthetic policy number.
#[must_use]
pub fn synthetic_policy_no(idx: usize) -> String {
    let s = splitmix64(u64::try_from(idx).unwrap_or(0) ^ 0x9909);
    format!("PDAA20269901{:010}", 100_000_000 + (s % 8_999_999_999))
}

/// Generates a synthetic date string (`YYYY-MM-DD`).
#[must_use]
pub fn synthetic_date(idx: usize, base_year: u64) -> String {
    let s = splitmix64(u64::try_from(idx).unwrap_or(0) ^ 0xAA0A);
    let year = base_year + (s % 4);
    let month = 1 + (s >> 8) % 12;
    let day = 1 + (s >> 16) % 28;
    format!("{year:04}-{month:02}-{day:02}")
}

/// Generates a synthetic compact date string (`YYYYMMDD`).
#[must_use]
pub fn synthetic_date_compact(idx: usize, base_year: u64) -> String {
    let s = splitmix64(u64::try_from(idx).unwrap_or(0) ^ 0xAA0B);
    let year = base_year + (s % 3);
    let month = 1 + (s >> 8) % 12;
    let day = 1 + (s >> 16) % 28;
    format!("{year:04}{month:02}{day:02}")
}

/// Generates a synthetic 32-char lowercase hex MD5-like vehicle ID.
#[must_use]
pub fn synthetic_md5_hex(idx: usize) -> String {
    let base = u64::try_from(idx).unwrap_or(0);
    let lo = splitmix64(base ^ 0xBB01);
    let hi = splitmix64(base ^ 0xBB02);
    format!("{hi:016x}{lo:016x}")
}

/// Generates a realistic 20–45 KiB vertical portrait JPEG (`240x320`) encoded as Base64 for face-compare samples.
#[must_use]
pub fn synthetic_portrait_jpeg_b64(idx: usize) -> String {
    let base = u64::try_from(idx).unwrap_or(0);
    let s = splitmix64(base ^ 0xCC01);
    let width: u32 = 240;
    let height: u32 = 320;
    let mut raw = Vec::with_capacity(240 * 320 * 3);
    let bg_r = 60 + i32::try_from(s & 0x5F).unwrap_or(0);
    let bg_g = 60 + i32::try_from((s >> 8) & 0x5F).unwrap_or(0);
    let bg_b = 70 + i32::try_from((s >> 16) & 0x5F).unwrap_or(0);
    let fg_r = 192 + i32::try_from((s >> 24) & 0x2F).unwrap_or(0);
    let fg_g = 148 + i32::try_from((s >> 32) & 0x2F).unwrap_or(0);
    let fg_b = 122 + i32::try_from((s >> 40) & 0x2F).unwrap_or(0);
    let cx = 100 + i32::try_from((s >> 48) % 40).unwrap_or(20);
    let cy = 110 + i32::try_from((s >> 52) % 30).unwrap_or(15);
    let mut rng = splitmix64(base ^ 0xCC02);

    for y in 0..320i32 {
        let dy = i64::from(y - cy);
        for x in 0..240i32 {
            let dx = i64::from(x - cx);
            let inside = dx * dx * 4_900 + dy * dy * 2_704 <= 2_704 * 4_900;
            let (r, g, b) = if inside {
                (fg_r, fg_g, fg_b)
            } else {
                (bg_r + (x / 8), bg_g + (y / 10), bg_b)
            };
            rng = rng
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let n1 = i32::try_from((rng >> 32) & 63).unwrap_or(0) - 31;
            let n2 = i32::try_from((rng >> 40) & 63).unwrap_or(0) - 31;
            let n3 = i32::try_from((rng >> 48) & 63).unwrap_or(0) - 31;
            raw.push(u8::try_from((r + n1).clamp(0, 255)).unwrap_or(0));
            raw.push(u8::try_from((g + n2).clamp(0, 255)).unwrap_or(0));
            raw.push(u8::try_from((b + n3).clamp(0, 255)).unwrap_or(0));
        }
    }
    let img =
        RgbImage::from_raw(width, height, raw).unwrap_or_else(|| RgbImage::new(width, height));
    let quality = u8::try_from(72 + (s % 20)).unwrap_or(82);
    let mut bytes = Vec::with_capacity(32 * 1024);
    let mut enc = JpegEncoder::new_with_quality(&mut bytes, quality);
    if enc.encode_image(&img).is_err() {
        return String::new();
    }
    base64::engine::general_purpose::STANDARD.encode(&bytes)
}

/// Generates one deterministic, asterisk-free, contract-compliant `customBody` object for `product_id` and `idx`.
#[must_use]
pub fn generate_product_custom_body(product_id: &str, idx: usize) -> Map<String, Value> {
    let mut map = Map::new();
    let new_energy = matches!(
        product_id,
        "30000103" | "30000112" | "30000116" | "30000117"
    );
    let plate = synthetic_plate(idx, new_energy);
    let vin = synthetic_vin(idx);
    let id_card = synthetic_id_card(idx);
    let mobile = synthetic_mobile(idx);
    let name = synthetic_person_name(idx);
    let company = synthetic_company_name(idx);
    let credit_code = synthetic_credit_code(idx);

    match product_id {
        // Vehicle info V1/V2 whose doc spec previously mixed output fields into request_fields.
        "30000110" | "30000111" => {
            map.insert("vin".to_string(), json!(vin));
            map.insert("license".to_string(), json!(plate));
            return map;
        }
        // Async vehicle reports with structured `photos` array.
        "30000162" | "30000163" => {
            map.insert("vin".to_string(), json!(vin));
            map.insert("style".to_string(), json!("COMPLETE"));
            map.insert("adapt".to_string(), json!("PC"));
            map.insert(
                "photos".to_string(),
                json!([
                    {"type": "1", "url": format!("https://mock-assets.invalid/vehicles/{vin}/license.jpg")},
                    {"type": "3", "url": format!("https://mock-assets.invalid/vehicles/{vin}/holder.jpg")}
                ]),
            );
            return map;
        }
        "30000164" => {
            map.insert("vin".to_string(), json!(vin));
            map.insert(
                "photos".to_string(),
                json!([
                    {"type": "1", "url": format!("https://mock-assets.invalid/vehicles/{vin}/license.jpg")},
                    {"type": "3", "url": format!("https://mock-assets.invalid/vehicles/{vin}/holder.jpg")},
                    {"type": "5", "url": format!("https://mock-assets.invalid/vehicles/{vin}/auth.jpg")}
                ]),
            );
            return map;
        }
        // Any-one-of products (`vin` / `plateNumber` / `idNum`).
        "30000101" => {
            map.insert("vin".to_string(), json!(vin));
            map.insert("plateNumber".to_string(), json!(plate));
            map.insert("licenseType".to_string(), json!("02"));
            return map;
        }
        // Face compare 4 products with real 20-80 KiB portrait JPEG Base64.
        "30000137" | "30000138" | "30000139" | "30000140" => {
            map.insert("name".to_string(), json!(name));
            map.insert("idCode".to_string(), json!(id_card));
            map.insert("photo".to_string(), json!(synthetic_portrait_jpeg_b64(idx)));
            return map;
        }
        _ => {}
    }

    let Some(doc) = PRODUCT_DOC_SPECS
        .iter()
        .find(|d| d.product_id == product_id)
    else {
        map.insert("vin".to_string(), json!(vin));
        return map;
    };

    let has_required = doc.request_fields.iter().any(|f| f.required);
    let ctx = SyntheticFieldCtx {
        idx,
        vin: &vin,
        plate: &plate,
        id_card: &id_card,
        mobile: &mobile,
        name: &name,
        company: &company,
        credit_code: &credit_code,
    };
    for field in doc.request_fields {
        if has_required && !field.required {
            continue;
        }
        let val = synthetic_field_value(field.name, field.description, &ctx);
        map.insert(field.name.to_string(), val);
    }

    if map.is_empty() {
        map.insert("vin".to_string(), json!(vin));
    }
    map
}

struct SyntheticFieldCtx<'a> {
    idx: usize,
    vin: &'a str,
    plate: &'a str,
    id_card: &'a str,
    mobile: &'a str,
    name: &'a str,
    company: &'a str,
    credit_code: &'a str,
}

fn synthetic_field_value(
    field_name: &str,
    description: &str,
    ctx: &SyntheticFieldCtx<'_>,
) -> Value {
    let idx = ctx.idx;
    let vin = ctx.vin;
    let plate = ctx.plate;
    let id_card = ctx.id_card;
    let mobile = ctx.mobile;
    let name = ctx.name;
    let company = ctx.company;
    let credit_code = ctx.credit_code;
    let s = splitmix64(u64::try_from(idx).unwrap_or(0) ^ 0xDD01);
    match field_name {
        "vin" | "vinNo" | "frameNo" => json!(vin),
        "license" | "plateNumber" | "plateNum" | "plateNo" | "vehicleNumber" | "carNo" => {
            json!(plate)
        }
        "vnos" => {
            let p2 = synthetic_plate(idx.wrapping_add(1), false);
            json!(format!("{plate}_2,{p2}_2"))
        }
        "licenseType" => json!(if s.is_multiple_of(5) { "52" } else { "02" }),
        "plateColor" => json!(format!("{}", 1 + (s % 3))),
        "idCode" | "idNum" | "idCard" | "identityCard" => json!(id_card),
        "name" | "firstBeneficiary" => json!(name),
        "mobile" | "phone" | "phoneNo" => json!(mobile),
        "companyName" => json!(company),
        "regNo" | "creditCode" | "uscc" => json!(credit_code),
        "key" => json!(company),
        "keyType" => json!("0"),
        "id" => json!(synthetic_md5_hex(idx)),
        "engineNo" => json!(synthetic_engine_no(idx)),
        "policyNumber" => json!(synthetic_policy_no(idx)),
        "batteryPackCode" => json!(format!(
            "031PE990101{:013}",
            100_000_000_000 + (s % 899_999_999_999)
        )),
        "mileage" => json!(format!("{}", 12_000 + (s % 140_000))),
        "insuredAmount" | "liabilityLimit" => json!(format!("{}.00", 100_000 + (s % 10) * 50_000)),
        "provinceCode" => json!("990000"),
        "dataState" => json!(if s.is_multiple_of(2) { "1" } else { "0" }),
        "useProperty" => json!("非营运"),
        "brand" => json!(pick_str(&VEHICLE_BRANDS, s, "星澜")),
        "licensePic" => json!(format!("https://mock-assets.invalid/licenses/{vin}.jpg")),
        "registerDate" | "issueDate" | "time" => json!(synthetic_date(idx, 2022)),
        "expireDate" => json!(synthetic_date_compact(idx, 2026)),
        "startTime" => {
            if description.contains("HH:mm:ss") {
                json!(format!("{} 08:00:00", synthetic_date(idx, 2026)))
            } else {
                json!(synthetic_date_compact(idx, 2022))
            }
        }
        "endTime" => {
            if description.contains("HH:mm:ss") {
                json!(format!("{} 18:30:00", synthetic_date(idx, 2026)))
            } else {
                json!(synthetic_date_compact(idx, 2032))
            }
        }
        "photo" => json!(synthetic_portrait_jpeg_b64(idx)),
        _ => json!(format!("SYN-{:04}", 1 + (idx % 9999))),
    }
}

/// Validates a business product `customBody` against the product's input contract and field formats.
///
/// # Errors
/// Returns a concise Chinese error description when required fields are missing, contain placeholders,
/// or fail format/image decoding validation.
pub fn validate_product_custom_body(
    product_id: &str,
    custom_body: &Map<String, Value>,
) -> Result<(), String> {
    if custom_body.is_empty() {
        return Err("customBody 不能为空对象".to_string());
    }

    // Reject placeholder tokens anywhere in top-level string fields.
    for (k, v) in custom_body {
        if let Some(s) = v.as_str() {
            let trimmed = s.trim();
            if PLACEHOLDER_TOKENS.iter().any(|tok| trimmed.contains(tok)) {
                return Err(format!("字段 {k} 不能使用占位符值"));
            }
        }
    }

    // Product-specific structural rules for special schemas.
    match product_id {
        "30000101" => {
            let has_any = ["vin", "plateNumber", "idNum"]
                .iter()
                .any(|k| non_empty_str(custom_body, k).is_some());
            if !has_any {
                return Err("vin、plateNumber、idNum 至少必填其一".to_string());
            }
        }
        "30000110" | "30000111" => {
            let has_any = ["vin", "license", "plateNumber"]
                .iter()
                .any(|k| non_empty_str(custom_body, k).is_some());
            if !has_any {
                return Err("vin 或 license 至少必填其一".to_string());
            }
        }
        "30000159" => {
            let has_id = non_empty_str(custom_body, "idCode").is_some();
            let has_key = non_empty_str(custom_body, "key").is_some();
            if !has_id && !has_key {
                return Err("idCode 与 key 至少必填其一".to_string());
            }
            if has_key && non_empty_str(custom_body, "keyType").is_none() {
                return Err("填写 key 时 keyType 必填".to_string());
            }
        }
        "30000162" | "30000163" | "30000164" => {
            if non_empty_str(custom_body, "vin").is_none() {
                return Err("缺少必填字段 vin".to_string());
            }
            let min_photos = if product_id == "30000164" { 3 } else { 2 };
            let Some(photos) = custom_body.get("photos").and_then(Value::as_array) else {
                return Err("缺少必填数组字段 photos".to_string());
            };
            if photos.len() < min_photos {
                return Err(format!("photos 至少需要 {min_photos} 张图片"));
            }
            for item in photos {
                let Some(obj) = item.as_object() else {
                    return Err("photos 元素必须为对象".to_string());
                };
                if non_empty_str(obj, "type").is_none() || non_empty_str(obj, "url").is_none() {
                    return Err("photos 元素必须包含非空 type 和 url".to_string());
                }
            }
        }
        _ => {
            if let Some(doc) = PRODUCT_DOC_SPECS
                .iter()
                .find(|d| d.product_id == product_id)
            {
                for field in doc.request_fields {
                    if !field.required {
                        continue;
                    }
                    if !has_non_empty_value(custom_body, field.name) {
                        return Err(format!("缺少必填字段 {}", field.name));
                    }
                }
            }
        }
    }

    // Format validation on present typed fields.
    for (k, v) in custom_body {
        let Some(raw) = v.as_str().map(str::trim).filter(|s| !s.is_empty()) else {
            continue;
        };
        validate_field_format(product_id, k, raw)?;
    }

    Ok(())
}

fn non_empty_str<'a>(map: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    map.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn has_non_empty_value(map: &Map<String, Value>, key: &str) -> bool {
    match map.get(key) {
        None | Some(Value::Null) => false,
        Some(Value::String(s)) => !s.trim().is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
        Some(Value::Bool(_) | Value::Number(_)) => true,
    }
}

fn validate_field_format(product_id: &str, key: &str, val: &str) -> Result<(), String> {
    match key {
        "vin" | "vinNo" | "frameNo" => {
            if !is_valid_vin(val) {
                return Err(format!("字段 {key} 必须为 17 位有效车架号(不含 I/O/Q)"));
            }
        }
        "idCode" | "idCard" | "identityCard" => {
            if !is_valid_id_card(val) {
                return Err(format!("字段 {key} 必须为 18 位有效身份证号"));
            }
        }
        "idNum" => {
            if !is_valid_id_card(val) && !is_valid_credit_code(val) {
                return Err("字段 idNum 必须为 18 位身份证号或统一社会信用代码".to_string());
            }
        }
        "mobile" | "phone" | "phoneNo" => {
            if !is_valid_mobile(val) {
                return Err(format!("字段 {key} 必须为 11 位有效手机号"));
            }
        }
        "regNo" | "creditCode" | "uscc" => {
            if !is_valid_credit_code(val) {
                return Err(format!("字段 {key} 必须为 18 位统一社会信用代码"));
            }
        }
        "plateNumber" | "plateNum" | "plateNo" | "vehicleNumber" | "carNo" => {
            if !is_valid_plate(val) {
                return Err(format!("字段 {key} 必须为 7-8 位有效车牌号"));
            }
        }
        "license" => {
            if !is_valid_plate(val) && !is_valid_vin(val) {
                return Err("字段 license 必须为有效车牌号或 17 位车架号".to_string());
            }
        }
        "vnos" => {
            for part in val.split(',') {
                let plate = part.split('_').next().unwrap_or("").trim();
                if !is_valid_plate(plate) {
                    return Err(format!("字段 vnos 包含非法车牌: {part}"));
                }
            }
        }
        "photo"
            if matches!(
                product_id,
                "30000137" | "30000138" | "30000139" | "30000140"
            ) =>
        {
            validate_portrait_photo(val)?;
        }
        _ => {}
    }
    Ok(())
}

fn validate_portrait_photo(raw: &str) -> Result<(), String> {
    let b64 = match raw.find("base64,") {
        Some(idx) => raw.get(idx + 7..).unwrap_or(""),
        None => raw,
    };
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .map_err(|_| "字段 photo 必须为合法 Base64 图片".to_string())?;
    if bytes.len() < 1024 || bytes.len() > 2 * 1024 * 1024 {
        return Err("字段 photo 解码后体积需在 1 KB 至 2 MB 之间".to_string());
    }
    load_image_bytes(&bytes)
        .map_err(|_| "字段 photo 必须为可解码的 JPEG/PNG/GIF 图片".to_string())?;
    Ok(())
}

/// Validates a 17-character VIN (ASCII alphanumeric, excluding `I`, `O`, `Q`).
#[must_use]
pub fn is_valid_vin(raw: &str) -> bool {
    raw.len() == 17
        && raw.bytes().all(|b| {
            let u = b.to_ascii_uppercase();
            u.is_ascii_alphanumeric() && !matches!(u, b'I' | b'O' | b'Q')
        })
}

/// Validates an 18-character ID card number (17 digits + digit or `X`/`x`).
#[must_use]
pub fn is_valid_id_card(raw: &str) -> bool {
    if raw.len() != 18 {
        return false;
    }
    let bytes = raw.as_bytes();
    let Some((prefix, last_slice)) = bytes.split_at_checked(17) else {
        return false;
    };
    let Some(&last) = last_slice.first() else {
        return false;
    };
    prefix.iter().all(u8::is_ascii_digit) && (last.is_ascii_digit() || last == b'X' || last == b'x')
}

/// Validates an 11-digit mainland mobile number (`1[3-9]xxxxxxxxx`).
#[must_use]
pub fn is_valid_mobile(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    bytes.len() == 11
        && bytes.first() == Some(&b'1')
        && bytes.get(1).is_some_and(|&b| (b'3'..=b'9').contains(&b))
        && bytes.iter().all(u8::is_ascii_digit)
}

/// Validates an 18-character Unified Social Credit Code.
#[must_use]
pub fn is_valid_credit_code(raw: &str) -> bool {
    raw.len() == 18
        && raw.bytes().all(|b| {
            let u = b.to_ascii_uppercase();
            USCC_CHARS.contains(&u)
        })
}

/// Validates a 7- or 8-character Chinese license plate (non-ASCII province char + ASCII alnum).
#[must_use]
pub fn is_valid_plate(raw: &str) -> bool {
    let mut chars = raw.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if first.is_ascii() {
        return false;
    }
    let Some(second) = chars.next() else {
        return false;
    };
    if !second.is_ascii_alphabetic() {
        return false;
    }
    let rest: Vec<char> = chars.collect();
    (5..=6).contains(&rest.len()) && rest.iter().all(char::is_ascii_alphanumeric)
}
