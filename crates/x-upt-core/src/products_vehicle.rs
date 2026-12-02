//! Realistic 50-item mock sample generators for VehicleInfo (17) and InsuranceFraud (19) interfaces.

use serde_json::{Map, Value, json};

use crate::products::{pick, str_field};

const PLATE_PREFIXES: [&str; 50] = [
    "京A", "京C", "沪A", "沪B", "粤A", "粤B", "粤S", "浙A", "浙B", "浙C", "苏A", "苏B", "苏E",
    "鲁A", "鲁B", "豫A", "川A", "渝A", "鄂A", "湘A", "皖A", "皖B", "闽A", "闽D", "赣A", "冀A",
    "冀D", "晋A", "辽A", "辽B", "吉A", "黑A", "陕A", "甘A", "青A", "宁A", "新A", "津A", "琼A",
    "桂A", "云A", "贵A", "藏A", "蒙A", "浙D", "苏D", "粤E", "鲁F", "川B", "鄂E",
];

const BRANDS: [&str; 20] = [
    "比亚迪牌",
    "吉利美日牌",
    "红旗牌",
    "长安牌",
    "奇瑞牌",
    "长城牌",
    "广汽传祺牌",
    "上汽荣威牌",
    "蔚来牌",
    "理想牌",
    "小鹏牌",
    "零跑牌",
    "极氪牌",
    "丰田牌",
    "大众牌",
    "本田牌",
    "日产牌",
    "别克牌",
    "福特牌",
    "沃尔沃牌",
];

const MODELS: [&str; 10] = [
    "BYD7150WT6HEV",
    "MR7153D06",
    "CA7202E6",
    "SC7151AAA6",
    "SQR7160T1E",
    "CC6460BM00",
    "GAC6480E1",
    "CSA7152MDM",
    "HFC6502ECEV",
    "LXA6500SHEV",
];

const LOSS_GRADES: [&str; 12] = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L"];

fn synth_vin(idx: usize) -> String {
    let prefixes = [
        "LSVDF6C4X",
        "LGBH52E0X",
        "LFV3A23C8",
        "LSGJA52U1",
        "LGWEF4A59",
    ];
    let p = pick(&prefixes, idx, "LSVDF6C4X");
    format!("{p}N{:07}", 103_600 + idx * 137)
}

fn synth_plate(idx: usize) -> String {
    let pref = pick(&PLATE_PREFIXES, idx, "京A");
    format!("{pref}{:05}", 12080 + idx * 713)
}

pub(crate) fn build_vehicle_sample(
    product_id: &str,
    idx: usize,
    custom_body: &Map<String, Value>,
) -> Value {
    match product_id {
        "30000101" => json!(format!("{}", (8 + (idx % 45)) * 10_000)),
        "30000102" => sample_battery_health(idx),
        "30000103" => sample_maint_mileage(idx, custom_body),
        "30000104" => json!(if idx.is_multiple_of(5) { "1" } else { "0" }),
        "30000105" => sample_vehicle_five(idx, custom_body),
        "30000106" => json!(if idx.is_multiple_of(6) { "0" } else { "1" }),
        "30000107" => json!(pick(&PLATE_PREFIXES, idx, "京A")),
        "30000108" => sample_vehicle_bx(idx),
        "30000109" => sample_vehicle_plus_ins(idx),
        "30000110" => sample_vehicle_v1(idx),
        "30000111" => sample_vehicle_nev(idx),
        "30000112" => sample_total_value(idx),
        "30000113" => sample_repair_records(idx, custom_body),
        "30000114" => json!(pick(&["0", "1", "1", "2", "3"], idx, "0")),
        "30000115" => json!(pick(&["01", "02", "02", "03", "04", "05"], idx, "02")),
        "30000116" => json!(format!("{:02}", (idx % 21) + 1)),
        "30000117" => json!(pick(&["0", "0", "0", "1", "2"], idx, "0")),
        _ => json!("0"),
    }
}

