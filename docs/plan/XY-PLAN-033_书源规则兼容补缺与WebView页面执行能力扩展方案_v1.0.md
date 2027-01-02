# XY-PLAN-033：书源规则兼容补缺与 WebView 页面执行能力扩展方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-033 |
| 日期 | 2026-12-31 |
| 状态 | Part A 已实施并完成本地验证；Part B 文档闸门（`XY-ADR-0021`、`XY-COMPAT-001 v0.5 补充 3`、`XY-ARCH-010/013`、`XY-SPEC-003 v2.2 补充 1`、`XY-SPEC-005 v0.2 校订 3`）已完成，W1 核心代码/单测已落地（`XY-IMPL-098`）；2027-01-02 WP4 核对：Windows 真机本地 WebView2 桥已通过（`XINGYUE_WEBVIEW2_OK`，见 `XY-IMPL-106 §7.5/§8`），真实站点/书源兼容性仍待 `external-smoke` 或人工证据，标 `partial` 保留 |
| 基线 | `task/adr0020-search-session-20261231`，起点 `b4daa65`（`XY-TEST-005 §13` 3000 源规则支持度测试入档） |
| 上位依据 | `XY-ADR-0008/0012/0013/0017`、`XY-ARCH-007/008/009/010/011/013`、`XY-SPEC-003 v2.2`、`XY-SPEC-005 v0.2（校订 2）`、`XY-COMPAT-001 v0.5`、`XY-ENG-001/002` |
| 输入证据 | `XY-TEST-005 §13`、`docs/test/evidence/yckceo-3000-20261231/static_support_summary.txt`（源仓库前 3000 条书源静态编译 + Linux 运行时实测） |
| 关联记录 | `XY-IMPL-096 §7/§8`、`XY-PLAN-032`、`XY-PLAN-030` |

## 1. 背景与问题现状

对源仓库镜像 `https://www.yck2027.vip`「阅读 → 书源」前 3000 条书源做全量静态编译（3000 条，真实书源仅留本地 corpus，不提交仓库）：

- 无诊断 2119 条（70.6%）；仅告警 143 条（4.8%）；至少一个字段 Error **738 条（24.6%）**。
- 单字段错误只丢弃该字段，不阻塞整源；但字段缺失会使搜索、详情、目录或正文链路失效。
- 运行期搜索 2342 条文本源（去重 URL 后 2569 条导入）10s 仅扫描 40 条、失败 39 条；约 60s 扫描 305 条、失败 273 条。失败同时受站点失效、反爬、登录态、JS 宿主 API 与 WebView 页面影响。

规则缺口分三类：

1. **不冲突、属于既有规格承诺的实现缺口**（本方案 Part A 实施）：
   - URL options 非严格 JSON（单引号、无引号 key、尾逗号、注释等）：101 源；
   - 默认 Jsoup 语法的数字/负数/多值/范围/排除索引与 `class.`/`tag.`/`id.` 前缀：索引类 152 源、默认前缀类 39 源；
   - 模式前缀大小写/写法识别（`@json:`/`@json:` 变体、`@XPath:`、`@css:`、`css:`）：约 20 源；
   - 分支模式识别顺序与 `{{}}` 模板词法器引号/JS 块处理：模板/JSONPath 混入 56 源、`unclosed_quote` 4 源、`unclosed_template` 3 源；
   - S-4 已承诺但实现缺失的 XPath 节点测试：`text()`（16 源）、`@attr` 节点结尾（5 源）。
2. **与现行冻结口径冲突，不纳入本方案**：
   - `&&`/`||` 混接 CSS 与 JS/正则、混接 JSON 与 CSS（`XY-SPEC-005 §3.2` 明确禁止）；
   - `@get/@put` 与 JS 组合自动降级（规格明确 JS 内须用 `java.put/java.get`）；
   - XPath 新增谓词/函数/布尔复合谓词（S-4 已冻结 D2 子集）；
   - 正则新增 `\h/\H/\V`、占有量词等（`XY-SPEC-005 §3.3` 与 `XY-ENG-002` 已冻结对照表）；
   - 常量 URL/字面量连接分支、`+@js:`/`-@js:`/`@webjs:` 等未定义前缀；
   - `sourceRegex` 字段（`XY-COMPAT-001` 明确 1.0 不支持）。
