# 21 VS-21 词典查词审计（阶段 2，主机 A 只读初检）

- 审计基线：`task/vs19-audit-a @ 8e679fd`（高于 `main d378c6a`，含 VS-19 主机 A 初检文档与 VS-05 主机 B 复核 GAP-072/073；未改 `main`）
- 审计分支/工作树：`task/vs21-audit-a` / `/home/user/Doubao/chats/38461405970773506-vs21-audit-a-20261228`
- 审计方式：只读静态追溯 + 冲突/单测/门禁（主机 A 2 vCPU / 3.9 GiB，未跑真实桌面 UI/桌面壳全量）；仅新增/修改审计文档、证据，**未改业务代码/UI/schema/依赖**
- 依据文档：`XY-IMPL-026 v1.0`（旧 `apps/reader-slice` 实现记录）、`XY-DESIGN-006 v1.0 §4.7/§4.8/§6/§7/补充记录`、`XY-DESIGN-007 v0.1`（已确认归档）、`XY-SPEC-003 v1.5 §2.12`（含 M5-3 注记）、`XY-SPEC-004 v0.1` VS-21 范围注记、`XY-SPEC-007 v2.0/v2.1`、`XY-PLAN-016`、`XY-PLAN-017`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005`、`XY-ENG-001/002`、最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`（词典浮层 `:2949-2962`、`irOpenDict`/`irAddWordBook`/长按拖选 `:7547-7635`）
- 编号：避让 `main` 已占 GAP-072/073 与 VS-19 已占 GAP-074～076/OBS-043～044；本片新增 **GAP-077～079 / OBS-045～048**；VS-06 主机 B 复核已占 GAP-080～082；阶段 3 主机 A 初检已占 GAP-083～084/OBS-049～051；后续主机 B 新问题自 **GAP-085 / OBS-052** 起。

## 1. 结论摘要

