//! Realistic 50-item mock sample generators for IdentityFace (11) and LocationTransport (7) interfaces.

use serde_json::{Map, Value, json};

use crate::products::{pick, str_field};

const CITIES: [(&str, &str, &str, &str); 25] = [
    ("北京市", "北京市", "朝阳区", "建国路88号东向120米"),
    ("上海市", "上海市", "浦东新区", "世纪大道200号南向85米"),
    ("广东省", "深圳市", "南山区", "深南大道9966号西向160米"),
    ("广东省", "广州市", "天河区", "珠江新城花城大道68号北向90米"),
    ("浙江省", "杭州市", "滨江区", "江南大道3850号东北方向210米"),
    ("江苏省", "南京市", "建邺区", "江东中路305号东南方向140米"),
    ("江苏省", "苏州市", "工业园区", "现代大道158号西向75米"),
    ("山东省", "济南市", "历下区", "经十路11890号正东110米"),
    ("山东省", "青岛市", "崂山区", "香港东路195号西南方向95米"),
    ("四川省", "成都市", "武侯区", "天府大道北段1700号南向180米"),
    ("湖北省", "武汉市", "洪山区", "珞喻路1037号东向130米"),
    ("湖南省", "长沙市", "岳麓区", "潇湘中路283号北向150米"),
    ("河南省", "郑州市", "郑东新区", "商务内环路29号西北方向80米"),
    ("安徽省", "合肥市", "蜀山区", "潜山路190号正南105米"),
    ("福建省", "厦门市", "思明区", "环岛东路1699号西南方向220米"),
    ("陕西省", "西安市", "雁塔区", "锦业路69号正西135米"),
    ("重庆市", "重庆市", "渝北区", "金开大道1222号东北方向170米"),
    ("天津市", "天津市", "滨海新区", "第二大街62号东向95米"),
    ("河北省", "石家庄市", "裕华区", "槐安东路136号南向115米"),
    ("辽宁省", "沈阳市", "和平区", "青年大街286号北向145米"),
    ("云南省", "昆明市", "官渡区", "春城路289号东南方向190米"),
    ("江西省", "南昌市", "红谷滩区", "红谷中大道1619号西向88米"),
    (
        "广西壮族自治区",
        "南宁市",
        "青秀区",
        "民族大道131号东向160米",
    ),
    ("山西省", "太原市", "小店区", "长风街116号南向102米"),
    ("吉林省", "长春市", "南关区", "人民大街7088号正北128米"),
];

pub(crate) fn build_identity_sample(
    product_id: &str,
    idx: usize,
    _custom_body: &Map<String, Value>,
) -> Value {
    match product_id {
        "30000137" => {
            let code = if idx.is_multiple_of(8) {
                "02XX"
            } else if idx == 49 {
                "01XX"
            } else {
                "00XX"
            };
            let score = format!("{}.{:02}", 860 + (idx * 27) % 138, (idx * 19) % 100);
            let inner = json!({
                "authResult": code,
                "authResultRetainData": { "rxfs": score }
            });
            json!(inner.to_string())
        }
        "30000138" | "30000139" => {
            let verdicts = [
                "身份证号与姓名匹配，照片系统判断为同一人",
                "身份证号与姓名匹配，照片系统判断为同一人",
                "身份证号与姓名匹配，照片系统判断为同一人",
                "身份证号与姓名匹配，人像相似度疑似，建议人工复核",
                "身份证号与姓名匹配，照片比对非同一人",
            ];
            json!(pick(
                &verdicts,
                idx,
                "身份证号与姓名匹配，照片系统判断为同一人"
            ))
        }
        "30000140" => {
            let score = 815 + (idx * 3) % 180;
            let msg = if score >= 850 {
                "身份证号与姓名匹配，照片系统判断为同一人"
            } else {
                "身份证号与姓名匹配，照片比对分值偏低"
            };
            let inner = json!({
                "message": msg,
                "verificationScore": format!("{score}")
            });
            json!(inner.to_string())
        }
        "30000141" => json!({
            "rxfs": "0",
            "isLosted": if idx == 45 { "1" } else { "0" },
            "isNewest": if idx.is_multiple_of(12) { "0" } else { "1" },
            "hjzt": if idx == 48 { "1" } else { "0" },
            "isExpired": if idx.is_multiple_of(15) { "1" } else { "0" }
        }),
        "30000142" | "30000146" | "30000147" => {
            json!(if idx.is_multiple_of(7) {
                "不匹配"
            } else {
                "匹配"
            })
        }
        "30000143" => {
            json!(if idx.is_multiple_of(7) {
                "身份信息不一致"
            } else {
                "身份信息有效"
            })
        }
        "30000144" | "30000145" => {
            json!(if idx.is_multiple_of(6) {
                "不一致"
            } else {
                "一致"
            })
        }
        _ => json!("匹配"),
    }
}