fn sample_battery_health(idx: usize) -> Value {
    let soh = 82 + (idx % 18);
    let cap = 50 + (idx % 52);
    let bat_types = ["磷酸铁锂", "三元锂", "刀片磷酸铁锂", "固态混合锂"];
    let makers = ["宁德时代", "弗迪电池", "中创新航", "国轩高科", "亿纬锂能"];
    json!({
        "rateMileage": 420 + (idx % 260),
        "rateCapacity": cap,
        "usageDate": pick(&["A", "B", "C", "D"], idx, "B"),
        "nominalEnergy": cap + 8,
        "batteryType": pick(&bat_types, idx, "磷酸铁锂"),
        "brand": pick(&BRANDS, idx, "比亚迪牌"),
        "batteryManufacturer": pick(&makers, idx, "宁德时代"),
        "batteryValidFlag": 1,
        "internalResistanceScore": 85 + (idx % 15),
        "volumeScore": soh,
        "voltConsistenceScore": 88 + (idx % 12),
        "temperatureConsistenceScore": 90 + (idx % 10),
        "fullChargedDrivingMile": 390 + (idx % 230),
        "totalChargeSoc": 12_400 + idx * 380,
        "totalChargeCnt": 160 + idx * 9,
        "fastChargeRatio": 18 + (idx % 55),
        "chargeSocAvg": 62 + (idx % 25),
        "chargeIntensity": 12 + (idx % 18),
        "depthDischargeFactor": 8 + (idx % 15),
        "suspectedMileageAdjust": idx.is_multiple_of(17),
        "suspectedMileageBeforeAdjust": 0,
        "suspectedMileageAfterAdjust": 0,
        "faultScore": 95 - (idx % 8),
        "evalDate": format!("2026-{:02}-{:02} 10:{:02}:18", (idx % 12) + 1, (idx % 28) + 1, idx % 60)
    })
}

fn sample_maint_mileage(idx: usize, custom_body: &Map<String, Value>) -> Value {
    let vin = str_field(custom_body, &["vin"]).map_or_else(|| synth_vin(idx), ToString::to_string);
    json!({
        "vin": vin,
        "order": format!("1227980526{:08}", 285_100 + idx * 31),
        "lastMile": format!("{}", 8_500 + idx * 2_350),
        "lastDate": format!("2026-{:02}-{:02}", (idx % 12) + 1, (idx % 27) + 1)
    })
}

fn sample_vehicle_five(idx: usize, custom_body: &Map<String, Value>) -> Value {
    let lic = str_field(custom_body, &["license", "plateNumber"])
        .map_or_else(|| synth_plate(idx), ToString::to_string);
    let usages = ["非营运", "预约出租客运", "货运", "租赁", "非营业企业"];
    let types = ["乘用车", "专用乘用车", "客车", "货车", "商用车"];
    json!({
        "vin": synth_vin(idx),
        "engine": format!("EN{:07}", 608_100 + idx * 97),
        "carName": pick(&BRANDS, idx, "比亚迪牌"),
        "recordDate": format!("202{}-{:02}-{:02}", idx % 6, (idx % 12) + 1, (idx % 28) + 1),
        "vehicleModel": pick(&MODELS, idx, "BYD7150WT6HEV"),
        "plate": lic,
        "cllb": pick(&types, idx, "乘用车"),
        "type": format!("{}", (idx % 2) + 1),
        "usage": pick(&usages, idx, "非营运")
    })
}