**VS-21 主链路静态/轻量通过，暂不判 A**。真实词典执行器已在新基线落地并接入桌面壳：`RealDictionaryExecutor`（M5-3 从旧实现迁入）+ `CompositeDictionaryExecutor`（`fixture://dict` 走夹具，其余走真实 http(s) 规则）+ `DefaultDictionaryRepository`（按启用的 `RuleKind::Dict`、`sort_order ASC, name ASC` 顺序执行、首条命中短路、无启用规则 `attempted_rules=0`、全部失败且无命中转 `ReadingError::RuleFailed`）；`DictionaryFeature` 以 `DictionaryLookupTask::{prepare_lookup,run}` 走后台异步并维护 `idle/loading/hit/nomatch/no-rules/failed` 六态；桌面 Binder `dispatch_dictionary_task` 先投影 loading，经 `AsyncTasks` 后台执行，完成后以 `generations.dictionary` 丢弃过期结果，关闭/重试/离开会话均有 overlay/代次/选区清理；`ReaderText` 已按 `PageScene`/`PageCell` 做 450ms 长按字符级选区、拖动扩选、就近 152×44「复制｜查词」操作条、滚动模式按整章偏移截取文本；`Overlay::ReaderDictionary` 优先级 7 与 Esc 先关浮层再清选区链路成立（`shell_escape → navigate_back → reader_back` 在无 overlay 且有选区时清选区）。轻量测试与门禁全绿：`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`xy-reader-app --lib` 30/0、`xy-reader-rule dictionary` 2/0、`xy-reader-store --lib` 20/0；根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11 无 `0012+`。

初检发现 3 个 **P2 缺口**与 4 组观察项：

- **GAP-077（D+UI，P2，源码确认，待 host-b 真实 UI）**：`ReaderDictionarySheet` 的 `panel` 是普通 `Rectangle`，未放拦截指针的 `TouchArea`；全屏遮罩 `backdrop` 的 `TouchArea` 在面板下方，点击查询词/释义/来源/底部说明等面板空白区域会穿透到遮罩关闭词典浮层。同仓 `ReaderFontSettings`/`ReaderSourceOptionSheet`/`ReaderSourceGroupSheet` 均显式放面板 `TouchArea` 拦截（注释「避免穿透到遮罩把弹层关掉」）；`XY-DESIGN-006 §4.8` 只要求点遮罩关闭，面板内点击不应关闭。
- **GAP-078（D+E，P2，源码确认）**：词典查词不响应关闭/重试/换选区/离开阅读页的取消。`DictionaryLookupTask` 在 `AsyncTasks` worker 同步调用 `DefaultDictionaryRepository::lookup` → `RealDictionaryExecutor`，每个规则使用新建且永不取消的 `SourceCancel::new()`、默认超时 15s、多条规则顺序执行；`generations.dictionary` 只丢弃过期 UI 结果，不会中止在途 HTTP，关闭/重试/重新选词会并行遗留后台任务并占用默认 4 worker 的 `AsyncTasks` 池，最多 `N×15s`，拖慢搜索/详情/阅读加载等其他任务；违反 `XY-ARCH-011 §1.2/§6.1` 后台可取消/不阻塞要求（`XY-ARCH-011 §10` 亦列连接级取消未完成，但本片新增异步词典链路应接入取消并补测）。
- **GAP-079（D+E，P2，源码确认）**：`DictionaryFeature::format_lookup_error` 仅对 `RuleFailed` 做中文安全映射；其他错误走 `other => format!("查词失败：{other}")`，直接拼 `ReadingError` 的 `Display`，当 `rules.list_rules` 失败（DB 读错误/只读/损坏）会向结果浮层泄漏 `查词失败：storage error: ...`/SQLite 细节；与 Feature 注释「错误统一转成可读文本（不泄露内部堆栈）」及 GAP-016/019/026 同口径不一致。`InvalidInput` 空白 query 当前被 Binder 前置拦截不会走到该分支。
- 观察项：**OBS-045** 最新整合原型词典浮层与当前规则驱动六态实现存在口径差异；**OBS-046** 滚动模式选区完全滚出视口后操作条固定在左上角；**OBS-047** `XY-SPEC-003`/`XY-IMPL-026`/`XY-SPEC-004`/`XY-DESIGN-006` 文档滞后/术语歧义；**OBS-048** `dispatch_dictionary_task` 忽略 `tasks.spawn` 返回值（队列满/关闭时永久 loading，跨任务系统性问题）。C 边界：结果区无内部滚动（`XY-IMPL-026 §8` 已登记）、无内置在线词典/AI 释义/划词翻译/朗读/规则编辑器增强/生词本、schema v11、真实桌面 UI 待 host-b。

## 2. 五层链路复核

| 层 | 当前实现与核对点 | 判定 | 依据/缺口 |
|---|---|---|---|
| Model/Port | `DictionaryQuery::parse` trim、空串 `InvalidInput("请选择要查询的文字")`；`DictionaryMatch`/`DictionaryRuleFailure`/`DictionaryLookupResult`；`DictionaryRepository::lookup`/`DictionaryRuleExecutor::execute` 端口；`ReadingError::RuleFailed { failures }` | 通过 | `crates/xy-reader-model/src/dictionary/{dictionary_query,dictionary_match,dictionary_rule_failure,dictionary_lookup_result}.rs`、`ports/{dictionary_repository,dictionary_rule_executor}.rs`、`error.rs` |
| Data/Store | `DefaultDictionaryRepository::lookup` 读取启用 `RuleKind::Dict`，`sort_order ASC, name ASC`，跳过禁用；空规则 `attempted_rules=0` 返回正常结果；首条命中短路；全无命中且有失败 → `RuleFailed { failures }`；`dict_rules` 复用 `0008_create_rules.sql`，schema v11；store 9 个词典单测随 `xy-reader-store --lib` 20/0 | 通过 | `crates/xy-reader-store/src/dictionary/{dictionary_repository,dictionary_rule_executor}.rs`、`source/source/rule_store.rs`、`host-a/vs21_static_checks.txt` |
| Rule/真实执行器 | `RealDictionaryExecutor`（M5-3 迁入）：同步 `HttpFetcher::fetch(&request, &SourceCancel::new())`、默认超时 15s；仅接受 http(s)；`{{key}}`/`{{q}}`/`{q}` 占位符并按 Java 风格 UTF-8 编码；空 `show_rule` 返回原文/HTML 转文本，非空编译 `show` 规则并在 `RuleContext`（Detail,dictionary）执行（含 JS）；HTTP/解析错误映射中文安全文案；命中 `title=query.trim()`、`source=final_url`；2 个单测通过；桌面 `CompositeDictionaryExecutor::new` + `build_real_dictionary_executor` 装配 NetClient/NetHttpFetcher/HostRuleBridge/JsPool，bootstrap 注入 `DefaultDictionaryRepository` | 主链路通过；取消缺口见 GAP-078 | `crates/xy-reader-rule/src/dictionary.rs`、`apps/reader-desktop/src/composition/dictionary_router.rs`、`composition/bootstrap.rs:248-253`、`host-a/vs21_static_checks.txt` |
| App/Feature | `DictionaryFeature` 状态 `status: Idle/Loading/Ready`、`query`、`result/attempted_rules`、`error`；`prepare_lookup` 空白 query 置 Ready+error 不返回任务，正常置 Loading 并清旧结果/错误；`DictionaryLookupTask::run` 在后台调用 `LookupDictionary`；`apply_lookup_result` 成功置 result/Ready，失败清 result 并 `format_lookup_error`；`retry` 复用当前 query，`clear` 复位；4 个 Feature 单测；`Host` `dictionary()/dictionary_mut()` 已接线 | 通过；非 `RuleFailed` 错误文案见 GAP-079 | `crates/xy-reader-app/src/features/dictionary/{feature,state}.rs`、`dictionary/usecases/lookup_dictionary.rs`、`assemble.rs:59,190,235`、`host.rs:44,144-149`、`host-a/vs21_tests.txt` |
| Desktop Binder/异步 | `on_reader_lookup_selection` 取选区文本 trim，空则 toast，否则 push `Overlay::ReaderDictionary`、隐藏 chrome、递增 `generations.dictionary`、`prepare_lookup`、`dispatch_dictionary_task`；dispatch 先投影 loading，再 `tasks.spawn(task.run)`，完成后核对代次，应用结果、`sync_reader_overlays`、投影；重试已打开浮层才执行；关闭 pop overlay 后 sync；`sync_reader_overlays` 在非 dictionary-open 时递增代次并 clear，非阅读页清选区；`leave_reader_session` 清 overlay/dictionary/选区；`project_dictionary_state` 映射 loading/error→failed/hit/no-rules(attempted_rules==0)/nomatch/idle，nomatch 文案「已尝试 N 条启用规则，均未命中。此状态为正常结果态，不会打断阅读。」；16ms 事件循环 drain 回填 | 主链路通过；取消见 GAP-078、spawn 返回值见 OBS-048 | `apps/reader-desktop/src/bindings/reader.rs`（`dispatch_dictionary_task:789-814`、`sync_reader_overlays:1045-1120`、`dismiss_top_overlay:1125-1145`、`leave_reader_session:1147-1180`、`on_reader_lookup_selection/dictionary_retry/dictionary_close:2030-2170`）、`ui_model.rs:787-810,3479-3570` |
| Desktop 选区/几何 | `ReaderPageGeometry::from_scene`/`from_scene_with_block_bases` 从 `PageScene` 生成 `PageCell`（跳过 synthetic 标题，glyph 数不一致按行宽均分），分页 `selection_text` 切 `page_text`、滚动模式 `chapter_text_range` 取整章区间；`ReaderText.slint` 450ms Timer + 7px 移动取消、已有选区按住直接拖动扩选、操作条 152×44「复制｜查词」各 68×36、选区上方/不足翻下方、水平 clamp 8px、隐藏只读 TextInput 写剪贴板、FocusScope Tab/Enter/Space；`dictionary-open` 时隐藏操作条、保留高亮，点击外围空白清选区 | 通过；滚动选区完全滚出视口见 OBS-046 | `apps/reader-desktop/src/reader_page.rs`、`apps/reader-desktop/ui/components/ReaderText.slint`、`pages/ReaderPage.slint:295-313,465-530` |
| Desktop 浮层/路由 | `Overlay::ReaderDictionary` priority 7（介于 Settings 与 More 之间）；单测 `reader_dictionary_sits_between_settings_and_more`、关闭顺序 Cache→BookSwitchTopMenu→BookSwitchMain→Settings→Dictionary→Toc；Esc `capture-key-pressed → shell_escape → navigate_back`：先 `dismiss_top_overlay` 关词典（代次失效、清词典态），无 overlay 时 `reader_back` 清选区；账户菜单「字典规则」打开规则页 tab 2；`ReaderDictionarySheet.slint` 六态渲染，响应式 `compact<=640` 贴底全宽、`narrow 641-760` width-24 bottom12 显拖动条、宽屏 `min(720,width-64)` bottom16，`sheet-max-height` 按窗口减 24/32px；底部说明「选中文本查词 · 不暂停阅读会话 · 不改页码/进度/书签/缓存」「Esc 关闭」 | 主链路通过；面板点击穿透见 GAP-077；无内部滚动为 C 边界 | `apps/reader-desktop/src/shell/overlay.rs:20,37,157-162,181-188`、`ui/components/ReaderDictionarySheet.slint`、`ui/app.slint`、`shell/window.rs`、`bindings/reader.rs:1125-1145,1350-1365` |
| 规则入口/数据 | 账户菜单「字典规则」打开规则管理词典 tab；`RuleKind::Dict` 复用 `dict_rules`；`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0 验证真实/夹具词典主链路；无新表/迁移（schema v11） | 通过 | `crates/xy-reader-app/tests/{t_vs21_dictionary,u_p4_dictionary_feed_host}.rs`、`host-a/vs21_tests.txt` |

