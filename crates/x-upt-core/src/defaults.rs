//! Built-in deterministic default posts (1,020 records) and 3-scene benchmark images (100 PNGs).

use std::io::Cursor;
use std::sync::OnceLock;

use image::{DynamicImage, ImageFormat, Rgb, RgbImage};

use crate::imgs::{PhotoScene, average_hash};
use crate::services::Post;

/// Total count of built-in default posts (`1..=1020`).
pub const DEFAULT_POST_COUNT: usize = 1020;

/// Total count of built-in default benchmark images (`img_001.png`..=`img_100.png`).
pub const DEFAULT_IMAGE_COUNT: usize = 100;

const GENERATED_FIRST_ID: u64 = 21;
const GENERATED_LAST_ID: u64 = 1020;
const IMAGE_EDGE: u32 = 120;

const SYSTEMS: &[&str] = &[
    "Kafka",
    "Redis",
    "MySQL",
    "Nginx",
    "Kubernetes",
    "Nacos",
    "Pulsar",
    "ClickHouse",
    "MinIO",
    "PostgreSQL",
    "RabbitMQ",
    "Elasticsearch",
];

const TOPICS: &[&str] = &[
    "鉴权", "对账", "缓存", "队列", "配置", "监控", "发布", "扩容", "限流", "审计", "调度", "存储",
];

const VERBS: &[&str] = &[
    "优化", "迁移", "重构", "治理", "接入", "排查", "降级", "加固",
];

const SHARED_TITLES: &[&str] = &[
    "重复告警收敛方案",
    "夜间批次失败复盘",
    "配置热更新回滚演练",
    "慢查询治理周报",
    "证书到期巡检",
];

const ERRORS: &[&str] = &[
    "ECONNRESET",
    "SQLSTATE 40001",
    "502 Bad Gateway",
    "429 Too Many Requests",
    "context deadline exceeded",
];

const REST_USERS: [u64; 34] = [
    1, 2, 3, 4, 5, 8, 9, 11, 12, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30,
    31, 32, 33, 34, 35, 36, 38, 39, 40,
];

/// Pre-encoded built-in benchmark image ready for initial seeding or reset.
#[derive(Debug, Clone)]
pub struct DefaultImageSpec {
    /// Deterministic filename (`img_001.png`..=`img_100.png`).
    pub filename: String,
    /// Assigned scene (`1..=40` cover, `41..=70` avatar, `71..=100` banner).
    pub scene: PhotoScene,
    /// MIME type (`image/png`).
    pub mime: &'static str,
    /// Pixel width (`120`).
    pub width: u32,
    /// Pixel height (`120`).
    pub height: u32,
    /// 16-char lowercase hex of 64-bit perceptual average hash.
    pub ahash: String,
    /// Encoded PNG bytes.
    pub bytes: Vec<u8>,
}

/// Returns the cached slice of all 1,020 built-in deterministic default posts (`id = 1..=1020`).
#[must_use]
pub fn default_posts() -> &'static [Post] {
    static POSTS: OnceLock<Vec<Post>> = OnceLock::new();
    POSTS.get_or_init(|| {
        let mut all = Vec::with_capacity(DEFAULT_POST_COUNT);
        all.extend(fixed_posts());
        all.extend((GENERATED_FIRST_ID..=GENERATED_LAST_ID).map(generate_post));
        all
    })
}

/// Returns the cached slice of all 100 built-in deterministic default PNG benchmark images.
///
/// # Errors
/// Returns an error description if in-memory PNG encoding or perceptual hashing fails.
pub fn default_images() -> Result<&'static [DefaultImageSpec], String> {
    static IMAGES: OnceLock<Result<Vec<DefaultImageSpec>, String>> = OnceLock::new();
    let res = IMAGES.get_or_init(|| {
        let mut out = Vec::with_capacity(DEFAULT_IMAGE_COUNT);
        for index in 1..=100u32 {
            out.push(build_default_image(index)?);
        }
        Ok(out)
    });
    match res {
        Ok(list) => Ok(list.as_slice()),
        Err(msg) => Err(msg.clone()),
    }
}

