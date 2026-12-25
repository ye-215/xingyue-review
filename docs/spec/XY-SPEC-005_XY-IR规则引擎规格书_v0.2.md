# XY-SPEC-005：XY-IR 统一规则中间表示与 Legado 前端规格书（v0.2）

| 项目 | 内容 |
|---|---|
| 编号 | XY-SPEC-005 |
| 版本 | v0.2（对齐 `XY-PLAN-013 v1.0（补充 2）§5.1/§5.2`、`XY-ADR-0012`、`XY-ADR-0013`） |
| 状态 | 现行草案·待实施：2026-12-25 用户确认启动 `XY-PLAN-014`（1.0 前引擎切片）；1.0 前 E2 落 `crates/xy-reader-rule`，1.0 后 M5 收口；旧 `crates/xy-rule` 保留为 `EngineBackend::Legacy` 回退与词典现状实现 |
| 关联 | `XY-ADR-0008`（加注实施时点）、`XY-ADR-0012`、`XY-ADR-0013`、`XY-PLAN-013 v1.0（补充 2）`、`XY-PLAN-014 v1.0`、`XY-ARCH-007 v1.3`、`XY-ARCH-010 v1.1`、`XY-ARCH-011 v1.1`、`XY-ENG-002 v1.1`、`XY-SPEC-003 v1.5`、`XY-COMPAT-001 v0.5` |

> v0.2 变更：以 `XY-PLAN-013 §5.1` 为准重写 §2–§7（模块落位 `ir/` + `exec/`；切分为感知引号/括号/注释/JS 的词法器；正则三档；Jsoup 伪类与 XPath 子集边界；缓存版本键与 1.0 不持久化 IR；`put/get` job 作用域与 `XY-ADR-0013` 线程模型）；里程碑改为 `XY-PLAN-014` E2 起实施。v0.1 移入归档区。

## 1. 目标与范围

- **目标**：为书源规则提供统一、可编译、可诊断、可缓存、可静态分析的内部表示 XY-IR；存量 Legado 书源零迁移。
- **在范围内（1.0 前 E2 落 `xy-reader-rule`）**：Legado 3.x 规则方言（`@css`/`@xpath`/`@json`/默认 Jsoup 语法、`##` 替换、`||`/`&&`/`%%`/`@@`、`{{}}` 模板、`@js:`/`<js>`、`@put/@get`、URL 模板选项）编译到 XY-IR；search/explore/detail/toc/content 五阶段执行。1.0 前规则内核随 `XY-PLAN-014` E2–E5 经 Host `EngineBackend { Legacy, Native }` 灰度接入；E5 前不改生产 UI 路径。
- **不在范围**：用原生格式替代 Legado；WebView 登录/验证码；TTF 字体反爬；RAR；完整 Java 互操作（见 `XY-COMPAT-001 v0.5` 的 C3）；IR 持久化（1.0 不做，见 §3/§5）；`xy-reader-js` 宿主 API 的实现（归 E3，本规格只约定桥接边界）。

## 2. 架构与模块落位

依据 `XY-ARCH-007 v1.3 §2.7` 与 `XY-PLAN-013 §4.4`，规则内核全部落在 `crates/xy-reader-rule`，只依赖 `xy-reader-model`，不依赖任何旧 `xy-*`：

```text
crates/xy-reader-rule/src/
  ir/  { lexer.rs, split.rs, ast.rs, compile.rs, validate.rs, pretty.rs, cache_key.rs }
  exec/{ dom.rs, css.rs, xpath.rs, json.rs, regex.rs, template.rs, replace.rs, step.rs, trace.rs, fastpath.rs }
```

```text
Legado JSON/规则方言 ─► ir::{lexer → split → ast → compile → validate} ─► XY-IR（不可变 Arc）
                                                                              │
                                                                              ▼
exec::{step, dom/css/xpath/json/regex/template/replace, fastpath, trace} ◄─ RuleExecutor（阶段/变量/取消/预算）
   ├─ 选择器与 DOM：exec/dom.rs（Jsoup 伪类 + XPath 子集）、exec/css.rs（纯 CSS 快路径）、exec/xpath.rs、exec/json.rs
   ├─ 变换：exec/template.rs、exec/replace.rs
   ├─ JS 桥接：经 xy-reader-js（exec/step.rs 调端口；不直接依赖 rquickjs）
   └─ 诊断：exec/trace.rs（步骤/摘要/耗时），对外映射 `XY-SPEC-003 v1.5` 的 `SourceFailure`
```