## 3. 轻量测试、门禁与静态核对

- `host-a/vs21_tests.txt`：
  - `cargo test -p xy-reader-app --test t_vs21_dictionary --offline -j 1` → **2 passed / 0 failed**（0.86s）
  - `cargo test -p xy-reader-app --test u_p4_dictionary_feed_host --offline -j 1` → **2 passed / 0 failed**（1.06s）
  - `cargo test -p xy-reader-app --lib --offline -j 1` → **30 passed / 0 failed**
  - `cargo test -p xy-reader-rule dictionary --offline -j 1` → **2 passed / 0 failed**（0.08s；其余测试目标 0/过滤）
  - `cargo test -p xy-reader-store --lib --offline -j 1` → **20 passed / 0 failed**（0.35s）
- `host-a/vs21_format_and_gates.txt`：根 `cargo fmt --all -- --check` exit 0；桌面壳 `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml -- --check` exit 0；`python3 tools/ui_gate.py` → `ui_gate: app.slint=742 行；errors=0 warnings=0`；`python3 tools/engine_gate.py` → v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor'] errors=0 warnings=0；`LATEST_SCHEMA_VERSION=11`，迁移 0001～0011 无 `0012+`。
- `host-a/vs21_static_checks.txt`：五层定位、Binder 异步/代次、Esc/选区、`ReaderDictionarySheet` 面板无 `TouchArea` 与同仓兄弟浮层拦截对比、无 `ScrollView`/`clip`、`format_lookup_error` 原文、`RealDictionaryExecutor` `SourceCancel::new()`/15s、`AsyncTasks` 4 workers、原型词典浮层与 JS、文档滞后引用。
- 主机 A 未执行：桌面壳完整构建/测试、真实 UI 截图与交互、真实外网词典、Windows/Android 实机、托管 CI；未改任何生产代码。

## 4. 缺口与观察项

### GAP-077（D+UI，P2，源码确认，待 host-b 真实 UI）：词典浮层面板空白区点击穿透关闭

- **事实/位置**：`apps/reader-desktop/ui/components/ReaderDictionarySheet.slint` 根为 `if root.open : Rectangle`，先声明全屏 `TouchArea { clicked => { root.backdrop-clicked(); } }`，再声明 `panel := Rectangle { ... }`，`panel` 内只有 `VerticalLayout` + 文本 + 按钮 `TouchArea`，**`panel` 自身及其空白/文字区域无拦截 `TouchArea`**。同仓 `ReaderFontSettings.slint`、`ReaderSourceOptionSheet.slint`、`ReaderSourceGroupSheet.slint` 均在面板内放 `TouchArea { }` 并注释「面板空白处也要吃掉点击，避免穿透到遮罩把弹层关掉」。
- **影响**：点击查询词行、释义文本、来源行、底部说明等面板非按钮区域时，事件落到下方 `backdrop` 的 `TouchArea`，词典浮层被关闭（仍保留选区/操作条）；只有按钮能正常操作，容易误关。违反 `XY-DESIGN-006 §4.8` 只有点击遮罩才关闭的交互语义。
- **修复方向（未实施）**：在 `panel` 顶层放透明 `TouchArea { }`（或与兄弟浮层一致的拦截写法）吞掉面板空白区点击；`backdrop` 保持在面板下方；host-b 真实 UI 点击面板标题/查询词/释义/来源/底部说明确认不关闭，点遮罩仍关闭，键盘 Esc/关闭按钮仍正常；不改变 `app.slint` 行棘轮。

### GAP-078（D+E，P2，源码确认）：词典查词不取消在途请求，关闭/重试/换选区遗留后台任务占用 AsyncTasks worker

- **事实/位置**：`apps/reader-desktop/src/bindings/reader.rs:789-814` `dispatch_dictionary_task` 只把 `task.run()` 交给 `AsyncTasks::spawn`，生成的 `RequestGenerations::dictionary` 代次只在回调比对（关闭/重试/换词时代次递增，丢弃过期 UI 结果）；`crates/xy-reader-app/src/features/dictionary/feature.rs` 的 `DictionaryLookupTask` 持 `LookupDictionary`，无取消句柄；`crates/xy-reader-rule/src/dictionary.rs` 对每条规则调用 `HttpFetcher::fetch(&request, &SourceCancel::new())` 并默认 15s 超时，无法从外部取消；多条启用规则顺序执行、全部未命中/失败时最坏 `N×15s`；`AsyncTasks` 默认 4 个 worker（全应用搜索/详情/阅读/维护等异步任务共用）。
- **影响**：用户长按查词后立刻关闭浮层/重试/另选词，旧请求仍在后台网络线程/worker 内阻塞至响应或 15s 超时；快速多次操作或慢速/多条词典规则可占满 4 worker，导致其他页面异步任务排队/卡住，应用退出也可能等待后台任务自然结束；`XY-ARCH-011 §1.2/§6.1` 要求后台化且可取消/不阻塞（`XY-ARCH-011 §10` 记录连接级取消尚未完成，本片异步词典链路应同步补齐取消语义并形成测试）。
- **修复方向（未实施）**：为 `DictionaryRepository::lookup` / `DictionaryRuleExecutor` 增加取消令牌（如 `&SourceCancel` 或请求上下文），由 Feature/Binder 按查询代次创建并在关闭/重试/新查词/离开阅读页/应用退出时 `cancel()`；`RealDictionaryExecutor` 把同一令牌传入 `HttpFetcher::fetch`，规则循环每步检查取消并返回可读中文「查词已取消」或静默丢弃过期结果；`AsyncTasks` 回调仍需代次校验；补慢速本地回环 HTTP 服务器测试（关闭后请求中断/worker 尽快释放、重试取消旧请求、过期结果不覆盖新结果）；不改 schema，不改 UI 结构。

