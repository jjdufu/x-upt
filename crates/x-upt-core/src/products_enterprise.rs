//! Realistic 50-item mock sample generators for EnterpriseCredit (7) and AsyncReport (3) interfaces.

use serde_json::{Map, Value, json};

use crate::products::{pick, str_field};

const ENT_PREFIXES: [(&str, &str, &str, &str); 25] = [
    ("北京市", "110000", "海淀区", "110108"),
    ("上海市", "310000", "浦东新区", "310115"),
    ("广东省", "440000", "深圳市南山区", "440305"),
    ("广东省", "440000", "广州市天河区", "440106"),
    ("浙江省", "330000", "杭州市余杭区", "330110"),
    ("江苏省", "320000", "苏州市吴中区", "320506"),
    ("江苏省", "320000", "南京市江宁区", "320115"),
    ("山东省", "370000", "济南市历城区", "370112"),
    ("四川省", "510000", "成都市高新区", "510109"),
    ("湖北省", "420000", "武汉市东湖高新区", "420115"),
    ("湖南省", "430000", "长沙市雨花区", "430111"),
    ("河南省", "410000", "郑州市金水区", "410105"),
    ("安徽省", "340000", "合肥市高新区", "340104"),
    ("福建省", "350000", "厦门市湖里区", "350206"),
    ("陕西省", "610000", "西安市高新区", "610113"),
    ("重庆市", "500000", "两江新区", "500112"),
    ("天津市", "120000", "南开区", "120104"),
    ("河北省", "130000", "石家庄市长安区", "130102"),
    ("辽宁省", "210000", "大连市高新园区", "210211"),
    ("江西省", "360000", "南昌市青山湖区", "360111"),
    ("云南省", "530000", "昆明市盘龙区", "530103"),
    ("山西省", "140000", "太原市迎泽区", "140106"),
    ("广西壮族自治区", "450000", "南宁市良庆区", "450108"),
    ("贵州省", "520000", "贵阳市观山湖区", "520115"),
    ("吉林省", "220000", "长春市朝阳区", "220104"),
];

const ENT_BRANDS: [&str; 10] = [
    "华辰智联科技",
    "中恒远通供应链",
    "乾元新材料",
    "盛达精密制造",
    "云帆数智信息",
    "泰和绿能环保",
    "博远现代物流",
    "辰星汽车服务",
    "万象汇通商贸",
    "致远智能装备",
];

const LEGAL_REPS: [&str; 10] = [
    "陈建华",
    "林志远",
    "周明辉",
    "张书恒",
    "王海涛",
    "李文博",
    "赵立新",
    "黄思源",
    "吴正清",
    "徐景春",
];

const CAR_BRANDS: [&str; 10] = [
    "丰田牌",
    "大众牌",
    "比亚迪牌",
    "本田牌",
    "吉利牌",
    "红旗牌",
    "长安牌",
    "蔚来牌",
    "理想牌",
    "别克牌",
];

pub(crate) fn build_enterprise_sample(
    product_id: &str,
    idx: usize,
    custom_body: &Map<String, Value>,
) -> Value {
    match product_id {
        "30000155" => sample_enterprise_info(idx, custom_body),
        "30000156" => sample_ic_four_factor(idx),
        "30000157" => sample_dishonest_person(idx),
        "30000158" => sample_dishonest_org(idx),
        "30000159" => json!({ "count": idx % 5 }),
        "30000160" => json!(format!("{}", idx % 11)),
        "30000161" => json!(format!("{}", idx % 8)),
        _ => json!({ "count": 0 }),
    }
}

