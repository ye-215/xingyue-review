# XY-PLAN-023 Wave 5 Step 0 门槛核查（2026-12-29）

> 约束：未获用户批准前不修改 `Cargo.lock`、不新增依赖；本文件记录 Step 0 证据与保持的显式 Unsupported/降级边界。

## Wave 5A：multipart 载荷

**核查命令与结果**
- `grep -rIn "FormData\|multipart/form-data\|multipart" docs/compat crates apps tools`（排除 `target`）：仅 `docs/plan/XY-PLAN-023` 命中，无实现/契约命中。
- `docs/compat/api-list.json`：无 `FormData`/`multipart` API 条目；JS API 清单未定义浏览器 `FormData`。
- `docs/compat/corpus/20261222-200/manifest.json`（200 源分层样本）与 `scan.json`（4458 源汇总 API 频次）：无 `FormData`/`multipart` 字段或 API 统计；`api_freq` 中 `post` 9 源、`ajax` 401 源等均为既有字符串/JSON body 请求。
- **证据边界**：仓库仅保存 200 源元数据/扫描汇总，未保存 4458 源原始脚本正文，无法在本地对脚本字符串做全量字面量 grep；如后续真实源出现 `FormData`/`multipart/form-data` 失败样本，再按方案“无新增依赖实现”分支补结构化 multipart。

**结论（按方案 Step 0 分支 1）**：现有契约与可得语料未证明结构化 multipart 需求；`body` 字符串 + 自定义 `Content-Type` 已覆盖手动 boundary 字符串 POST。**不实施 multipart 代码/JS FormData 构造器，不列为缺口，不改 `api-list.json` 支持状态。**

## Wave 5B：zstd 响应解压

- 现状核查：`xy-reader-net` 仅启用 gzip/brotli/deflate（`proxy.rs::build_client`），`Cargo.lock` 无 zstd 依赖；本地语料无真实响应头抓取样本（仅书源元数据），无法量化 `Content-Encoding: zstd` 站点占比。
- 按方案 Step 0 补网络守卫：新增 `xy-reader-net/src/content_encoding.rs::unsupported_content_encoding`，`client.rs` 读取响应头后若发现 `Content-Encoding` 含 `zstd`（大小写不敏感、支持逗号组合值）立即返回 `NetError::Unsupported("zstd 响应压缩暂不支持")`，不读取/解码压缩字节为正文。
- 测试：`cargo test -p xy-reader-net --offline --lib content_encoding` 1/1；`cargo test -p xy-reader-net --offline --test content_encoding` 2/2（zstd 显式 Unsupported、`gzip, zstd` 拒绝而普通正文通过）。
- **结论**：不引入 zstd 依赖（推荐 1.0 冻结期保持）；保持显式 Unsupported，待用户批准 `Cargo.lock` 变更后按 5B 获批步骤接入。

## Wave 5C：socks 代理

- 现状核查：reqwest 未启用 `socks`；`request.rs` 对 `socks5/socks5h/socks4` 记 `UrlOptionIssue`（“socks proxy is unsupported without extra dependency; falls back to global proxy policy”），`proxy.rs` 全局 `ProxyPolicy` 仅接受 http(s)，非法/socks 手动地址回落 System；设置模型 `normalize_http_proxy_url` 仅 http/https。
- **结论**：保持显式 Unsupported + 回退全局策略，不直连绕过用户代理；诊断 issues/最近失败摘要不含凭据；待用户批准 `socks` feature 后按 5C 获批步骤实现。

## Wave 5D：WebView/JS 挑战

- 现状核查：`xy-reader-platform::browser` 保持 `UnsupportedBrowserSolver`/`degraded_browser_solver()`；`request.rs` 对 `webView:true` 记 Unsupported；`S-WV-01` 已记录首轮评估与依赖/ADR 门槛。
- 文案修正：`SourceFailure::user_message` 的 Challenge 文案改为“站点要求浏览器验证，当前版本不支持自动验证，请稍后重试或切换书源”，不伪造验证成功、不等待浏览器页面；单测 `challenge_and_rate_limited_have_stable_kinds_retryability_and_friendly_messages` 复跑通过。
- **结论**：不引入 WebView/WebView2 依赖，维持显式 `Challenge`/Unsupported 中文提示；待用户批准 ADR 与依赖后按 5D Spike/实现门槛推进。

## Wave 5 总结

Wave 5A/5B/5C/5D 的 Step 0 均已完成；当前仅新增 5B 显式 Unsupported 守卫与 5D 友好文案，未改 `Cargo.lock`、未新增依赖。获批依赖项仍待用户确认。