pub(crate) fn build_location_sample(
    product_id: &str,
    idx: usize,
    custom_body: &Map<String, Value>,
) -> Value {
    match product_id {
        "30000148" => sample_driver_cert(idx, custom_body),
        "30000149" => json!(if idx.is_multiple_of(9) {
            "未入网"
        } else {
            "入网"
        }),
        "30000150" => sample_history_track_v1(idx),
        "30000151" => sample_history_track_v2(idx),
        "30000152" => sample_in_transit(idx, custom_body),
        "30000153" => sample_latest_pos(idx),
        "30000154" => sample_transport_permit(idx, custom_body),
        _ => json!("入网"),
    }
}

fn sample_driver_cert(idx: usize, custom_body: &Map<String, Value>) -> Value {
    let (prov, city, dist, _) = pick(&CITIES, idx, ("安徽省", "芜湖市", "镜湖区", ""));
    let person = str_field(custom_body, &["name"]).map_or_else(
        || crate::synthetic::synthetic_person_name(idx),
        ToString::to_string,
    );
    let id_doc = str_field(custom_body, &["idCode", "idNum"]).map_or_else(
        || crate::synthetic::synthetic_id_card(idx),
        ToString::to_string,
    );
    let mobile = str_field(custom_body, &["mobile"]).map_or_else(
        || crate::synthetic::synthetic_mobile(idx),
        ToString::to_string,
    );
    let categories = ["01001", "02001", "03001", "09001", "11002"];
    let inner = json!({
        "nameOfPerson": person,
        "gender": if idx.is_multiple_of(3) { "2" } else { "1" },
        "identityDocumentNumber": id_doc,
        "qualificationCertificateNumber": format!("9901002020{:08}", 10_500 + idx * 73),
        "qualificationCertificateCategoryCode": pick(&categories, idx, "02001"),
        "certificationUnit": format!("{city}交通运输管理处"),
        "licenseInitialReleaseDate": format!("2020{:02}16", (idx % 12) + 1),
        "periodStartDate": format!("2022{:02}01", (idx % 12) + 1),
        "periodEndDate": format!("2028{:02}01", (idx % 12) + 1),
        "communicationNumber": format!("{prov}{city}{dist}迎宾大道{}号", 18 + idx * 3),
        "mobileTelephoneNumber": mobile
    });
    json!(inner.to_string())
}

fn sample_history_track_v1(idx: usize) -> Value {
    let base_lat = 18_100_000 + idx * 92_000;
    let base_lon = 68_400_000 + idx * 115_000;
    let mut points = Vec::with_capacity(4);
    for step in 0..4usize {
        points.push(json!({
            "lat": format!("{}", base_lat + step * 320),
            "lon": format!("{}", base_lon + step * 480),
            "spd": format!("{}", 45 + (idx + step * 7) % 42),
            "address": Value::Null,
            "agl": format!("{}", (idx * 15 + step * 10) % 360),
            "hgt": format!("{}", 35 + (idx * 9) % 320),
            "gtm": format!("202605{:02}/10{:02}25", (idx % 28) + 1, 10 + step * 5),
            "mlg": format!("{}", 285_400 + idx * 1_200 + step * 8)
        }));
    }
    json!(Value::Array(points).to_string())
}

fn sample_history_track_v2(idx: usize) -> Value {
    let base_lat = 19_250_000 + idx * 84_000;
    let base_lon = 70_120_000 + idx * 98_000;
    let mut arr = Vec::with_capacity(3);
    for step in 0..3usize {
        arr.push(json!({
            "agl": format!("{}", (idx * 22 + step * 8) % 360),
            "gtm": format!("202606{:02}/09{:02}12", (idx % 28) + 1, 15 + step * 10),
            "hgt": format!("{}", 20 + (idx * 11) % 260),
            "lat": format!("{}", base_lat + step * 510),
            "lon": format!("{}", base_lon + step * 630),
            "mlg": format!("{}.{}", 310_200 + idx * 950 + step * 6, (idx + step) % 10),
            "spd": format!("{}.0", 52 + (idx + step * 5) % 38)
        }));
    }
    json!({
        "mileage": format!("{}.{}", 18 + (idx % 85), (idx * 3) % 10),
        "trackArray": arr
    })
}

