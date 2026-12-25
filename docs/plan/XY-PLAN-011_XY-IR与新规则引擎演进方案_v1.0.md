# XY-PLAN-011：XY-IR 与新规则引擎演进方案 v1.0

> **归档声明（2026-12-25）**：`XY-ADR-0012` 生效后，`XY-PLAN-011` 的规则引擎演进范围（I-0～I-6）由 `XY-PLAN-013` v1.0（补充 2）与 `XY-PLAN-014` v1.0（E0–E6）取代并归档；
> 本文件不删除、不再维护、不进入 1.0 前引擎切片计划；其规则引擎规格由 `XY-SPEC-005 v0.2` 承接，依赖 allowlist 退出条件由 `XY-ENG-002 v1.1` 承接。

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-PLAN-011 v1.0 |
| 日期 | 2026-12-25 |
| 状态 | **已归档·被取代（2026-12-25）**：本计划 I-0～I-6 的规则引擎演进范围已被 `XY-PLAN-013`（目标架构）/`XY-PLAN-014`（1.0 前引擎切片）与 `XY-ADR-0012` 取代，**禁止按本计划并行开发**；仅作历史与边界/风险参考保留 |
| 性质 | 架构演进专项规划（不占 VS 编号；`XY-PLAN-008` P1～P4 已完成，当前过渡期全部走旧引擎适配，后续迁移仍以本计划为准） |
| 直接约束 | `XY-ADR-0008 v1.0`（外部保留 Legado 方言、内部引入 XY-IR 编译型规则体系）、`XY-SPEC-005 v0.1`（XY-IR 规格草案）、`XY-COMPAT-001 v0.4`（Legado 兼容契约）、`XY-ARCH-010 v1.0`（源与规则执行架构与旧引擎迁移路线）、`XY-ENG-002 v1.0`（依赖门禁/旧引擎 allowlist 退出条件） |
| 间接约束 | `XY-ARCH-005 v1.2`、`XY-ARCH-007 v1.2`、`XY-ARCH-009 v1.0`、`XY-ARCH-011 v1.0`、`XY-SPEC-003 v1.4`、`XY-PLAN-008 v1.0`（当前过渡适配与 allowlist 事实）、`XY-PLAN-009 v1.0`（CI/门禁） |

## 1. 目标与不变量

**目标**：用 XY-IR 编译型规则引擎替换旧 `xy-source`/`xy-rule` 运行期解释链，同时保持 Legado 3.x 书源与规则方言外部兼容，最终移除 `xy-reader-platform` 对旧引擎的过渡依赖。

**不变量**：

1. 外部书源 JSON/规则方言不变，用户不需要改源；XY-IR 是内部表示，不强制原生格式；
2. 当前 `XY-PLAN-008` 的 `source_bridge` 端口契约（`BookDiscoveryPort`、`ChapterSourceAdapter`、`SourceFailure`、`SourceCancel`/`SourceRequestContext`）不被本轮推翻；新引擎替换适配器背后的执行器；
3. Core/Data/Feature/UI 不接触旧 `xy-*` 或 XY-IR 内部类型，仍通过端口消费；
4. 未实现/不支持的规则必须显式失败并可诊断，不静默返回空列表；
5. 旧引擎与 XY-IR 切换期不允许静默双跑混用；以源或构建开关显式选择并记录版本；
6. 旧依赖只有在兼容语料、差分回归和新引擎验收均通过后才能移除。

**非目标**：不重写 Legado 方言；不做 WebView 登录/验证码/TTF 反爬/RAR/完整 Java 互操作（按 `XY-COMPAT-001` C3）；不在此计划改 UI 或新增产品功能；不替换网络栈 `xy-net` 与 JS 运行时 `xy-js`（除非后续 ADR 决定）。

## 2. 阶段与任务清单