fn sample_vehicle_bx(idx: usize) -> Value {
    let cats = ["轿车", "SUV", "MPV", "掀背车", "旅行车"];
    json!({
        "vehicleengineno": format!("ENG{:06}", 310_200 + idx * 43),
        "emissionstandards": pick(&["国六B", "国六A", "国五", "纯电动零排放"], idx, "国六B"),
        "motortypecode": pick(&["11", "12", "21", "52"], idx, "12"),
        "brandname": pick(&BRANDS, idx, "吉利美日牌"),
        "isnotown": if idx.is_multiple_of(7) { "1" } else { "0" },
        "firstregisterdate": format!("202{}年{:02}月{:02}日", idx % 6, (idx % 12) + 1, (idx % 28) + 1),
        "vehicledisplacement": pick(&["1.5T", "2.0T", "1.8L", "0.0L", "2.5L"], idx, "1.5T"),
        "lfdate": format!("202{}年{:02}月15日", idx % 6, (idx % 12) + 1),
        "usenaturecode": pick(&["210", "211", "100", "220"], idx, "210"),
        "drivernumber": format!("{}任", (idx % 3) + 1),
        "carcategory": pick(&cats, idx, "SUV"),
        "isbusinessrecord": if idx.is_multiple_of(9) { "1" } else { "0" },
        "vehiclestyle": format!("{} 智享旗舰型", 2021 + (idx % 5)),
        "ratedpasscapa": pick(&["5", "5", "7", "6", "4"], idx, "5"),
        "ownertype": if idx.is_multiple_of(6) { "2" } else { "1" }
    })
}

fn sample_vehicle_plus_ins(idx: usize) -> Value {
    json!({
        "underWritingInfo": {
            "recordicpending": if idx.is_multiple_of(11) { "是" } else { "否" },
            "isrobber": "0",
            "inscompensation": if idx.is_multiple_of(13) { "是" } else { "否" },
            "recordIwriteoff": if idx.is_multiple_of(8) { "是" } else { "否" }
        },
        "vehicleInfo": {
            "drivernumber": format!("{}任", (idx % 4) + 1),
            "isbusinessrecord": if idx.is_multiple_of(10) { "1" } else { "0" },
            "isnotown": if idx.is_multiple_of(7) { "1" } else { "0" },
            "lfdate": format!("201{}年{:02}月{:02}日", 6 + (idx % 4), (idx % 12) + 1, (idx % 28) + 1),
            "usenaturecode": pick(&["210", "211", "220"], idx, "210")
        }
    })
}

fn sample_vehicle_v1(idx: usize) -> Value {
    let screen = pick(
        &["12.8英寸", "14.6英寸", "15.6英寸", "10.25英寸"],
        idx,
        "12.8英寸",
    );
    json!({
        "pzdj": pick(&["尊贵型", "旗舰型", "豪华型", "智驾版", "运动版"], idx, "尊贵型"),
        "dmtpz": {
            "zkyjpcc": screen, "clw": "标配", "yysbkzxt": "标配", "GPSdhxt": "标配",
            "lyczdh": "标配", "ysqsl": format!("{}喇叭", 6 + (idx % 8)), "USBTypeCjksl": "4"
        },
        "blhsj": {
            "qhddcc": "前/后标配", "ccyjsjgn": "全车一键升降", "ccfjsgn": "标配",
            "dcgybl": if idx.is_multiple_of(2) { "前排多层隔音" } else { "全车多层隔音" }, "gyysgn": "雨量感应式"
        },
        "dgpz": {
            "jgdgy": "LED", "ygdgy": "LED矩阵式", "LEDrjxcd": "标配",
            "zdtd": "标配", "ddgdkd": "标配", "cnhjfwd": format!("{}色氛围灯", 32 + (idx % 2) * 32)
        },
        "dpzx": {
            "ctjg": "承载式", "qdfs": pick(&["前置前驱", "后置后驱", "双电机四驱"], idx, "前置前驱"),
            "qxjlx": "麦弗逊式独立悬架", "hxjlx": "多连杆式独立悬架", "zllx": "电动助力"
        },
        "bsx": {
            "dwgs": pick(&["1", "7", "8", "9"], idx, "8"),
            "bsxlx": pick(&["电动车单速变速箱", "湿式双离合(DCT)", "手自一体(AT)"], idx, "手自一体(AT)"),
            "jc": format!("{}挡自动", 7 + (idx % 3))
        },
        "ddj": {
            "dclx": pick(&["磷酸铁锂电池", "三元锂电池"], idx, "磷酸铁锂电池"),
            "dcrl": format!("{}kWh", 55 + (idx % 45)),
            "gxbxhlc": format!("{}km", 480 + idx * 5)
        }
    })
}

