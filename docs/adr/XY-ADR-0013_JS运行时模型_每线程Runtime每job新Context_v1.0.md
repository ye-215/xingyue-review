# ADR-0013：JS 运行时模型——每线程独占 Runtime、每 job 新建 Context、超限丢线程重建

| 项目 | 内容 |
|---|---|
| 编号 | XY-ADR-0013 |
| 日期 | 2026-12-25 |
| 状态 | 已接受（E1 文档闸门；实现随 `XY-PLAN-014` E3，阈值以 Spike S-1/S-2 结论复核） |
| 决策者 | 项目负责人 |
| 关联文档 | `XY-PLAN-013 v1.0（补充 2）§5.3`、`XY-PLAN-014 v1.0`、`XY-ARCH-010 v1.1`、`XY-ARCH-011 v1.1`、`XY-SPEC-003 v1.5`、`XY-ARCH-009 v1.0`（现状段）、`XY-ADR-0012` |

## 背景

- 旧 `xy-js` 宿主（约 9122 行）经 `QuickJsEvaluator` 为每个任务创建隔离 `rquickjs::Runtime`（3s / 64MB）；`XY-ARCH-010 v1.0 §10` 把"Android JS 引擎选型"列为未决，`§4.3/§6` 与 `XY-ARCH-011 v1.0 §1.1` 的线程基线写为"每任务独立运行时 / 3 线程"。
- 新引擎要同时承接 `@js:` 规则字段（语料 1875 源，42.1%）、`<js>` 脚本块、`java.ajax`（401 源）、`put/get`（230/200 源）与 `jsLib`（非空仅 1 源），并满足取消、超时、内存上限与隔离要求。
- `rquickjs::Runtime` / `Context` 是 `!Send`，只能在创建它的 OS 线程上使用；每任务都新建 Runtime 的建造成本未知，需要 S-2 实测。

## 备选方案

| 方案 | 说明 | 优点 | 缺点 |
|---|---|---|---|
| A. 每任务新建 Runtime（旧实现） | 每 job 独立 Runtime + Context，任务结束销毁 | 隔离最强 | 每任务 Runtime 创建成本高；无跨 job 复用；线程模型与取消需重做 |
| B. 每线程独占 1 Runtime + 每 job 新建 Context（**选定，D3**） | 4–6 个 JS 专用 OS 线程（默认 4），每线程 1 个 Runtime 跨 job 复用；每 job 新建 Context 并执行 `jsLib` | Runtime 复用降成本；Context 级隔离；线程绑定符合 `!Send`；与 tokio/CPU 池解耦 | 需要严格清理 job 作用域状态（`put/get`、`globalThis`），超限丢线程重建 |
| C. 每线程 1 Runtime + 持久 Context 复用 | Context 也跨 job 复用 | 成本最低 | `globalThis` / 原型污染 / `put/get` 跨 job 泄漏风险高；隔离不达标 |

## 决策

1. **线程模型**：`xy-reader-js` 使用 4–6 个专用 OS 线程（默认 4，与并发源数对齐）；每线程独占 1 个 `rquickjs::Runtime` 并跨 job 复用；任务经 mpsc 投递。
2. **Context 策略（D3）**：每个 job 新建 `Context`；`jsLib` 若存在只在该 job 内执行一次；`put/get` 变量存 host 侧 job 作用域，不放 `globalThis`，每 job 开始/结束清空。
3. **资源上限**：每 Runtime 堆上限 64MB、单 job 超时 3s；超时 / 超内存 / 崩溃式错误 → 丢弃该线程的 Runtime 与线程并重建，不复用脏状态。
4. **`java.ajax`**：在 JS 线程内用 current-thread tokio runtime `block_on` 执行，可 `select` 取消；超时取 `min(剩余 JS 预算, 单请求超时)`；计入每源/每 host 请求限流；不触发交互式 WebView 验证，遇挑战返回 `Challenge` 分类错误；与主客户端、WebView 回注共用同一内存 `CookieStore`。
5. **rquickjs 版本**：0.9 → 0.13 由 Spike S-1 验证 API/feature 差异，未升级前不得假设 0.13 行为；S-1/S-2 结论若与本节冲突，先按 `XY-PLAN-013` D4 修订 013 与本 ADR 再实施。
6. **关闭未决项**：`XY-ARCH-010 v1.0 §10` 的"Android JS 引擎选型"由本 ADR 关闭（1.0 统一 rquickjs 0.13；Android 不引入第二 JS 引擎）；`§4.3/§6` 与 `XY-ARCH-011 §1.1` 统一为"4–6 个专用 OS 线程（默认 4）、每线程 1 Runtime 跨 job 复用、每 job 新建 Context、超限重建、64MB/3s"。
7. **实现归属与边界**：实现只在 `xy-reader-js`（依赖 `xy-reader-model`；网络/规则经 `HttpFetcher`/`CookieStore`/`RuleBridge` 端口，过渡期适配放 `xy-reader-host`）；`cfg(target_os)` 不进入 `xy-reader-js`；`Packages`/`importClass` 与 `java/javax/jsoup/crypto/ttf` 宿主语义保持旧 `xy-js` 行为。

## 理由

- `Runtime` 是 `!Send` 且创建成本显著高于 `Context`（S-2 给出数据）；每线程复用 Runtime、每 job 新 Context 在隔离（无 `globalThis`/`put`/`get` 串漏）与吞吐之间取平衡。
- 语料中非空 `jsLib` 仅 1 源，每 job 执行一次 `jsLib` 的成本可接受（D3）。
- 旧实现"每任务隔离 Runtime"的隔离语义被"每 job 新 Context + 超限丢线程重建 + job 作用域变量"等价承接；`Arch-010 §4.3` 的"不复用可变全局状态"仍成立（可变状态只在单 job Context 内）。

## 后果

- **正面**：JS 沙箱与取消/超时/内存预算统一；`java.ajax` 与主客户端共享 Cookie；与旧实现的宿主 API 语义保持一致（E3 逐项对照 `scan.json` TOP API 与 `docs/compat/api-list.json`）。
- **负面 / 成本**：4–6 个常驻 OS 线程占用内存；`Context` 创建成本需 S-2 实测；超限重建需要线程池自愈逻辑与测试。
- **后续行动**：E1 落 S-1（rquickjs 0.13 升级记录）与 S-2（Context 成本/线程模型/`java.ajax` 数据表）；E3 实现线程池与超限重建；若 S-2 表明默认 4 线程不是最优，按 D4 修订 `XY-PLAN-013` 与本 ADR 后调整。

## 修订记录

| 日期 | 说明 |
|---|---|
| 2026-12-25 | v1.0 初版并接受（E1 文档闸门，冲3）：锁定 D3 线程/Context/Runtime 模型，关闭 `XY-ARCH-010 §10` JS 选型未决 |
| 2026-12-25 | E1 S-2 实测回填：`Runtime::new()` 9.7µs、`Context::full()` 91.8µs、每 job 新 Context 108µs vs 持久 Context 13.3µs（85% 为 Context 创建）；隔离探针：新 Context 无 `globalThis` 泄漏、持久 Context 泄漏（true）；4 线程吞吐 17.2k jobs/s（6 线程无增益）；ajax 模拟 8×20ms：1 线程 161ms vs 4 线程 40.5ms。结论：**维持 D3（每 job 新 Context）与默认 4 线程**；数据见 `docs/plan/spike-reports/S-2.md` |