# 20261202-211206 修复 `/docs` 卡片异常拉高并改为默认展开的索引目录

## 背景

`/docs` 页面此前看起来非常空旷，且通过下拉框与顶部标签页分散展示 64 项信封业务产品接口和 15 项多协议接入面文档。通过 Chrome DevTools 测量 DOM 几何尺寸定位到根因：`UiCard.vue` 默认无条件附加了 `h-full`（`height: 100%`），在两栏 CSS Grid 布局中右栏 `<section data-testid="docs-detail-pane">` 随网格行拉伸到 `1752px` 后，右栏内每张纵向堆叠的卡片都被撑成 `1752px` 高，产生大面积空白。同时接口文档本身结构清晰，更适合去掉分类下拉与标签切换，直接带顺序编号汇总在默认展开的分类索引目录里。

## 代码

- `web/src/components/ui/UiCard.vue`：移除默认的 `h-full` 与 `flex-1`，改为通过显式可选属性 `fullHeight`（默认 `false`）控制卡片是否铺满网格等高行，仅在需要底部按钮对齐的多列网格卡片上开启。
- `web/src/components/MethodSwitchCard.vue`、`web/src/views/FrontsView.vue`、`web/src/components/EnvelopeProductsSection.vue`、`web/src/components/assets/EnvelopesPanel.vue`：在多列等高网格卡片上显式传递 `full-height`，保持右下角操作按钮贴底对齐。
- `web/src/views/ContractsView.vue`：在两栏网格容器上补充 `items-start`，避免左右栏互相拉伸。
- `web/src/views/DocsView.vue`：
  - 移除顶部标签切换与全部分类下拉框（页面内 `select` / `combobox` 数量降为 `0`）。
  - 将 64 项信封业务产品接口与 15 项多协议接入面合并为单一左侧粘性索引目录，按 8 个默认展开的分类标记分组并附带连续顺序编号 `#01`–`#79`，提供关键词全文检索、单组折叠/展开以及全部折叠/展开按钮。
  - 右侧详情区改为紧凑三卡布局（概览与接口地址、请求/响应字段明细与状态码、格式化报文与 `curl` 示例），补充「上一项 / 下一项」顺序浏览按钮，并调整表格列宽避免标签与数据类型异常折行。

## 数据库

无。

## 配置与契约文档

无（管理接口、协议契约及运行配置结构未变化）。

## 验证

- 前端门禁与单元测试：
  - `pnpm --dir web lint`（`eslint --max-warnings 0`）：通过，0 告警。
  - `pnpm --dir web typecheck`（`vue-tsc --noEmit`）：通过。
  - `pnpm --dir web test`（`vitest run`）：1 个测试文件、8 个用例全部通过。
  - `pnpm --dir web build` + `python3 scripts/web-guard.py` + `python3 scripts/embed-guard.py`：`WEB-GUARD PASS`、`EMBED-GUARD PASS (328755 bytes)`。
- 二进制构建：`cargo build --release --locked` 编译通过并热替换本地 `./x-upt`（监听 `0.0.0.0:18768`）。
- Chrome DevTools MCP 实测（`127.0.0.1:9224`）：
  - `1440×900` 桌面端 `/docs`：`selectCount = 0`，8 个分类全部默认展开（`79 / 79`），右栏三张卡片高度恢复为紧凑自然高度（`191px`、`568px`、`758px`，不再是每张 `1752px`），切换协议接入面 `rest`、上一项/下一项及折叠/展开交互均正常，横向溢出 `0px`。
  - `1440×900` 桌面端 `/fronts`：18 张网格卡片底部按钮距卡底与卡右边距均为 `17px`，无回归。
  - `390×844` 移动端 `/docs`、`/fronts`、`/assets-data`、`/contracts`、`/logs` 横向溢出均为 `0px`，控制台错误数为 `0`。

## 部署说明

重新执行前端构建与 `cargo build --release --locked` 生成内嵌新版静态资源的 `x-upt` 单二进制并重启服务即可生效，无需数据迁移或配置调整。

## 文件清单

- `web/src/components/ui/UiCard.vue`
- `web/src/components/MethodSwitchCard.vue`
- `web/src/components/EnvelopeProductsSection.vue`
- `web/src/components/assets/EnvelopesPanel.vue`
- `web/src/views/ContractsView.vue`
- `web/src/views/FrontsView.vue`
- `web/src/views/DocsView.vue`
- `changelog/20261202-211206-docs-compact-indexed-layout.md`
