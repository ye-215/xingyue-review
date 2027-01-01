# XY-SPEC-005：XY-IR 统一规则中间表示与 Legado 前端规格书（v0.2 校订 3）
> **现行约束说明（2027-01-01）**：本文后续历史补充中的 `≤400` 行、`≤760` 行硬阈值、“不新增 Route/Overlay/global”等表述属于当时阶段记录，不再作为当前约束；现行规则以 `XY-ARCH-007 v2.1`、`XY-ARCH-008 v1.1`、`XY-ENG-002 v2.0` 与 `XY-DOC-000` 为准。


| 项目 | 内容 |
|---|---|
| 编号 | XY-SPEC-005 |
| 版本 | v0.2（校订 3：按 `XY-ADR-0021`/`XY-PLAN-033 Part B` 将 WebView 页面执行纳入 1.0 且仅 Windows，MVP 含 `webView:true`/`webJs`/`java.webView*`/`startBrowser*`，`getVerificationCode`/登录态/`sourceRegex` 后置；`XY-PLAN-013 v1.0（补充 4）§5.1/§5.2` 与 Part A 冻结边界不变） |
| 状态 | 现行草案·E0–E5 已实施：`xy-reader-rule` 于 E2 落地（`XY-IMPL-034`）；1.0 纳入完整 M0–M5（`XY-ADR-0015`），E6-M5 待进入 M5-0/G0-A；G0-A Go 后由 M5-5 删除旧 `crates/xy-rule`/`source_bridge`，G0-A 前旧 `xy-rule` 保留为 `EngineBackend::Legacy` 回退与词典现状实现 |
| 关联 | `XY-ADR-0008`（加注实施时点）、`XY-ADR-0012`、`XY-ADR-0013`、`XY-PLAN-013 v1.0（补充 4）`、`XY-PLAN-014 v1.0（补充 2）`、`XY-ARCH-007 v2.0`、`XY-ARCH-010 v1.1`、`XY-ARCH-011 v1.1`、`XY-ENG-002 v1.1`、`XY-SPEC-003 v1.5`、`XY-COMPAT-001 v0.5（补充 1）` |

> v0.2 变更：以 `XY-PLAN-013 §5.1` 为准重写 §2–§7（模块落位 `ir/` + `exec/`；切分为感知引号/括号/注释/JS 的词法器；正则三档；Jsoup 伪类与 XPath 子集边界；缓存版本键与 1.0 不持久化 IR；`put/get` job 作用域与 `XY-ADR-0013` 线程模型）；里程碑改为 `XY-PLAN-014` E2 起实施。v0.1 移入归档区。
>
> v0.2（校订 1）变更：按 Legado-with-MD3 开发文档（`dev/` 语法、URL 参数、源字段、JS、XPath、正则、调试页）逐条核对，修正 `%%`/`@@` 语义（`%%` 为交替取值，`@@` 为 `{{}}` 模板默认规则标志头，二者都不是顶层分隔符/连接符）；补齐模板上下文、连接符同种限制、`@js:`/`<js>` 位置、`@put/@get` 与 `java.put/get` 边界、Java 正则/XPath 子集诊断、URL options 映射与 MD3 文档对照范围表。**不改变架构方向、C2 范围与 E2–E5 切片边界。**

