# E5 S-7 子集：20 源并发搜索 / CPU 池饱和 / 取消 / 内存（`xy-reader-source`）

> 日期：2026-12-25｜场景：`s7_source_subset`｜命令：`cargo run -p xy-reader-source --release --example s7_source_bench -- --out docs/test/evidence/engine-slice/e5/s7_source_bench_20261225.json`（仓库根）｜原始数据：`s7_source_bench_20261225.json`
> 口径：Linux x86_64 / 2 核 / release；进程内 `MockFetcher`（固定模拟时延，不访问真实网络），`java.ajax` 经同一 `ScheduledFetcher` 的每 host 请求门；20 源并发默认配置 `max_inflight_sources=4 / max_jobs_per_source=2 / max_requests_per_host=8 / cpu_workers=2 / batch_window_ms=120 / batch_max_items=8`。P50/P95 为 20 个源各自 `elapsed_ms`（从批次任务启动到结果发送）升序的 nearest-rank 分位。

| 场景 | 结果 | 关键观测 |
|---|---|---|
| 20 源并发搜索（含 1 个 `java.ajax` 源） | 20 源 / 20 条 / 0 失败 / 3 个流式批次；**P50 53 ms，P95 85 ms，max 99 ms**，批次 wall 117 ms | 20 次搜索 + 1 次 ajax = 21 HTTP 请求；同一 host 门计数 21；阻塞池并发峰值 4（等于 `max_inflight_sources`）；ajax 源返回 `ajax-书19`；20 源健康度均 `successes=1 / failures=0` |
| CPU 池饱和（20 源 × 100 书 × 4 字段 = 8000 次字段抽取） | **1 worker**：2000 条 / 0 失败 / 20 批；P50 140 ms，P95 178 ms，wall 185 ms；**4 workers**：P50 122 ms，P95 164 ms，wall 170 ms | 单 worker 按设计饱和（20 源共享 1 个 CPU worker），结果完整、无死锁；4 workers 相比 1 worker wall 低约 8%（短测、单次样本，仅作量级参考）；阻塞池峰值均为 4 |
| 运行中取消（慢请求模拟 300 ms；30 ms 后取消） | `Cancelled`；批次 wall 30 ms，**取消后响应 0 ms**，在慢请求完成前返回 | 收集器经 `select!` 监听 `AppScope`/用户取消并立即返回，不等待后台慢抓取；后台任务只计 `cancelled` 不记失败（源引擎集成测试覆盖） |
| 内存（`/proc/self/status` VmRSS） | before 3840 KB → 20 源搜索后 9884 KB（+6044 KB）→ CPU 饱和后 14380 KB | 进程级 RSS 近似，包含惰性线程/分配器保留，不是严格堆上限；仅作子集回归证据 |

- **与既有基线的比较**：E1 基线只覆盖规则评估微基准（`docs/test/evidence/engine-slice/e1/engine_bench_baseline_20261225.md`），未建立旧引擎 20 源搜索批量基线，因此**不对 20 源搜索作跨引擎数值劣化断言**；E5 未修改 `xy-reader-rule`，规则热路径复用 E1/E2 基线（如 `css_field_list_200` 0.82 ms、`content_extract_120_paras` 93.32 µs，均不劣于旧引擎），本文件作为 S-7 的 20 源并发/饱和/取消/内存子集基线。
- **Host 主线程单次调用观测**（debug 测试构建、`e5_native_source_host` 内嵌回环站点，3 次重复 `--nocapture` 采样，非正式 release 基准）：Native `search 32–35 ms / detail 9–14 ms / reader_open 19–21 ms`；Legacy `search 18–24 ms / detail 20–23 ms / reader_open 18–24 ms`。两者同量级；搜索含首次 JS/网络初始化，`detail` Native 更快、`reader_open` 持平；单次样本波动较大，只用于确认未出现主线程长阻塞（详见 `XY-IMPL-037 §5`）。
- 未覆盖/后置：真实站点子集与 Windows/Android 交叉、TLS ALPN/外网、完整 S-7（启动、翻页帧时间）与连接级取消的中断时延仍归 `XY-PLAN-009` R-2 / 后续；同步 `HttpFetcher` 端口在途阻塞抓取只能在返回边界检查取消。