### GAP-079（D+E，P2，源码确认）：非 RuleFailed 错误直拼英文/内部细节

- **事实/位置**：`crates/xy-reader-app/src/features/dictionary/feature.rs` `format_lookup_error`：`RuleFailed { failures }` 格式化为「没有规则命中，且至少一条启用规则执行失败。\n· 规则名：原因」；其余走 `ReadingError::other => format!("查词失败：{other}")`。`DefaultDictionaryRepository::lookup` 首先 `rules.list_rules(RuleKind::Dict)`，DB 读失败/锁/损坏时返回 `ReadingError::Storage(...)`，`Display` 为 `storage error: ...`；`ReadingError::InvalidInput` 的 `Display` 为 `invalid input: ...`（当前空白词被 Binder 前置拦截，但直接调用用例仍可能返回）。Feature 模块注释声称错误统一转成可读文本（不泄露内部堆栈）。
- **影响**：词典浮层 `failed` 态会向用户显示「查词失败：storage error: ...」等英文前缀/SQLite 细节，与 GAP-016/019/026 同族，不满足 `XY-ARCH-011 §1.2` UI 文本安全中文/不暴露内部实现；只读/损坏 DB 的真实 UI 回归会直接暴露。
- **修复方向（未实施）**：在 Feature 层按动作语义统一安全文案（例如读取规则失败→「查词失败：无法读取词典规则，请稍后重试」；输入无效→「请选择要查询的文字」；未知→「查词失败，请稍后重试」），原始错误仅写日志；复用/新增 `safe_error_text` 类映射并确保不误伤 `RuleFailed` 已安全的中文原因；补 `DictionaryRepository` 返回 `Storage`/`InvalidInput` 时 Feature 错误文案无英文前缀单测；与 GAP-016/026 批次统一口径。

### VS-21 观察项

- **OBS-045（P3，最新原型/实现/文档口径冲突，待用户确认）**：最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html:2949-2962` 词典浮层为「词头 + 拼音 + 释义 + 来源『现代汉语词典 · 本地词库 · 不联网』 + 按钮『加入生词本（原型演示）』『收起』 + 右上 ×」，JS `irOpenDict`/`irAddWordBook`（`:7547-7635`）使用内置 `IR_DICT` 示例、加入生词本仅 toast、鼠标选中文本 `mouseup` 直接触发；当前实现遵循 `XY-DESIGN-006 §4.8`/`XY-SPEC-004` 候选 A：长按 450ms + 就近「复制｜查词」操作条、规则驱动六态浮层（词头可含读音但未解析拼音、无生词本、关闭为「关闭」/遮罩/Esc、无「收起」、网络词典规则真实请求而非本地词库）。`XY-SPEC-004` VS-21 范围注记排除了在线词典/AI 释义/划词翻译/朗读/规则编辑器增强，但未明确排除「加入生词本」/拼音展示/本地词库文案；若以最新整合原型为验收唯一依据则属未实现项，若以 `XY-DESIGN-006 §4.8` 为准则需同步原型注记/范围说明并明确「在线词典」术语（禁止内置在线词典 vs 允许用户配置 http(s) 词典规则）。请 host-b 记录截图事实、用户裁决，不擅自定级修复。
- **OBS-046（P3，滚动选区 UX，待 host-b 实测）**：`bindings/reader.rs:634-664 project_selection` 对滚动模式用当前视口 `cells` 计算所选范围的高亮矩形；选区完全滚出视口时 `rect` 为 `None`，投影改为 `x=0,y=0,w=0,h=0` 而 `selection-active = !text.is_empty()` 仍为 true；`ReaderText.slint` 操作条在 `selection-active && !dictionary-open` 可见，`bar-x`/`bar-y` 取 `max(8, ...)`/`if bar-below 10 else ...` → 操作条固定在阅读区左上角 `(8,10)`，选区内无任何高亮；`XY-DESIGN-006 §4.8` 只写「选区完全滚出视口时清空高亮矩形」，未规定操作条处置。host-b 滚轮/拖动滚出后实拍，确认是否应隐藏操作条或清选区/保持复制查词入口。
- **OBS-047（P3，文档滞后/术语歧义，建议随 VS-21 文档收口）**：
  1. `docs/spec/XY-SPEC-003_内部接口契约_v1.5.md` §2.12 主端口表仍写「当前实现 `FixtureDictionaryExecutor` … 不联网」，同文档 M5-3 注记已说明 `DictionaryRuleExecutor` 上移 model、真实执行器为 `xy-reader-rule::RealDictionaryExecutor`，且当前桌面装配为 `CompositeDictionaryExecutor`（fixture + 真实），需同步主表/注记。
  2. `docs/engineering/XY-IMPL-026_VS-21词典查词实现记录_v1.0.md` 仍记录旧 `apps/reader-slice`、同步夹具、旧 `ReaderPage`/`app.slint` 行数与「接入异步执行器后补取消/防抖测试」；当前已迁入 `apps/reader-desktop` 且已接 `DictionaryLookupTask` 异步后台，但仍缺取消（GAP-078），需更新现状/路径/行数/已接异步未取消/无内部滚动边界。
  3. `XY-SPEC-004`/`XY-DESIGN-006` 中「不做在线词典」与当前用户配置 http(s) 词典规则真实网络请求存在术语歧义，建议明确为「不做内置在线词典/生词本等服务，保留用户自定义词典规则 http(s) 执行」，并明确 `XY-IMPL-026 §8` 结果区无内部滚动在当前六态/多失败规则下仍为已知 C 边界。
- **OBS-048（P3，跨任务系统性队列满处理，待后续横切批次确认）**：`bindings/reader.rs:789-814 dispatch_dictionary_task` 未检查 `state.borrow().tasks.spawn(...)` 返回 `bool`；`AsyncTasks::spawn`（`async_tasks.rs`）在队列满（256）或关闭时返回 false 且不执行任务，而词典状态已投影为 `Loading`，之后无回调无超时，UI 将永久 loading 且无错误/重试提示。当前所有 `tasks.spawn` 调用方均为同样忽略模式，建议作为 `XY-ARCH-011` 跨任务批次统一处理（队列满回退错误态/拒绝新任务并提示），本片不单独改业务代码。另：`AsyncTasks` 默认 4 worker、队列 256，结合 GAP-078 的遗留任务更易触发。

### C 边界

- `ReaderDictionarySheet` 结果区无 `ScrollView` 且 panel 无 `clip: true`，`sheet-max-height` 只限制容器高度；失败规则很多/长错误/窄屏 720×520/115% 大字号可能内容溢出或底部按钮不可达，`XY-IMPL-026 §8` 已登记为已知边界；host-b 实测记录溢出情况（多失败规则 ≥8～10 条）。
- 词典规则来源仅启用 `RuleKind::Dict` 用户规则；不内置在线词典/AI 释义/划词翻译/朗读/规则编辑器增强/生词本/拼音自动生成；不新增表/迁移，schema v11。
- `FixtureDictionaryExecutor` 保留仅用于 `fixture://dict` 夹具规则（桌面运行时 `CompositeDictionaryExecutor` 仍可路由），真实规则走 `RealDictionaryExecutor`；不访问外网由 host-b 使用本机回环 HTTP 服务验证。
- 不改动阅读页码/进度/书签/缓存，不暂停阅读会话；`ReaderPageGeometry` 仅基于当前 `PageScene`/整章文本，不引入前端估算排版。
- 主机 A 未执行真实桌面壳/UI、Windows/Android 实机、托管 CI、真实外网词典、多规则并发/慢网压测，均交 host-b。

