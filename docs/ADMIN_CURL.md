# `x-upt` 控制面 cURL 操作手册

控制面全部管理操作均通过 `/api/v1/*` 暴露，与 WebUI 能力一一对应，完整契约见 [admin-openapi.json](../crates/x-upt/admin-openapi.json)。

## 1. 通用环境变量与鉴权

```bash
export ADMIN="http://127.0.0.1:18768"

# 未设置 X_UPT_ADMIN_TOKEN 时无需鉴权头
AUTH_HEADER=()

# 设置了 X_UPT_ADMIN_TOKEN 时携带 Bearer 口令
# export X_UPT_ADMIN_TOKEN="your-secret-token"
# AUTH_HEADER=(-H "Authorization: Bearer ${X_UPT_ADMIN_TOKEN}")
```

### 注意事项

- 纯 `curl` 请求默认不发送 `Origin` 头，管理端 `origin_and_host_guard` 直接放行，仅校验合法 `Host` 头。
- 容器 bridge 部署时，`deploy/compose.yml` 预留 `16000-16049` 端口段映射（含 15 个默认接入面端口与 34 个扩展端口）。未开启的接入面在容器内不监听端口，程序应通过 `GET /api/v1/fronts` 的 `running` 字段判断接入面状态，而不依赖宿主机端口扫描。
- 业务子接口或接入面处于运行状态时，清空对应依赖资源或删除最后一条依赖记录会返回 `409 Conflict`。

---

## 2. 一键拉起 3 核心业务与 REST 接入面

首次启动后，数据库内置 1,020 条帖子与 500 张 3 场景图片（20–80 KB JPEG），所有业务子接口与接入面初始关闭。按以下顺序执行即可拉起服务并调用：

```bash
# 1. 创建应用凭据
curl -fsS -X POST "${ADMIN}/api/v1/apps" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{
    "client_id": "auto_client",
    "client_secret": "AutoSecret_9xK2mQp8Lz",
    "name": "Automation Client",
    "methods": [
      "x_upt.posts.search",
      "x_upt.photos.render",
      "x_upt.imgdef.compare"
    ]
  }'

# 2. 开启 3 个核心业务子接口
for m in x_upt.posts.search x_upt.photos.render x_upt.imgdef.compare; do
  curl -fsS -X POST "${ADMIN}/api/v1/methods/${m}/enable" "${AUTH_HEADER[@]}"
done

# 3. 开启 rest 接入面（默认监听 16002）
curl -fsS -X POST "${ADMIN}/api/v1/fronts/rest/enable" "${AUTH_HEADER[@]}"

# 4. 验证调用帖子检索与场景图片渲染
curl -fsS -X POST "http://127.0.0.1:16002/posts/search" \
  -H "Content-Type: application/json" \
  -H "X-API-Key: AutoSecret_9xK2mQp8Lz" \
  -d '{"keyword":"gRPC","user_id":6,"page":1,"page_size":10,"sort":"id_desc"}'

curl -fsS -X POST "http://127.0.0.1:16002/photos/render" \
  -H "Content-Type: application/json" \
  -H "X-API-Key: AutoSecret_9xK2mQp8Lz" \
  -d '{"scene":"article_cover","width":64,"height":64,"format":"png"}'
```

---

## 3. 健康检查与全局参数

```bash
# 健康检查
curl -fsS "${ADMIN}/health"

# 查看全量状态（素材数、3 个核心方法、15 个接入面与缺失条件）
curl -fsS "${ADMIN}/api/v1/status" "${AUTH_HEADER[@]}"

# 读取与更新全局模拟参数
curl -fsS "${ADMIN}/api/v1/settings" "${AUTH_HEADER[@]}"

curl -fsS -X PUT "${ADMIN}/api/v1/settings" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{
    "latency_min_ms": 10,
    "latency_max_ms": 50,
    "token_expire_minutes": 30,
    "token_cleanup_seconds": 300,
    "token_max_per_client": 0,
    "sign_window_seconds": 300,
    "sign_nonce_ttl_seconds": 600,
    "job_expire_seconds": 600
  }'
```

