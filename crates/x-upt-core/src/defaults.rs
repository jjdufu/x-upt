//! Built-in deterministic default posts (1,020 records) and 3-scene benchmark images (500 JPEGs, 20-80 KB).

use std::sync::OnceLock;

use image::RgbImage;
use image::codecs::jpeg::JpegEncoder;

use crate::imgs::{PhotoScene, average_hash, load_image_bytes};
use crate::services::Post;

/// Total count of built-in default posts (`1..=1020`).
pub const DEFAULT_POST_COUNT: usize = 1020;

/// Total count of built-in default benchmark images (`img_001.jpg`..=`img_500.jpg`).
pub const DEFAULT_IMAGE_COUNT: usize = 500;

/// Minimum target byte size of each built-in benchmark JPEG (`20 KiB`).
pub const DEFAULT_IMAGE_MIN_BYTES: usize = 20 * 1024;

/// Maximum target byte size of each built-in benchmark JPEG (`80 KiB`).
pub const DEFAULT_IMAGE_MAX_BYTES: usize = 80 * 1024;

const GENERATED_FIRST_ID: u64 = 21;
const GENERATED_LAST_ID: u64 = 1020;
const DEFAULT_IMAGE_LAST_INDEX: u32 = 500;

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
    /// Deterministic filename (`img_001.jpg`..=`img_500.jpg`).
    pub filename: String,
    /// Assigned scene (`1..=200` cover, `201..=350` avatar, `351..=500` banner).
    pub scene: PhotoScene,
    /// MIME type (`image/jpeg`).
    pub mime: &'static str,
    /// Pixel width.
    pub width: u32,
    /// Pixel height.
    pub height: u32,
    /// 16-char lowercase hex of 64-bit perceptual average hash.
    pub ahash: String,
    /// Encoded JPEG bytes (`20 KiB`..=`80 KiB`).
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

/// Generates all 500 built-in deterministic default JPEG benchmark images (`20 KiB`..=`80 KiB`) on demand.
///
/// Images are generated in parallel across available CPU cores and are not cached in a process-wide
/// static so runtime memory is only held by the active snapshot.
///
/// # Errors
/// Returns an error description if in-memory JPEG encoding or perceptual hashing fails.
pub fn default_images() -> Result<Vec<DefaultImageSpec>, String> {
    let workers = std::thread::available_parallelism()
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(1)
        .clamp(1, 8);
    let total = usize::try_from(DEFAULT_IMAGE_LAST_INDEX).unwrap_or(DEFAULT_IMAGE_COUNT);
    let chunk_size = total.div_ceil(workers);

    let chunks: Result<Vec<Vec<DefaultImageSpec>>, String> = std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(workers);
        for w in 0..workers {
            let start = w * chunk_size + 1;
            let end = ((w + 1) * chunk_size).min(total);
            if start > end {
                break;
            }
            handles.push(
                scope.spawn(move || -> Result<Vec<DefaultImageSpec>, String> {
                    let mut part = Vec::with_capacity(end - start + 1);
                    for idx_usize in start..=end {
                        let index = u32::try_from(idx_usize).unwrap_or(1);
                        part.push(build_default_image(index)?);
                    }
                    Ok(part)
                }),
            );
        }
        let mut all = Vec::with_capacity(handles.len());
        for handle in handles {
            let part = handle
                .join()
                .map_err(|_| "default image worker thread panicked".to_string())??;
            all.push(part);
        }
        Ok(all)
    });

    let mut out = Vec::with_capacity(DEFAULT_IMAGE_COUNT);
    for part in chunks? {
        out.extend(part);
    }
    Ok(out)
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
        1..=200 => PhotoScene::ArticleCover,
        201..=350 => PhotoScene::Avatar,
        _ => PhotoScene::Banner,
    }
}