## 5. UI/验收矩阵（host-b 真实 UI 重点）

| 验收点 | 期望/核对 | 对应实现/缺口 |
|---|---|---|
| 长按选词 | 450ms 长按取最近字符并高亮；7px 内移动不取消；按住已有选区拖动扩选；选区外点击清选区；普通点击左右翻页/中间切 chrome 不受影响 | `ReaderText.slint` |
| 复制/查词操作条 | 选区上方/空间不足翻下方，水平 clamp 8px；152×44「复制｜查词」各 68×36；复制写系统剪贴板；查词隐藏操作条保留高亮并开浮层；键盘 Tab/Enter/Space | `ReaderText.slint`、`ReaderPage.slint` |
| 六态词典浮层 | `loading` 可见；`hit` 显示命中徽标/标题/释义/规则名/来源；`nomatch` 显示「已尝试 N 条启用规则，均未命中…」；`no-rules` 显示未配置启用规则说明且非错误；`failed` 显示规则失败与「规则名：原因」+重试/关闭；`idle` 不闪现 | `DictionaryFeature`、`project_dictionary_state`、`ReaderDictionarySheet.slint` |
| 真实规则请求 | 本地回环 http(s) 规则单条命中、show_rule 空原文/HTML 转文本/非空规则/JS；多规则按 `sort_order,name` 顺序首条命中短路；空规则 `no-rules`；全部未命中 `nomatch`；部分/全部失败 `failed`；中文安全网络错误 | `RealDictionaryExecutor`、`DefaultDictionaryRepository` |
| 不改变阅读状态 | 查词/重试/关闭前后页码、进度、书签、缓存、阅读会话不变；快速翻页/关浮层不串结果 | Binder 接线/DB 快照 |
| 关闭/Esc/遮罩/面板 | 点遮罩关闭；Esc 先关浮层再按 Esc 清选区；关闭按钮/拖动条（narrow）正常；**GAP-077 面板空白区点击不应关闭** | `app.slint`、`window.rs`、`reader.rs`、`ReaderDictionarySheet` |
| 取消/并发 | **GAP-078**：慢速回环规则（延迟 5～10s/多条）查词后立即关闭/重试/另选词/退出阅读/退应用，核对请求是否被取消、worker 是否释放、旧结果不覆盖新结果 | `dispatch_dictionary_task`、`RealDictionaryExecutor` |
| 错误安全 | **GAP-079**：DB 读错误/损坏导致规则读取失败时，`failed` 态不得出现 `storage error:`/`invalid input:`/SQLite 细节 | `format_lookup_error` |
| 滚动选区 | 滚动模式拖动扩选、跨视口截取整章文本、复制/查词正确；选区完全滚出视口观察高亮清空与操作条位置；回滚高亮恢复；窗口 resize/切页清选区 | `ReaderPageGeometry::from_scene_with_block_bases`、`chapter_text_range`、OBS-046 |
| 响应式/字号 | 1280×800、960×700、720×520 × 100%/115%；compact≤640 贴底全宽、narrow 641-760 显拖动条；长错误/多失败规则/115% 下按钮与底部说明可见或如实登记溢出（C 边界） | `ReaderDictionarySheet`、`ReaderPage.slint` |
| 最新原型对照 | 记录拼音/生词本/收起/本地词库文案/鼠标选中直接弹浮层 vs 当前长按+操作条+规则六态；提交事实不擅自修改 | OBS-045、`XY-DESIGN-006 §4.8` |

## 6. 主机分工与下一步

- **主机 A（本机，2 vCPU / 3.9 GiB）**：已完成本片只读静态/轻量初检、证据落盘、报告与 01～04/XY-PLAN-017/README/总索引/OVERVIEW 同步、提交推送 `task/vs21-audit-a`；不跑真实桌面壳/桌面全量/外网。VS-01～VS-21 阶段 2 主机 A 初检至此全部覆盖（VS-21 为最后一片）。
- **主机 B（5 vCPU / 8.2 GiB）**：按既有队列复核 **VS-06→VS-07→VS-08→VS-09→VS-10→VS-11→VS-12→VS-13→VS-15→VS-16→VS-17→VS-18→VS-19→VS-21**（VS-05 复核已合入 `main` 并占 GAP-072/073）；VS-21 复核基于 `origin/task/vs21-audit-a` 新建 `task/vs21-audit-b`，只新增 `remote-vs21-b*` 证据，不修代码、不推 main；新问题编号自 **GAP-085 / OBS-052** 起（GAP-080～082 已由 VS-06 B 占用，GAP-083～084/OBS-049～051 已由阶段 3 初检占用）。
- **用户确认事项**：GAP-077/078/079 是否纳入修复批次及优先级（建议顺序：GAP-077 面板拦截改动小且影响交互可先修；GAP-079 与安全错误文案族合并；GAP-078 取消令牌改动涉及端口/执行器/Feature/Binder，与 `XY-ARCH-011` 连接级取消横切项一起安排并需主机 B 慢速回环复核）；OBS-045 最新原型与 `XY-DESIGN-006 §4.8` 口径裁决；OBS-047 文档同步是否随本片收口；OBS-046/048 与既有 C 边界可由 host-b 实测后决定。此前 OBS-003/OBS-004②/GAP-004 保持暂停，GAP-012 移交 VS-16 待修。
- **后续阶段**：等主机 B 完成 VS-21 复核后，由用户确认修复批次；全体切片汇总（阶段 3）与文档收口待复核队列回传后推进。

