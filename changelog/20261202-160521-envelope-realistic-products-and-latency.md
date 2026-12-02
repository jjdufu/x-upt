# 信封 64 项真实业务产品随机样本模拟、单接口开关与分级随机时延

## 背景

放开 [IRON_RULES.md](../IRON_RULES.md) 中信封接入面仅返回固定 `{ok, reason, hit, fields, digest}` 结构的限制，对 `docs/api-docs/` 中 `运营商三要素核验.docx` 请求示例里的一处真实公网 IP 字面量做无损 XML 脱敏，按 64 份接口文档的真实网关接入规范（`GET /getToken.do` 换票 + `POST /route.do` / `POST /zxIcInfoValidate` 路由 + `30000302` 异步报告查询与文件下载）落地 64 项模拟业务产品接口（每接口内置 50 条真实业务模拟数据随机返回），并为业务子接口、接入面、信封画像与信封产品接口补齐独立开关、WebUI 随机时延调节能力及高并发运行时优化。

## 代码

- **`crates/x-upt-core`**：
  - 在 `domain.rs`、`services.rs`、`preconditions.rs` 新增 `LatencyPolicy { enabled, min_ms, max_ms }`（`0 <= min_ms <= max_ms <= 60000` 毫秒），扩展 `MethodStatus`、`FrontRecord` 与 `EnvelopeProfileSpec` 支持单接口/单画像独立开关和随机时延。
  - 新增 `products.rs`、`products_vehicle.rs`、`products_identity.rs`、`products_enterprise.rs`，按 6 大业务分类（车辆基础与估值 17 项、车险核保与反欺诈 19 项、身份与人像核验 11 项、定位轨迹与运政 7 项、企业工商与征信 7 项、异步报告与下载 3 项）定义全部 64 项产品接口（`30000101`–`30000164`，兼容别名 `30000296 -> 30000110` 及补充轮询 `30000302`），每个接口提供 50 条互不重复的真实模拟业务样本并按文档还原 `resultCode`（`1000` / `1143` / `1174`）与 `resultBody` 形态（对象、数组、纯字符串或序列化 JSON 字符串）。
  - 在 `logger_types.rs` 增加 `appsecret` 查询参数脱敏与 `photo` Base64 字段剥离；在 `docs_model.rs` 动态生成业务产品网关在线文档与上游 OpenAPI 定义。
- **`crates/x-upt-crypto`**：
  - 在 `profile.rs` 与 `pipeline.rs` 支持信封画像级 `enabled` 与 `latency`；在 `nonce.rs` 为 `NonceStore` 与 `EnvelopeTokenStore` 引入 5 秒节流淘汰机制，消除高频并发下的每次请求全表线性扫描。
- **`crates/x-upt-store`**：
  - 新增 `ops_products.rs` 并更新 `schema.rs`、`dto.rs`、`queries.rs`、`ops_switches.rs`、`ops_assets.rs`，支持单接口时延持久化、64 项信封产品接口单条与按分类批量更新，以及 `envelope_token_plain` 在启用业务产品目录时的前置条件校验与运行期依赖保护。
- **`crates/x-upt-fronts`**：
  - 新增 `envelope_products.rs` 承载 `GET /getToken.do`、`POST /route.do`、`POST /zxIcInfoValidate`、`30000302` 异步报告缓存轮询、可选 `callbackUrl` 异步推送及 `GET /files/reports/*.{pdf,png}` 报告下载。
  - 改造 `logger.rs` 使用独立后台有界队列缓冲写线程（64 KiB `BufWriter`）非阻塞落盘 31 列访问日志；在 `fronts_graphql.rs` 使用 `OnceLock<Schema>` 复用编译好的 GraphQL Schema；在 `snapshot.rs` 及全部 15 个接入面落地「单接口/画像时延 > 接入面时延 > 全局默认时延」三级无阻塞随机休眠。
- **`crates/x-upt` 与 `web/`**：
  - 新增 `PUT /api/v1/methods/{method}/latency`、`GET /api/v1/envelope-products`、`PUT /api/v1/envelope-products/batch`、`PUT /api/v1/envelope-products/{product_id}` 四个控制面接口。
  - 更新 `MethodSwitchCard.vue`、`FrontsView.vue` 并新建 `EnvelopeProductsSection.vue`，支持在 WebUI 上按子接口、接入面和 64 项信封业务产品（含分类筛选、关键词检索、批量开关与批量时延）实时切换开关与调节随机时延。

## 数据库

