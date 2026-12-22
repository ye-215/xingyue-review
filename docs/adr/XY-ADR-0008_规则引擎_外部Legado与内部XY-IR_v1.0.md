# ADR-0008：书源规则引擎——外部保留 Legado 方言，内部引入 XY-IR 编译型规则体系

| 项目 | 内容 |
|---|---|
| 编号 | XY-ADR-0008 |
| 日期 | 2026-12-22 |
| 状态 | 已接受（Phase 1 实施，当前阶段先落规范与兼容基线） |
| 决策者 | 项目负责人 |
| 关联文档 | XY-DESIGN-001 §4.1；XY-COMPAT-001 v0.4；XY-SPEC-005 v0.1；XY-SPIKE-S2；XY-SPIKE-S2-USER-FULL |

## 背景

- 现有 S2 harness（`spikes/s2-js-host`）是「字符串规则直接解释 + rquickjs JS + HTML/JSON 解析」的验证原型：约 399 个可达用户书源中 109 PASS / 81 PARTIAL / 209 FAIL（27.3%），其中大部分是站点/出口失败，但仍暴露三类引擎侧问题：
  1. 规则按字段分散解析、无统一中间表示，CSS/XPath/JSONPath/Legado 默认语法/模板/JS 的边界逻辑重复且难以诊断（失败时难以回答"哪一步、哪条规则、响应是什么"）。
  2. 书源持续失效主要来自站点改版/反爬/域名变动，而不是语法本身；用户需要"换源、修规则、定位失效原因"的效率，而不是学习一套新语法。
  3. 若改成全新书源格式，会重蹈 Legado-Tauri 换用新 `.js` 书源导致生态割裂的覆辙；社区已有项目（如 `legado-rust-engine` 0.1.0，AGPL-3.0）说明 Rust 规则引擎可行，但许可与不完整实现不适合直接引入。

## 备选方案

| 方案 | 优点 | 缺点 |
|---|---|---|
| A. 继续扩展 S2 解释器（字符串规则直接求值） | 改动最小、直接承接存量 | 规则重复解析、无静态能力分析、错误归因弱、性能与缓存难统一，长期会变成第二个"大杂烩解释器" |
| B. 外部保留 Legado 3.x 书源 JSON 与规则方言；内部编译到统一 IR（XY-IR），类型化执行器 + 可选原生前端 | 存量零迁移；一次解析/编译、多后端共享算子；可静态分析、缓存、诊断与回退；未来可提供原生 YAML/JSON 规则 | 需先实现 Legado 前端 + IR 执行器并做差分验证；短期成本高于 A |
| C. 直接用新语法取代 Legado（只支持 XY 原生规则） | 语法干净、可自由设计 | 存量书源生态清零，社区与用户迁移成本高，不可接受 |
| D. 引入 `legado-rust-engine` 或 Android Rhino 边车承接全部规则 | 接近原版行为 | AGPL-3.0 与项目许可/合规不匹配；边车体积/启动/内存不符合 Phase 0 基线；`legado-rust-engine` 仍不完整 |

## 决策

1. **外部兼容不变**：Legado 3.x 书源 JSON 与规则方言（`@css`/`@xpath`/`@json`/默认 Jsoup 语法、`##替换`、`||` 回退、`&&` 合并、模板 `{{}}`、`@js:`/`<js>`、`@put/@get` 等）作为**长期稳定的一等输入**，不要求用户改源。
2. **内部新增 XY-IR（`xy-rule` crate，Phase 1 落地）**：多前端 → 统一 IR → 类型化执行器。
   - 前端：`LegadoFront`（唯一承诺兼容的前端）；`XyNativeFront`（YAML/JSON pipeline，**可选**，仅在 IR/执行器稳定后提供，不作为存量替代）。
   - IR 节点：`Pipeline`、`Step::{Select,Prop,Map,Filter,Alt,Concat,Replace,Template,Js,Put,Get}`、`GroupPlan`（列表/目录/正文/搜索的字段分组与阶段默认值）。
   - 值模型：`Value::{Text,Json,Nodes,Html,List,Bytes}`；`Select` 支持 Css/XPath/JsonPath/LegacyDom/RegexList；一次响应只解析一次 DOM/JSON，选择器预编译并缓存。
   - 执行上下文带阶段（search/explore/detail/toc/content）、变量表、取消令牌、超时与资源预算；错误模型保留 Legado 兼容的可观察结果，同时附结构化诊断（阶段/字段/规则片段/响应前 2KB）。
3. **可用性保障（验收门槛）**：
   - Phase 1 只上线「Legado 前端 + XY-IR 执行器」；以**原版 Legado（K40/桌面）为 oracle** + 离线 fixtures 做差分（R-01–R-08 扩展），差异逐项归因。
   - S2 harness 保留为参考实现；XY-IR 先影子运行，不一致时回退旧路径并记录诊断；稳定后再切换主路径。
   - 性能门禁沿用 S2 实测基线（空脚本/典型规则 P90、取消延迟、RSS、ajax 宿主开销），不得回退。
   - 静态能力分析标注 `JS`/`WebView`/`TTF` 等风险，源诊断可直接展示"失效原因 + 可修字段"。
4. **范围边界**：XY-IR 不承诺 WebView 登录/验证码、TTF 反爬、RAR 解压、非标准 Java 互操作；这些沿用 COMPAT v0.4 的 C3/扩展边界。

## 理由

- 存量兼容是阅读器的生命线：用户与社区资产是 Legado 书源，换语法等于放弃生态；参考 Legado-Tauri 改用新 `.js` 源导致源生态割裂的教训，原生前端只能做增量。
- IR 把"解析/取数/变换/诊断"统一，使规则可编译、可缓存、可静态分析、可差分测试，直接回应"失效定位难、修源慢"的痛点。
- `legado-rust-engine` 为 AGPL-3.0，直接引代码有许可风险（项目为 GPL-3.0-or-later）；只借鉴架构思路与自建 fixtures，不引其代码。

## 后果

- **正面**：一份引擎同时承接存量与未来原生规则；诊断与测试可复用；性能优化有统一入口；书源失效排查成本下降。
- **负面 / 成本**：Phase 1 1a 需投入 Legado 前端编译器、IR 执行器、差分 fixtures 与回退开关；需维护原版 Legado oracle 对比环境。
- **后续行动**：
  - Phase 1 1a：落地 `crates/xy-rule`（XY-IR 模型 + Legado 前端 + 执行器 + 缓存/诊断），先通过 R-01–R-08 扩展 fixture 与 S2 自测等价用例。
  - Phase 1 1a：接入 S2 用户库可达源离线回放，报告 PASS/PARTIAL/FAIL 与失败阶段分布；影子运行 + 回退。
  - Phase 1 1b：接入 WebView 桥后补 C3；原生 YAML 前端在设计稳定后另行评审。

## 修订记录

| 日期 | 说明 |
|---|---|
| 2026-12-22 | v1.0 初版并接受（用户确认加入项目，后续阶段实现） |