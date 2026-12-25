# E4 S-5a 本地回环 HTTP/2+Brotli 基准（对比 HTTP/1.1 明文）

> 日期：2026-12-25｜场景：`s5a_loopback_h2_br_vs_h1`｜命令：`cargo run -p xy-reader-net --release --example s5_http_bench`（仓库根）｜原始数据：`s5a_http_bench_20261225.json`
> 口径：使用真实 `NetClient::fetch`（`reqwest 0.12` + `tokio` + `brotli` 解码），本地回环、单进程、每场景预热 50 次后并发 8 × 125 = 1000 次请求；响应 HTML 2645 B，Brotli 压缩后 183 B（压缩比约 14.5×）。HTTP/2 采用 h2c prior-knowledge 隔离 TLS 证书变量；HTTP/2 帧与 Brotli 解码路径与 HTTPS ALPN h2 相同，不代表真实外网 TLS 性能。

| 场景 | requests | concurrency | wall_ms | ops/s | avg_ms | p50_ms | p95_ms | p99_ms | max_ms | RSS before→after（MB） |
|---|---|---|---|---|---|---|---|---|---|---|
| `h2c_br`（HTTP/2 + Brotli） | 1000 | 8 | 82.52 | 12117.6 | 0.358 | 0.305 | 0.523 | 0.825 | 40.44 | 4.36→4.98（+0.63） |
| `h1_identity`（HTTP/1.1 明文基线） | 1000 | 8 | 65.91 | 15172.1 | 0.500 | 0.456 | 0.950 | 1.516 | 2.73 | 5.23→5.86（+0.63） |

- 结论：默认栈 `reqwest(rustls/http2/brotli/gzip)` 可在本地回环完成 HTTP/2 多路复用 + Brotli 响应解码（断言解压后正文长度 2645 B）；中位/P95/P99 延迟低于 HTTP/1.1 明文基线（h2c 少一次每请求 TCP 建连），总吞吐短测略低（82.5 ms vs 65.9 ms，单次 `max 40.4 ms` 为首批连接/多路复用启动抖动；1000 次短测仅作量级证据，不代表稳态大样本）。未引入 `wreq`、WebView 或平台浏览器依赖。
- RSS 为进程级 `/proc/self/status` VmRSS 近似值，含测试程序自身与分配器保留；每轮较 before +0.63 MB。
