# XY-IMPL-097：XY-PLAN-033 Part A 书源规则兼容补缺实施记录 v1.0

| 字段 | 内容 |
|---|---|
| 文档编号 | XY-IMPL-097 |
| 版本 | v1.0 |
| 日期 | 2026-12-31 |
| 关联方案 | `docs/plan/XY-PLAN-033_书源规则兼容补缺与WebView页面执行能力扩展方案_v1.0.md` |
| 关联规格 | `docs/spec/XY-SPEC-005_XY-IR规则引擎规格书_v0.2.md`（v0.2 校订 2） |
| 状态 | Part A 本地实施与验证完成；Part B（WebView 1.0 内、仅 Windows、MVP 不止 `webView:true`）待 `XY-ADR-0021` 与契约修订后启动 |

## 1. 范围与约束

- 只修改 `xy-reader-rule` 内部实现与测试，不新增依赖、不改 `Cargo.lock`、schema、迁移、Route/Overlay/global、不改 Slint；单文件 ≤400 行。
- 只处理 `XY-PLAN-033 Part A` 不冲突缺口，不扩展连接符、`@put/@get`+JS、XPath 停用轴/并集/谓词内 `text()`、正则三档等冻结边界；`webView:true` 在本轮仍诊断 `unsupported_url_option`。
- 所有改动保持既有 IR 枚举/语义不变，仅补齐编译器与执行器对既有语法的归一化/词法识别。

## 2. 实施内容（A1～A5）

| 编号 | 文件 | 改动摘要 |
|---|---|---|
| A1 URL options 宽松解析 | `crates/xy-reader-rule/src/exec/url_options.rs`（新增）、`src/exec/template.rs`、`src/exec/mod.rs` | 新增确定性 JS 对象字面量解析器：裸 key、单/双引号、尾逗号、`//` 与 `/* */` 注释、嵌套 object/array、bool/null/数字、严格 JSON 对象；不执行 JS/eval。`parse_url_options` 改用该解析器；对 `@js:`/`<js>`/`{{` 脚本体内 `,{...}` 解析失败时回退整段脚本，不误报 options；`webView`/非法选项诊断口径不变。 |
| A2 默认 Jsoup 语法/索引归一化 | `crates/xy-reader-rule/src/exec/css.rs`、`src/ir/compile.rs` | 支持 token 尾部方括号索引 `[n]`/`[-n]`/`[a:b]`/`[a:]`/`[:b]`/`[a,b]`/`[!n]`/`[!a,b]`/`[!a:b]`（有界同号区间），归一化到既有 `IndexSpec`；保留 `[attr=...]` 属性选择器不误识别；去掉 token 尾部孤立 `.`；`class.` 按空白/`.` 拆分并对 Tailwind 特殊字符做 CSS 标识符转义。 |
| A3 前缀/分支识别 | `crates/xy-reader-rule/src/ir/compile.rs`、`src/ir/compile/compile_parts.rs` | `@json:`/`@xpath:`/`@css:` 与无 `@` 的 `css:` 大小写不敏感；`pure_xpath` 排除 `@js:`/`<js>`/`{{`；`selector<js>...</js>` 的选择器统一走 `compile_expr`；`looks_like_js` 提前到 `//` XPath 判定前（多行裸 JS 按 JS）。 |
| A4 模板词法修复 | `crates/xy-reader-rule/src/ir/lexer/lexer_scan.rs`、`src/ir/lexer.rs`、`src/ir/template_compile.rs` | 移除 `ScanState.template`，新增 `scan_template_end`：感知单/双引号、转义、正则字面量、嵌套花括号、块注释；单行 `//div/a` 不误判 JS 行注释，仅当换行早于 `}}` 才按 JS 行注释跳过；`//*` 成对消费；`has_close_quote` 防止 `##` 替换中的孤立引号误判模板未闭合；`find_template_end` 统一供 lexer/template 编译复用。 |
| A5 XPath S-4 补齐 | `crates/xy-reader-rule/src/ir/compile.rs`、`tests/compat_plan033.rs` | 配合 pure XPath/`selector<js>` 分支修正，使 S-4 已承诺的 `text()`/`@attr` 节点测试与 `@js:` 尾段组合可用；未扩展 `|`、其他轴、谓词内 `text()` 等冻结边界。 |

