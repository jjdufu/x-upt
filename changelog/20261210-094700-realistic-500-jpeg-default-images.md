# 内置基准图片升级为 500 张 20–80 KB 连续分布 JPEG 并补充 WebUI 分页

## 背景

原有内置基准图片仅有 100 张 `120×120` 合成 PNG，体积离散落在 4 个窄带（0.85–28.4 KB），无法真实模拟移动端前置摄像头人像压缩后的 JPEG 体积分布与解码负载，也不足以支撑较大基数的图片比对测试。

## 代码

- `crates/x-upt-core/src/defaults.rs`：
  - 将内置默认基准图片从 100 张 `120×120` PNG 升级为 **500 张 JPEG**（`img_001.jpg`～`img_500.jpg`，`article_cover` 200 张、`avatar` 150 张、`banner` 150 张）。
  - 按场景区分画幅（`avatar` 竖屏 3:4：`480×640` / `540×720` / `600×800`；`article_cover` 横版 4:3：`640×480` / `720×540` / `800×600`；`banner` 16:9：`800×450` / `960×540`），通过确定性 PRNG 合成背景渐变、区域色块、人像头肩轮廓与分级高频颗粒，并用质量二分使全部 500 张图连续分布于 **20–80 KiB**（实测 `20,707 B`～`81,297 B`，均值 `51.7 KB`，500/500 唯一 aHash）。
  - 移除 `OnceLock` 全局字节缓存改为按需并行生成（`std::thread::scope` 最多 8 核），消除进程长期双份内存常驻。
- `web/src/components/assets/ImagesPanel.vue`：新增每页 24 张前端分页与总数徽章（`image-total-count`），更新恢复默认提示文案。
- `crates/x-upt-core/src/lib.rs`、`crates/x-upt-store/src/lib.rs`、`web/e2e/smoke.spec.ts`、`test/acceptance.py`：同步更新数量、MIME、20–80 KiB 体积区间、aHash 离散度与分页断言。

## 数据库

无（沿用现有 `images` 表结构，无需新增迁移）。

## 配置与契约文档

同步更新 `docs/API.md`、`docs/SPEC.md`、`docs/ADMIN_CURL.md`、`AGENTS.md` 中的默认内置图片数量与格式说明。

## 验证

- `bash scripts/gate/all.sh` 全量门禁通过（G1 静态守卫 + G2 前端 lint/typecheck/test/build/embed-guard + Rust fmt/clippy/test/doc/release build + G3 Playwright E2E 与 15 接入面黑盒验收）。
- 实测 release 版生成 500 张 JPEG 耗时 `2.20s`，总占用 `24.67 MiB`，体积区间 `20,707 B`～`81,297 B`（均值 `51,734.6 B`，标准差 `13,577.9 B`），500 张 aHash 零碰撞。

## 部署说明

存量数据目录升级后可通过 `POST /api/v1/images/reset` 或 WebUI「恢复默认」原子替换为 500 张 20–80 KB JPEG 基准图，不影响已有应用凭据、接入面开关与业务配置。

## 文件清单

- `crates/x-upt-core/src/defaults.rs`
- `crates/x-upt-core/src/lib.rs`
- `crates/x-upt-store/src/ops_assets.rs`
- `crates/x-upt-store/src/lib.rs`
- `crates/x-upt/src/api_assets.rs`
- `web/src/components/assets/ImagesPanel.vue`
- `web/e2e/smoke.spec.ts`
- `test/acceptance.py`
- `docs/ADMIN_CURL.md`
- `docs/API.md`
- `docs/SPEC.md`
- `AGENTS.md`
- `changelog/20261210-094700-realistic-500-jpeg-default-images.md`