fn dims_for_scene(scene: PhotoScene, seed: u64) -> (u32, u32) {
    match scene {
        PhotoScene::Avatar => match seed % 3 {
            0 => (480, 640),
            1 => (540, 720),
            _ => (600, 800),
        },
        PhotoScene::ArticleCover => match seed % 3 {
            0 => (640, 480),
            1 => (720, 540),
            _ => (800, 600),
        },
        PhotoScene::Banner => match seed % 2 {
            0 => (800, 450),
            _ => (960, 540),
        },
    }
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn byte_from_u64(v: u64) -> u8 {
    u8::try_from(v & 0xFF).unwrap_or(0)
}

fn clamp_i32_u8(v: i32) -> u8 {
    u8::try_from(v.clamp(0, 255)).unwrap_or(0)
}

fn target_bytes_for_index(index: u32) -> usize {
    let idx = u64::from(index);
    // Triangular-like continuous distribution across 21 KiB..=79 KiB (median ~48 KiB).
    let span = u64::try_from(DEFAULT_IMAGE_MAX_BYTES - DEFAULT_IMAGE_MIN_BYTES - 2048).unwrap_or(1);
    let u1 = splitmix64(idx.wrapping_mul(0x517C_C1B7_2722_0A95) ^ 0x101) % span;
    let u2 = splitmix64(idx.wrapping_mul(0x2545_F491_4F6C_DD1D) ^ 0x202) % span;
    let mixed = if index.is_multiple_of(5) {
        // Keep tails populated near 20-30 KB and 70-80 KB.
        u1
    } else {
        (u1 + u2) / 2
    };
    DEFAULT_IMAGE_MIN_BYTES + 1024 + usize::try_from(mixed).unwrap_or(0)
}

#[derive(Clone, Copy)]
struct ImageParams {
    w: i32,
    h: i32,
    bg_r: i32,
    bg_g: i32,
    bg_b: i32,
    grad_rx: i32,
    grad_gy: i32,
    grad_bxy: i32,
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
    fg_r: i32,
    fg_g: i32,
    fg_b: i32,
    acc_x: i32,
    acc_y: i32,
    acc_r2: i64,
    acc_dr: i32,
    acc_dg: i32,
    acc_db: i32,
    noise_mask: u64,
    noise_half: i32,
    is_avatar: bool,
    seed: u64,
}

impl ImageParams {
    fn from_index(
        index: u32,
        scene: PhotoScene,
        width: u32,
        height: u32,
        target_bytes: usize,
    ) -> Self {
        let idx = u64::from(index);
        let h1 = splitmix64(idx ^ 0xA001);
        let h2 = splitmix64(idx ^ 0xB002);
        let h3 = splitmix64(idx ^ 0xC003);
        let h4 = splitmix64(idx ^ 0xD004);
        let w = i32::try_from(width).unwrap_or(480);
        let h = i32::try_from(height).unwrap_or(640);
        let is_avatar = scene == PhotoScene::Avatar;

        let cx =
            (w / 3) + i32::try_from(h2 % u64::try_from((w / 3).max(1)).unwrap_or(1)).unwrap_or(0);
        let cy = if is_avatar {
            (h * 32 / 100)
                + i32::try_from(h2.rotate_right(16) % u64::try_from((h / 6).max(1)).unwrap_or(1))
                    .unwrap_or(0)
        } else {
            (h / 4)
                + i32::try_from(h2.rotate_right(16) % u64::try_from((h / 2).max(1)).unwrap_or(1))
                    .unwrap_or(0)
        };
        let rx = (w * 20 / 100)
            + i32::try_from(h3 % u64::try_from((w / 8).max(1)).unwrap_or(1)).unwrap_or(0);
        let ry = if is_avatar {
            (h * 22 / 100)
                + i32::try_from(h3.rotate_right(12) % u64::try_from((h / 10).max(1)).unwrap_or(1))
                    .unwrap_or(0)
        } else {
            (h * 20 / 100)
                + i32::try_from(h3.rotate_right(12) % u64::try_from((h / 6).max(1)).unwrap_or(1))
                    .unwrap_or(0)
        };

        let acc_x = i32::try_from(h4 % u64::try_from(w.max(1)).unwrap_or(1)).unwrap_or(0);
        let acc_y =
            i32::try_from(h4.rotate_right(20) % u64::try_from(h.max(1)).unwrap_or(1)).unwrap_or(0);
        let acc_rad =
            i64::from((w.min(h) / 5) + i32::try_from(h4.rotate_right(40) % 60).unwrap_or(0));

        // Higher target size gets richer high-frequency sensor grain so JPEG encoding naturally spans 20-80 KB.
        let ratio = ((target_bytes.saturating_sub(DEFAULT_IMAGE_MIN_BYTES)) * 100)
            / (DEFAULT_IMAGE_MAX_BYTES - DEFAULT_IMAGE_MIN_BYTES).max(1);
        let (noise_mask, noise_half): (u64, i32) = if ratio < 30 {
            (15, 7)
        } else if ratio < 70 {
            (31, 15)
        } else {
            (63, 31)
        };

        let (fg_r, fg_g, fg_b) = if is_avatar {
            (
                188 + i32::from(byte_from_u64(h3)) % 52,
                142 + i32::from(byte_from_u64(h3 >> 8)) % 48,
                118 + i32::from(byte_from_u64(h3 >> 16)) % 44,
            )
        } else {
            (
                40 + i32::from(byte_from_u64(h3)) % 190,
                40 + i32::from(byte_from_u64(h3 >> 8)) % 190,
                40 + i32::from(byte_from_u64(h3 >> 16)) % 190,
            )
        };

        Self {
            w,
            h,
            bg_r: 35 + i32::from(byte_from_u64(h1)) % 150,
            bg_g: 35 + i32::from(byte_from_u64(h1 >> 8)) % 150,
            bg_b: 35 + i32::from(byte_from_u64(h1 >> 16)) % 150,
            grad_rx: i32::from(byte_from_u64(h1 >> 24)) % 140 - 70,
            grad_gy: i32::from(byte_from_u64(h1 >> 32)) % 140 - 70,
            grad_bxy: i32::from(byte_from_u64(h1 >> 40)) % 120 - 60,
            cx,
            cy,
            rx: rx.max(24),
            ry: ry.max(24),
            fg_r,
            fg_g,
            fg_b,
            acc_x,
            acc_y,
            acc_r2: acc_rad * acc_rad,
            acc_dr: i32::from(byte_from_u64(h2 >> 32)) % 120 - 60,
            acc_dg: i32::from(byte_from_u64(h2 >> 40)) % 120 - 60,
            acc_db: i32::from(byte_from_u64(h2 >> 48)) % 120 - 60,
            noise_mask,
            noise_half,
            is_avatar,
            seed: splitmix64(idx ^ 0xE005),
        }
    }
}

fn render_synthetic_rgb(params: ImageParams) -> RgbImage {
    let width = u32::try_from(params.w).unwrap_or(480);
    let height = u32::try_from(params.h).unwrap_or(640);
    let total_bytes = usize::try_from(width)
        .unwrap_or(480)
        .saturating_mul(usize::try_from(height).unwrap_or(640))
        .saturating_mul(3);
    let mut raw = Vec::with_capacity(total_bytes);
    let rx2 = i64::from(params.rx) * i64::from(params.rx);
    let ry2 = i64::from(params.ry) * i64::from(params.ry);
    let rhs = rx2 * ry2;
    let shoulder_y = params.cy + params.ry + (params.ry / 4);
    let shoulder_rx = (params.rx * 17) / 10;
    let shoulder_rx2 = i64::from(shoulder_rx) * i64::from(shoulder_rx);
    let mut rng = params.seed;
    let w_plus_h = (params.w + params.h).max(1);

    for y in 0..params.h {
        let g_row = params.bg_g + (params.grad_gy * y) / params.h;
        let ady2 = i64::from(y - params.acc_y) * i64::from(y - params.acc_y);
        let dy_term = i64::from(y - params.cy) * i64::from(y - params.cy) * rx2;
        let eye_band =
            params.is_avatar && y > params.cy - (params.ry / 4) && y < params.cy - (params.ry / 10);
        let mouth_band =
            params.is_avatar && y > params.cy + (params.ry / 3) && y < params.cy + (params.ry / 2);
        let in_shoulder_y = params.is_avatar && y >= shoulder_y;

        for x in 0..params.w {
            let mut r = params.bg_r + (params.grad_rx * x) / params.w;
            let mut g = g_row;
            let mut b = params.bg_b + (params.grad_bxy * (x + y)) / w_plus_h;

            let adx = i64::from(x - params.acc_x);
            if adx * adx + ady2 < params.acc_r2 {
                r += params.acc_dr;
                g += params.acc_dg;
                b += params.acc_db;
            }

            let dx = i64::from(x - params.cx);
            if dx * dx * ry2 + dy_term <= rhs {
                let shade = i32::try_from((dx * 28) / i64::from(params.rx)).unwrap_or(0);
                r = params.fg_r - shade;
                g = params.fg_g - (shade / 2);
                b = params.fg_b - (shade / 2);
                if eye_band {
                    let eye_x = (x - params.cx).abs();
                    if eye_x > params.rx / 6 && eye_x < params.rx / 2 {
                        r -= 78;
                        g -= 72;
                        b -= 68;
                    }
                } else if mouth_band && (x - params.cx).abs() < params.rx / 3 {
                    r -= 32;
                    g -= 52;
                    b -= 48;
                }
            } else if in_shoulder_y && dx * dx <= shoulder_rx2 {
                r = (params.bg_r ^ 0x5A) & 0xBF;
                g = (params.bg_g ^ 0x3C) & 0xBF;
                b = (params.bg_b ^ 0x6E) & 0xBF;
            }

            let wave = (((x + y) >> 4) & 1) * 9 - 4;
            rng = rng
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let n1 = i32::from(byte_from_u64((rng >> 32) & params.noise_mask)) - params.noise_half;
            let n2 = i32::from(byte_from_u64((rng >> 40) & params.noise_mask)) - params.noise_half;
            let n3 = i32::from(byte_from_u64((rng >> 48) & params.noise_mask)) - params.noise_half;

            raw.push(clamp_i32_u8(r + wave + n1));
            raw.push(clamp_i32_u8(g - wave + n2));
            raw.push(clamp_i32_u8(b + n3));
        }
    }
    RgbImage::from_raw(width, height, raw).unwrap_or_else(|| RgbImage::new(width, height))
}

fn encode_jpeg_with_quality(img: &RgbImage, quality: u8) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::with_capacity(64 * 1024);
    let mut encoder = JpegEncoder::new_with_quality(&mut bytes, quality);
    encoder
        .encode_image(img)
        .map_err(|e| format!("encode default jpeg failed: {e}"))?;
    Ok(bytes)
}