- 新文件 ≤400 行；禁止 `utils.rs/helpers.rs/common.rs/misc.rs`；`mod.rs`/`lib.rs` 只声明与重导出（`XY-ARCH-007 v1.3 §2.7`、`XY-ENG-002 v1.1`）。
- `xy-reader-rule` 不感知平台（无 `cfg(target_os)`）、不做网络（经注入的规则求值端口取得响应文本）、不写库。

## 3. 值模型与 IR

- `Value = Text | Json | Nodes | Html | List | Bytes`；规则求值始终产出一个 `Value`，渲染/字符串化规则集中实现（`exec/template.rs`）。
- **IR 节点（`ir/ast.rs`，对齐 `XY-PLAN-013 §5.1` 第 2 条）**：
  - `Pipeline(Vec<Step>)`
  - 选择器节点：`Css`、`CssWithContains`（Jsoup `:contains` 文本匹配）、`Index`（`:eq`/位置）、`XPathSubset`（`//tag[@attr="v"]`、`/child`、`[tag]`、`[-1]`、`following-sibling::tag` 等）、`Regex`、`JsonPath`
  - `Step::Select { kind: Css | CssWithContains | XPathSubset | JsonPath | LegacyDom | RegexList, expr, index, attr }`
  - `Step::Prop(String)`（字段/属性提取）
  - `Step::Map(Box<Step>)`、`Step::Filter(Box<Step>)`、`Step::Alt(Vec<Step>)`、`Step::Concat(Vec<Step>)`
  - `Step::Replace { pattern, replacement }`
  - `Step::Template(Vec<TemplatePart>)`（字面量 / `{{规则}}` / JS 表达式）
  - `Step::Js(ScriptKind, String)`（`<js>` 段、`@js:` 尾部、模板表达式）
  - `Step::Put { key, value }` / `Step::Get { key }`
- `GroupPlan`：把书源字段（searchUrl/searchList/tocUrl/chapterList/contentUrl/content 等）按阶段编组，统一注入阶段默认变量与回退策略。
- 所有 `Step` 不可变、可 `Arc` 共享。

### 3.1 词法切分（`ir/lexer.rs` + `ir/split.rs`）

- 分隔符 `||`、`&&`、`%%`、`##`、`@@`、`<js>`、`{{}}` 的切分必须是**感知引号、括号、注释与 JS 代码块**的词法器，**禁止裸 `split`**（依据：333 源，7.5%，在 `@js:` 后 200 字符内出现 `##` 或 `||`）；
- 切分失败或括号/引号不闭合 → 编译期诊断（字段、规则片段、字节 span），不进入运行期。

### 3.2 静态校验（`ir/validate.rs`）

- 导入/启用时编译并静态校验；失败给出字段、规则片段与 Span（`ir/compile.rs` 生成）；
- **不支持的特性在编译期诊断**，运行期不静默失败；`unsupported` 诊断项带稳定错误码；
- 坏正则、模板错误、非法 `XPathSubset` 在编译期报错，不落运行期 `Rule` 错误。

### 3.3 正则三档（`exec/regex.rs`）

| 档 | 条件 | 执行 |
|---|---|---|
| 线性安全子集 | 无 lookaround/反向引用等 | `regex` crate |
| 需回溯特性 | lookaround / 反向引用等 | `fancy_regex`（`XY-ENG-002 v1.1` allowlist），带步数/时间预算；预算耗尽 → 结构化 `Rule`/`Script` 错误 |
| 不支持 | 超过预算能力 | 编译期诊断，**禁止静默按字面量** |

### 3.4 Jsoup 伪类与 XPath（`exec/dom.rs` / `exec/css.rs` / `exec/xpath.rs`）

- 保留旧 `xy-rule/src/html_dom.rs` 已实现的 Jsoup 伪类（`:contains` 文本匹配、索引 `:eq` 等）与简化 XPath 子集行为；
- 标准 `scraper/selectors` 选择器只作**纯 CSS 快路径**，不能替代伪类 lowering 层；
- 完整 XPath 覆盖边界由 Spike S-4 决定（纯 Rust 转 DOM 或桌面 libxml2）；结果写入 E1 报告并回填本节。

### 3.5 缓存与版本键（`ir/cache_key.rs`）

