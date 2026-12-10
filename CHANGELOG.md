# Changelog

## [0.1.9](https://github.com/jjdufu/x-upt/compare/v0.1.8...v0.1.9) (2026-12-11)

### Features

* **products:** 64 项业务产品升级为每接口 500 条无星号拟真样本与强入参校验 ([14d8b85](https://github.com/jjdufu/x-upt/commit/14d8b85368df05de9ea12711e49325dc8fa9803c))

## [0.1.8](https://github.com/jjdufu/x-upt/compare/v0.1.7...v0.1.8) (2026-12-11)

### Features

* **images:** 内置默认基准图升级为 500 张 20-80KB 连续分布 JPEG 并补充 WebUI 分页 ([c6a3027](https://github.com/jjdufu/x-upt/commit/c6a3027f3391d876f1282e761359e0411ffc6549))

## [0.1.7](https://github.com/jjdufu/x-upt/compare/v0.1.6...v0.1.7) (2026-12-10)

### Features

* **log:** 支持小时级日志保留(默认3h)、1h 压缩轮转与环境变量配置 ([62a774e](https://github.com/jjdufu/x-upt/commit/62a774ed45b03578054f759b85c12d20c1fa6691))

## [0.1.6](https://github.com/jjdufu/x-upt/compare/v0.1.5...v0.1.6) (2026-12-05)

### Features

* **log:** 支持 x-upt.log 按周期自动切分 gzip 压缩与保留天数配置，并根治多桌面焦点抢夺 ([fa7587b](https://github.com/jjdufu/x-upt/commit/fa7587b7940cce5bbf22ca7612a363c16f53c6b7))

## [0.1.5](https://github.com/jjdufu/x-upt/compare/v0.1.4...v0.1.5) (2026-12-04)

### Bug Fixes

* **web:** 根治弹窗与后台轮询抢夺焦点问题 ([44be6a1](https://github.com/jjdufu/x-upt/commit/44be6a1b4862cf609a8c70ca6189889241c6a1da))

## [0.1.4](https://github.com/jjdufu/x-upt/compare/v0.1.3...v0.1.4) (2026-12-03)

### Features

* **assets:** 内置默认核心素材、新增清空恢复与 cURL 手册并扩宽预留端口段 ([bfe0f7a](https://github.com/jjdufu/x-upt/commit/bfe0f7a75d4709b173541e8337174061d4a6b8f3))

## [0.1.3](https://github.com/jjdufu/x-upt/compare/v0.1.2...v0.1.3) (2026-12-03)

### Bug Fixes

* **web:** 修复 /docs 卡片异常拉高并将接口文档改为默认展开的索引目录 ([f535054](https://github.com/jjdufu/x-upt/commit/f535054e2d2c9f181eeb9db8faedfd4ed316da73))

## [0.1.2](https://github.com/jjdufu/x-upt/compare/v0.1.1...v0.1.2) (2026-12-03)

### Features

* **web,docs:** 统一全站交互组件与右下角排版，补齐样本增删面、内嵌全量接口文档与日志搜索 ([72b3329](https://github.com/jjdufu/x-upt/commit/72b332904c32f91dc3205ed34632eafcb47a25fc))
* **core,store,fronts,admin:** 支持 64 项产品预设样本增删恢复、全量内嵌接口文档与日志全文搜索 ([994bfd0](https://github.com/jjdufu/x-upt/commit/994bfd087c6a00b5eca66681671d78aeb1fe2a65))
* **admin,web,docs:** 适配单接口随机时延调节与 64 项信封业务产品 WebUI 控制台 ([8ae9d3c](https://github.com/jjdufu/x-upt/commit/8ae9d3c3cacceb9709898cab09485282d1f6ad1d))
* **store,fronts:** 落地 SQLite v2 迁移、64 项产品网关路由与高并发异步日志 ([ad5e88d](https://github.com/jjdufu/x-upt/commit/ad5e88df88fed5765eb9bbd4102adb3f05522968))
* **core,crypto:** 新增单接口随机时延策略模型与 64 项真实业务产品 50 条随机样本核 ([01f1ee1](https://github.com/jjdufu/x-upt/commit/01f1ee183f66029ccfaafae0c090de2d595e2c09))

## [0.1.1](https://github.com/jjdufu/x-upt/compare/v0.1.0...v0.1.1) (2026-11-26)

### Features

* 落地 SQLite 状态化存储、接口开关前置门控与内嵌 WebUI 控制台 ([dc63f7c](https://github.com/jjdufu/x-upt/commit/dc63f7c80edc3432a2f26243e98619104ef78021))

## 0.1.0 (2026-11-26)

首次发布。

### Features

* 初始化 x-upt 仓库与 CI/Release 工作流 ([38e1b8c](https://github.com/jjdufu/x-upt/commit/38e1b8c95fcdf01c5189d7a9453c095e6644548a))