> v0.2（校订 3）变更（`XY-ADR-0021`/`XY-PLAN-033 Part B`，2027-01-01）：① §4 URL options `webView:true` 由“1.0 不支持诊断”改为“1.0 内仅 Windows 走页面执行端口”，编译期保留识别、运行期能力由端口决定；`method`/`body` 与 `webView:true` 组合不承诺页面请求体注入（保守按 URL+等待处理或显式诊断）；② §4.1 `ruleContent.webJs` 不再作为不支持字段告警，而作为页面脚本规则进入内容阶段；③ §3.2/§4.1 同步 `java.webView*`/`startBrowser*` MVP 最小集与 `getVerificationCode` 排除边界；④ `sourceRegex` 保持不支持诊断。Part A 词法/索引/XPath 边界不变。
> v0.2（校订 2）变更（`XY-PLAN-033 Part A`，2026-12-31）：补充已承诺语义的确定性实现口径，不改变连接符、JS 位置、XPath S-4 子集、正则三档与 WebView 边界：① §3.1 `{{}}` 模板词法感知 JS 引号/转义、正则字面量、注释与嵌套花括号；单行模板内 `//` 按 XPath 处理，多行 `//` 按 JS 行注释处理。② §3.2 模式前缀 `@json:`/`@xpath:`/`@css:` 及无 `@` 的 `css:` 大小写不敏感；默认 Jsoup `class.`/`tag.`/`id.` 前缀的 Tailwind 特殊字符转义与方括号索引归一化；`selector<js>` 中模板/URL 常量选择器按模板分支编译。③ §3.4 S-4 的 `text()`/`@attr` 节点测试与 `@js:` 尾段选择器组合（选择器先编译，XPath 纯规则不得吞掉 `@js:`/`<js>`）。④ §4 URL options 接受确定性 JS 对象字面量（裸 key、单引号、尾逗号、注释），不执行任意 JS；`webView:true` 在本版仍按 `unsupported_url_option` 诊断，Part B（1.0 内、仅 Windows）由 `XY-ADR-0021` 修订后再改判。

## 1. 目标与范围

- **目标**：为书源规则提供统一、可编译、可诊断、可缓存、可静态分析的内部表示 XY-IR；存量 Legado 书源零迁移。
- **在范围内（1.0 前 E2 落 `xy-reader-rule`）**：Legado 3.x 规则方言（`@css`/`@xpath`/`@json`/默认 Jsoup 语法、`##` 替换、连接符 `||`/`&&`/`%%`、模板标志 `@@`、`{{}}` 模板、`@js:`/`<js>`、`@put/@get`、URL 模板选项）编译到 XY-IR；search/explore/detail/toc/content 五阶段执行。1.0 前规则内核随 `XY-PLAN-014` E2–E5 经 Host `EngineBackend { Legacy, Native }` 灰度接入；E5 前不改生产 UI 路径。**1.0 兼容基线仍是 `XY-COMPAT-001 v0.5（补充 1）` C2 非 WebView 清单与旧 `xy-js` 语义；Legado-with-MD3 开发文档只用于核对语义与发现缺口，不自动扩大 1.0 范围。**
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
  - `Step::Map(Box<Step>)`、`Step::Filter(Box<Step>)`、`Step::Alt(Vec<Step>)`、`Step::Concat(Vec<Step>)`、`Step::Interleave(Vec<Step>)`
  - `Step::Replace { pattern, replacement }`
  - `Step::Template(Vec<TemplatePart>)`（字面量 / `{{规则}}` / JS 表达式；`TemplatePart` 需保留 `@@` 等模板标志，供编译期决定求值器）
  - `Step::Js(ScriptKind, String)`（`<js>` 段、`@js:` 尾部、模板表达式）
  - `Step::Put { key, value }` / `Step::Get { key }`
- `GroupPlan`：把书源字段（searchUrl/searchList/tocUrl/chapterList/contentUrl/content 等）按阶段编组，统一注入阶段默认变量与回退策略。
- 所有 `Step` 不可变、可 `Arc` 共享。

### 3.1 词法切分（`ir/lexer.rs` + `ir/split.rs`）

- 连接符 `||`、`&&`、`%%`、替换分隔 `##`、`<js>` 代码块、`{{}}` 模板与 `@js:` 尾部切分必须是**感知引号、括号、注释与 JS 代码块**的词法器，**禁止裸 `split`**（依据：333 源，7.5%，在 `@js:` 后 200 字符内出现 `##` 或 `||`）；
- `@@` **不是顶层分隔符，也不是连接符**；它只在 `{{}}` 模板内作为“默认 Legado 规则”标志头解析（如 `{{@@class.odd.0@tag.a.0@text}}`），不得由顶层 `split` 消费；
- `{{}}` 模板扫描感知 JS 引号/转义、正则字面量、行/块注释与嵌套花括号：字符串内 `}}` 不得提前闭合模板；模板内单行 `//...` 按显式 XPath 规则处理，多行 `//` 按 JS 行注释跳过；`##` 替换段中的非配对引号不破坏模板闭合（无闭合引号候选时按普通字符处理）。
- 切分失败或括号/引号不闭合 → 编译期诊断（字段、规则片段、字节 span），不进入运行期。