fn sample_vehicle_nev(idx: usize) -> Value {
    json!({
        "pp": pick(&BRANDS, idx, "比亚迪牌"),
        "zbzl": format!("{}", 1650 + idx * 15),
        "hxnbk": "0",
        "rlzl": pick(&["纯电动", "插电式混合动力", "增程式混合动力"], idx, "纯电动"),
        "hxnbc": "0",
        "cllx": pick(&["乘用车及客车", "专用汽车", "货车"], idx, "乘用车及客车"),
        "zs": "2",
        "edzzl": "450",
        "fdjxh": format!("TZ200XSA{:02}", idx % 50),
        "pl": "0",
        "clmc": "纯电动多用途乘用车",
        "zzl": format!("{}", 2120 + idx * 15),
        "g": format!("{}", 1510 + (idx % 220)),
        "zqyzzl": "0",
        "clxh": pick(&MODELS, idx, "BYD7150WT6HEV"),
        "lts": "4",
        "k": format!("{}", 1870 + (idx % 120)),
        "hxnbg": "0",
        "c": format!("{}", 4680 + (idx % 350)),
        "pfsp": "纯电动零排放",
        "ccnf": format!("{}", 2021 + (idx % 6)),
        "ml": format!("{}", 204 + (idx % 280)),
        "qdxs": pick(&["4X2后驱", "4X4双电机四驱", "4X2前驱"], idx, "4X2后驱"),
        "fdjqy": "智能动力科技有限公司",
        "xhlc": format!("{}", 510 + idx * 4),
        "dclx": pick(&["磷酸铁锂蓄电池", "三元锂离子动力电池"], idx, "磷酸铁锂蓄电池"),
        "dccs": pick(&["宁德时代新能源科技股份有限公司", "弗迪电池有限公司", "中创新航科技集团"], idx, "弗迪电池有限公司")
    })
}

fn sample_total_value(idx: usize) -> Value {
    if idx == 49 {
        return json!("L");
    }
    if idx == 48 {
        return json!("0");
    }
    json!(format!("{}.00", (idx + 1) * 10_000))
}

fn sample_repair_records(idx: usize, custom_body: &Map<String, Value>) -> Value {
    let vin = str_field(custom_body, &["vin"]).map_or_else(|| synth_vin(idx), ToString::to_string);
    let faults = [
        (
            "常规保养及机油滤芯更换",
            "更换全合成机油;更换机滤;全车电脑检测;",
            "机油滤清器1只;密封垫1片",
        ),
        (
            "前制动片磨损报警检查",
            "拆装前轮制动分泵;更换前刹车片;",
            "前制动摩擦片1套",
        ),
        (
            "空调制冷效果减弱检修",
            "清洗冷凝器表面;补充环保冷媒;更换空调滤芯;",
            "活性炭空调滤芯1件",
        ),
        (
            "右前门车窗升降异响处理",
            "拆卸右前门内饰板;润滑玻璃导轨并紧固升降器;",
            "",
        ),
        (
            "四轮定位与轮胎动平衡校准",
            "激光四轮定位调整;四轮动平衡配重;",
            "平衡铅块4组",
        ),
    ];
    let (name, items, parts) = pick(&faults, idx, ("常规保养", "全车点检;", ""));
    json!({
        "report": [{
            "date": format!("2025-{:02}-{:02}", (idx % 12) + 1, (idx % 27) + 1),
            "mile": format!("{}", 12_000 + idx * 1_850),
            "name": name,
            "items": items,
            "parts": parts
        }],
        "info": {
            "vin": vin,
            "order": format!("1221869155{:08}", 331_000 + idx * 19),
            "date": format!("2026-{:02}-15 14:{:02}:17", (idx % 12) + 1, idx % 60)
        }
    })
}