fn sample_enterprise_info(idx: usize, custom_body: &Map<String, Value>) -> Value {
    let (prov, prov_code, dist, dist_code) =
        pick(&ENT_PREFIXES, idx, ("北京市", "110000", "海淀区", "110108"));
    let ent_name = str_field(custom_body, &["key", "companyName"]).map_or_else(
        || crate::synthetic::synthetic_company_name(idx),
        ToString::to_string,
    );
    let credit_code = str_field(custom_body, &["regNo", "creditCode"]).map_or_else(
        || crate::synthetic::synthetic_credit_code(idx),
        ToString::to_string,
    );
    let frdb = str_field(custom_body, &["name"]).map_or_else(
        || crate::synthetic::synthetic_person_name(idx),
        ToString::to_string,
    );
    json!([{
        "ENTNAME": ent_name,
        "SHXYDM": credit_code,
        "REGNO": format!("99010000{:07}", 120_400 + idx * 33),
        "ORGID": format!("MA{:06}-{}", 201_000 + idx * 17, idx % 9),
        "FRDB": frdb,
        "REGCAP": (idx + 1) * 500,
        "REGCAPCUR": "人民币元",
        "REGCAPCUR_CODE": "156",
        "ENTSTATUS": "在营（开业）",
        "ENTSTATUS_CODE": "1",
        "ENTTYPE": "有限责任公司(自然人投资或控股)",
        "ESDATE": format!("201{}-{:02}-12", idx % 9, (idx % 12) + 1),
        "APPRDATE": format!("2024-{:02}-18", (idx % 12) + 1),
        "OPFROM": format!("201{}-{:02}-12", idx % 9, (idx % 12) + 1),
        "OPTO": "2048-12-31",
        "REGORG": format!("{dist}市场监督管理局"),
        "PROVINCE": prov,
        "PROVINCE_CODE": prov_code,
        "CITY": prov,
        "CITY_CODE": prov_code,
        "DISTRICT": dist,
        "DISTRICT_CODE": dist_code,
        "DOM": format!("{prov}{dist}科创产业园{}号楼{}室", (idx % 18) + 1, 301 + idx),
        "INDUSTRY": "信息传输、软件和信息技术服务业",
        "INDUSTRY_CODE": "I",
        "INDUSTRYM": "软件和信息技术服务业",
        "INDUSTRYM_CODE": "65",
        "INDUSTRYSUB": "信息系统集成和物联网技术服务",
        "INDUSTRYSUB_CODE": "6531",
        "OPSCOPE": "技术开发、技术咨询、数据处理服务、供应链管理及智能软硬件销售",
        "JWD": format!("{}.{:04},{}.{:04}", 113 + (idx % 8), 2100 + idx * 13, 23 + (idx % 16), 1400 + idx * 19),
        "CANDATE": "",
        "REVDATE": "",
        "OLDNAME": "",
        "ENDDATE": "",
        "ENGNAME": "",
        "WEBSITE": ""
    }])
}

fn sample_ic_four_factor(idx: usize) -> Value {
    let all_ok = !idx.is_multiple_of(6);
    json!({
        "regNo": "true",
        "companyName": if idx == 47 { "false" } else { "true" },
        "idCard": if all_ok { "true" } else { "false" },
        "name": if all_ok { "true" } else { "false" }
    })
}

fn sample_dishonest_person(idx: usize) -> Value {
    let (prov, _, dist, _) = pick(&ENT_PREFIXES, idx, ("河南省", "410000", "金水区", "410105"));
    let year = 2021 + (idx % 5);
    let arr = json!([{
        "CASE_CODE": format!("({year})执{:05}号", 1200 + idx * 23),
        "CARDNUM": format!("410105198{}****{:04}", idx % 9, 1020 + idx * 17),
        "COURT_NAME": format!("{dist}人民法院"),
        "AREA_NAME": prov,
        "GIST_CID": format!("({year})民初{:05}号", 3100 + idx * 19),
        "GIST_UNIT": format!("{dist}人民法院"),
        "DUTY": format!("依法限期支付生效调解书确定的货款本金{}000元及迟延履行利息", 15 + idx * 3),
        "PERFORMANCE": if idx.is_multiple_of(5) { "部分未履行" } else { "全部未履行" },
        "DISREPUT_TYPE_NAME": "有履行能力而拒不履行生效法律文书确定义务",
        "PUBLISH_DATE": format!("2025-{:02}-{:02}", (idx % 12) + 1, (idx % 28) + 1),
        "REG_DATE": format!("{year}-{:02}-09", (idx % 12) + 1),
        "PERFORMED_PART": if idx.is_multiple_of(5) { "已履行10000元" } else { "暂无" },
        "UNPERFORM_PART": if idx.is_multiple_of(5) { "剩余款项未履行" } else { "暂无" },
        "QUERYCOUNT": idx % 12,
        "INAME": pick(&LEGAL_REPS, idx, "张书恒"),
        "SX_ID": format!("SX{:010}", 800_100_000 + idx * 91),
        "INFOACTIONTYPE": "1"
    }]);
    json!(arr.to_string())
}

fn sample_dishonest_org(idx: usize) -> Value {
    let (prov, _, dist, _) = pick(&ENT_PREFIXES, idx, ("山东省", "370000", "历城区", "370112"));
    let year = 2021 + (idx % 5);
    let arr = json!([{
        "CASE_CODE": format!("({year})执{:05}号", 2400 + idx * 31),
        "CARDNUM": format!("MA3C{:05}-{}", 10200 + idx * 13, idx % 9),
        "COURT_NAME": format!("{dist}人民法院"),
        "AREA_NAME": prov,
        "GIST_CID": format!("({year})商初{:05}号", 4500 + idx * 29),
        "GIST_UNIT": format!("{dist}人民法院"),
        "DUTY": format!("给付买卖合同欠款{}0000元及违约金", 8 + idx * 2),
        "PERFORMANCE": "全部未履行",
        "DISREPUT_TYPE_NAME": "违反财产报告制度",
        "PUBLISH_DATE": format!("2025-{:02}-15", (idx % 12) + 1),
        "REG_DATE": format!("{year}-{:02}-03", (idx % 12) + 1),
        "PERFORMED_PART": "暂无",
        "UNPERFORM_PART": "暂无",
        "BUESINESSENTITY": pick(&LEGAL_REPS, idx, "周明辉"),
        "QUERYCOUNT": (idx % 20) + 1,
        "INAME": format!("{}{}商贸有限公司", dist, pick(&ENT_BRANDS, idx, "万象汇通")),
        "SX_ID": format!("SXORG{:09}", 500_200_000 + idx * 67)
    }]);
    json!(arr.to_string())
}

