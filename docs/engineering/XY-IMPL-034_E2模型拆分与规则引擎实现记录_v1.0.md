# XY-IMPL-034：E2 模型拆分、`xy-reader-rule` 规则引擎与 S-3/S-4 实现记录 v1.0

> 日期：2026-12-25｜阶段：`XY-PLAN-014 §5 E2`（对应 `XY-PLAN-013` M1）｜状态：✅ E2 检查项完成，**待用户确认进入 E3**
> 约束：不改 Host 生产路径、不改 UI/DB/Route/Overlay；旧 `xy-rule` 仍保留；实现口径按 `XY-SPEC-005 v0.2（校订 1）`。
> 证据：S-3/S-4 `docs/plan/spike-reports/S-3.md`、`S-4.md`；`docs/test/evidence/engine-slice/e2/s3_diff.json`、`engine_bench_compare_20261225.{md,json}`。

## 1. E2-a：`xy-reader-model` 拆分

- 新建 `crates/xy-reader-model`：纯模型、错误、规则诊断与全部端口（`xy-reader-core` 的模型/`ports/` 下沉）。
- `xy-reader-core` 保留 usecases/`reader/rules`/`library/content_relocation.rs`，并从 `xy-reader-model` 重导出；旧路径调用不变。
- 根 `Cargo.toml` members 增 `xy-reader-model`、`xy-reader-rule`（共 20 个 member；`engine_gate.py` members 白名单通过）。

## 2. E2-b：`xy-reader-rule`

### 2.1 结构与依赖

- 目录：`src/ir/`（`ast/lexer/split/compile/template_compile/validate/pretty/cache_key`，含子模块 `compile/{compile_parts,connectors,source,url_rule}`、`lexer/lexer_scan`）与 `src/exec/`（`step/{step,step_expr}`、`xpath/xpath_eval`、`dom/css/fastpath/json/list/template/replace/regex/trace`）；33 个 `.rs` 文件，rustfmt 后最大文件 368 行（≤400 门禁通过）。
- 依赖矩阵：`xy-reader-rule → xy-reader-model`（唯一引擎内部依赖）+ `serde`/`serde_json`/`regex`/`fancy-regex 0.16`/`scraper 0.24`/`url 2`；不依赖旧 `xy-rule`/`xy-domain`/`xy-js`（`engine_gate` 通过）。
- `fancy-regex` 第二档默认回溯预算 `1_000_000`（`DEFAULT_FANCY_BACKTRACK_LIMIT`），超限运行期映射 `BudgetExceeded`；`scraper`/`url`/`fancy-regex` 到期条件在 `XY-ENG-002` allowlist 中复核。

### 2.2 编译器与最新语义修正（校订 1）

- `@@`：仅作为 `{{}}` 模板内默认 Legado 规则标志头（`TemplateFlag::DefaultRule`，AST 保留标志）；不再作为顶层分隔符/连接符；顶层旧方言前缀兼容保留。
- `%%`：`MainExpr::Interleave`，字符串按行索引交替、列表按项索引交替；不映射 `Alt`/`Concat`。
- 连接符 `||`/`&&`/`%%`：静态校验只能连接同种规则族，禁止连接 JS/正则；错误码 `connector_disallows_js_regex`/`connector_mixed_rule`。
- 模板上下文：普通字段默认 JS，`@@`/`@css:`/`@xpath:`/`//`/`@json:`/`$.` 显式规则（`TemplateFlag`）；`searchUrl`/`exploreUrl` 只允许 JS 表达式，违者 `template_context_js_only`。
- `@js:` 仅尾部/纯 JS、`<js>` 任意位置；`@put/@get` 只用于非 JS 规则：JS 文本内出现给 `js_directive_unsupported`，`@put` 值为 JS 给 `put_js_unsupported`；顶层 `selector@put:{...}@js:...`（put 值非 JS）兼容。
- 正则：Java 特性对照（lookaround/反向引用走 fancy；内联 `(?i)`、Unicode 类走线性；占有量词/`\Q...\E`/`\G`/原子组/条件组/`[a&&b]` 等给 `regex_unsupported`，非法给 `regex_invalid`）；替换串按 Java 语义转换（`$1x`→`${1}x`、`\#`→`#`、`\$`→字面 `$`）。
- URL 字段：`compile_source` 编译 `searchUrl`/`exploreUrl` 并保存 `CompiledSource.urls` / `url_options`；`retry/proxy/type` 解析映射保留 E4；`webView:true` 不生效并给 `unsupported_url_option`；`<,{{page}}>` 分页简写编译通过；options 非法 JSON 给 `url_options_invalid`。
- 整源字段：未知字段忽略；已知 1.0 不支持字段 `themeAware`/`bookInfoInit`/`relatedBooks`/`homepageModules`/`canReName`/`webJs`/`sourceRegex` 给 `unsupported_field` 警告诊断、不进入 groups；坏字段收集诊断但不阻塞整源。
- 两级 LRU（`RuleCache`：规则/源、版本键失效）与 Span/字段诊断保留。