fn fixed_posts() -> Vec<Post> {
    let raw: [(u64, u64, &str, &str); 20] = [
        (
            1,
            1,
            "sunt aut facere repellat provident occaecati excepturi optio reprehenderit",
            "quia et suscipit\nsuscipit recusandae consequuntur expedita et cum\nreprehenderit molestiae ut ut quas totam\nnostrum rerum est autem sunt rem eveniet architecto",
        ),
        (
            1,
            2,
            "qui est esse",
            "est rerum tempore vitae\nsequi sint nihil reprehenderit dolor beatae ea dolores neque\nfugiat blanditiis voluptate porro vel nihil molestiae ut reiciendis\nqui aperiam non debitis possimus qui neque nisi nulla",
        ),
        (
            1,
            3,
            "ea molestias quasi exercitationem repellat qui ipsa sit aut",
            "et iusto sed quo iure\nvoluptatem occaecati omnis eligendi aut ad\nvoluptatem doloribus vel accusantium quis pariatur\nmolestiae porro eius odio et labore et velit aut",
        ),
        (
            1,
            4,
            "eum et est occaecati",
            "ullam et saepe reiciendis voluptatem adipisci\nsit amet autem assumenda provident rerum culpa\nquis hic commodi nesciunt rem tenetur doloremque ipsam iure\nquis sunt voluptatem rerum illo velit",
        ),
        (
            1,
            5,
            "nesciunt quas odio",
            "repudiandae veniam quaerat sunt sed\nalias aut fugiat sit autem sed est\nvoluptatem omnis possimus esse voluptatibus quis\nest aut tenetur dolor neque",
        ),
        (
            2,
            6,
            "Pricing API 接入方案设计与实现",
            "设计并实现统一费率 Pricing API 的接入方案，支持多币种实时汇率转换与阶梯费率计算，需保证高可用与低延迟响应",
        ),
        (
            2,
            7,
            "用户鉴权中间件重构",
            "将现有 RBAC 鉴权中间件重构为基于 JWT + OAuth2.0 的双模鉴权体系，支持服务间调用与用户态请求的统一拦截与放行",
        ),
        (
            2,
            8,
            "支付对账系统延迟优化",
            "分析支付对账系统每日峰值期的高延迟问题，优化数据库查询索引与批处理策略，将 T+1 对账完成时间从 6 小时压缩至 30 分钟内",
        ),
        (
            3,
            9,
            "Gateway 熔断降级策略升级",
            "基于 Sentinel 实现 API Gateway 的细粒度熔断降级策略，按接口维度配置 QPS 阈值与慢调用比例，保障核心交易链路稳定性",
        ),
        (
            3,
            10,
            "分布式事务 Seata AT 模式迁移",
            "将原有 TCC 模式的分布式事务逐步迁移至 Seata AT 模式，降低业务侵入性，同时保证最终一致性及全局事务的隔离级别",
        ),
        (
            3,
            11,
            "全链路压测方案设计与执行",
            "设计基于 ChaosBlade + JMeter 的全链路压测方案，覆盖网关、应用、中间件、数据库四层，输出各节点容量水位与瓶颈分析报告",
        ),
        (
            4,
            12,
            "配置中心 Apollo 到 Nacos 迁移",
            "制定 Apollo 到 Nacos 的平滑迁移方案，支持配置双向同步与灰度切换，确保存量应用无感迁移并兼容历史配置格式",
        ),
        (
            4,
            13,
            "异步任务消息队列选型与实践",
            "对比 RocketMQ、RabbitMQ、Pulsar 三种消息队列在异步任务场景下的吞吐、延迟与运维成本，选定 RocketMQ 并完成核心业务的消息异步化改造",
        ),
        (
            4,
            14,
            "容器化部署 K8s 迁移方案",
            "将传统 VM 部署的 20+ 微服务迁移至 K8s 集群，设计 Helm Chart 模板与 ArgoCD 持续交付流水线，实现灰度发布与自动扩缩容",
        ),
        (
            5,
            15,
            "数据库分库分表 ShardingSphere 实践",
            "针对订单表日均千万级数据量，基于 ShardingSphere 实施分库分表方案，按用户 ID 哈希分 16 库 64 表，查询延迟降低 90%",
        ),
        (
            5,
            16,
            "日志采集系统 ELK 到 Loki 迁移",
            "为降低日志存储成本，将 ELK 日志系统迁移至 Grafana Loki + MinIO 方案，存储成本降低 70%，查询性能提升 3 倍",
        ),
        (
            5,
            17,
            "单元测试覆盖率提升专项",
            "制定增量代码 90%、存量代码 60% 的覆盖率目标，引入 cargo-nextest + tarpaulin 工具链，建设 CI 门禁阻止覆盖率下滑",
        ),
        (
            6,
            18,
            "gRPC 双向流推送服务设计",
            "基于 gRPC 双向流模式设计实时行情推送服务，支持百万级并发连接与 10ms 以内消息投递延迟，实现客户端断线重连与消息补推",
        ),
        (
            6,
            19,
            "OpenTelemetry 可观测性建设",
            "基于 OpenTelemetry 统一 Trace/Metric/Log 三点数据采集，接入 Jaeger 分布式追踪与 Prometheus 监控告警，实现端到端可观测性覆盖",
        ),
        (
            6,
            20,
            "Redis 缓存一致性治理",
            "针对缓存与数据库一致性问题，设计基于 Canal + MQ 的最终一致性方案，配合本地缓存双删策略，将缓存不一致窗口缩短至 100ms 以内",
        ),
    ];
    raw.into_iter()
        .map(|(user_id, id, title, body)| Post {
            user_id,
            id,
            title: title.to_string(),
            body: body.to_string(),
        })
        .collect()
}