pub(crate) fn build_async_report_sample(
    product_id: &str,
    idx: usize,
    custom_body: &Map<String, Value>,
    base_url: &str,
    tx_id: &str,
) -> Value {
    let vin_tail = str_field(custom_body, &["vin"])
        .and_then(|v| v.get(v.len().saturating_sub(4)..))
        .map_or_else(|| format!("{:04}", 1009 + idx * 37), ToString::to_string);
    let brand = pick(&CAR_BRANDS, idx, "丰田牌");
    let claimed = idx.is_multiple_of(3);
    let low_price = format!("{}.{:02}", 6 + (idx % 22), (idx * 15) % 100);
    let high_price = format!("{}.{:02}", 8 + (idx % 22), (idx * 25) % 100);
    let pdf_url = format!("{base_url}/files/reports/{tx_id}.pdf");
    let pic_url = format!("{base_url}/files/reports/{tx_id}.png");

    match product_id {
        "30000162" => json!({
            "rptInfo": format!("{brand}_{vin_tail}_{}_0", usize::from(claimed)),
            "url": pdf_url,
            "picUrl": pic_url,
            "emissionStandards": pick(&["国六B", "国六A", "国五"], idx, "国六B"),
            "insuranceCasePendingRecord": "否",
            "extInfo": {
                "vin": vin_tail,
                "brand": brand,
                "claimed": claimed,
                "overTime": false,
                "buyPrice": low_price,
                "sellPrice": high_price
            }
        }),
        "30000163" => json!({
            "rptInfo": format!("{brand}_{vin_tail}_{}_0", usize::from(claimed)),
            "url": pdf_url,
            "picUrl": pic_url,
            "extInfo": {
                "vin": vin_tail,
                "brand": brand,
                "claimed": claimed,
                "overTime": false,
                "buyPrice": low_price,
                "sellPrice": high_price
            }
        }),
        _ => sample_async_simple_report(
            idx,
            &vin_tail,
            brand,
            claimed,
            &low_price,
            &high_price,
            tx_id,
        ),
    }
}

fn sample_async_simple_report(
    idx: usize,
    vin_tail: &str,
    brand: &str,
    claimed: bool,
    low_price: &str,
    high_price: &str,
    tx_id: &str,
) -> Value {
    let colors = ["珍珠白", "曜石黑", "星际银", "苍穹灰", "宝石蓝"];
    json!({
        "reportNumber": tx_id,
        "reportCreateTime": format!("2026.{:02}.{:02}", (idx % 12) + 1, (idx % 28) + 1),
        "extInfo": {
            "vin": vin_tail,
            "brand": format!("{brand}智享轿车"),
            "claimed": claimed,
            "overTime": false,
            "buyPrice": low_price,
            "sellPrice": high_price
        },
        "vehicleInfo": {
            "color": pick(&colors, idx, "珍珠白"),
            "engineNumber": format!("EA888G{:05}", 21040 + idx * 29),
            "firstRegisterDate": format!("202{}-{:02}-10", idx % 5, (idx % 12) + 1)
        },
        "majorAccident": {
            "soakWater": "0", "burn": "0", "robbery": "0",
            "structuralDamage": "0", "engineCheck": "0", "gearboxesCheck": "0", "airbagCheck": "0"
        },
        "vehicleDamageInfo": {
            "historicalAccidentRecords": if claimed { "1次" } else { "0次" },
            "totalDamageAmount": if claimed { "2600" } else { "0" },
            "damageAmount": if claimed { "2600" } else { "0" },
            "damagedParts": if claimed { "右前翼子板喷漆" } else { "无" }
        },
        "insuranceContinuity": {
            "compulsoryInsuranceValid": "1",
            "commercialInsuranceValid": "1"
        },
        "accidentRecords": if claimed {
            json!([{
                "date": format!("2025-{:02}-12", (idx % 12) + 1),
                "insuranceDetail": {
                    "insuranceType": "机动车损失保险",
                    "cause": "刮擦碰撞",
                    "damageAmount": "2600",
                    "damagePart": "右前翼子板"
                },
                "replacementItem": [],
                "maintainItem": ["右前翼子板钣金喷漆"]
            }])
        } else {
            json!([])
        }
    })
}