pub(crate) fn build_insurance_sample(
    product_id: &str,
    idx: usize,
    _custom_body: &Map<String, Value>,
) -> Value {
    match product_id {
        "30000118" => json!({
            "isBurned": if idx == 47 { "2" } else { "3" },
            "isWaterFlooded": if idx == 46 { "2" } else { "3" },
            "largeAmount": pick(&LOSS_GRADES, idx, "B"),
            "vehicleStyle": format!("{}款 智联舒适版", 2020 + (idx % 6)),
            "accidentNumber": if idx.is_multiple_of(4) { "1" } else { "0" },
            "lastMile": format!("{}", 9_600 + idx * 2_100),
            "lastDate": format!("2025-{:02}-{:02}", (idx % 12) + 1, (idx % 28) + 1)
        }),
        "30000119" | "30000130" | "30000134" => {
            json!(if idx.is_multiple_of(6) {
                "不一致"
            } else {
                "一致"
            })
        }
        "30000120" | "30000121" | "30000122" | "30000123" | "30000124" | "30000125"
        | "30000126" | "30000131" | "30000132" | "30000133" => {
            json!(if idx.is_multiple_of(5) { "0" } else { "1" })
        }
        "30000127" => sample_insurance_detail(idx),
        "30000128" | "30000129" => sample_antifraud(product_id, idx),
        "30000135" => json!(if idx.is_multiple_of(4) { "1" } else { "0" }),
        "30000136" => json!(pick(&["0", "0", "1", "1", "2"], idx, "0")),
        _ => json!("1"),
    }
}

fn sample_insurance_detail(idx: usize) -> Value {
    let times = idx % 4;
    let grade = pick(&LOSS_GRADES, idx, "C");
    json!({
        "underWritingInfo": {
            "recordicpending": "否",
            "cpidangtimes": format!("{times}次"),
            "isrobber": "0",
            "largeclaims": if idx > 42 { "是" } else { "否" },
            "iseffectiveCPI": "1",
            "iseffectiveMVL": "1",
            "isburned": "3",
            "cmidangtimes": format!("{}次", (idx + 1) % 3),
            "iswaterflooded": "3",
            "iseffectiveTPL": "1",
            "inscompensation": "否",
            "isseriescoverCPI": "1",
            "iseffectiveCMI": "1",
            "largeamount": grade,
            "isseriescoverCDR": "1",
            "recordIwriteoff": "否"
        },
        "caClaimDetailsList": [{
            "vehiclelossamount": grade,
            "accidentliab": pick(&["1", "2", "3"], idx, "1"),
            "claimstatus": "5",
            "lossoccurdate": format!("202{}年{:02}月{:02}日", 2 + (idx % 4), (idx % 12) + 1, (idx % 27) + 1)
        }]
    })
}

fn sample_antifraud(product_id: &str, idx: usize) -> Value {
    let score = format!("{}.{:02}", 10 + (idx % 75), (idx * 17) % 100);
    let frame_hash = format!(
        "49d3c1ef73a593986993271c{:08x}",
        0x754f_0000_u32 + u32::try_from(idx).unwrap_or(0)
    );
    if product_id == "30000128" {
        json!({
            "Total": score,
            "FrameNo": frame_hash,
            "b19": score,
            "1": format!("{}", idx % 3),
            "2": format!("{}", (idx + 1) % 2)
        })
    } else {
        json!({
            "Total": score,
            "FrameNo": frame_hash,
            "b19": score,
            "frontBumper": if idx.is_multiple_of(3) { "1" } else { "0" },
            "rearBumper": if idx.is_multiple_of(4) { "1" } else { "0" }
        })
    }
}
