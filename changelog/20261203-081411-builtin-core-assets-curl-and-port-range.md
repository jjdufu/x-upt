# 20261203-081411 内置默认核心素材、清空恢复能力、控制面 cURL 手册与预留端口段扩宽

## 背景

`x-upt` 此前遵循空库零预置策略，全新部署后需要手工导入帖子与图片素材才能开启 3 个核心业务子接口。本次调整为代码算法确定性内置 1,020 条帖子与 100 张 3 场景基准图片，首次启动或空库升级自动落盘，所有业务子接口与接入面开关默认保持关闭；同时保留完整增删改与导入能力，补充一键恢复默认与清空能力、控制面纯 cURL 操作手册，并将 Compose 预留端口映射段扩宽为 `16000-16049`。

## 代码

- `crates/x-upt-core/src/defaults.rs`、`crates/x-upt-core/src/lib.rs`：新增确定性默认素材生成器（1,020 条帖子与 100 张 120×120 PNG 图片，按 `article_cover` 40 张、`avatar` 30 张、`banner` 30 张分布，进程内 `OnceLock` 缓存并预计算 64 位 `aHash`）及单元测试。
- `crates/x-upt-store/src/schema.rs`、`crates/x-upt-store/src/ops_assets.rs`、`crates/x-upt-store/src/lib.rs`：新增 `clear_all_images`、`reset_default_images`、`clear_all_posts`、`reset_default_posts`（清空操作受运行期依赖锁保护，启用状态下返回 `409 Conflict`），更新存储层单元测试。
- `crates/x-upt/src/api_assets.rs`、`crates/x-upt/src/router.rs`：新增 `DELETE /api/v1/images`、`POST /api/v1/images/reset`、`DELETE /api/v1/posts`、`POST /api/v1/posts/reset` 4 项控制面操作并补充纯 cURL 路径路由单测。
- `web/src/api/assets.ts`、`web/src/components/assets/ImagesPanel.vue`、`web/src/components/assets/PostsPanel.vue`：前端图片与帖子面板新增「恢复默认」与「清空」按钮及二次确认弹窗。
- `test/acceptance.py`、`web/e2e/smoke.spec.ts`：覆盖默认内置素材初始全关状态、清空触发 `409` / `未就绪` 门控拦截、一键恢复默认及自定义导入回归。

## 数据库

- 在 `crates/x-upt-store/src/schema.rs` 新增只追加幂等迁移 `v4`（`seed_default_core_assets`）：当 `posts` 表为空时一次性写入 1,020 条默认帖子，当 `images` 表为空时一次性写入 100 张默认基准图片至 `<data-dir>/images/` 与 `images` 表；已有数据不被覆盖，重启不会重复写入。

## 配置与契约文档

- `crates/x-upt/admin-openapi.json`：同步登记 4 项新增操作（共 36 路径 / 48 操作）。
- `deploy/compose.yml`、`deploy/.env.example`、`Dockerfile`：将预留上游端口映射扩宽为可配置范围 `X_UPT_FRONTS_PORTS=16000-16049`（默认 50 个端口）。
- `IRON_RULES.md`、`AGENTS.md`、`docs/API.md`、`docs/SPEC.md`：更新默认核心素材内置、开关默认关闭、清空与恢复默认及 Compose 预留端口说明。
- `docs/ADMIN_CURL.md`：新增控制面完整 cURL 操作手册，覆盖凭据、核心子接口、15 个接入面、素材、信封、契约与日志操作。

## 验证

- 运行 `python3 .../clean-craft/scripts/lint_copy.py`：`OK: 0 copy anti-patterns found.`
- 运行 `bash scripts/gate/all.sh`：G1（`LINT-GUARD`、`WEB-GUARD`、`DOCS-GUARD`、`ROUTES-GUARD (48 operations)`、`release-test.sh` 26/26、`shellcheck`）、G2（前端 lint/typecheck/vitest 8/8/build、`embed-guard`、`cargo fmt/clippy/test/doc/build --release`）、G3（Playwright 浏览器冒烟、`acceptance.py` 57/57、`envelope_acceptance.py`、热启停、SIGTERM 停机、重启持久化）全绿输出 `ALL GATES PASS`。
- 热替换目标容器二进制后，在 `192.168.50.254` 实机验证：已有空库自动执行迁移 `v4` 补齐 100 张图片与 1,020 条帖子，纯 `curl` 创建凭据、开启 3 核心与 `rest` 接入面（16002），调用 `posts.search`、`photos.render`、`imgdef.compare` 全部通过，运行期清空返回 `409`，停用后清空与一键恢复正常。

## 部署说明

- 已有旧库升级到新镜像重启时，迁移 `v4` 自动在帖子/图片表为空时补齐默认素材，不影响既有业务配置。
- Compose 部署将预留端口段调整为 `16000-16049:16000-16049`（支持通过 `X_UPT_FRONTS_PORTS` 自定义），未开启的接入面不监听容器内端口，通过管理 API 或 WebUI 开启后直接生效。

## 文件清单

- `AGENTS.md`
- `Dockerfile`
- `IRON_RULES.md`
- `crates/x-upt-core/src/defaults.rs`
- `crates/x-upt-core/src/lib.rs`
- `crates/x-upt-store/src/lib.rs`
- `crates/x-upt-store/src/ops_assets.rs`
- `crates/x-upt-store/src/schema.rs`
- `crates/x-upt/admin-openapi.json`
- `crates/x-upt/src/api_assets.rs`
- `crates/x-upt/src/router.rs`
- `deploy/.env.example`
- `deploy/compose.yml`
- `docs/ADMIN_CURL.md`
- `docs/API.md`
- `docs/SPEC.md`
- `test/acceptance.py`
- `web/e2e/smoke.spec.ts`
- `web/src/api/assets.ts`
- `web/src/components/assets/ImagesPanel.vue`
- `web/src/components/assets/PostsPanel.vue`
- `changelog/20261203-081411-builtin-core-assets-curl-and-port-range.md`