### 3.2 静态校验（`ir/validate.rs`）

- 导入/启用时编译并静态校验；失败给出字段、规则片段与 Span（`ir/compile.rs` 生成）；
- **不支持的特性在编译期诊断**，运行期不静默失败；`unsupported` 诊断项带稳定错误码；
- 坏正则、模板错误、非法 `XPathSubset` 在编译期报错，不落运行期 `Rule` 错误；
- **上下文限制编译期校验**：`@js:` 只能位于规则最后，`<js>` 可在任意位置；连接符只能连接同种规则，且不能连接 JS/正则；`@put`/`@get` 只能用于非 JS 规则，JS 内使用 `java.put`/`java.get`；`{{}}` 在搜索/发现 URL 中只按 JS 表达式求值，在普通规则字段中默认 JS、改用其他语法须带 `@@`/`@xpath:`/`//`/`@json:`/`$.`/`@css:` 标志；违反时给稳定错误码；
- 未知书源字段（`ruleReview`、`loginUrl`、`loginUi` 等）不报错，只忽略或保留原值；已知但 1.0 不支持的字段/选项在被实际使用或进入支持判定时给 `Unsupported` 诊断（见 §4.1）。
- **模式前缀与选择器分支（`XY-PLAN-033 Part A`）**：`@json:`/`@xpath:`/`@css:` 与无 `@` 的 `css:` 大小写不敏感（`@JSon:`/`@XPath:` 等均识别）；`selector<js>...</js>`/`selector@js:` 的选择器先按 `compile_expr` 判分支，含 `{{}}`/`$.`/`https://` 常量时走模板或规则分支，不得误送 CSS 校验；顶层 XPath 纯规则判定不得吞掉 `@js:`/`<js>` 或 `{{}}`。

### 3.3 正则三档（`exec/regex.rs`）

| 档 | 条件 | 执行 |
|---|---|---|
| 线性安全子集 | 无 lookaround/反向引用等 | `regex` crate |
| 需回溯特性 | lookaround / 反向引用等 | `fancy_regex`（`XY-ENG-002 v1.1` allowlist），带步数/时间预算；预算耗尽 → 结构化 `Rule`/`Script` 错误 |
| 不支持 | 超过预算能力 | 编译期诊断，**禁止静默按字面量** |

- MD3 开发文档按 Java 风格正则描述（含 lookaround、反向引用、字符集、量词、内联标志等）；实现不得把“文档出现”等同于“已支持”。§4.1 维护 Java 正则特性对照表（如 lookaround、反向引用、占有量词、`\Q...\E`、内联标志、Unicode 类、替换 `$1` 语义、`i/g/m` 标志）；未实现的构造在解析/校验阶段报稳定错误码，不能静默降级。

### 3.4 Jsoup 伪类与 XPath（`exec/dom.rs` / `exec/css.rs` / `exec/xpath.rs`）

- 保留旧 `xy-rule/src/html_dom.rs` 已实现的 Jsoup 伪类（`:contains` 文本匹配、索引 `:eq` 等）与简化 XPath 子集行为；
- **默认 Jsoup 语法归一化（`XY-PLAN-033 Part A`，不扩展 IR）**：`class.`/`tag.`/`id.`/`text.`/`children.` 前缀按既有规则 lowering；`class.` 按空白/`.` 分隔多个 class，并对 Tailwind 类名中的 `/`、`:`、`[`、`]`、`#` 等非标识符字符做 CSS 转义；token 尾部方括号索引 `[n]`/`[-n]`/`[a:b]`/`[a:]`/`[:b]`/`[a,b,c]`/`[!n]`/`[!a,b]`/`[!a:b]`（有界同号区间）归一化到既有 `IndexSpec`（`Single/Range/List/Exclude/ExcludeMany`）；属性选择器 `[attr=...]` 不参与索引识别；无界或混合符号排除区间无法表达时保留 `css_invalid` 诊断；
- 标准 `scraper/selectors` 选择器只作**纯 CSS 快路径**，不能替代伪类 lowering 层；
- MD3 开发文档描述完整 XPath 1.0 语义（13 种轴、谓语、内置函数、多路径 `|`）；1.0 当前只承诺“旧实现子集 + S-4 结论确定的范围”，S-4 完成前不得宣称完整 XPath；不支持的轴/函数须在编译期诊断并在 S-3 差异中单独归因；
- **S-4 结论（2026-12-25，E2）**：1.0 **维持 D2 简化子集**（不引入完整 XPath/`libxml2`）。支持轴 `descendant::`/`//`、`child::`/`/`、`following-sibling::`、`descendant-or-self::`；节点测试 `*`、元素名、`text()`、`@attr`；谓词数字索引/`last()`/`position()<n|<=|=`/`contains(@attr,'v')`/`@attr` 存在与比较/`[tag]`。并集 `|`、其他轴、谓词内 `text()` 等函数/布尔复合谓词在编译期给 `xpath_unsupported`；语法错误（引号不匹配等）给 `xpath_invalid`。`XY-PLAN-033 Part A` 已补齐实现与 S-4 一致：`text()`/`@attr` 节点测试在纯 XPath 与 `selector@js:` 尾段中均可用，未扩展上述冻结边界。报告见 `docs/plan/spike-reports/S-4.md`；语料 67 条 XPath 规则触达、S-3 差异已单列归因。