fn mix(id: u64, salt: u64) -> u64 {
    id.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(salt.wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .rotate_left(13)
}

fn pick<'a>(id: u64, salt: u64, items: &'a [&str]) -> &'a str {
    let len = u64::try_from(items.len()).unwrap_or(1);
    let idx = usize::try_from(mix(id, salt) % len).unwrap_or(0);
    items.get(idx).copied().unwrap_or("")
}

fn user_for_id(id: u64) -> u64 {
    let n = id.saturating_sub(GENERATED_FIRST_ID);
    match n {
        0..=71 => 10,
        72..=143 => 20,
        144..=173 => 6,
        174 => 7,
        175 => 13,
        176 => 37,
        _ => {
            let len = u64::try_from(REST_USERS.len()).unwrap_or(1);
            let idx = usize::try_from((n.saturating_sub(177)) % len).unwrap_or(0);
            REST_USERS.get(idx).copied().unwrap_or(1)
        }
    }
}

fn tag_for(id: u64, user_id: u64) -> &'static str {
    let tag = match mix(id, 9) % 20 {
        0..=2 => "API",
        3..=4 => "网关",
        5 => "超时",
        6 => "timeout",
        7 => "retry",
        8 => "gRPC",
        _ => "",
    };
    if user_id == 6 && tag.contains("gRPC") {
        "protobuf"
    } else {
        tag
    }
}

fn title_for(id: u64, user_id: u64, tag: &str) -> String {
    if mix(id, 1).is_multiple_of(16) {
        return pick(id, 2, SHARED_TITLES).to_string();
    }
    let sys = pick(id, 3, SYSTEMS);
    let topic = pick(id, 4, TOPICS);
    let verb = pick(id, 5, VERBS);
    let mut title = if mix(id, 11).is_multiple_of(5) {
        format!("{sys} {topic} {verb} playbook #{id}")
    } else {
        format!("{sys}{topic}{verb}专项")
    };
    if !tag.is_empty() && mix(id, 12).is_multiple_of(2) {
        title.push(' ');
        title.push_str(tag);
    }
    if user_id == 6 && title.contains("gRPC") {
        title = title.replace("gRPC", "HTTP2");
    }
    title
}

fn body_for(id: u64, user_id: u64, tag: &str, title: &str) -> String {
    let sys = pick(id, 3, SYSTEMS);
    let err = pick(id, 6, ERRORS);
    let ticket = format!("INC-{id:04}");
    let trace = format!("trc-{:016x}", mix(id, 7));
    let mut body =
        format!("工单 {ticket}：{title}\n涉及 {sys}，最近一次错误 {err}，trace={trace}。");
    if !tag.is_empty() {
        body.push_str(&format!("\n关键词 {tag} 出现在变更窗口与回滚检查清单中。"));
    }
    if mix(id, 8).is_multiple_of(7) {
        let para = format!(
            "\n复盘记录 {ticket}：变更单已合并到生产，观察期 30 分钟。\n\
             1) 核对 {sys} 连接池与超时；2) 对照 {err} 是否复现；3) 保留 {trace} 供审计。\n\
             附：灰度 5% → 20% → 100%，每档核对错误率与 P99。下游调用方需准备 retry 与熔断阈值。"
        );
        body.push_str(&para.repeat(6));
    }
    if user_id == 6 {
        body = body.replace("gRPC", "HTTP2");
    }
    body
}