3. **1.0 内能力扩展**（本方案 Part B，先修订 ADR/契约再实施；2026-12-31 用户确认 WebView 纳入 1.0、MVP 不止 `webView:true`、仅 Windows）：
   - `webView:true` 书源页面加载（172 源，`unsupported_url_option`）；
   - `ruleContent.webJs`（13 处告警）与 `java.webView*`/`startBrowser*`/`getVerificationCode` 等 C 档浏览器交互能力；
   - 现有 WebView2 sidecar 仅做反爬挑战 clearance（`XY-ARCH-013`/`XY-ADR-0017`），不是通用书源页面渲染器，二者不得混称。

## 2. 目标与总体原则

- **目标 A（规则兼容补缺）**：消除上述“不冲突”的字段级解析错误，不改变连接符、JS 位置、XPath 子集、正则三档与 WebView 1.0 边界；用 3000 条本地 corpus 复跑前后对比。
- **目标 B（WebView 能力扩展，1.0 内、仅 Windows）**：为 `webView:true` 及 MVP 范围内的页面执行/脚本能力提供受控、可取消、有界并发的通道；组件缺失/未开启/超时时显式 `Unsupported`，绝不静默空成功；不把通用 WebView 能力表述为“反爬 clearance”。MVP 不止 `webView:true`，具体最小 API/字段清单在 `XY-ADR-0021` 冻结。
- **总原则**：
  1. 先文档后代码：Part A 先补 `XY-SPEC-005`/`XY-COMPAT-001` 的语义说明与测试矩阵；Part B 先出 ADR 修订并同步 `XY-COMPAT-001`、`XY-ARCH-009/010/013`。
  2. 架构落点不变：规则归一化只在 `xy-reader-rule`（编译/执行层）；WebView 能力走 `xy-reader-model` 端口 + Platform 适配，Core 不依赖 WebView/平台，`xy-reader-net` 不依赖 Platform。
  3. 不新增依赖、不改 `Cargo.lock`、不改 schema/迁移；行数门禁（单文件 ≤400、`app.slint ≤760`）保持；不新增 Route/Overlay/页面 ID/global。
  4. 诊断继续使用 `RuleDiagnostic` 字段级错误/告警与稳定错误码，不静默降级；未支持项保持显式诊断。
  5. 真实书源只留本地 corpus；测试证据只归档统计、脱敏片段与截图，不提交完整书源 JSON。

## 3. Part A：不冲突的规则兼容补缺

### A1 URL options 宽松解析（对应 101 源）

- **现状**：`xy-reader-rule::exec::template::parse_url_options` 走严格 JSON 解析，Legado 书源大量使用单引号、无引号 key、尾逗号、注释（部分还混入模板/JS 表达式）。
- **方案**：在 `parse_url_options` 前增加确定性“宽松对象字面量 → 严格 JSON”适配层，支持单引号、无引号 key、尾逗号、`//`/`/* */` 注释；不执行任意 JS、不做 `eval`；解析结果仍走既有 `UrlOptions` 校验与未知 key 诊断；含不受支持 JS 表达式的选项仍显式报 `url_options_invalid`（不静默空对象）。
- **落点**：`crates/xy-reader-rule/src/ir/compile/url_rule.rs`、`exec/template.rs`（或新增同目录小模块，避免单文件超 400 行）。
- **验收**：单引号/无引号 key/尾逗号/注释四类单测；模板/JS 混合选项保持失败诊断；3000 源中 `url_options_invalid` 显著下降且无新增静默降级。

### A2 默认 Jsoup 语法与索引归一化（对应索引 152 源、默认前缀 39 源）

- **现状**：`p.0`、`a[-1]`、`[0]`、`[-1]`、`[!0]`、`[1:3]`、`[!0:-1]`、`td[0,-1]` 等被直接送进 CSS 解析器；无 `@css:` 的 `class.`/`tag.`/`id.` 默认写法同样失败。
- **方案**：在 `compile_dom_steps` 的 token 归一化阶段，将 Legado 默认语法按既有 `IndexSpec`（`Single/Range/List/Exclude/ExcludeMany`，已存在无需改 AST/IR）lowering：
  - `p.0` / `a[-1]` → 选择器 + `Single(n)`；
  - `[n]` / `[!n]` / `[a:b]` / `[!a:b]` / `[a,b,c]` → 对应 `IndexSpec`；
  - 仅当无显式模式前缀且 token 以 `class.`/`tag.`/`id.` 开头时，转换为 `.class`/tag/`#id`，不改变普通 CSS 规则；
  - 对未定义边界（如 `p[!-1]`、`li[-3:]`）先按现有 `IndexSpec` 语义规则定义并补测，不能识别时保留 `css_invalid` 诊断。