### 3.5 缓存与版本键（`ir/cache_key.rs`）

- 进程内两级 LRU：`规则字符串 → Arc<CompiledRule>`（有容量上限，避免无限增长）、`源 → Arc<CompiledSource>`；
- 键 = `(IR_FORMAT_VERSION, compiler_version, source_hash)`；
- **1.0 不持久化 IR**；确需持久化时 1.0 后另行评审（不在 schema v11 内加表/列）；
- `pretty.rs` 仅用于诊断/测试输出，不作为持久化格式。

## 4. Legado 前端编译约定（必须与 `XY-COMPAT-001 v0.5` 一致）

| Legado 语法 | 编译结果 | 备注 |
|---|---|---|
| `@css:...` / `@xpath:...` / `@json:...` | `Select(kind, ...)` | 未写前缀按默认规则（含 `@` 属性）走 LegacyDom 解析；`@XPath:`/`//`、`@json:`/`$.` 均按 MD3 语法识别 |
| `##regex##replacement` | `Replace` | 支持 `##` 后为空删除、`###` 字面量转义按 Legado 口径；净化替换为循环替换 |
| `a\|\|b` | `Alt` | 优先取第一个有值结果；仅可连接同种规则，不含 JS 与正则；不得跨语法族混接 |
| `a&&b` | `Concat` | 合并所有取到的值；仅可连接同种规则，不含 JS 与正则 |
| `a%%b` | `Interleave` | **交替取值（按索引交错）**，不得 lowering 为 `Alt` 或 `Concat`；仅可连接同种规则，不含 JS 与正则 |
| `{{@@...}}` | `Template` + `TemplateFlag::DefaultRule` | **`@@` 是 `{{}}` 模板内的默认规则标志头**，不是顶层分隔符、不是连接符；模板内按默认 Legado 规则求值 |
| `{{...}}`（无标志） | `Template` | 搜索/发现 URL 中只按 JS 表达式求值；普通规则字段默认 JS；改用默认/CSS/XPath/JSONPath 须带 `@@`/`@css:`/`@xpath:`/`//`/`@json:`/`$.` 标志 |
| `<js>...</js>`、`@js:...` | `Js` | `<js>` 可位于规则任意位置并作为步骤边界；`@js:` 只能放规则最后，前序结果作为 `result`；JS 结果再按字符串继续后续步骤 |
| `@put:{"k":"rule"}` / `@get:{"k":...}` | `Put` / `Get` | **仅非 JS 规则**；JS 内使用 `java.put`/`java.get`；变量存 host 侧 job 作用域（每 job 开始/结束清空），不放 `globalThis`（`XY-ADR-0013` D3） |
| URL `,{...}` options | 选项对象 | `charset/method/headers/body/js` 映射；`retry/proxy/type` 按 §4.1 映射或显式 `Unsupported`；尾部 options 按确定性 JS 对象字面量解析（裸 key/单引号/尾逗号/注释，不执行 JS/eval），解析失败且规则以 `@js:`/`<js>`/`{{` 开头时按整段脚本处理；`<,{{page}}>` 分页简写按模板测试；`webView:true` 按 `XY-ADR-0021` 在 1.0 内仅 Windows 走 `WebPageFetcher`（编译期不诊断，运行期组件不可用/非 Windows 显式 `Unsupported`/`Unavailable`，不回退 HTTP） |
| `ruleContent.webJs` | `GroupPlan(Content, webJs → Js)` | 1.0 内仅 Windows：页面加载后执行脚本并返回字符串，作为正文规则输入；无 WebView 端口时显式 `Unsupported`；`sourceRegex` 仍 `unsupported_field` |
| `searchUrl` 等阶段默认值 | `GroupPlan` 默认注入 | 与 `XY-COMPAT-001 §10.7` 对齐 |