---

## 4. 帖子数据管理（增删改、导入、清空、恢复默认）

```bash
# 分页查询
curl -fsS "${ADMIN}/api/v1/posts?page=1&page_size=20&keyword=gRPC" "${AUTH_HEADER[@]}"

# 新建单条帖子（id 可省，省去自动递增分配）
curl -fsS -X POST "${ADMIN}/api/v1/posts" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{"userId": 6, "title": "示例帖子", "body": "示例正文"}'

# 更新指定帖子
curl -fsS -X PUT "${ADMIN}/api/v1/posts/18" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{"userId": 6, "title": "更新后的标题", "body": "更新后的正文"}'

# 批量导入帖子数组
curl -fsS -X POST "${ADMIN}/api/v1/posts/import" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{"items":[{"id":2001,"userId":1,"title":"导入帖子","body":"正文"}]}'

# 删除单条帖子
curl -fsS -X DELETE "${ADMIN}/api/v1/posts/2001" "${AUTH_HEADER[@]}"

# 清空全部帖子（须先停用 x_upt.posts.search）
curl -fsS -X DELETE "${ADMIN}/api/v1/posts" "${AUTH_HEADER[@]}"

# 一键恢复 1,020 条内置默认帖子
curl -fsS -X POST "${ADMIN}/api/v1/posts/reset" "${AUTH_HEADER[@]}"
```

---

## 5. 图片素材管理（上传、预览、删除、清空、恢复默认）

```bash
# 列出全部图片元数据
curl -fsS "${ADMIN}/api/v1/images" "${AUTH_HEADER[@]}"

# 方式 A：multipart 批量上传（scene 取值 article_cover | avatar | banner）
curl -fsS -X POST "${ADMIN}/api/v1/images" "${AUTH_HEADER[@]}" \
  -F "scene=article_cover" \
  -F "file=@./sample.png"

# 方式 B：JSON Base64 导入
curl -fsS -X POST "${ADMIN}/api/v1/images" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{"scene":"avatar","filename":"custom_avatar.png","base64":"<BASE64_PNG>"}'

# 下载原图字节
curl -fsS "${ADMIN}/api/v1/images/<IMAGE_ID>/raw" "${AUTH_HEADER[@]}" -o /tmp/preview.png

# 删除单张图片
curl -fsS -X DELETE "${ADMIN}/api/v1/images/<IMAGE_ID>" "${AUTH_HEADER[@]}"

# 清空全部图片（须先停用 photos.render 与 imgdef.compare）
curl -fsS -X DELETE "${ADMIN}/api/v1/images" "${AUTH_HEADER[@]}"

# 一键恢复 500 张内置 3 场景默认图片
curl -fsS -X POST "${ADMIN}/api/v1/images/reset" "${AUTH_HEADER[@]}"
```

---

## 6. 应用凭据、核心子接口与 15 个接入面控制

```bash
# 应用凭据增删改查
curl -fsS "${ADMIN}/api/v1/apps" "${AUTH_HEADER[@]}"
curl -fsS -X PUT "${ADMIN}/api/v1/apps/auto_client" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{"client_id":"auto_client","client_secret":"","name":"Renamed","methods":["x_upt.posts.search"]}'
curl -fsS -X DELETE "${ADMIN}/api/v1/apps/auto_client" "${AUTH_HEADER[@]}"

# 核心业务子接口启停与独立随机时延
curl -fsS -X POST "${ADMIN}/api/v1/methods/x_upt.posts.search/enable" "${AUTH_HEADER[@]}"
curl -fsS -X POST "${ADMIN}/api/v1/methods/x_upt.posts.search/disable" "${AUTH_HEADER[@]}"
curl -fsS -X PUT "${ADMIN}/api/v1/methods/x_upt.posts.search/latency" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{"enabled":true,"min_ms":20,"max_ms":80}'

# 接入面查询、修改配置（如调整端口到预留段内 16020 或开启免鉴权 none）与热启停
curl -fsS "${ADMIN}/api/v1/fronts" "${AUTH_HEADER[@]}"
curl -fsS -X PUT "${ADMIN}/api/v1/fronts/rest" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{
    "host": "0.0.0.0",
    "port": 16020,
    "http2": false,
    "h2c": false,
    "expire_minutes": 30,
    "auth": ["none", "api_key"],
    "tls_enabled": false,
    "ws_max_conn": 1024,
    "ws_ping_secs": 30,
    "job_workers": 4,
    "latency": {"enabled": false, "min_ms": 0, "max_ms": 0}
  }'
curl -fsS -X POST "${ADMIN}/api/v1/fronts/rest/enable" "${AUTH_HEADER[@]}"
curl -fsS -X POST "${ADMIN}/api/v1/fronts/rest/disable" "${AUTH_HEADER[@]}"
```