fn encode_jpeg_to_target(img: &RgbImage, target_bytes: usize) -> Result<Vec<u8>, String> {
    let mut lo: u8 = 15;
    let mut hi: u8 = 96;
    let initial_q = u8::try_from(
        42 + ((target_bytes.saturating_sub(DEFAULT_IMAGE_MIN_BYTES)) * 46)
            / (DEFAULT_IMAGE_MAX_BYTES - DEFAULT_IMAGE_MIN_BYTES).max(1),
    )
    .unwrap_or(68)
    .clamp(lo, hi);

    let mut q = initial_q;
    let mut best: Option<Vec<u8>> = None;

    for _ in 0..6 {
        let bytes = encode_jpeg_with_quality(img, q)?;
        let len = bytes.len();
        let in_bounds = (DEFAULT_IMAGE_MIN_BYTES..=DEFAULT_IMAGE_MAX_BYTES).contains(&len);
        let diff = len.abs_diff(target_bytes);
        let is_better = match &best {
            None => true,
            Some(prev) => {
                let prev_in =
                    (DEFAULT_IMAGE_MIN_BYTES..=DEFAULT_IMAGE_MAX_BYTES).contains(&prev.len());
                match (in_bounds, prev_in) {
                    (true, false) => true,
                    (false, true) => false,
                    _ => diff < prev.len().abs_diff(target_bytes),
                }
            }
        };
        if is_better {
            best = Some(bytes);
        }
        if in_bounds && diff <= 4096 {
            break;
        }
        if len < target_bytes {
            lo = q.saturating_add(1).min(hi);
        } else {
            hi = q.saturating_sub(1).max(lo);
        }
        let next_q = lo.midpoint(hi);
        if next_q == q {
            break;
        }
        q = next_q;
    }

    best.ok_or_else(|| "encode default jpeg produced no output".to_string())
}

fn build_default_image(index: u32) -> Result<DefaultImageSpec, String> {
    let scene = scene_for_index(index);
    let dim_seed = splitmix64(u64::from(index) ^ 0xF006);
    let (width, height) = dims_for_scene(scene, dim_seed);
    let target_bytes = target_bytes_for_index(index);
    let params = ImageParams::from_index(index, scene, width, height, target_bytes);
    let img = render_synthetic_rgb(params);
    let bytes = encode_jpeg_to_target(&img, target_bytes)?;
    // Hash the decoded JPEG bytes so comparing the exact stored file always yields Hamming distance 0.
    let decoded = load_image_bytes(&bytes)?;
    let hash = average_hash(&decoded).ok_or_else(|| "default image aHash failed".to_string())?;

    Ok(DefaultImageSpec {
        filename: format!("img_{index:03}.jpg"),
        scene,
        mime: "image/jpeg",
        width,
        height,
        ahash: format!("{hash:016x}"),
        bytes,
    })
}
