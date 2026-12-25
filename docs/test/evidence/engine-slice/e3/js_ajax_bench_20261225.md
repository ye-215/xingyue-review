# E3 含 java.ajax 本地回环压测（4/6 worker，各 1000 次）

> 日期：2026-12-25｜场景：`js_ajax_loopback_1000_jobs_each`｜命令见 `XY-IMPL-035`｜原始数据：`js_ajax_bench_20261225.json`

| worker/调用线程 | jobs | wall_ms | ops/s | avg_ms | p50_ms | p95_ms | p99_ms | max_ms | RSS before→after_run（MB） |
|---|---|---|---|---|---|---|---|---|---|
| 4/4 | 1000 | 987.8 | 1012.4 | 3.93 | 3.75 | 6.34 | 7.85 | 9.67 | 3.5→10.2（+6.8） |
| 6/6 | 1000 | 937.5 | 1066.6 | 5.53 | 5.41 | 9.43 | 12.00 | 13.65 | 9.8→12.4（+2.6） |

> RSS 为进程级 `/proc/self/status` VmRSS 近似值，含测试程序自身与分配器保留；多次运行间受上一轮释放影响，用作量级证据而非精确分摊。
> 纯 JS 场景使用 2KB 文本 + `String.replace(/a/g)` + `java.md5Encode` + `result` 回传；ajax 场景为每 job 一次本地回环 `java.ajax`（JSON body 28B，经 Host `LegacyHttpFetcher`→旧 `xy-net`→reqwest 阻塞客户端）。