| 编号 | 阶段 / 任务 | 具体内容 | 交付物 / 验收 |
|---|---|---|---|
| I-0 | 基线与门禁前置 | 清点旧引擎在 `xy-reader-platform` 的接触面（`source_bridge/{mapping,errors,discovery,chapter,dict,feed}.rs` 与 `production_engine`）及旧 `xy-domain/xy-net/xy-source/xy-rule/xy-js` 直接依赖；按 `XY-ENG-002`/`XY-PLAN-009` R-5 固定依赖边 allowlist 与退出条件；冻结 `XY-COMPAT-001` 语料基线 | 依赖清单与 allowlist 有到期日/退出条件；任何新代码不扩大旧引擎依赖边；基线可重复运行 |
| I-1 | XY-IR 规格收口 | 将 `XY-SPEC-005 v0.1` 草案评审为可实施版：值模型、选择器/转换算子、五阶段（search/explore/detail/toc/content）输入输出、变量/上下文、模板/URL options、替换、错误诊断结构（stage/field/rule/response 摘要 ≤2KB）与预算/取消 | 规格评审通过并版本化；与 `XY-SPEC-003` 端口契约、`XY-ARCH-010` 错误分类对齐；未决项有明确决策 |
| I-2 | Legado 前端与编译器 | 实现 Legado JSON/规则方言 → XY-IR 编译：默认 Jsoup/CSS/XPath/JSONPath、`##` 替换、`||`/`&&`、`{{}}` 模板、`@js:`/`<js>`、`@put/@get`、URL 模板选项；编译期静态校验坏正则/坏模板/不支持语法并产出结构化诊断 | 编译器单测覆盖各语法与错误用例；坏规则在编译/保存/运行期给出可定位失败；不改变外部书源格式 |
| I-3 | 类型化执行器与 JS 桥 | 实现 RuleExecutor + SelectorEngine + Transform + JsBridge + Diagnostics；接入取消/超时/预算（沿用 `SourceRequestContext`/`SourceCancel` 语义）；JS 沙箱防护与 `@js:`/`<js>` 行为对齐旧引擎；结果清洗与章节 options 规则保持一致 | 五阶段端到端测试与失败注入通过；超时/取消不写缓存、不崩溃；诊断摘要截断且不含 Cookie/Token/正文全文 |
| I-4 | 兼容差分与语料回放 | 建立旧引擎 vs XY-IR 的差分 harness：使用 `XY-COMPAT-001` 语料/现有 fixture（search/explore/detail/toc/content、GBK、JS、options、空结果、坏规则）比对规范化输出与错误分类；对差异逐项归类为 bug、可接受差异或兼容缺口 | 差分报告有逐项结论与覆盖率；关键主链零未解释差异；失败注入与超时/取消回放通过；语料结果归档 |
| I-5 | 适配器切换与回退 | 在 `xy-reader-platform` 引入可配置执行器选择（构建/Feature 开关或 Host 注入，不进入 Core/Feature 平台判断）；先用 mock/本地语料验证，再灰度切到真实书源；失败时显式返回结构化错误，不自动混用旧引擎结果；观察期记录失败分类与性能 | 开关显式可审计；切换前后同源同规则输出一致（已接受差异除外）；回退路径有测试；`XY-ARCH-010`/`XY-ARCH-009` 状态同步 |
| I-6 | 移除旧引擎依赖与清理 | 新引擎验收通过后，从 `xy-reader-platform` 移除 `xy-domain`/`xy-net`/`xy-source`/`xy-rule`/`xy-js` 旧引擎依赖（`xy-net` 若仍为新 HTTP 底座则单列保留决策）；旧 `xy-source/xy-rule/xy-js` 去留/归档按移除结论处理；关闭 `XY-ENG-002` allowlist 项；更新 ADR/架构/索引并归档旧文档 | `cargo tree`/依赖门禁证明 Platform 不再依赖旧规则引擎；全量测试/兼容回放/`ui_gate` 通过；ADR 与 `XY-ARCH-010` 状态更新；旧 crate 处理有结论 |

## 3. 执行顺序与决策门

```text
I-0 基线/门禁 ─► I-1 规格收口 ─► I-2 编译器 ─► I-3 执行器/JS 桥 ─► I-4 差分回放 ─► I-5 切换灰度 ─► I-6 移除旧依赖
                                                       │                 │
                                                       └─ 失败注入/兼容门 ─┘
```