- 进程内两级 LRU：`规则字符串 → Arc<CompiledRule>`（有容量上限，避免无限增长）、`源 → Arc<CompiledSource>`；
- 键 = `(IR_FORMAT_VERSION, compiler_version, source_hash)`；
- **1.0 不持久化 IR**；确需持久化时 1.0 后另行评审（不在 schema v11 内加表/列）；
- `pretty.rs` 仅用于诊断/测试输出，不作为持久化格式。

## 4. Legado 前端编译约定（必须与 `XY-COMPAT-001 v0.5` 一致）

| Legado 语法 | 编译结果 | 备注 |
|---|---|---|
| `@css:...` / `@xpath:...` / `@json:...` | `Select(kind, ...)` | 未写前缀按默认规则（含 `@` 属性）走 LegacyDom 解析 |
| `##regex##replacement` | `Replace` | 支持 `##` 后为空删除、`###` 字面量转义按 Legado 口径 |
| `a\|\|b` / `a&&b` | `Alt` / `Concat` | 空结果判定沿用 Legado（空串/空列表） |
| `%%`、`@@` | `Alt`/`Concat` 对应 lowering | 切分由词法器处理（§3.1） |
| `{{...}}`、`<js>`、`@js:` | `Template` / `Js` | 模板内子规则先求值再渲染；JS 结果再按字符串继续后续步骤 |
| `@put:{"k":"rule"}` / `@get:{"k":...}` | `Put` / `Get` | **变量存 host 侧 job 作用域**（每 job 开始/结束清空），不放 `globalThis`（`XY-ADR-0013` D3） |
| URL `,{...}` options | 选项对象 | `charset/method/headers/body/webView/js`；`webView` 在 1.0 不生效（见 `XY-COMPAT-001 v0.5` C 档） |
| `searchUrl` 等阶段默认值 | `GroupPlan` 默认注入 | 与 `XY-COMPAT-001 §10.7` 对齐 |

## 5. 执行语义与安全

- **单次解析**：一个响应文本在一次规则求值内最多解析一次 DOM / 一次 JSON；多个字段共享。JS/正则/替换产物需要二次解析时重新解析并限制次数（**每阶段上限 1 次**，防规则死循环重解析）；列表项提取先定位列表子树再在子树内查询。
- **阶段上下文**：`Stage::{Search,Explore,Detail,Toc,Content}` + 变量（`key/page/baseUrl/bookUrl/tocUrl/chapterUrl/title` 等）+ `source/book/chapter/cache/cookie` 门面；取消令牌父子继承，超时 deadline 来自 `SourceRequestContext.timeout_ms`（`XY-SPEC-003 v1.5 §2.12`）。
- **JS 隔离与线程（`XY-ADR-0013`）**：`xy-reader-rule` 经 `JsBridge` 端口调用 `xy-reader-js`；JS 专用 OS 线程 4–6（默认 4），每线程独占 1 `Runtime` 跨 job 复用、**每 job 新建 `Context`**、`jsLib` 只在 job 内执行一次、`put/get` 在 host 侧 job 作用域；单 job 超时 3s、每 Runtime 内存 64MB；超限/崩溃丢弃该线程 Runtime 并重建；`rhino_java_interop_unavailable` 等错误显式上抛为 `Script`，不静默空值；`java.ajax` 在 JS 线程内 current-thread `block_on` 并经 `HttpFetcher` 端口，可取消，遇 SDK/交互式挑战归 `Challenge`（不重试）。
- **预算**：单规则默认超时、取消延迟目标 ≤200ms（旧引擎 S2 实测 0.21ms 仅作参考）、单响应保留前 2KB 摘要用于诊断（`response_snippet` 按字符截断 ≤2048）。
- **错误**：内部 `RuleError { stage, field, rule_fragment, response_snippet, cause }` 映射到 `XY-SPEC-003 v1.5` 的 `SourceFailure`：`Rule`（运行期规则失败）、`Script`（JS 异常/超时/超内存）、`Challenge`/`RateLimited`（挑战/限流外部语义）与 `user_message` 唯一 UI 文案；对外结果保持 Legado 可观察语义（失败阶段、是否回退）；UI 不硬编码错误文案。
- **Trace/Span（`exec/trace.rs`）**：默认关闭，按需要打开；环形缓冲区限长，记录步骤序号、输入摘要、输出摘要、耗时（不落正文与敏感头）。

## 6. 可用性保障与测试

