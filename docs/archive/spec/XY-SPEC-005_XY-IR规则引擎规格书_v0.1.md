# XY-SPEC-005：XY-IR 统一规则中间表示与 Legado 前端规格书（v0.1 草案）

| 项目 | 内容 |
|---|---|
| 编号 | XY-SPEC-005 |
| 版本 | v0.1（Phase 1 实施基线草案） |
| 状态 | 待定（方向已接受；项目完成后实施，用户 2026-12-22 决定） |
| 关联 | XY-ADR-0008；XY-COMPAT-001 v0.4；XY-SPIKE-S2；XY-SPIKE-S2-USER-FULL |

## 1. 目标与范围

- **目标**：为书源规则提供统一、可编译、可诊断、可缓存、可静态分析的内部表示 XY-IR；存量 Legado 书源零迁移。
- **在范围内**：Legado 3.x 规则方言（`@css`/`@xpath`/`@json`/默认 Jsoup 语法、`##` 替换、`||`/`&&`、`{{}}` 模板、`@js:`/`<js>`、`@put/@get`、URL 模板选项）编译到 XY-IR；search/explore/detail/toc/content 五阶段执行。
- **不在范围**：用原生格式替代 Legado；WebView 登录/验证码；TTF 字体反爬；RAR；完整 Java 互操作（见 COMPAT v0.4 的 C3）。

## 2. 架构

```
Legado JSON/规则方言 ──► LegadoFront（解析/规范化/编译）──┐
XY YAML/JSON pipeline（可选、后置）─► XyNativeFront ─────┼─► XY-IR（类型化、可缓存）
                                                          └─► RuleExecutor（阶段/变量/取消/预算）
                                                                ├─ SelectorEngine（Css/XPath/JsonPath/LegacyDom/RegexList）
                                                                ├─ Transform（Map/Filter/Alt/Concat/Replace/Template）
                                                                ├─ JsBridge（rquickjs + Rhino-lite）
                                                                └─ Diagnostics（阶段/字段/规则片段/响应前2KB）
```

## 3. 值模型与 IR

- `Value = Text | Json | Nodes | Html | List | Bytes`；规则求值始终产出一个 `Value`，渲染/字符串化规则集中实现。
- IR 节点：
  - `Pipeline(Vec<Step>)`
  - `Step::Select { kind: Css|XPath|JsonPath|LegacyDom|RegexList, expr, index, attr }`
  - `Step::Prop(String)`（字段/属性提取）
  - `Step::Map(Box<Step>)`、`Step::Filter(Box<Step>)`、`Step::Alt(Vec<Step>)`、`Step::Concat(Vec<Step>)`
  - `Step::Replace { pattern, replacement }`
  - `Step::Template(Vec<TemplatePart>)`（字面量 / `{{规则}}` / JS 表达式）
  - `Step::Js(ScriptKind, String)`（`<js>` 段、`@js:` 尾部、模板表达式）
  - `Step::Put { key, value }` / `Step::Get { key }`
- `GroupPlan`：把书源字段（searchUrl/searchList/tocUrl/chapterList/contentUrl/content 等）按阶段编组，统一注入阶段默认变量与回退策略。
- 所有 `Step` 为不可变、可 `Arc` 共享；选择器编译结果进 LRU（key = kind + expr + attr + index）。

## 4. Legado 前端编译约定（必须与 COMPAT v0.4 一致）

| Legado 语法 | 编译结果 | 备注 |
|---|---|---|
| `@css:...` / `@xpath:...` / `@json:...` | `Select(kind, ...)` | 未写前缀按默认规则（含 `@` 属性）走 LegacyDom 解析 |
| `##regex##replacement` | `Replace` | 支持 `##` 后为空删除、`###` 字面量转义按 Legado 口径 |
| `a||b` / `a&&b` | `Alt` / `Concat` | 空结果判定沿用 Legado（空串/空列表） |
| `{{...}}`、`<js>`、`@js:` | `Template` / `Js` | 模板内子规则先求值再渲染；JS 结果再按字符串继续后续步骤 |
| `@put:{"k":"rule"}` / `@get:{"k":...}` | `Put` / `Get` | 变量表随阶段/章节上下文存活 |
| URL `,{...}` options | 选项对象 | `charset/method/headers/body/webView/js` |
| `searchUrl` 等阶段默认值 | `GroupPlan` 默认注入 | 与 COMPAT §10.7 对齐 |

## 5. 执行语义与安全

- **单次解析**：一个响应文本在一次规则求值内最多解析一次 DOM / 一次 JSON；多个字段共享。
- **阶段上下文**：`Stage::{Search,Explore,Detail,Toc,Content}` + 变量（`key/page/baseUrl/bookUrl/tocUrl/chapterUrl/title` 等）+ `source/book/chapter/cache/cookie` 门面。
- **JS 隔离**：rquickjs 线程内执行，带超时/内存/取消令牌；`rhino_java_interop_unavailable` 等错误显式上抛，不静默空值。
- **预算**：单规则默认超时、取消延迟目标 ≤200ms（S2 实测 0.21ms）、单响应保留前 2KB 摘要用于诊断。
- **错误**：结构化 `RuleError { stage, field, rule_fragment, response_snippet, cause }`；对外结果保持 Legado 可观察语义（失败阶段、是否回退）。

## 6. 可用性保障与测试

1. **差分 fixtures**：R-01–R-08 在 Phase 1 扩展为「Legado 原版输出 vs XY-IR 输出」双快照；不一致即回归失败。
2. **离线回放**：填充用户库可达源响应快照（脱敏、只本地），统计 PASS/PARTIAL/FAIL 与失败阶段分布；网络/站点失败单列，不混入引擎回归。
3. **影子运行**：XY-IR 与旧 harness 并行求值（采样），不一致自动回退旧路径并记录结构化诊断。
4. **性能门禁**：空脚本/典型规则 P90、取消延迟、RSS 增长、ajax 宿主开销不得劣于 S2 `bench.json` 基线。
5. **发布策略**：以「Legado 前端 + XY-IR 执行器」起步；原生 YAML 前端在 IR 稳定后另行评审，不强制迁移。

## 7. 里程碑

| 阶段 | 内容 | 验收 |
|---|---|---|
| M1（项目完成后） | `crates/xy-rule` IR 模型 + LegadoFront 主体（Select/Replace/Alt/Concat/Template/Js/Put/Get） | 通过 R-01–R-08 与 S2 selftest 等价用例 |
| M2 | 类型化执行器 + 选择器缓存 + 诊断 + 预算 | 399 源离线回放有阶段归因；性能不劣于基线 |
| M3 | 影子运行 + 回退开关 | 灰度可回退，差异可追踪 |
| M4（可选） | XyNativeFront（YAML/JSON pipeline） | 单独评审，不影响 Legado 承诺 |

> 实施时点：**待定，项目完成后启动**；当前规范冻结备查，不进入 Phase 1 计划。

## 8. 待定项

- XPath 子集覆盖边界（S2 已实现常见路径/属性/位置，Phase 1 继续对齐 Jsoup）；
- `js_template_expr`（模板中 `<js>` 表达式）在编译器中的静态切分与回退策略；
- 旧 harness 中扫描/归因脚本的复用边界（作为 oracle 工具保留，不进入安装包）。