- **落点**：`crates/xy-reader-rule/src/ir/compile/compile_parts.rs`、`exec/css.rs`；不修改 `XY-IR` 结构、不修改执行器语义。
- **验收**：数字/负数/范围/排除/多值索引、`class./tag./id.` 各单测；与现有 `:eq/:first/:last` 行为一致；3000 源 `css_invalid` 中该两类清零或降为未支持诊断。

### A3 模式前缀与分支识别顺序（对应前缀约 20 源、模板/JSONPath 混入 56 源）

- **现状**：`@json:` 仅认小写，`@JSon:`/`@Json:` 落入 CSS；`@XPath:` 仅认小写；`css:` 无 `@` 不识别；含 `{{}}`/`$.` 的分支被整条送 CSS。
- **方案**：
  1. 模式前缀大小写不敏感映射：`@json:`/`@JSON:`/`@JSon:` → JSON；`@xpath:`/`@XPath:` → XPath；`@css:`/`css:` → CSS；
  2. 编译前按顶层连接符切分（感知引号/括号/JS 块，禁止裸 split），每分支独立判模式，不因另一分支含 `{{}}`/`$.` 把整条规则送 CSS；
  3. 模板 `{{}}` 仍遵守 `XY-SPEC-005 §3.2`：URL 中只求值 JS，普通规则默认 JS，改用默认/CSS/XPath/JSONPath 必须带 `@@`/`@css:`/`@path` 标志；不扩大 `{{}}` 语义。
- **落点**：`crates/xy-reader-rule/src/ir/compile.rs`、`compile/compile_parts.rs`、`split.rs`/`lexer.rs`。
- **验收**：大小写前缀与混合分支单测；不改变同种连接符限制；不产生跨分支错误合并。

### A4 模板词法器引号/JS 块修复（对应 `unclosed_quote` 4 源、`unclosed_template` 3 源、`unclosed_js_tag` 1 源）

- **现状**：JS 字符串中的引号被模板词法器误判为未闭合（如 `let fuhao = ',.?!:;()[]"';`），`<js>` 与 `{{}}` 混排时边界误判。
- **方案**：`lexer.rs`/`split.rs` 对模板内 JS 字符串（单/双引号、模板反引号）与 `<js>...</js>` 块做完整状态机扫描；保持 `@js:` 仅尾部、`<js>` 任意位置约束；语法确实未闭合才报原错误码。
- **落点**：`crates/xy-reader-rule/src/ir/lexer.rs`、`split.rs`。
- **验收**：含嵌套引号、正则字面量、模板字符串、`<js>` 混排的单测；词法错误码与位置不变。

### A5 S-4 已承诺的 XPath 节点测试补齐（对应 `text()` 16 源、`@attr` 5 源）

- **现状**：`XY-SPEC-005 §3.4` S-4 结论已承诺节点测试 `*`、元素名、`text()`、`@attr`；实现却对 `text()` 与末尾 `@attr` 报 `xpath_unsupported`。
- **方案**：在 `exec/xpath.rs` 补 `text()` 文本节点测试与末尾 `@attr` 属性节点测试的解析/执行；**不扩展** S-4 之外的轴、函数、谓词内 `text()`/`contains(text(),...)` 与布尔复合谓词（继续 `xpath_unsupported`）；S-4 文档与实现一致化。
- **落点**：`crates/xy-reader-rule/src/exec/xpath.rs`。
- **验收**：`//a/text()`、`//*[@property='og:image']/@content` 与 R-02 既有夹具通过；S-4 之外构造仍报 `xpath_unsupported`；不引入 `libxml2`。

### A6 诊断与兼容度回归基线