1. **200 源夹具与差分**：E1 固化的 200 条受控夹具（`corpus/private/unique.json` 抽样，见夹具 README）；「Legado 旧引擎输出 vs 新 `xy-reader-rule` 输出」双快照，不一致即回归失败（`XY-PLAN-014 E2/E5`、`XY-PLAN-009 R-1`）。
2. **离线回放**：填充用户库可达源响应快照（脱敏、只本地），统计 PASS/PARTIAL/FAIL 与失败阶段分布；网络/站点失败单列，不混入引擎回归。
3. **影子运行（shadows）**：E5 切换前 `xy-reader-source` 与新规则引擎与旧 `source_bridge` 并行求值（采样），不一致记录结构化诊断并按 `XY-PLAN-014` 规则回退 `Legacy`；差异只存脱敏计数/摘要。
4. **性能门禁**：空脚本/典型规则 P90、取消延迟、RSS 增长、`java.ajax` 宿主开销不得劣于 E1 基准骨架产出的旧引擎基线（`XY-PLAN-013 §6` 指标表）；criterion 基准脚本 Linux 可跑、输出格式统一。
5. **发布策略**：以「Legado 前端 + XY-IR 执行器」起步；原生 YAML 前端在 IR 稳定后另行评审，不强制迁移；1.0 前不删旧 `xy-rule`（回退与词典）。

## 7. 里程碑（以 `XY-PLAN-014` 为准）

| 阶段 | 内容 | 验收 |
|---|---|---|
| E1（已启动，文档/夹具/基准/门禁） | 本规格书 v0.2；200 源夹具；criterion 基准骨架；`tools/engine_gate.py`；S-1/S-2/S-4 结论 | 全部勾选、`engine_gate.py` 通过；不改生产代码 |
| E2（1.0 前） | `crates/xy-reader-rule`：`ir/`（lexer/split/ast/compile/validate/pretty/cache_key）+ `exec/`（dom/css/xpath/json/regex/template/replace/step/trace/fastpath）；不接 Host 生产路径 | 夹具差分/单测通过；≤400 行与零旧 `xy-*` 依赖（`engine_gate.py`）；与旧引擎等价性影子对照达标 |
| E3–E5（1.0 前） | E3 `xy-reader-js`（`XY-ADR-0013` 线程模型）；E4 `xy-reader-net`；E5 `xy-reader-source` 接 Host `EngineBackend { Legacy, Native }` 灰度 | 200 源 shadows 差分、性能基线、回退演练；G0 六维判据（`XY-PLAN-014 §7`） |
| 1.0 后 M5 | 全量 XY-IR 收口：旧 `xy-rule`/`source_bridge` 删除、`xy-reader-app` 合并、持久化/原生前端重新评审 | `XY-PLAN-013` M5 验收；`XY-PLAN-009` R-7 记录 G0 结论与证据 |

> 实施时点：**已确定**——2026-12-25 用户确认启动 `XY-PLAN-014`（E0 完成、E1 进行中）；1.0 前 E2 落 `xy-reader-rule`，1.0 后 M5 收口（`XY-ADR-0012`）。

## 8. 待定项

- 完整 XPath 覆盖边界（S-4 决定：纯 Rust 转 DOM 或桌面 libxml2；E1 报告回填 §3.4）；
- `js_template_expr`（模板中 `<js>` 表达式）在编译器中的静态切分与回退策略（E2 前定并补测试）；
- 旧 harness 中扫描/归因脚本的复用边界（作为 oracle 工具保留，不进入安装包）；
- 正则 `fancy_regex` 的步数/时间预算具体数值（E2 实测后写入 `XY-ENG-002 v1.1` allowlist 的复审条件）；
- IR 持久化（1.0 明确不做；1.0 后按需另评）。

## 9. 修订记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-22 | v0.1 | Phase 1 实施基线草案（方向已接受；项目完成后实施） |
| 2026-12-25 | v0.2 | E1 文档闸门（冲7/张4）：对齐 `XY-PLAN-013 §5.1/§5.2` 与 `XY-ADR-0012/0013`——模块落位 `ir/` + `exec/`；§3.1 词法器切分（禁裸 `split`）；§3.2 编译期诊断；§3.3 正则三档（`fancy_regex` 预算）；§3.4 Jsoup 伪类与 XPath 子集边界（S-4）；§3.5 缓存版本键与 1.0 不持久化 IR；§4 `put/get` job 作用域；§5 JS 每 job 新 Context/3s/64MB/默认 4 线程、二次解析上限 1 次、错误映射 `SourceFailure`；§6 200 源夹具/影子/性能门禁；§7 里程碑改为 `XY-PLAN-014` E1→E5→M5；§8 待定项更新；v0.1 移入归档区 |