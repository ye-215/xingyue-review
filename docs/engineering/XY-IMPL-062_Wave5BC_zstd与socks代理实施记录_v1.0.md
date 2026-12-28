# XY-IMPL-062：XY-PLAN-023 Wave 5B/5C（zstd 响应解压与 socks 代理）实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-062 |
| 日期 | 2026-12-29 |
| 关联 | `XY-PLAN-023` §6.4.2/§6.4.3；用户已批准修改 `Cargo.lock` 启用 reqwest `zstd` 与 `socks` feature |
| 状态 | 已实现·待真机复核 |
| 证据 | `docs/test/evidence/remaining-chains-20261229/wave5bc_implementation.md` |

## 1. 依赖变更（已获用户批准）
- `crates/xy-reader-net/Cargo.toml`：reqwest features 增加 `zstd`、`socks`。
- `Cargo.lock` 新增：`zstd`、`zstd-safe`、`zstd-sys`、`jobserver`（均为 reqwest `zstd` feature 传递依赖）；socks 使用 reqwest 内置能力（`reqwest` 0.12 已带 tokio-socks 相关传递依赖或复用现有，无额外顶层 crate）。

## 2. Wave 5B：zstd
- `NetClient` 启用 reqwest zstd 自动解压；移除 Wave 5 Step 0 的临时 `content_encoding.rs` 守卫，响应经解压后再走既有 `read_capped` 上限与编码识别。
- 测试 `crates/xy-reader-net/tests/content_encoding.rs`：固定 zstd 帧回环解压得到“zstd 解压后的正文”、解压后 `Content-Encoding` 被移除；`max_bytes=4` 时解压后仍被截断（`truncated=true`，≤4 字节）。
- 解压后读取仍受 `max_bytes` 流式上限约束，避免 zstd 压缩炸弹突破上限。

## 3. Wave 5C：socks 代理
- 模型：`xy-reader-model::settings::network_settings` 新增 `normalize_proxy_url`（接受 `http`/`https`/`socks5`/`socks5h`，要求显式合法端口、禁止 userinfo/路径/查询/片段/IPv6 方括号、长度 ≤2048）；`normalize_http_proxy_url` 保留为兼容别名。`socks4` 明确拒绝（reqwest 不支持）。
- 网络层：`ProxyPolicy`/`ProxyHandle` 与请求级 URL options 接受 socks5/socks5h；`NetClient::client_for` 将合法 http(s)/socks5(h) 请求级代理优先于全局，socks4/非法继续记 `UrlOptionIssue` 并回退全局策略（不静默直连）。
- 设置/UI：`NetworkSettings.validated()` 接受 socks5/socks5h；`NetworkSettingsCard.slint` 提示更新为 `http://、https://、socks5:// 或 socks5h://`；`_` 代理诊断仍只记模式名（system/direct/manual），不输出地址/凭据。
- 测试：`proxy_settings.rs` 新增本地回环 mock SOCKS5 服务器验证 Manual socks5 与请求级 socks5 优先级；既有回退测试改为 socks4 回退全局；更新 `options.rs` 验证 socks5 被接受、socks4 记 issue。

## 4. 验证
- `cargo test -p xy-reader-net --offline`：全部通过（含 `content_encoding` 2/2、`proxy_settings` 6/6、`options` 6/6 及各既有测试）。
- `cargo test -p xy-reader-model --offline network_settings`：3/3 通过。
- `cargo check --workspace --offline`：通过（仅无关既有 spike 警告）。
- 未执行：Windows 真机对真实 socks5 客户端/站点的联调与代理凭据脱敏复核；全量测试。