fn generate_post(id: u64) -> Post {
    let user_id = user_for_id(id);
    let tag = tag_for(id, user_id);
    let title = title_for(id, user_id, tag);
    let body = body_for(id, user_id, tag, &title);
    Post {
        user_id,
        id,
        title,
        body,
    }
}

fn scene_for_index(index: u32) -> PhotoScene {
    match index {
        1..=40 => PhotoScene::ArticleCover,
        41..=70 => PhotoScene::Avatar,
        _ => PhotoScene::Banner,
    }
}

fn f64_to_u8_floor(val: f64) -> u8 {
    let clamped = val.clamp(0.0, 255.0);
    let mut lo: u16 = 0;
    let mut hi: u16 = 255;
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let mid_u8 = u8::try_from(mid).unwrap_or(255);
        if f64::from(mid_u8) <= clamped {
            lo = mid;
        } else {
            hi = mid.saturating_sub(1);
        }
    }
    u8::try_from(lo).unwrap_or(0)
}

fn pixel_for_pattern(index: u32, x: u32, y: u32) -> Rgb<u8> {
    let w_f = f64::from(IMAGE_EDGE);
    let idx_f = f64::from(index);
    match index % 4 {
        0 => {
            let r = f64_to_u8_floor((f64::from(x) / w_f) * 255.0);
            let g = f64_to_u8_floor((f64::from(y) / w_f) * 255.0);
            let b = f64_to_u8_floor((idx_f / 100.0) * 255.0);
            Rgb([r, g, b])
        }
        1 => {
            let half = f64::from(IMAGE_EDGE / 2);
            let dx = f64::from(x) - half;
            let dy = f64::from(y) - half;
            let dist = (dx * dx + dy * dy).sqrt();
            let r = f64_to_u8_floor((dist / 50.0).sin().abs() * 255.0);
            let g = f64_to_u8_floor((idx_f / 100.0) * 255.0);
            let b = f64_to_u8_floor((f64::from(x) / w_f) * 255.0);
            Rgb([r, g, b])
        }
        2 => {
            if x % 12 < 2 || y % 12 < 2 {
                Rgb([255, 255, 255])
            } else {
                let r = u8::try_from((index * 2) % 256).unwrap_or(0);
                let g = u8::try_from(x % 256).unwrap_or(0);
                let b = u8::try_from(y % 256).unwrap_or(0);
                Rgb([r, g, b])
            }
        }
        _ => {
            let val = (x + y + index * 5) % 255;
            let r = u8::try_from(val).unwrap_or(0);
            let g = u8::try_from(255 - val).unwrap_or(0);
            let b = u8::try_from((x * y) % 255).unwrap_or(0);
            Rgb([r, g, b])
        }
    }
}

fn build_default_image(index: u32) -> Result<DefaultImageSpec, String> {
    let mut img = RgbImage::new(IMAGE_EDGE, IMAGE_EDGE);
    for (x, y, px) in img.enumerate_pixels_mut() {
        *px = pixel_for_pattern(index, x, y);
    }
    let dyn_img = DynamicImage::ImageRgb8(img);
    let hash = average_hash(&dyn_img).ok_or_else(|| "default image aHash failed".to_string())?;
    let mut bytes = Vec::new();
    let mut cursor = Cursor::new(&mut bytes);
    dyn_img
        .write_to(&mut cursor, ImageFormat::Png)
        .map_err(|e| format!("encode default png failed: {e}"))?;

    Ok(DefaultImageSpec {
        filename: format!("img_{index:03}.png"),
        scene: scene_for_index(index),
        mime: "image/png",
        width: IMAGE_EDGE,
        height: IMAGE_EDGE,
        ahash: format!("{hash:016x}"),
        bytes,
    })
}