### 2.3 执行器与 `xy-js` 过渡适配

- 保留伪类 lowering、DOM 快路径、JSONPath、XPath D2 子集、模板/替换、列表/字段求值、trace；`eval_field`/`eval_list` 对齐旧引擎关键语义（S-3 修复见 §3）。
- `crates/xy-js/src/lib.rs` 的 `QuickJsEvaluator` 读取 bindings 中 `content_kind`（`json`/`html`）设置 `env.content_kind`；仅 E2 Host/S-3 过渡适配（解决 JSON 模式下 `java.getString("$.xxx")` 返回空），E3 由 `xy-reader-js` 端口替换，不属于新引擎越界依赖。

## 3. E2-c：S-3 差分、S-4 与基准

- S-3：5761 case、equal 4613、both_err 1067、diff **81**；归因 `legacy_bug=28`、`unsupported_1_0=53`、`md3_only_deferred=0`、`implementation_gap=0`、`unexplained=0`、`new_runtime_err_old_ok=0`；9 个差异类别逐条见 `S-3.md`。相较补充 1 之前的 35 条，新增 39 条连接符策略 + 6 条 JS 指令策略 + 1 条 XPath union 等均为 1.0 静态边界诊断。
- S-4：维护 D2 简化子集；语料 67 条 XPath 规则触达；未支持并集/轴/函数给 `xpath_unsupported`，语法错误 `xpath_invalid`；结论已回填 `XY-SPEC-005 §3.4`，无需 D4 修订 013。
- 基准（`cargo bench --manifest-path tools/engine-bench/Cargo.toml -- new`）：7 项 eval 全部不劣于 E1 旧基线——`static/css_field_list_200` 819.85 µs（15.56×）、`static/css_field_on_list_item` 9.620 µs（6.86×）、`static/content_extract_120_paras` 93.32 µs（2.35×）、`static/content_replace_chain` 92.95 µs（2.40×）、`json/list_200_items` 176.66 µs（1.03×）、`static/css_list_200_items` 898.74 µs（1.10×）、`template/basic` 377 ns（7.32×）；编译 `uncached_rule` 7.120 µs、`cache_hit` 116 ns。

## 4. 验证结果（2026-12-25 实跑）

| 检查 | 结果 |
|---|---|
| `cargo test -p xy-reader-rule` | 36 passed（compile_ir 14、exec_core 12、exec_interleave 2、exec_js 8；doc 0），0 failed |
| 根 `cargo test --workspace` | 346 passed，0 failed（84 个测试二进制） |
| 根 `cargo fmt --check` | 通过 |
| 切片 `cargo fmt --check` / `cargo test` / `cargo build` | 通过；18 passed；build OK |
| `python3 tools/engine_gate.py` | errors=0 warnings=0；max lines `xy-reader-model 241`、`xy-reader-rule 368` |
| `python3 tools/ui_gate.py` | errors=0 warnings=0；`app.slint=686` |
| `python3 tools/engine_fixture.py --check` | OK（200 条夹具、b1=127） |
| UI/DB 零改动 | `git diff --name-only -- apps/reader-slice/ui` 为空；`crates/*/src/database/migrations/` 无 0012+；schema v11 未动 |
| S-3 重跑 | 最终证据已按本次代码写入 `s3_diff.json` |

## 5. 未关闭/后置项

- E3 起：`xy-reader-js` 迁入与 `content_kind` 正式端口替换；E4 消费 URL `retry/proxy/type` 并决定映射或 `Unsupported`；E5 Host 切换与端到端回归。
- 1.0 后置：完整 XPath（含谓词 `text()`、并集/更多轴与函数）、`webView`/`webJs`/`sourceRegex`/登录/首页模块等 MD3 扩展。
