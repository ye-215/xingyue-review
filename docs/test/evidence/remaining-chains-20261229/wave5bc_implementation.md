# Wave 5B/5C 实施验证（2026-12-29）

- 用户批准：允许修改 `Cargo.lock`，启用 reqwest `zstd` 与 `socks` feature。
- `Cargo.lock` 新增依赖：`zstd`、`zstd-safe`、`zstd-sys`、`jobserver`（版本以 `cargo tree`/diff 为准）。
- `cargo check -p xy-reader-net --tests`：通过（首次在线拉取 `zstd`/`zstd-safe`/`zstd-sys`，之后 `--offline` 通过）。
- `cargo test -p xy-reader-net --offline`：通过。
  - `content_encoding`：2/2（zstd 解压正文、解压后 `max_bytes` 截断）。
  - `proxy_settings`：6/6（含本地 mock SOCKS5 握手+C{Connect}+转发：Manual socks5、请求级 socks5 优先于全局 Direct；socks4 回退全局代理）。
  - `options`：6/6（请求级 socks5 接受、socks4 记 Unsupported issue）。
  - 其余既有 net 测试全部通过。
- `cargo test -p xy-reader-model --offline network_settings`：3/3（Manual socks5 规范化、socks4/非法/凭据拒绝）。
- `cargo check --workspace --offline`：通过。
- 未执行：Windows 真机与真实 socks5 客户端联调、全量测试、真机证据截图。