- 新增本地/CI 可选规则兼容度扫描（不提交真实书源）：统计无诊断/仅告警/Error 源数、按错误码计数；CI 只跑合成夹具回归，3000 源扫描作为本地验收证据归档到 `docs/test/evidence/yckceo-3000-20261231/` 后续目录。
- 不新增 UI 页面/Route；若书源校验页展示字段诊断，复用现有状态条/详情行投影与 `XY-SPEC-003` 既有字段，先核对 `XY-ARCH-008` 与原型。

## 4. Part B：WebView 页面执行能力扩展（单独立项）

> 前置：必须先修订 `XY-COMPAT-001 §5/§12`、`XY-ARCH-010 §4/§6`、`XY-ARCH-013` 与新增/修订 ADR（建议 `XY-ADR-0021`），明确不再把“WebView 页面执行”与“L2 挑战 clearance”混为同一能力。未完成文档修订前不得改代码。

### B0 范围与边界

- **用户决策（2026-12-31）**：WebView **是 1.0 内能力**；**MVP 不止 `webView:true`**；**仅支持 Windows**。
- **纳入 MVP（W1）**：URL options `webView:true` 的 GET/模板 URL 页面加载（渲染后 HTML/最终 URL 交给现有五阶段规则解析）；`ruleContent.webJs` 页面脚本执行；`java.webView*`/`startBrowser*` 等与书源页面执行直接相关的核心宿主 API（具体最小方法集合、返回语义与安全上限由 `XY-ADR-0021` 冻结后写入 `XY-COMPAT-001`/`XY-SPEC-003/005`）。不改变规则编译器对上述字段/选项的“识别”语义，但不再一律按 1.0 `Unsupported` 拒绝。
- **MVP 边界待冻结**：`getVerificationCode` 与登录态/验证码交互是否纳入 MVP、页面脚本返回值/超时/大小/并发上限，由 `XY-ADR-0021` 明确；未明确前不得静默扩大为“通用浏览器自动化”，也不得静默降级为 HTTP 成功。
- **平台边界**：WebView 能力**仅 Windows** 通过现有 `browser-assist` WebView2 sidecar 扩展；Linux/其他平台无 WebView2 实现时能力状态为 `Unsupported`/`Unavailable`，不得伪造成功页；不引入第二套 WebView 技术栈，不新增 Linux WebKitGTK 适配。
- **安全边界**：独立临时用户目录、仅本地用户手动安装组件、默认关闭、总开关沿用现有设置；不读取/注入系统浏览器登录态；不执行书源任意 JS 到宿主；页面资源超限/导航超时/崩溃必须回收 sidecar 进程。

### B1 契约与端口（W1）

- `xy-reader-model` 新增能力查询与页面执行端口（命名实施时定，示例 `WebPageFetcher`/`WebPageRequest`/`WebPageError`）：
  - 输入：URL、`wait_ms`（上限受单源预算约束）、取消令牌、请求头/字符集（仅 MVP 支持项）；
  - 输出：最终 URL、渲染后 HTML（字符截断上限与 HTTP 响应一致）、状态/耗时；
  - 错误：`Unsupported`/`Unavailable`/`Timeout`/`Cancelled`/`TooLarge`/`Protocol`，映射到现有 `SourceFailure`，不新建旁路错误通道。
- 位置：端口定义在 `xy-reader-model::ports`，`xy-reader-source` 仅通过端口选择页面取回；`xy-reader-platform` 提供 sidecar 适配；`xy-reader-net` 保持 HTTP-only，不依赖 Platform。
- `XY-SPEC-003` 升版（新增端口章节，旧版归档至 `docs/archive/spec/`）；`XY-SPEC-005` 仅补 `UrlOptions.web_view` 的执行语义，不改 IR 结构。

### B2 sidecar 协议与实现（W1）

- 在 `apps/browser-assist` 现有 JSON 协议上增加版本化方法（如 `render_page`）：收 URL/等待策略/大小上限，返回最终 URL/HTML/状态；保留现有 clearance 方法不变，二者不复用结果缓存。
- 资源守卫：复用 Phase 5 WebView sidecar 并发 2/1 可取消门禁；单页超时取 `min(源剩余预算, 10s)`（与 `XY-ARCH-010 §3.2.2` WebView 10s 一致）；单页 HTML 大小上限与 HTTP 响应上限一致；队列满/组件未安装/开关关闭直接返回 `Unavailable`，不排队堆积。
- 取消：父会话取消/停止/软截止时立即取消页面任务并 kill 回收 sidecar，不等待导航自然结束；失败不重试。
- 观测：诊断字段沿用 `timeout_stage`/`elapsed_ms`，新增阶段值须先写入 `XY-SPEC-003`；不记录页面正文/Cookie 到日志。