### 4.1 与 Legado-with-MD3 开发文档的对照范围（1.0 校订）

> 口径：`XY-COMPAT-001 v0.5（补充 1）` C2 非 WebView 清单与旧 `xy-js` 行为是 1.0 兼容基线；以下 MD3 文档条目只作为语义核对与差异归因输入，不自动转成 1.0 承诺。

| 领域 | MD3 开发文档口径 | 1.0 支持 / 边界与诊断 | 依据 |
|---|---|---|---|
| 规则语法 `%%`/`@@` | `%%` 交替取值；`@@` 是 `{{}}` 默认规则标志 | 按 §3.1/§4 修正：`%%` → `Interleave`；`@@` 仅模板标志；禁止继续按 `Alt`/`Concat` 或顶层分隔符实现 | MD3 `syntax.md`；本规格 §3–§4 |
| XPath | XPath 1.0 风格：13 种轴、谓语、函数、多路径 `a\|b` | 当前只承诺旧实现子集 + S-4 结论；未支持轴/函数编译期诊断；S-3 差异单列，不宣称完整 XPath | MD3 `xpath.md`；§3.4 |
| Java 正则 | Java 风格元字符、断言、字符集、量词、标志 | 三档执行 + Java 正则对照表；支持 lookaround/反向引用等由 `fancy_regex` 预算决定；不支持构造编译期诊断，不静默按字面量 | MD3 `regex.md`；§3.3 |
| URL/请求选项 | `method`、`charset`、`headers`、`body`、`webView`、`js`、`type`、`retry`、`proxy`；`<,{{page}}>` | `charset/method/headers/body/js` 映射；`retry/proxy/type` 在 E4 明确“实现或 `Unsupported`”，不静默忽略；`webView` 1.0 `Unsupported`；`<,{{page}}>` 必须进模板单测 | MD3 `url-options.md`、`request-headers.md`；`XY-PLAN-014` E4 |
| JS 运行时与宿主 API | Rhino v1.8.0、可直接调用部分 Java 类，`java.*`/`source/book/chapter/cache/cookie` API 面较宽 | 1.0 统一 `rquickjs 0.13` + Rhino-lite（`XY-ADR-0013`）；C2 清单内 API 支持；清单外或 Java 互操作显式报错（如 `rhino_java_interop_unavailable`/`Unsupported`）；`Packages`/`importClass` 只按旧宿主行为兼容，不扩展 | MD3 `js.md`、`rule.md`；`XY-COMPAT-001 §12.3` |
| 登录/Cookie/WebView | CookieJar、Login UI、`loginUrl`/`loginCheckJs`、WebView 渲染与 `sourceRegex` 媒体嗅探、`webJs` | 1.0 仅内存 CookieJar（按源 `enabledCookieJar`，不落盘）；登录态不开放；WebView/`webView:true`/`webJs`/`sourceRegex` 显式 `Unsupported` 或保留不执行，不宣称支持 | MD3 `authentication.md`、`url-options.md`；`XY-COMPAT-001 §11.1/§12.2` |
| 五阶段外扩展 | `homepageModules`、`relatedBooks`、`bookInfoInit`、`themeAware`、字典/TTS/TXT 目录、字体解析、图片解密、`purchaseAction` | 不进入 1.0 `xy-reader-rule` 范围；词典继续走旧 `source_bridge::RealDictionaryExecutor`，订阅走 `RealFeedFetch`；`bookInfoInit`/`themeAware`/相关书籍/首页模块在当前 4458 源语料为 0 次出现，若后续源实际使用须给 `Unsupported`/后置诊断，不得静默当普通字段忽略；未知字段仍按 §3.2 保留 | MD3 `source-fields.md`、`spec/*`；`XY-PLAN-012`、`XY-PLAN-014 §3.2` |
| `nextTocUrl`/`nextContentUrl` | 目录/正文后续页 URL 规则，可返回字符串、数组或 JS 停止值 | 属五阶段规则链范围；E2/E5 按 `XY-COMPAT-001` 冻结语义支持或显式 `Unsupported`，S-3 差异必须归因 | MD3 `source-fields.md`；E2/E5 差分 |