## 3. 测试与验证

- 新增 `crates/xy-reader-rule/tests/compat_plan033.rs`（6 个测试）：URL options 宽松解析与 `webView`/非法诊断、脚本体不误报；方括号索引执行；Tailwind class 转义；前缀大小写别名；XPath `text()`/`@attr` + `@js:` 尾段；模板词法与 `selector<js>` 分支。
- 本地执行：
  - `cargo test -q -p xy-reader-rule --offline`：全部通过（含 `compat_plan033` 6 项、`compile_ir` 13 项等）。
  - `python3 tools/engine_gate.py`：`errors=0 warnings=0`。
  - `python3 tools/ui_gate.py`：`app.slint=757 行；errors=0 warnings=0`（本轮未改 UI）。
  - `cargo fmt --check` 与 `git diff --check` 通过。
- 完整 workspace 编译/桌面构建与 CI 按约束交由 GitHub Actions；本轮已提交推送并触发 CI，结果待补记。

## 4. 3000 源静态复扫结果

- 数据：`yckceo-first-3000.json`（本地，不提交）；统计文件归档 `docs/test/evidence/yckceo-3000-20261231/static_support_plan033_partA.txt`。
- 结果：至少一个字段 Error 的源数 **738 → 546**；字段级错误码（新口径为字段级次数）：`css_invalid 315`、`url_options_invalid 17`、`unsupported_url_option 197`（仍为 `webView:true`，Part B 范围）、`xpath_unsupported 70`、`connector_disallows_js_regex 54`、`connector_mixed_rule 38`、`js_directive_unsupported 21`、`regex_unsupported 19`、`regex_invalid 12`、`jsonpath_invalid 5`、`unclosed_template 5`、`unbalanced_bracket 4`、`unclosed_quote 4`、`xpath_invalid 2`、`unclosed_js_tag 1`。
- 口径差异：旧基线（`static_support_summary.txt`）按“涉及源数”统计并含 clean/warn_only 分类；本轮仅按字段级 Error 统计源数，二者不能逐项直接相减，也不能据此宣称“无诊断+仅告警”比例精确提升。
- 剩余归因：`unsupported_url_option` 属 Part B；`xpath_unsupported` 多为 S-4 冻结边界（`|` 并集、`contains(text())`、`text()=`、`and/not()`）；`css_invalid` 剩余主要是未纳入 Part A 的边界（选择器中间索引、JSONPath/JSON 选择器、`+@js:`/`-@js:`/`@webjs:`、常量 URL 分支、`[?()]` 过滤语法等）；`unclosed_template` 剩余 5 条多为源本身截断或超大/嵌套 JS 模板。
- 结论：Part A 已消除其目标集合内可静态识别的缺口，未扩大 1.0 冻结语义；运行时真实可用性仍受站点状态与 JS/WebView 能力影响，需后续实测。

## 5. 文档同步

- `XY-SPEC-005` 升至 v0.2（校订 2）：补 §3.1 模板词法、§3.2 前缀/分支与纯 XPath、§3.4 默认 Jsoup 索引归一化与 S-4 实现一致、§4 URL options 宽松对象字面量。
- `XY-PLAN-033`：状态更新为用户决策已确认；§7 批次状态更新；§8 改为决策记录（Part A 立即实施；WebView 为 1.0 内能力、MVP 不止 `webView:true`、仅 Windows；`XY-ADR-0021` 冻结最小 API 清单与验证码/登录态边界）。
- `XY-TEST-005 §14`：追加本轮静态复扫记录与口径说明。
- `00-项目文档总索引.md`：新增顶部条目与文档地图更新（索引 v6.27）。

## 6. 未完成/边界

- `XY-COMPAT-001` 仍为 v0.5：Part A 语义补注与 Part B WebView 决策需随 `XY-ADR-0021` 一并修订，避免契约与 ADR 脱节；本轮只在方案/规格记录决策。
- 未完成 Part B：`webView:true` 仍编译失败；`webJs`/`java.webView*`/`startBrowser*` 最小 API 集合、`getVerificationCode`/登录态边界待 ADR 明确；`apps/browser-assist` 协议与 `XY-ARCH-013` 并发门禁复用方式待设计。
- 本轮未做真实网络执行验证；GitHub CI 待推送后确认。
