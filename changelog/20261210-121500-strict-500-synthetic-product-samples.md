# 64 项业务产品升级为每接口 500 条无星号混淆拟真样本与强入参校验

## 背景

此前 64 项业务产品接口仅有 50 条预设样本，文档中 37 个产品仍使用 `"示例参数值"` 或 `"<BASE64_PORTRAIT_JPEG>"` 占位符，且服务端未对 `customBody` 执行必填项与格式校验，导致平台日志与压测中看不到真实业务入参与关联返回。

## 代码

- `crates/x-upt-core/src/synthetic.rs`（新增）：
  - 实现无星号格式保留混淆生成器：虚拟区划身份证（`99xxxx`/`88xxxx` + GB 11643 校验位）、工信部空置保留手机号（`142`/`143`/`154`/`160`）、虚拟未注册 WMI 车架号（`L9Z`/`L0X`/`L9X`/`Z9X` + ISO 3779 第 9 位校验位）、未启用地市车牌（`京X`/`沪X`/`浙X`/`苏Y` 等）、虚拟区划统一社会信用代码（`91990101...` + GB 32100 模 31 校验位）、合成姓名/企业名，以及 20–45 KiB 真实人像 JPEG Base64 生成器。
  - 实现 `generate_product_custom_body(product_id, idx)`（为 64 个产品生成各 500 组无星号合规入参）与 `validate_product_custom_body(product_id, custom_body)`（强校验必填项、多选一约束、占位符拦截、身份证/手机号/VIN/车牌/信用代码格式及人像 `photo` 真实 Base64+图像解码）。
- `crates/x-upt-core/src/products.rs`、`products_docs.rs`、`products_docs_data.rs`：
  - `SAMPLES_PER_PRODUCT` 从 `50` 升级至 `500`；`ProductSampleView` 新增配对 `request_custom_body` 并在生成样本时传入以保持入参/返回一一对应；移除全部 `sample_custom_body_json` 占位符。
- `crates/x-upt-core/src/products_vehicle.rs`、`products_identity.rs`、`products_enterprise.rs`：统一切换至 `synthetic::*` 虚拟保留号段并加强入参字段回填。
- `crates/x-upt-fronts/src/envelope_products.rs`：在 `dispatch_registered_product` 中接入 `validate_product_custom_body`，违规返回 `resultCode = 9909` 与具体错误原因。
- `web/src/components/ProductSamplesDialog.vue`、`crates/x-upt/src/router.rs`、`crates/x-upt-core/src/lib.rs`、`test/envelope_acceptance.py`：同步 500 条样本文案与断言，新增空 `customBody` / 占位符 / 非法 Base64 拒绝测试。

## 数据库

无（内置 500 条样本按确定性算法实时生成，不膨胀 SQLite）。

## 配置与契约文档

同步更新 `docs/ENVELOPE.md`、`docs/SPEC.md` 及内嵌文档模型 `crates/x-upt-core/src/docs_model.rs`。

## 验证

- `bash scripts/gate/all.sh`（G1/G2/G3 全量门禁，含前端 lint/typecheck/test/build/embed-guard、Rust fmt/clippy/test/doc/release build、Playwright E2E 与 15 接入面黑盒验收）。

## 部署说明

直接替换二进制并重启服务即可生效；存量数据目录无需迁移。开启 `customBody` 强校验后，调用方必须按接口契约传入合规业务字段（空 `{}` 或占位符将返回 `9909`）。

## 文件清单

- `crates/x-upt-core/src/synthetic.rs`
- `crates/x-upt-core/src/lib.rs`
- `crates/x-upt-core/src/products.rs`
- `crates/x-upt-core/src/products_docs.rs`
- `crates/x-upt-core/src/products_docs_data.rs`
- `crates/x-upt-core/src/products_vehicle.rs`
- `crates/x-upt-core/src/products_identity.rs`
- `crates/x-upt-core/src/products_enterprise.rs`
- `crates/x-upt-core/src/docs_model.rs`
- `crates/x-upt-store/src/ops_products.rs`
- `crates/x-upt-fronts/src/envelope_products.rs`
- `crates/x-upt/src/router.rs`
- `web/src/components/ProductSamplesDialog.vue`
- `test/envelope_acceptance.py`
- `docs/ENVELOPE.md`
- `docs/SPEC.md`
- `changelog/20261210-121500-strict-500-synthetic-product-samples.md`