- **差异归因四分类**：S-3/S-5 的每个新旧差异必须归入 `legacy_bug`（旧实现错误，新实现修正并记录）、`unsupported_1_0`（1.0 明确不支持，有诊断与范围登记）、`md3_only_deferred`（MD3/新版独有、1.0 后置）、`implementation_gap`（新实现缺陷，必须修复）；不得出现未解释差异。
- 当 MD3 文档与旧 `xy-js`/`XY-COMPAT-001` 观察行为不一致时，1.0 以旧行为与 C2 契约为准，并登记到上述分类；需要改变 C2 契约时另开评审，不在 E2 实现中暗改。

## 5. 执行语义与安全

- **单次解析**：一个响应文本在一次规则求值内最多解析一次 DOM / 一次 JSON；多个字段共享。JS/正则/替换产物需要二次解析时重新解析并限制次数（**每阶段上限 1 次**，防规则死循环重解析）；列表项提取先定位列表子树再在子树内查询。
- **阶段上下文**：`Stage::{Search,Explore,Detail,Toc,Content}` + 变量（`key/page/baseUrl/bookUrl/tocUrl/chapterUrl/title` 等）+ `source/book/chapter/cache/cookie` 门面；取消令牌父子继承，超时 deadline 来自 `SourceRequestContext.timeout_ms`（`XY-SPEC-003 v1.5 §2.12`）。
- **JS 隔离与线程（`XY-ADR-0013`）**：`xy-reader-rule` 经 `JsBridge` 端口调用 `xy-reader-js`；JS 专用 OS 线程 4–6（默认 4），每线程独占 1 `Runtime` 跨 job 复用、**每 job 新建 `Context`**、`jsLib` 只在 job 内执行一次、`put/get` 在 host 侧 job 作用域；单 job 超时 3s、每 Runtime 内存 64MB；超限/崩溃丢弃该线程 Runtime 并重建；`rhino_java_interop_unavailable` 等错误显式上抛为 `Script`，不静默空值；`java.ajax` 在 JS 线程内 current-thread `block_on` 并经 `HttpFetcher` 端口，可取消，遇 SDK/交互式挑战归 `Challenge`（不重试）。
- **预算**：单规则默认超时、取消延迟目标 ≤200ms（旧引擎 S2 实测 0.21ms 仅作参考）、单响应保留前 2KB 摘要用于诊断（`response_snippet` 按字符截断 ≤2048）。
- **错误**：内部 `RuleError { stage, field, rule_fragment, response_snippet, cause }` 映射到 `XY-SPEC-003 v1.5` 的 `SourceFailure`：`Rule`（运行期规则失败）、`Script`（JS 异常/超时/超内存）、`Challenge`/`RateLimited`（挑战/限流外部语义）与 `user_message` 唯一 UI 文案；对外结果保持 Legado 可观察语义（失败阶段、是否回退）；UI 不硬编码错误文案。
- **Trace/Span（`exec/trace.rs`）**：默认关闭，按需要打开；环形缓冲区限长，记录步骤序号、输入摘要、输出摘要、耗时（不落正文与敏感头）。

## 6. 可用性保障与测试