### B3 规则与执行接入（W1）

- `xy-reader-rule` 对 `webView:true`/`webJs`/MVP 宿主 API 按修订后的 `XY-SPEC-005`/`XY-COMPAT-001` 编译（不再把 `webView:true` 作为 1.0 `unsupported_url_option` 拒绝）；能力是否可用由运行期端口决定，组件不可用/未开启时保持 `Unsupported` 显式失败，不静默走 HTTP；
- `xy-reader-source` 在 fetch 阶段读取 `UrlOptions.web_view`，选择页面端口而非 HTTP 端口；`webJs`/页面脚本调用走同一页面执行端口；其余选择器/JS/替换链路完全复用现有规则执行器；页面 HTML 作为响应交给同一管线。
- 不改变搜索/换源/校验的会话状态机与并发档位；WebView 页面任务计入单源共享预算，不占 HTTP host gate（可评估单独 per-host 1 限流，作为待压测项）。

### B4 UI 与能力状态（遵守 UI 架构规范）

- 不新增 Route/Overlay/页面 ID/global；沿用设置「网络代理」卡片内现有浏览器组件开关/状态区展示“网页渲染能力：已就绪/未安装/缺少运行时/未开启”，由 Binder 只读能力快照投影，不在 `.slint` 写状态机。
- 书源校验/搜索失败文案区分“组件未安装/未开启/页面加载超时/规则字段不支持”；仅在既有状态条/行内状态投影，不新建页面；文案先写入 `XY-DESIGN-005/006` 与 `XY-SPEC-003` 再改 Slint；`app.slint ≤760`。
- Windows 真机与 Linux 缺组件路径分别验收；未验不得写达标。

### B5 测试与验收（W1）

- 单测：`webView:true`/`webJs`/核心宿主 API 编译与请求路由、Mock sidecar 协议成功/超时/取消/超大 HTML/组件缺失/协议非法/取消后进程回收；`engine_gate`/`ui_gate` 0/0。
- 3000 源静态扫描前后对比（仅统计归档）；真实 `webView:true`/`webJs` 样本在 Windows 真机开启组件后验证搜索/详情/目录/正文链路，记录成功数、耗时、失败原因；组件关闭/未安装及 Linux 平台验证显式 `Unsupported`。
- CI 仍把完整编译/桌面测试放 GitHub Actions，本地仅轻量检查。

## 5. 实施顺序与批次

| 批次 | 内容 | 前置 | 状态/改动面 |
|---|---|---|---|
| P0 文档闸门 | Part A 规格/兼容契约补语义与测试矩阵；Part B 先出 ADR 草案与能力边界 | 用户确认本方案 | **Part A 完成（`XY-SPEC-005 v0.2 校订 2`）；Part B 完成（`XY-ADR-0021` + 契约/架构/规格补充，`XY-IMPL-098`）** |
| P1 规则补缺 1 | A1 URL options 宽松解析、A3 前缀/分支识别、A4 词法器修复 | P0 | **已完成**（`exec/url_options.rs`、`compile.rs`、`compile_parts.rs`、`lexer_scan.rs`、`template_compile.rs`） |
| P2 规则补缺 2 | A2 索引/默认语法归一化、A5 XPath 节点测试补齐 | P1 | **已完成**（`exec/css.rs`、`compile.rs` pure XPath 顺序修复；无 IR 变更） |
| P3 验证与归档 | A6 单测、3000 源扫描复跑、证据/实现记录、CI | P2 | **本地完成；GitHub CI 待推送后确认**（`XY-IMPL-097`） |
| W1 WebView MVP | B1 端口 → B2 sidecar → B3 管线接入 → B4 UI 能力状态 → B5 验证 | `XY-ADR-0021` 等文档闸门完成 | **B1～B4 已落地（`XY-IMPL-098`）：`WebPageFetcher` 端口、sidecar 协议 v2/页面脚本/HTML 载入、规则 `webView:true`/`webJs`、源引擎 `webView`/`webJs` 取回、JS `java.webView*`/`startBrowser*`、桌面注入与设置卡片文案更新；Linux mock/单测通过。B5：Windows 真机（真实书源/组件开关/取消回收）与 GitHub CI 待验；`getVerificationCode`/登录态/`sourceRegex` 仍 W2** |
| W2 后置能力 | `getVerificationCode`/登录态/验证码（以 ADR-0021 冻结边界为准） | W1 真机稳定后另评 | 另评 |

