# WebUI 全站排版交互重构、64 项产品样本增删管理、全量内嵌接口文档与日志搜索

## 背景

通过 `chrome-devtools` MCP 在桌面端（1440×900）与移动端小屏（390×844）下全量巡检控制台各页面，集中解决卡片内按钮随文案行数上下浮动、Tailwind CSS v4 默认按钮无手型光标与无外边框、悬停与点击交互反馈弱、局域网 HTTP 非安全上下文剪贴板复制报错、小屏横向滚动溢出、中英文混排冗余、64 项信封业务产品缺乏 50 条预设数据展示与增删入口、代码预览未格式化难框选复制、64 份接口文档未完整内嵌至页面以及日志页缺少全文搜索等问题。

## 代码

- **`crates/x-upt-core`**：
  - 在 `products.rs` 新增 `ProductCustomSample`、`ProductSampleView`、`build_product_samples_view` 与 `pick_active_product_sample`，支持按产品维护内置 50 条预设样本移除列表与自定义样本追加池。
  - 新增 `products_docs.rs` 与 `products_docs_data.rs`，从 64 份脱敏接口规范文档提取完整请求参数表、响应参数表、状态码说明与多行格式化 JSON / `curl` 示例；在 `domain.rs` 与 `docs_model.rs` 清理中英文混排名称，仅保留纯中文与标准英文协议名词。
- **`crates/x-upt-store`、`crates/x-upt-fronts`、`crates/x-upt`**：
  - 在 `ops_products.rs` 与 `api_control.rs` 新增产品样本列表查询、自定义样本新增、内置或自定义样本单条删除（启用状态下保护至少保留 1 条样本）及一键恢复默认 50 条样本接口。
  - 在 `api_assets.rs` 新增 `GET /api/v1/docs/products` 返回全部 64 项产品实时端口内嵌文档；在 `logger.rs` 为 `AccessLogger::query_recent` 增加请求方法过滤与跨字段全文关键词（路径、业务标识、查询参数、客户端、来源 IP、错误信息与请求响应报文）大小写不敏感检索。
- **`web/`**：
  - 重构 `style.css`、`UiButton.vue`、`UiInput.vue`、`UiSelect.vue`、`UiSwitch.vue`、`UiTabs.vue`、`UiDialog.vue`：统一全部按钮与输入框的 `1px` 实线边框、手型光标、悬停微抬升变色、聚焦外发光环与点击按压缩放回弹特效。
  - 重构 `UiCard.vue` 为等高纵向弹性容器（`flex h-full min-w-0 flex-col`），配合 `MethodSwitchCard.vue`、`FrontsView.vue`、`EnvelopeProductsSection.vue`、`ImagesPanel.vue` 的 `mt-auto` 底栏将所有卡片操作按钮统一固定在卡片右下角。
  - 新增 `useClipboard.ts`（兼容局域网非安全上下文复制）与 `UiCodeBlock.vue`，支持 JSON / XML / `curl` 自动格式化缩进、默认自动换行零横向滚动、一键全选框选与复制。
  - 新增 `ProductSamplesDialog.vue` 展示 64 项产品各自的 50 条预设数据，支持来源筛选、关键词过滤、模板填入新增、按条删除与一键恢复默认 50 条；重构 `DocsView.vue` 内嵌全部 64 项业务产品完整文档与 15 个协议面文档，重构 `LogsView.vue`、`ContractsView.vue` 与素材面板支持全文搜索及 390px 小屏零横向溢出。

## 数据库

新增幂等递增迁移 `version = 3`（`envelope_product_samples_crud`）：
- 新建 `envelope_product_deleted_builtins (product_id, sample_idx)` 表记录被移除的内置预设样本序号。
- 新建 `envelope_product_samples (id, product_id, result_code, result_body_json, created_at)` 表及 `product_id` 索引持久化自定义新增样本。

## 配置与契约文档

- 同步更新 `crates/x-upt/admin-openapi.json`（新增 5 个管理端操作，共 44 个操作）与 `docs/SPEC.md` 中的 v3 表结构及管理接口速查表。

## 验证

1. **静态守卫与构建测试**：`check_routes.py`（44 个操作对齐）、`web-guard.py`、`embed-guard.py`、`docs-and-plans-guard.py`、`pnpm --dir web lint/typecheck/test/build`（8 项前端单测通过）、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` 与 `cargo test --workspace --locked` 全部通过。
2. **浏览器双视口逐页复验**：更新本地 `0.0.0.0:18768` 服务后，通过 `chrome-devtools` MCP 连接 `127.0.0.1:9224` 在 `1440×900` 桌面视口与 `390×844` 移动小屏视口下逐页验证：18 张卡片底部右侧按钮间距固定一致（`17px`）、全站按钮 `100%` 具备 `1px` 边框与 `pointer` 光标、8 个路由与子标签在 `390px` 宽度下横向溢出均为 `0px`、产品样本库 `50 -> 新增 51 -> 删除 50 -> 恢复 50` 全链路通过、64 项内嵌产品文档与格式化代码一键框选复制通过、日志全文搜索通过、浏览器控制台零报错。

## 部署说明

- 服务已在本地重新编译并热更新绑定于 `0.0.0.0:18768`（数据目录 `./data` 在启动时已自动无损执行 `v3` 迁移），直接刷新浏览器页面即可使用新版控制台。

## 文件清单

- `crates/x-upt-core/src/{lib.rs,domain.rs,docs_model.rs,products.rs,products_docs.rs,products_docs_data.rs}`
- `crates/x-upt-store/src/{lib.rs,schema.rs,dto.rs,queries.rs,ops_products.rs}`
- `crates/x-upt-fronts/src/{lib.rs,envelope_products.rs,logger.rs}`
- `crates/x-upt/admin-openapi.json`、`crates/x-upt/src/{api_control.rs,api_assets.rs,router.rs}`
- `web/src/{App.vue,style.css}`、`web/src/composables/useClipboard.ts`
- `web/src/api/{types.ts,fronts.ts,docs.ts,logs.ts}`
- `web/src/components/ui/{UiButton.vue,UiCard.vue,UiCodeBlock.vue,UiDialog.vue,UiInput.vue,UiSelect.vue,UiSwitch.vue,UiTabs.vue}`
- `web/src/components/{MethodSwitchCard.vue,EnvelopeProductsSection.vue,ProductSamplesDialog.vue}`
- `web/src/components/assets/{ImagesPanel.vue,PostsPanel.vue,AppsPanel.vue,EnvelopesPanel.vue}`
- `web/src/views/{FrontsView.vue,DocsView.vue,LogsView.vue,ContractsView.vue}`
- `web/src/__tests__/ui-and-guards.spec.ts`、`docs/SPEC.md`
- `changelog/20261202-170932-webui-ux-overhaul-samples-and-embedded-docs.md`