1. **200 源夹具与差分**：E1 固化的 200 条受控夹具（`corpus/private/unique.json` 抽样，见夹具 README）；「Legado 旧引擎输出 vs 新 `xy-reader-rule` 输出」双快照，不一致即回归失败（`XY-PLAN-014 E2/E5`、`XY-PLAN-009 R-1`）；差异按 §4.1 四分类逐条归因，不允许未解释差异。
2. **离线回放**：填充用户库可达源响应快照（脱敏、只本地），统计 PASS/PARTIAL/FAIL 与失败阶段分布；网络/站点失败单列，不混入引擎回归。
3. **影子运行（shadows）**：E5 切换前 `xy-reader-source` 与新规则引擎与旧 `source_bridge` 并行求值（采样），不一致记录结构化诊断并按 `XY-PLAN-014` 规则回退 `Legacy`；差异只存脱敏计数/摘要。
4. **性能门禁**：空脚本/典型规则 P90、取消延迟、RSS 增长、`java.ajax` 宿主开销不得劣于 E1 基准骨架产出的旧引擎基线（`XY-PLAN-013 §6` 指标表）；criterion 基准脚本 Linux 可跑、输出格式统一。
5. **发布策略**：以「Legado 前端 + XY-IR 执行器」起步；原生 YAML 前端在 IR 稳定后另行评审，不强制迁移；1.0 前不删旧 `xy-rule`（回退与词典）。

## 7. 里程碑（以 `XY-PLAN-014` 与 `XY-ADR-0015` 为准）

| 阶段 | 内容 | 验收 |
|---|---|---|
| E0–E1（已完成） | 范围冻结、文档闸门/夹具/基准/门禁；本规格书 v0.2（校订 1）；200 源夹具；criterion 基准骨架；`tools/engine_gate.py`；S-1/S-2 结论 | 已通过（`XY-IMPL-033`） |
| E2（已完成，1.0 内） | `crates/xy-reader-rule`：`ir/`（lexer/split/ast/compile/validate/pretty/cache_key）+ `exec/`（dom/css/xpath/json/regex/template/replace/step/trace/fastpath）；不接 Host 生产路径 | 已通过（`XY-IMPL-034`：夹具差分/单测、差异四分类、≤400 行与零旧 `xy-*`，S-3/S-4 结论回填） |
| E3–E5（已完成，1.0 内） | E3 `xy-reader-js`（`XY-ADR-0013`）；E4 `xy-reader-net`；E5 `xy-reader-source` 接 Host `EngineBackend { Legacy, Native }` 灰度，默认 `Native` | 已通过（`XY-IMPL-035/036/037`；200 源 shadows 差分、性能基线、回退演练） |
| E6-M5（1.0 内，待进入 M5-0/G0-A） | M5-0 文档与基线冻结 → M5-1 真实外网 R-1 + Native-only 基线 + G0-A → M5-2 `xy-reader-app` → M5-3 `xy-reader-store` → M5-4 `text/local/render` → M5-5 词典/订阅迁移并删除旧 `xy-rule`/`source_bridge`/运行时 `Legacy` → M5-6 壳改名/`xy-doctor`/门禁 → M5-7 R-1～R-7 全量复跑 + G0-B；持久化/原生前端重新评审仍后置 | 各子阶段核查与 `XY-PLAN-013` M5 验收；G0-A/G0-B 六维判据与 `XY-PLAN-009` R-7 结论；G0-A No-Go 停 M5 回 `Legacy` 发布，G0-B No-Go 不得发布 |

> 实施时点：**已确定并修订**——2026-12-25 用户确认 `XY-PLAN-014`；E0–E5 已完成（E2 `XY-IMPL-034`），原“1.0 后 M5”改由 `XY-ADR-0015` 纳入 1.0 的 E6-M5（G0-A Go 后，M5-5 删除旧 `xy-rule`/`source_bridge`）；G0-A No-Go 时回原路径以 `Legacy` 发布 1.0。

## 8. 待定项