- 每批完成后新增 `XY-IMPL-*` 实施记录与证据，同步 `XY-SPEC-005`/`XY-COMPAT-001`/`XY-SPEC-003`（如升版归档）、`XY-ARCH-010/013/009`、`XY-ADR-0000`、`00-项目文档总索引.md`；未验项如实保留，不写成达标。
- 编译/完整测试/构建继续放 GitHub Actions；本地只做 fmt、非桌面轻量测试、`engine_gate`/`ui_gate`/`git diff --check`；真机验证走 `build-linux-*`/`build-win-*` 产物。

## 6. 验收标准

- **Part A**：A1～A5 新增单测全部通过；3000 源扫描中对应诊断类别清零或仅剩未支持边界；无新增依赖/schema/Route/Slint 变更；`engine_gate`/`ui_gate` 0/0；连接符、JS 位置、XPath 冻结边界、正则三档、`sourceRegex`/`webJs` 仍保持原诊断，不越界。
- **Part B（W1）**：`webView:true` 源在 Windows 真机组件就绪时可完成页面取回并进入现有规则解析；取消/超时 ≤1s 触发回收（按真机日志）；组件缺失/未开启返回明确不可用文案；并发不超过 2/1；Mock/真机证据归档；不改动 clearance 语义与 1.0 既有 HTTP 链路。
- **总体**：静态支持度（无诊断 + 仅告警）较 75.4% 有可量化提升；运行期失败原因可区分规则解析/组件能力/站点失败；所有未验平台与未实现能力如实登记。

## 7. 风险与回退

- A1 宽松解析若误收非法配置：仅接受确定性对象字面量，失败保持 `url_options_invalid`；可按开关回退严格 JSON。
- A2 索引语义差异：严格按 `IndexSpec` 现有语义与测试基准，遇未定义边界保留诊断；回退即关闭默认语法 lowering。
- A5 XPath 节点补齐不影响既有谓词边界；若回归失败回退新增节点测试分支。
- B1/B2 WebView sidecar 协议扩展影响现有 clearance：保持旧方法不变、协议版本化；默认开关关闭、失败回退到 `Unsupported`，不影响 HTTP 书源与挑战 clearance。
- B3 接入若影响搜索会话状态机：仅替换 fetch 端口选择，不改状态机/计数；可按能力开关停用页面通道。

## 8. 决策记录（2026-12-31 用户已确认）

1. **Part A**：按 P0→P3 立即进入规格修订与实现；A1～A5 已实施并通过单测，3000 源扫描复跑见 `XY-IMPL-097`。
2. **WebView 时点与 MVP**：WebView 是 **1.0 内能力**；**MVP 不止 `webView:true`**（纳入 `webJs` 与页面执行核心宿主 API，具体最小清单由 `XY-ADR-0021` 冻结）；`getVerificationCode`/登录态边界在 ADR 中明确。
3. **平台**：WebView **仅支持 Windows**；Linux 及其他平台保持 `Unsupported`/`Unavailable`，不评估 Linux WebKitGTK。

> 遗留待 `XY-ADR-0021` 冻结：MVP 核心宿主 API/`webJs` 的最小方法集合与返回语义、`getVerificationCode`/登录态是否纳入、页面脚本与页面加载资源上限。

## 9. WP4 收口核对（2027-01-02，`XY-IMPL-106 §8`）

- **`partial`**：Windows 10 真机 `webview2` 场景完成 `browser-assist 0.1.0` 版本校验与本地 HTML 加载，JS 回传 `XINGYUE_WEBVIEW2_OK`，本地 sidecar/JS 桥自动部分可关闭。
- 真实第三方书源站点/规则兼容性未由本地页替代；`external-smoke` 需用户本地 corpus 与网络显式运行，当前未验，保留在本计划与覆盖矩阵 `partial` 项中。不以本地页通过宣称 W1 真机全部验收通过。