---

## 7. 信封密钥、画像、64 项业务产品与契约日志

```bash
# 生成或上传信封密钥
curl -fsS -X POST "${ADMIN}/api/v1/envelopes/secrets" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{"name":"aes_demo","generate":"bytes_16"}'
curl -fsS "${ADMIN}/api/v1/envelopes/secrets" "${AUTH_HEADER[@]}"
curl -fsS -X DELETE "${ADMIN}/api/v1/envelopes/secrets/aes_demo" "${AUTH_HEADER[@]}"

# 读取与替换信封画像
curl -fsS "${ADMIN}/api/v1/envelopes/envelope_sign_plain/profiles" "${AUTH_HEADER[@]}"
curl -fsS -X PUT "${ADMIN}/api/v1/envelopes/envelope_sign_plain/profiles" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{"profiles":[]}'

# 64 项信封业务产品开关、时延与样本管理
curl -fsS "${ADMIN}/api/v1/envelope-products" "${AUTH_HEADER[@]}"
curl -fsS -X PUT "${ADMIN}/api/v1/envelope-products/30000105" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{"enabled":true,"latency":{"enabled":false,"min_ms":0,"max_ms":0}}'
curl -fsS -X PUT "${ADMIN}/api/v1/envelope-products/batch" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{"category":"identity","enabled":true}'
curl -fsS "${ADMIN}/api/v1/envelope-products/30000105/samples" "${AUTH_HEADER[@]}"
curl -fsS -X POST "${ADMIN}/api/v1/envelope-products/30000105/samples" "${AUTH_HEADER[@]}" \
  -H "Content-Type: application/json" \
  -d '{"result_code":1000,"result_body":{"status":"ok"}}'
curl -fsS -X POST "${ADMIN}/api/v1/envelope-products/30000105/samples/reset" "${AUTH_HEADER[@]}"

# 在线文档、契约导出与运行日志
curl -fsS "${ADMIN}/api/v1/docs/fronts" "${AUTH_HEADER[@]}"
curl -fsS "${ADMIN}/api/v1/docs/products" "${AUTH_HEADER[@]}"
curl -fsS "${ADMIN}/api/v1/contracts/grpc.proto" "${AUTH_HEADER[@]}"
curl -fsS "${ADMIN}/api/v1/contracts/grpc.fds?download=1" "${AUTH_HEADER[@]}" -o x_upt.fds
curl -fsS "${ADMIN}/api/v1/contracts/soap.wsdl" "${AUTH_HEADER[@]}"
curl -fsS "${ADMIN}/api/v1/contracts/graphql.sdl" "${AUTH_HEADER[@]}"
curl -fsS "${ADMIN}/api/v1/contracts/upstream-openapi.json" "${AUTH_HEADER[@]}"
curl -fsS "${ADMIN}/api/v1/contracts/admin-openapi.json" "${AUTH_HEADER[@]}"
curl -fsS "${ADMIN}/api/v1/logs/recent?limit=50" "${AUTH_HEADER[@]}"
curl -fsS "${ADMIN}/api/v1/jobs" "${AUTH_HEADER[@]}"
```