- ~~完整 XPath 覆盖边界~~：已由 S-4 结论关闭（1.0 维持 D2 简化子集，§3.4 已回填；完整 XPath 后置）；
- ~~`js_template_expr`（模板中 `<js>` 表达式）~~：已由 E2 模板上下文/`<js>` 位置校验与单测关闭（`TemplateFlag` + `template_context_js_only`）；
- ~~Java 正则特性对照表~~：E2 已冻结（支持线性/fancy 两档与 Java 替换转换；不支持的占有量词/`\Q...\E`/`\G`/原子组/条件组/`[a&&b]` 等给 `regex_unsupported`，非法给 `regex_invalid`）；
- URL options 的 `retry/proxy/type` 在 E4 的映射或 `Unsupported` 结论，以及 `<,{{page}}>` 简写测试（E2 模板 + E4 请求两层验证）；
- `bookInfoInit`、`themeAware`、`relatedBooks`、`homepageModules` 等扩展字段的后置评估（当前 4458 源语料为 0 次出现；出现时按 §4.1 显式诊断）；
- 旧 harness 中扫描/归因脚本的复用边界（作为 oracle 工具保留，不进入安装包）；
- ~~正则 `fancy_regex` 的步数/时间预算具体数值~~：E2 冻结为 `DEFAULT_FANCY_BACKTRACK_LIMIT = 1_000_000`，已写入 `XY-ENG-002 v1.1` allowlist 复审条件；
- IR 持久化（1.0 明确不做；1.0 后按需另评）。

## 9. 修订记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-22 | v0.1 | Phase 1 实施基线草案（方向已接受；项目完成后实施） |
| 2026-12-25 | v0.2 | E1 文档闸门（冲7/张4）：对齐 `XY-PLAN-013 §5.1/§5.2` 与 `XY-ADR-0012/0013`——模块落位 `ir/` + `exec/`；§3.1 词法器切分（禁裸 `split`）；§3.2 编译期诊断；§3.3 正则三档（`fancy_regex` 预算）；§3.4 Jsoup 伪类与 XPath 子集边界（S-4）；§3.5 缓存版本键与 1.0 不持久化 IR；§4 `put/get` job 作用域；§5 JS 每 job 新 Context/3s/64MB/默认 4 线程、二次解析上限 1 次、错误映射 `SourceFailure`；§6 200 源夹具/影子/性能门禁；§7 里程碑改为 `XY-PLAN-014` E1→E5→M5；§8 待定项更新；v0.1 移入归档区 |
| 2026-12-25 | v0.2（S-4 回填） | E2 S-4 结论回填 §3.4（1.0 维持 D2 简化子集、支持轴/节点测试/谓词清单、未支持轴/函数 `xpath_unsupported`、语法错误 `xpath_invalid`）；关闭 §8 中 XPath/`js_template_expr`/Java 正则对照表/`fancy_regex` 预算待定项；同步 `XY-IMPL-034` |
| 2026-12-25 | v0.2（校订 1） | 按 Legado-with-MD3 开发文档校订：§1 明确 MD3 文档不扩大 1.0 范围；§3 AST 增 `Interleave` 与模板标志；§3.1 移除 `@@` 顶层分隔符并说明其为模板标志；§3.2 补上下文/位置/同种连接符静态校验；§3.3 补 Java 正则对照与诊断；§3.4 明确完整 XPath 边界须 S-4 回填；§4 修正 `%%` 为交替取值、`@@` 为模板标志、连接符同种限制、`{{}}` URL/普通字段差异、`@js:` 尾部与 `@put/@get` 边界、URL options 与 `<,{{page}}>`；新增 §4.1 MD3 对照范围与差异四分类；§6/§7/§8 同步；不改变架构、C2 范围与 E2–E5 边界 |
| 2027-01-01 | v0.2（校订 3） | 按 `XY-ADR-0021` 将 URL options `webView:true` 与 `ruleContent.webJs` 纳入 1.0 仅 Windows 页面执行 MVP（`WebPageFetcher` 端口，错误显式不伪造；`java.webView*`/`startBrowser*` 同步兼容边界，`getVerificationCode`/登录态/`sourceRegex` 后置）；Part A 词法/索引/XPath 边界不变 |
| 2026-12-31 | v0.2（校订 2） | 按 `XY-PLAN-033 Part A` 补充实现口径：§3.1 模板词法（引号/正则/注释/嵌套花括号、单行 `//` XPath 与多行 JS 注释）；§3.2 前缀大小写不敏感、`selector<js>` 模板分支、纯 XPath 不吞 `@js:`/`<js>`；§3.4 默认 Jsoup 前缀/索引归一化与 S-4 `text()`/`@attr` 实现一致化；§4 URL options 宽松对象字面量与脚本规则回退；不改变连接符、JS 位置、XPath/正则冻结边界与 1.0 WebView 边界（`webView:true` 仍诊断，待 Part B `XY-ADR-0021`） |