fn sample_in_transit(idx: usize, custom_body: &Map<String, Value>) -> Value {
    let (prov, city, county, road) =
        pick(&CITIES, idx, ("湖北省", "武汉市", "洪山区", "珞喻路100号"));
    let vno = str_field(custom_body, &["vnos"])
        .and_then(|s| s.split(',').next())
        .map_or_else(
            || format!("{}_2", crate::synthetic::synthetic_plate(idx, false)),
            ToString::to_string,
        );
    json!({
        "firstVcl": {
            "adr": format!("{prov}{city}{county}{road}"),
            "city": city,
            "code": "0000",
            "county": county,
            "drc": format!("{}", (idx * 18) % 360),
            "estimateArriveTime": format!("2026-08-{:02} 18:30:00", (idx % 28) + 1),
            "lat": format!("{}", 18_124_440 + idx * 65_000),
            "lon": format!("{}", 67_168_060 + idx * 78_000),
            "mil": format!("{}.4", 512_300 + idx * 1_450),
            "offlineState": "false",
            "offlineTime": "",
            "province": prov,
            "remainDistance": format!("{}.5", 85 + (idx * 13) % 420),
            "runDistance": format!("{}.2", 140 + (idx * 17) % 560),
            "spd": format!("{}.0", 56 + (idx % 32)),
            "utc": format!("{}", 1_765_718_373_000_u64 + u64::try_from(idx).unwrap_or(0) * 60_000),
            "vno": vno
        },
        "others": []
    })
}

fn sample_latest_pos(idx: usize) -> Value {
    let (prov, city, country, road) =
        pick(&CITIES, idx, ("浙江省", "杭州市", "滨江区", "江南大道"));
    let inner = json!({
        "adr": format!("{prov}{city}{country}{road}"),
        "city": city,
        "country": country,
        "drc": format!("{}", (idx * 15) % 360),
        "lat": format!("{}", 16_784_031 + idx * 71_200),
        "lon": format!("{}", 65_283_950 + idx * 83_400),
        "province": prov,
        "spd": format!("{}.0", 42 + (idx % 48)),
        "utc": format!("{}", 1_768_687_763_000_u64 + u64::try_from(idx).unwrap_or(0) * 45_000)
    });
    json!(inner.to_string())
}

fn sample_transport_permit(idx: usize, custom_body: &Map<String, Value>) -> Value {
    let (_, city, _, _) = pick(&CITIES, idx, ("山东省", "济南市", "历下区", ""));
    let vno = str_field(custom_body, &["vehicleNumber"]).map_or_else(
        || crate::synthetic::synthetic_plate(idx, false),
        ToString::to_string,
    );
    let scopes = [
        "道路普通货物运输",
        "货物专用运输(集装箱)",
        "货物专用运输(冷藏保鲜)",
        "大型物件运输",
    ];
    let classes = [
        "重型厢式货车",
        "重型半挂牵引车",
        "中型栏板货车",
        "重型仓栅式货车",
    ];
    let inner = json!({
        "businessScope": pick(&scopes, idx, "道路普通货物运输"),
        "businessState": "营运",
        "businessStateCode": "10",
        "certificationUnit": format!("{city}交通运输局"),
        "checkStateExpireDate": format!("2027{:02}28", (idx % 12) + 1),
        "issuingDate": format!("2023{:02}15", (idx % 12) + 1),
        "licensePlateTypeCode": "2",
        "periodEndDate": format!("2028{:02}15", (idx % 12) + 1),
        "periodStartDate": format!("2023{:02}16", (idx % 12) + 1),
        "roadTransportCertificateNumber": format!("990102{:06}", 208_100 + idx * 29),
        "vehicleClassification": pick(&classes, idx, "重型厢式货车"),
        "vehicleCorporationName": crate::synthetic::synthetic_company_name(idx),
        "vehicleHeight": format!("{}", 3650 + (idx % 6) * 60),
        "vehicleLength": format!("{}", 9600 + (idx % 5) * 600),
        "vehicleMaximumTractionWeight": if idx.is_multiple_of(2) { "40000" } else { "" },
        "vehicleNumber": vno,
        "vehicleTonnage": format!("{}", 12 + (idx % 20)),
        "vehicleWidth": "2550",
        "vinNo": crate::synthetic::synthetic_vin(idx)
    });
    json!(inner.to_string())
}