## 7. 可直接转发主机 B 提示词（VS-21；排在 VS-19 后执行）

```text
你在主机 B（5 vCPU / 8.2 GiB，Ubuntu）执行星阅《XY-PLAN-017》阶段 2 VS-21「词典查词」只读复核。仓库：/home/user/Doubao/chats/<clean-git>（origin git@gitee.com:liangjiahe-gitee/xingyue-review.git；以当前主机实际 clean-git 路径为准）。先 fetch origin，基于最新 origin/task/vs21-audit-a 新建独立 worktree 和分支 task/vs21-audit-b；禁止修改 main、禁止 push main、禁止 force/重写历史，只允许推送 task/vs21-audit-b。只读复核：不要改业务代码/UI/schema/依赖，只新增 docs/test/evidence/ui-backend-audit-20261227/remote-vs21-b* 证据（报告 remote-vs21-b.md、日志 remote-vs21-b-*.txt、截图 remote-vs21-b-screenshots/、DB 快照 remote-vs21-b-db-*.txt）。先读 docs/test/evidence/ui-backend-audit-20261227/21_vs21_audit.md、20_vs19_audit.md、00_baseline_and_sources.md、docs/engineering/XY-IMPL-026_VS-21词典查词实现记录_v1.0.md、docs/design/XY-DESIGN-006_纸墨阅读界面设计规范_v1.0.md §4.7/§4.8、docs/spec/XY-SPEC-003_内部接口契约_v1.5.md §2.12、docs/spec/XY-SPEC-004_功能验收清单_v0.1.md VS-21 范围注记、docs/plan/XY-PLAN-017*、最新整合原型 docs/design/ui-prototype-paper-ink-integrated-v1.html 词典浮层（:2949-2962、:7547-7635）；遵守 XY-ARCH-005/007/008/009/011、XY-DESIGN-004/005/006、XY-SPEC-007、XY-ENG-001/002 与最新原型，所有实现/判断以新基线为准。

主机 A 初检结论（待你逐项确认真实 UI）：主链路静态/轻量通过，暂不判 A；新增：
- GAP-077（D+UI-P2，源码确认，待你真实 UI 确认）：apps/reader-desktop/ui/components/ReaderDictionarySheet.slint 的 panel 是普通 Rectangle，无拦截 TouchArea；全屏 backdrop TouchArea 在下方，点击查询词/释义/来源/底部说明等面板空白区会穿透关闭浮层。同仓 ReaderFontSettings/ReaderSourceOptionSheet/ReaderSourceGroupSheet 均用面板 TouchArea 拦截。请真实 UI 点击面板标题/查询词/释义/来源/底部说明，确认是否误关；点遮罩/关闭按钮/Esc 应正常关闭。
- GAP-078（D+E-P2，源码确认）：词典查词经 AsyncTasks 后台执行（默认 4 worker），但 DictionaryLookupTask/DefaultDictionaryRepository/RealDictionaryExecutor 无可取消令牌：每条规则 new SourceCancel::new()、默认 15s 超时、多条规则顺序执行；关闭/重试/换选区仅递增 generations.dictionary 丢弃 UI 结果，不中止在途 HTTP；快速关闭/重试/另选词/退出阅读/退应用会遗留后台任务占用 worker，最坏 N×15s。请用本机回环慢速 HTTP 词典服务（延迟 5～10s，可配多条规则）构造：打开查词→立即关闭/重试/另选词/退出阅读/退应用，观察服务端连接/请求日志、桌面进程响应、其他异步任务（搜索/打开书）是否排队，旧结果是否不覆盖新结果；并核对执行器/Feature/Binder 源码与 XY-ARCH-011 §1.2/§6.1/§10。
- GAP-079（D+E-P2，源码确认）：DictionaryFeature::format_lookup_error 对非 RuleFailed 走 `format!("查词失败：{other}")`，直接 Display ReadingError；规则读取失败（DB 只读/损坏/锁）会显示 `查词失败：storage error: ...` 等英文前缀/SQLite 细节。请用只读/损坏/失败注入令 rules.list_rules 失败（或如受限则说明原因并做静态核对），截图 failed 态文案，确认是否泄漏英文/内部细节。
- OBS-045（待用户口径）：最新整合原型词典浮层含词头+拼音+释义+来源「现代汉语词典 · 本地词库 · 不联网」+按钮「加入生词本（原型演示）」「收起」+右上 ×，JS 用内置 IR_DICT 示例、鼠标选中 mouseup 直接弹浮层；当前遵循 XY-DESIGN-006 §4.8 候选 A：长按 450ms+「复制｜查词」操作条、规则驱动六态浮层、词头可含读音但未解析拼音、无生词本/收起、用户 http(s) 规则真实请求。请截图对照并记录事实与差异，提交建议，不擅自改代码/定级。
- OBS-046：滚动模式选区完全滚出视口后 highlight rect 为 0、selection-active 仍 true、操作条固定在左上角 (8,10)；请滚动模式长按扩选后滚轮/拖动滚出再滚回截图确认。
- OBS-047（文档滞后/术语歧义）：XY-SPEC-003 §2.12 主表仍写 FixtureDictionaryExecutor/不联网（同文档 M5-3 注记已说明真实执行器）；XY-IMPL-026 仍写旧 apps/reader-slice/同步夹具/旧行数；XY-SPEC-004/XY-DESIGN-006「不做在线词典」与用户 http(s) 词典规则真实请求有歧义；请核对并给出同步建议，不改文档。
- OBS-048：dispatch_dictionary_task 忽略 tasks.spawn 返回 bool；队列满（256）/关闭时状态永久 loading 无错误；请核对 AsyncTasks 源码并记录（跨任务系统性问题，不要求修代码；阶段 3 OBS-051 更正：队列满 256 实际溢出到一次性线程而非直接 false，仅溢出线程创建失败/池关闭/结果回传失败丢回调）。
- 既有边界：XY-IMPL-026 §8 结果区无内部滚动（panel 无 clip/ScrollView）；请用 720×520、1280×800、960×700 × 100%/115%、≥8～10 条失败规则/长错误实测浮层高度、内容溢出、按钮可达性；并核对查词不改页码/进度/书签/缓存/阅读会话。

环境：5 vCPU / 8.2 GiB，CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target，PATH="$HOME/.cargo/bin:$PATH"，cargo 一律 --offline -j 1；真实 UI 用 Xvfb+openbox，宽 1280×800 / 960×700 / 720×520，独立隔离数据目录；不访问外网，用本机 127.0.0.1 回环 HTTP 词典服务（记录端口/脚本/请求日志/清理）。

自动化（真实运行并保存日志）：
- 桌面壳：cd apps/reader-desktop && cargo test --offline -j 1；cargo build --offline -j 1；
- 根 workspace：cargo test --workspace --no-fail-fast --offline -j 1；记录当前是否 root；若既有 root 权限项 e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails 失败，用同一二进制 nobody 复验并如实登记，不宣称 root 全绿；
- 目标：cargo test -p xy-reader-app --test t_vs21_dictionary --offline -j 1；u_p4_dictionary_feed_host；cargo test -p xy-reader-app --lib --offline -j 1；cargo test -p xy-reader-rule dictionary --offline -j 1；cargo test -p xy-reader-store --lib --offline -j 1；
- fmt：根 cargo fmt --all -- --check 与桌面壳 --manifest-path apps/reader-desktop/Cargo.toml -- --check；python3 tools/ui_gate.py；python3 tools/engine_gate.py；核对 schema 仍 v11 无 0012+。

真实 UI（至少 30～40 张截图 + 日志 + DB 快照 + 报告）：
1) 准备：规则管理词典规则 tab 创建/启用多条本地回环 http(s) 规则（覆盖：单条命中含 title/definition/rule-name/source；show_rule 空返回 JSON/HTML 转文本；show_rule 提取规则/JS 规则；多规则 sort_order+name 顺序与首条命中短路；全部未命中 nomatch 显示已尝试 N 条；无启用规则 no-rules；至少一条失败+无命中 failed 显示「规则名：原因」；全部失败 failed）；核对 dict_rules 表与 schema v11。
2) 选区与操作条：阅读页长按 450ms 选词高亮、7px 内移动不取消、已有选区按住拖动扩选、选区外点击清选区、普通点击左/中/右区域翻页/切 chrome 不回归；操作条位置上方/不足翻下方/边缘 clamp；复制写系统剪贴板（核对粘贴内容）；Tab/Enter/Space 操作；查词隐藏操作条保留高亮并开浮层。
3) 六态与请求：点击查词观察 loading→hit（标题/释义/规则/来源）、nomatch、no-rules、failed+重试/关闭、retry 复用当前 query、关闭后重选词/再查不串旧结果；查词前后页码/进度/书签/缓存/阅读会话与 DB 快照不变。
4) 关闭语义：关闭按钮、点遮罩、Esc 第一次关浮层第二次清选区、返回键/窗口离开；GAP-077 点击面板标题/查询词/释义/来源/底部说明等空白区确认是否误关（如穿透截图并记录）；narrow 641-760 拖动条显示与操作。
5) GAP-078 取消/并发：慢速回环服务（延迟 5～10s、可多条）下查词后立即关闭/重试/另选词/退出阅读/退应用；记录服务端请求/断开日志、请求耗时、worker/UI 响应、其他异步任务（搜索/打开书）排队情况、是否出现旧结果回填/崩溃；核对源码路径与测试缺口。
6) GAP-079 错误安全：只读/损坏/失败注入使 rules.list_rules 失败，核对浮层 failed 态是否含 `storage error:`/`invalid input:`/SQLite 细节，截图保存；如失败注入不可行，明确受限原因并静态记录。
7) 滚动模式：长按选词/拖动扩选/复制/查词；滚动使选区部分移出视口、完全滚出、滚回，核对高亮裁剪/清空/恢复、操作条位置（OBS-046）、跨视口文本从整章截取是否与复制/查词一致；调整窗口/切页核对选区清空。
8) 响应式/字号/长内容：1280×800、960×700、720×520 × 100%/115%，≤640 贴底全宽/641-760 narrow/宽屏宽 panel；≥8～10 条失败规则/长错误/长释义下核对 sheet-max-height、是否溢出、底部按钮/说明/Esc 提示是否可见可操作（C 边界实测记录）。
9) 原型/文档对照：对照最新整合原型词典浮层与 JS 记录 OBS-045 差异截图；核对 OBS-047 文档滞后项与 OBS-048 AsyncTasks 源码；如有新问题单列现象/截图/复现/根因初判，新编号从 GAP-085 / OBS-052 起（GAP-080～082 已由 VS-06 主机 B 复核占用、GAP-083～084/OBS-049～051 已由阶段 3 初检占用；避开 GAP-072～084/OBS-043～051）。

回传要求：仅提交并推送 task/vs21-audit-b（基于 origin/task/vs21-audit-a），只新增 docs/test/evidence/ui-backend-audit-20261227/remote-vs21-b* 证据；报告中逐条给出自动化命令真实结果、GAP-077/078/079 确认或未复现、OBS-045～048 实测结果、新增问题（现象/截图/复现/根因初判）、受限未执行项（Windows 实机、Android、托管 CI、真实外网词典如实登记）。不要修代码、不要推 main、不要假称未执行项通过。
```