- **启动决策门**：`XY-ADR-0008` 写明“项目完成后实施”，因此需用户明确启动；启动前不写 XY-IR 生产代码，不提前改 `Cargo.toml` 移除旧依赖。
- **规格门**：I-1 未通过不进入 I-2/I-3，避免边写边改 IR 值模型。
- **切换门**：I-4 关键差异未清零/未解释，不切灰度；I-6 必须在 I-5 观察期通过且回退测试通过后进行。
- **与其它计划关系**：`XY-PLAN-009` 的 R-5 门禁是本计划 I-0/I-6 的工具基础；`XY-PLAN-010` Android 新壳应消费端口而非直接接旧引擎或 XY-IR；`XY-PLAN-012` 候选能力不阻塞本计划。

## 4. 风险与待决

| 风险 / 待决 | 影响 | 处理 |
|---|---|---|
| `XY-SPEC-005 v0.1` 仍是草案，算子/值模型可能反复 | 编译器和执行器返工 | I-1 先评审收口；小步实现，先覆盖主链五阶段再扩展 |
| 旧引擎行为存在历史 quirk，差分噪声大 | 无法判断是否回归 | 差分 harness 先规范输出与错误分类；逐项记录“接受差异”需有理由与用户确认，不得整体放宽 |
| JS 兼容性（Rhino/QuickJS 差异） | `@js:` 书源差异 | 复用 `xy-js`/兼容契约；差分覆盖 `@js:`/`<js>`/`@put/@get`；不支持项显式 `Unsupported`/`Script` |
| 切换期双引擎并存导致数据/缓存串用 | 用户数据或缓存污染 | 显式选择执行器，不静默混用；缓存 key 与 raw cache 语义保持；回退可复现 |
| 旧 `xy-net` 是否保留未定 | 依赖清理范围不清 | I-6 前单独评估：若 `xy-net` 作为 HTTP 基础设施保留，则在 allowlist 中单列并更新理由/到期日；不把“移除旧规则引擎”等同于“移除所有旧 crate” |
| 移除旧 crate 影响旧线/工具 | 构建失败 | 先查全 workspace/spikes/旧线引用；归档或保留只读基线；不删除未迁移的兼容语料 |

## 5. 复核结论与状态

- **已复核**：方向、边界与 `XY-ADR-0008`、`XY-SPEC-005 v0.1`、`XY-COMPAT-001 v0.4`、`XY-ARCH-010`、`XY-ENG-002` 一致；明确不偷跑（`XY-PLAN-008` P4 已按旧引擎适配完成真实词典/订阅，当前规则执行仍走旧 `xy-rule`/`xy-js`/`xy-source`/`xy-net`）；未虚构已实现内容。
- **当前未启动**：I-0～I-6 均未开始；`XY-SPEC-005` 仍为待定草案；Platform 旧依赖 allowlist 事实为 `source_bridge` 直接依赖 `xy-domain/xy-net/xy-source/xy-rule/xy-js`（P4 因词典显示规则新增直接 `xy-rule`）。
- **下一步**：等待用户决定启动时点；启动前先收口 `XY-SPEC-005` 并完成 I-0。若先做 `XY-PLAN-009` R-5，可顺便固定依赖门禁基线。

## 6. 变更记录

| 日期 | 版本 | 说明 |
|---|---|---|
| 2026-12-25 | v1.0 | 首次成文：综合 XY-IR/新规则引擎后续，拆出 I-0 基线与门禁、I-1 规格收口、I-2 Legado 前端/编译器、I-3 类型化执行器/JS 桥、I-4 差分回放、I-5 切换灰度、I-6 移除旧依赖与清理；明确启动/规格/切换门与“不偷跑”；复核通过、尚未启动 |
| 2026-12-25 | v1.0（状态同步） | `XY-PLAN-008` P4 完成同步：当前过渡适配 P1～P4 全部落地（`XY-IMPL-027`～`030`），真实词典/订阅仍走旧 `xy-rule`/`xy-js`/`xy-net`；I-0～I-6 未启动，等待用户决定启动时点 |