新增幂等递增迁移 `version = 2`（`per_interface_latency_and_envelope_products`）：
- 为 `business_methods` 与 `fronts` 表幂等追加 `latency_enabled`、`latency_min_ms`、`latency_max_ms` 三列（默认关闭独立覆盖，区间默认 `20`–`100` 毫秒）。
- 新建 `envelope_products` 表并幂等初始化 `30000101`–`30000164` 共 64 行产品接口状态记录（初始 `enabled = 0`）。

## 配置与契约文档

- 规则与规范文档：更新 `IRON_RULES.md`，无损脱敏并纳入 `docs/api-docs/` 下全部 64 份 `.docx` 接口文档。
- 管理端契约与在线手册：同步更新 `crates/x-upt/admin-openapi.json`（共 39 个操作）及 `docs/API.md`、`docs/ENVELOPE.md`、`docs/SPEC.md`。

## 验证

1. **静态守卫与构建审计**：`check_routes.py`（39 个操作对齐）、`docs-and-plans-guard.py`、`web-guard.py`、`embed-guard.py`、`lint-guard` 源码扫描、`pnpm --dir web lint/typecheck/test/build`（7 项前端单测全绿）、`cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked`、`cargo test --workspace --locked` 与 `cargo build --release --locked` 全部通过。
2. **单二进制全协议端到端回归**：启动编译后的单二进制，运行 `test/acceptance.py`（54 项核心协议与 10 种鉴权断言全过）与 `test/envelope_acceptance.py`（6 个信封面密码学断言 + 64 项产品网关换票、独立开关 `9960`、50 条随机样本差异性、单接口随机时延、`/zxIcInfoValidate` 及异步报告 PDF 下载共 31 项断言全过），验证 `SIGTERM` 优雅退出与 `SQLite` 重启状态恢复通过。
3. **真实浏览器 MCP 页面验证**：启动单二进制并通过 `chrome-devtools` MCP 连接 `127.0.0.1:9224` 驱动真实 Chrome 页面完成素材与凭据录入、子接口开关与随机时延保存、64 项信封产品单条/按分类批量开关与随机时延调节、`envelope_token_plain` 热绑定、真实上游调用耗时核对、调用日志与在线接口文档核验，浏览器控制台零报错。

## 部署说明

- 本地二进制启动：先构建前端并编译二进制后执行 `./x-upt serve --admin-listen 0.0.0.0:18768 --data-dir ./data`，已有 `v1` 数据库在启动或执行 `./x-upt check --data-dir ./data` 时自动幂等升级至 `v2`。
- WebUI 操作：在「数据与素材 -> 应用凭据」创建调用凭据后，回到「接入面」页面按需开启 `信封业务产品接口` 中的目标接口、调节随机时延区间，并开启 `envelope_token_plain` 接入面即可通过 `/getToken.do` 与 `/route.do`（或 `/zxIcInfoValidate`）发起调用。

## 文件清单

- `.gitignore`、`IRON_RULES.md`
- `docs/api-docs/**`（64 份脱敏后的业务产品接口文档）
- `crates/x-upt-core/src/{lib.rs,domain.rs,services.rs,preconditions.rs,logger_types.rs,docs_model.rs,products.rs,products_vehicle.rs,products_identity.rs,products_enterprise.rs}`
- `crates/x-upt-crypto/src/{lib.rs,nonce.rs,profile.rs,pipeline.rs}`
- `crates/x-upt-store/src/{lib.rs,schema.rs,dto.rs,queries.rs,ops_switches.rs,ops_assets.rs,ops_products.rs}`
- `crates/x-upt-fronts/src/{lib.rs,logger.rs,snapshot.rs,token.rs,jobstore.rs,envelope_products.rs,fronts_gateway.rs,fronts_rest_rpc.rs,fronts_graphql.rs,fronts_grpc.rs,fronts_soap.rs,fronts_ws_job_env.rs}`
- `crates/x-upt/admin-openapi.json`、`crates/x-upt/src/{api_control.rs,router.rs}`
- `web/src/api/{types.ts,status.ts,fronts.ts}`、`web/src/components/{MethodSwitchCard.vue,EnvelopeProductsSection.vue}`、`web/src/views/FrontsView.vue`、`web/src/__tests__/ui-and-guards.spec.ts`
- `docs/{API.md,ENVELOPE.md,SPEC.md}`、`test/envelope_acceptance.py`
- `changelog/20261202-160521-envelope-realistic-products-and-latency.md`