## 8. 文档同步清单

- 新增：`21_vs21_audit.md`、`host-a/vs21_tests.txt`、`host-a/vs21_static_checks.txt`、`host-a/vs21_format_and_gates.txt`。
- 同步：`01_slice_audit_matrix.md`（标题/顶部状态/切片表 VS-21 行/§3.18/§22）、`02_ui_delta_matrix.md`（标题/顶部状态/§1.17/§23）、`03_gap_register.md`（标题/顶部同步/GAP-077～079/OBS-045～048/优先级建议）、`04_evidence_index.md`（标题/顶部/§28）、`XY-PLAN-017`（状态/适用基线/切片表/§8.15/changelog）、`README.md`、`00-项目文档总索引.md` v5.12、`XY-OVERVIEW-001` 补记 33。
## 9. 单轨轻量复核（2026-12-28，当前审计链 `task/stage3-audit-a @ d6a69c8`）

- 背景：按 `XY-PLAN-017 §6` 单轨策略，不再等待 `task/vs21-audit-b`；当前 4 GiB 主机在最新审计链完成静态/源码/轻量自动化复核，真实 UI/桌面壳/根全量列入待大内存集中补证清单。
- 基线/范围：`task/stage3-audit-a @ d6a69c8`；只读审计，不改业务代码/UI/schema/依赖。核对 `XY-IMPL-026`、`XY-DESIGN-006 §4.7/§4.8/§6/§7`、`XY-DESIGN-007`、`XY-SPEC-003 §2.12`、`XY-SPEC-004`、`XY-SPEC-007`、`XY-PLAN-016/017`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005`、`XY-ENG-001/002` 与最新整合原型词典浮层段落。
- 轻量自动化（日志 `host-a/vs21_single_tests.txt`）：`t_vs21_dictionary` **2/0**（0.82s）、`u_p4_dictionary_feed_host` **2/0**（1.07s）、`xy-reader-app --lib` **30/0**、`xy-reader-rule dictionary` **2/0**（0.05s，其余目标 0 过滤）、`xy-reader-store --lib` **20/0**（0.29s）。
- 门禁/静态（日志 `host-a/vs21_single_fmt_gates.txt`）：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（0001～0011，无 0012+）。
- 当前源码复核（日志 `host-a/vs21_single_source_checks.txt`）：
  - **GAP-077 仍存在**：`ReaderDictionarySheet.slint:37-52` 根先声明全屏 `TouchArea` 调 `backdrop-clicked`，随后 `panel := Rectangle` 内仅 Text 与按钮 `TouchArea`（`:117/263/291` 等），面板自身无拦截 `TouchArea`；点查询词/释义/来源/底部说明等空白与文本区仍会落到遮罩关闭浮层。
  - **GAP-078 仍存在**：`bindings/reader.rs:789-814 dispatch_dictionary_task` 仅 `state.borrow().tasks.spawn(move || task.run(), ...)`，回调只比对 `generations.dictionary`；`DictionaryLookupTask` 无取消句柄；`xy-reader-rule/src/dictionary.rs:109` 仍 `fetch(&request, &SourceCancel::new())`，`:277` 兼容实现忽略 `_cancel`；Store/Feature/端口无取消令牌；关闭/重试/换词/离页只递增代次，不中止在途请求。
  - **GAP-079 仍存在**：`features/dictionary/feature.rs:115-126 format_lookup_error` 仍对非 `RuleFailed` 走 `format!("查词失败：{other}")`，直接 Display `ReadingError`（`storage error:`/`invalid input:` 等）；无安全中文映射。
  - **OBS-045 仍存在**：最新整合原型 `ui-prototype-paper-ink-integrated-v1.html:2949-2962` 仍为词头+拼音+释义+来源「现代汉语词典 · 本地词库」+「加入生词本」「收起」+× 原型浮层，当前仍为候选 A 长按选区+操作条+规则驱动六态浮层，口径待裁决。
  - **OBS-046 仍存在**：`bindings/reader.rs:636-663 project_selection` 在 `rect=None` 时写 0 矩形但 `selection_active=!text.is_empty()` 仍为真；`ReaderText.slint:55-56/179` 操作条在 `selection-active && !dictionary-open && selection-text != ""` 可见且坐标 clamp 到 `(8,10)` 左上，滚动选区完全出视口后仍固定左上角风险仍在。
  - **OBS-047 仍存在**：`XY-SPEC-003 §2.12` 主表仍写 `FixtureDictionaryExecutor`/不联网（同文档 M5-3 注记已说明真实执行器）；`XY-IMPL-026` 仍写旧 `apps/reader-slice`/同步夹具/旧行数/「接入异步执行器后补取消」；`XY-SPEC-004`/`XY-DESIGN-006`「不做在线词典」与用户 http(s) 词典规则真实请求歧义未清。
  - **OBS-048 仍存在（附事实更正）**：`dispatch_dictionary_task` 仍忽略 `tasks.spawn` 返回 `bool`；当前 `AsyncTasks::spawn`（`async_tasks.rs:68-100`）队列满 256 时溢出到一次性线程 `xy-ui-task-overflow` 并返回创建是否成功，仅在池关闭或溢出线程创建失败时返回 false；此时词典已投影 Loading 且无回调/超时，仍会永久 loading（阶段 3 OBS-051 事实更正一致）。
- 结论：无新增 GAP/OBS（后续新编号仍自 **GAP-085 / OBS-052** 起）；GAP-077～079、OBS-045～048 状态不变（待用户确认修复批次/OBS-045 口径）；**VS-21 单轨轻量复核完成，暂不判 A**，真实 UI 待大内存集中补证。
- 待大内存补证清单（VS-21）：桌面壳构建/测试、根全量、Xvfb+openbox 1280×800/960×700/720×520 真实 UI——词典规则管理 tab 创建/启用多条本地回环 http(s) 规则（单条命中 title/definition/rule-name/source、show_rule 空原文/HTML 转文本、show_rule 提取/JS、多规则顺序与首条命中短路、全部未命中 nomatch、无启用规则 no-rules、部分/全部失败 failed+规则名原因、重试/关闭）、dict_rules 表与 schema v11；阅读页 450ms 长按选词高亮/7px 内移动不取消/已有选区拖动扩选/选区外点击清选区/普通点击翻页或切 chrome 不回归、152×44 操作条上方或翻下方/边缘 clamp/复制剪贴板/Tab Enter Space、查词隐藏操作条保留高亮；六态 loading→hit/nomatch/no-rules/failed+重试/关闭、retry 复用 query、关闭重选词不串旧结果、查词前后页码/进度/书签/缓存/会话与 DB 快照不变；关闭按钮/点遮罩/Esc 第一次关浮层第二次清选区/返回离开，**GAP-077** 面板标题/查询词/释义/来源/底部说明点击是否穿透误关、narrow 641-760 拖动条；**GAP-078** 本机慢速回环（5～10s、多条规则）下查词后立即关闭/重试/另选词/退出阅读/退应用，核对服务端请求/断开日志、worker/UI 响应、其他异步任务排队、旧结果不覆盖；**GAP-079** 只读/损坏/失败注入令 `list_rules` 失败核对 failed 态无 `storage error:`/`invalid input:`/SQLite 细节；滚动模式长按扩选/跨视口截取/滚出与滚回高亮裁剪恢复及 **OBS-046** 操作条位置；1280×800/960×700/720×520 × 100%/115% 与 ≥8～10 条失败规则/长错误/长释义下浮层溢出与按钮/说明/Esc 可达（C 边界实测）、≤640 贴底全宽/641-760 narrow/宽屏 panel；原型差异截图（OBS-045）与文档滞后（OBS-047）；宽窄屏/深色/115% 与 DB 快照。
