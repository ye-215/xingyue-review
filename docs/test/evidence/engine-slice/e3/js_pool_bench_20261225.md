# E3 纯 JS 线程池压测（1/4/6 worker，各 1000 次）

> 日期：2026-12-25｜场景：`js_pure_1000_jobs_each`｜命令见 `XY-IMPL-035`｜原始数据：`js_pool_bench_20261225.json`

| worker/调用线程 | jobs | wall_ms | ops/s | avg_ms | p50_ms | p95_ms | p99_ms | max_ms | RSS before→after_run（MB） |
|---|---|---|---|---|---|---|---|---|---|
| 1/1 | 1000 | 2132.2 | 469.0 | 2.13 | 2.02 | 2.72 | 3.06 | 3.43 | 1.8→5.0（+3.3） |
| 4/4 | 1000 | 1160.4 | 861.8 | 4.52 | 4.23 | 8.31 | 11.25 | 14.48 | 3.8→10.0（+6.2） |
| 6/6 | 1000 | 1144.3 | 873.9 | 6.73 | 6.47 | 11.94 | 15.05 | 19.21 | 4.7→13.1（+8.5） |

> RSS 为进程级 `/proc/self/status` VmRSS 近似值，含测试程序自身与分配器保留；多次运行间受上一轮释放影响，用作量级证据而非精确分摊。
> 纯 JS 场景使用 2KB 文本 + `String.replace(/a/g)` + `java.md5Encode` + `result` 回传；ajax 场景为每 job 一次本地回环 `java.ajax`（JSON body 28B，经 Host `LegacyHttpFetcher`→旧 `xy-net`→reqwest 阻塞客户端）。
