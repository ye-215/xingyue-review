# VS-10 替换净化应用 · 阶段 2 垂直切片复核（主机 A 初检）

- 审计日期：2026-12-27
- 排查计划：`XY-PLAN-017`（UI 改造后端闭环与垂直切片复核排查）
- 切片：`VS-10 替换净化应用`（`XY-IMPL-011`，叠加 `XY-ENG-001 §7.3`、`XY-ARCH-005/007/008/009`、`XY-SPEC-006 replace_rules`、`XY-SPEC-007`、`XY-DESIGN-004/005/006` 与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` 的阅读选项/替换净化段落）
- 主机 A 分支：`task/vs10-audit-a`（基线 `task/vs09-audit-a @ c73b24c`；工作树 `/home/user/Doubao/chats/38461405970773506-vs10-audit-a-20261227`）
- 主机 B：当前仍不可用，本片完成后提供可转发提示词（§7），待主机 B 恢复后依次复核 VS-05～VS-10
- 本轮范围：**只读审计**——未改业务代码、UI、schema、依赖；新增审计文档与 `host-a/vs10_*` 证据
- 初检结论：**暂不判 A**；新增 `GAP-030`～`GAP-034`、`OBS-025`～`OBS-026`，待主机 B 真实 UI/自动化复核与用户确认修复批次；`OBS-022`（`timeout_ms` 未消费）沿用 VS-09 登记不重复编号

## 1. 范围与不变量核对

`XY-IMPL-011` 范围：加载章节时读取已启用替换净化规则，按顺序作用于章节标题与正文的展示副本；支持字面量、正则（含 `$1` 捕获替换）、空替换删除；支持标题/正文作用范围、包含/排除范围（按章节标题正则）、启停；保存规则时校验正则、包含范围、排除范围可编译；运行期坏正则跳过不影响可读性；原始正文缓存不改写；规则增删改停后重新打开章节重算；清缓存后同从原文重算。TXT 目录规则应用归 VS-13、词典规则应用归 VS-21；不含书源搜索/发现字段与订阅文章。

| 不变量（`XY-IMPL-011` §1/§3） | 源码/实测 | 结论 |
|---|---|---|
| 仅启用规则参与；按 `sort_order` 顺序作用标题/正文 | `ReplaceRuleTextFilter` 过滤 `is_enabled`；`rule_store.rs:85-86` 排序；`i_rule_application::rules_run_in_order_and_changes_apply_to_cached_chapter` 通过 | 基本满足；同 `sort_order` 启停/编辑改变 `updated_at` 导致顺序漂移 → GAP-031 |
| 字面量/正则/`$1` 捕获/空替换删除/标题与正文范围 | `apply_replace_rules`；`i_rule_application` 4 项通过；探针 `capture_text="[123]结束"`（标题/正文替换、字面量点号、删除均已覆盖） | 满足（常规规则） |
| 包含范围/排除范围按章节标题正则判断；停用规则跳过 | `scope_matches(rule, &chapter.title)`；`i_rule_application::scope_and_exclude_scope_match_chapter_title_and_disabled_rules_are_ignored` 通过 | 首次打开满足；**刷新/重试当前章时章节对象标题已被过滤，作用域重判错误 → GAP-030** |
| 保存时校验正则/包含范围/排除范围可编译；运行期历史坏正则跳过 | `DefaultRuleRepository::save_replace_rule` → `validate_replace_patterns`；`h_rules::invalid_rules_are_rejected_without_persisting`、`i_rule_application::invalid_regex_is_skipped_without_breaking_reading` 通过 | 满足；但历史/外部空 `pattern` 运行期无保护 → GAP-032 |
| 原始正文缓存不改写；规则变更后重新打开按当前规则重算 | 过滤发生在 `LoadChapter::execute` 读取 `content.load_content` 之后的内存副本；`i_rule_application` 覆盖缓存先写原文再改规则重开；`h_rules` 覆盖清缓存与备份 | 满足 |
| 过滤后字符长度变化时偏移按过滤后长度 clamp，进度以 `chapter_id` 保存 | `LoadChapter::execute` 对过滤后 `content.char_len()` clamp；`save_progress` 保存当前偏移；探针确认过滤坐标落库 | 符合记录口径；规则变更后旧偏移可能漂移 → OBS-025（记录已声明 clamp，仅提示产品确认） |
| 读取规则失败不得吞异常（`XY-ENG-001 §7.3`） | `replace_filter.rs:30-35` `let Ok(rules) = … else { return 未过滤 }`，无日志/无状态/无错误返回 | **不满足** → GAP-033 |
| 阅读页可手动应用替换净化（最新整合原型阅读选项） | 原型 `ui-prototype-paper-ink-integrated-v1.html:6174-6180,6211-6214` 有「替换净化」行与 `purifyReaderChapter()`；当前 `ReaderPage.slint:909-915` 仅有换源/刷新/离线缓存/书签/重新分段/日志 | **缺失** → GAP-034 |
| 不改 schema/依赖；过滤范围限阅读标题/正文 | schema v11 无新增；`Cargo.lock` 未改；`XY-IMPL-011 §5` 明确不含搜索/发现/订阅 | 满足（C 边界） |

补充核对：迁移仍为 `0001`～`0011`、`LATEST_SCHEMA_VERSION=11`；无新增表/迁移；未改业务代码/UI/依赖。

## 2. 五层链路静态核查

1. **Model / 端口**：`crates/xy-reader-model/src/reader/ports/chapter_text_filter_port.rs`（19 行）定义 `ChapterTextFilterPort::filter_chapter(book, chapter, title, text) -> FilteredChapterText`；`FilteredChapterText { title, text }` 无失败结果通道（GAP-033 的结构原因）。`reader/mod.rs` 与 `ports/mod.rs` 重导出，无 DB/UI 依赖。
2. **UseCase**：`crates/xy-reader-app/src/reader/usecases/load_chapter.rs`（197 行）`execute` 先 `content.load_content(book, chapter)`，再调用 `text_filter.filter_chapter(book, chapter, &content.title, &content.text)`，随后用 `filtered.title` 构造 `display_chapter`（`display_chapter.title = filtered.title`）并替换 `content.title/text`，再 `clamp_offset` 与 `layout_with_script`。`reflow` 明确只对已加载（含过滤结果）内存正文重排、不重复过滤（`reflow_loaded` 用于设置/视口变化，无重复过滤问题）。
   - `features/reader/feature.rs:522-525` `begin_retry_current` 取 `self.chapter.clone()`（首次加载成功后为**已过滤标题的 `display_chapter`**）再 `make_chapter_task` 重走 `LoadChapter::execute`；`filter_chapter` 的 `scope_matches` 使用这个已过滤的 `chapter.title`，导致第二次刷新/重试时作用域规则被错误跳过/误用（GAP-030，探针 `first_open text="Z"` → `retry_current text="X"`）。
3. **Data / Store**：`crates/xy-reader-store/src/reader/replace_filter.rs`（108 行）`ReplaceRuleTextFilter` 调 `RuleStore::list_rules(RuleKind::Replace)`，读取失败静默返回原文（GAP-033）；`apply_replace_rules` 对启用规则逐条按 `scope_matches` 检查、正则编译一次后用于标题/正文，历史坏正则 `continue`；字面量与正则均未判空模式（GAP-032）。`source/repository/rule_repository.rs` `validate_replace_patterns` 校验新保存规则的正则/范围，保存校验不拦历史/外部直写（测试与探针通过 `host.store()` 写历史数据绕开）。`database/stores/rule_store.rs`（335 行）`list_rules(Replace)` SQL 为 `ORDER BY sort_order ASC, updated_at DESC, name ASC`（GAP-031 的根因：`set_rule_enabled` 更新 `updated_at`，编辑保存也更新 `updated_at`）。
4. **Host / 装配**：`crates/xy-reader-app/src/assemble.rs:63,115` `HostParts.text_filter` 通过 `LoadChapter::new(p.content, p.layout.clone()).with_text_filter(p.text_filter)` 注入；生产 `apps/reader-desktop/src/composition/bootstrap.rs:246-247,293` 用 `ReplaceRuleTextFilter::new(rule_store.clone())`，测试装配 `crates/xy-reader-app/src/test_support/bootstrap.rs:386-387,433` 同路径，确认桌面真实阅读与集成测试均走同一过滤链路。
5. **Binder / UI**：`apps/reader-desktop/ui/pages/ReaderPage.slint`（1489 行）三点菜单区域 `:909-915` 为「换源/刷新/离线缓存/添加或移除书签/重新分段（暂未提供）/日志」，无「替换净化」项；`apps/reader-desktop/src/bindings/reader.rs:1925-1997` `on_refresh_current_chapter` 调 `begin_retry_current()`（即 GAP-030 路径），成功后保存进度并 toast「已刷新当前章并保留当前进度」。全仓库搜索 `净化/purify/重新净化` 仅命中维护页入口、规则编辑文案与注释，无阅读页手动净化回调/UI；截至当前无 `ReaderUi.purify-current-chapter` 类投影。
   - 规则修改后的生效方式：`ReplaceRuleTextFilter` 每次 `LoadChapter::execute` 重新 `list_rules`，因此退出重开章节/书籍可生效；当前已加载章节不会自动重净，也没有原型的手动「替换净化」动作；`刷新`可重走加载但会触发 GAP-030。

## 3. 验证与证据（全部真实执行）

证据目录：`docs/test/evidence/ui-backend-audit-20261227/host-a/`

| 检查 | 命令/对象 | 真实结果 | 日志 |
|---|---|---|---|
| 替换规则应用集成 | `cargo test -p xy-reader-app --test i_rule_application --offline -j 1` | **4 passed / 0 failed**（字面量/正则/删除/标题、顺序与缓存即时生效、坏正则跳过、包含/排除范围与停用） | `vs10_i_rule_application.txt` |
| 规则管理回归 | `cargo test -p xy-reader-app --test h_rules --offline -j 1` | **3 passed / 0 failed** | `vs10_h_rules.txt` |
| App 层单测 | `cargo test -p xy-reader-app --lib --offline -j 1` | **30 passed / 0 failed** | `vs10_app_lib.txt` |
| 临时只读探针 | 临时 `vs10_probe.rs`（已删源码，仅留日志） | **1 passed / 0 failed**；实测空模式膨胀、捕获组、启停顺序漂移、进度偏移、刷新重试作用域 | `vs10_probe.txt` |
| 格式 | 根 workspace `cargo fmt --check`；`apps/reader-desktop` 同命令 | 均 exit 0 | `vs10_format_and_gates.txt` |
| UI 门禁 | `python3 tools/ui_gate.py` | `app.slint=742 行；errors=0 warnings=0` | 同上 |
| 引擎门禁 | `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']`，errors=0 warnings=0 | 同上 |
| Schema | 迁移目录 + `LATEST_SCHEMA_VERSION` | `0001`～`0011`，`LATEST_SCHEMA_VERSION=11`，无 `0012+` | 同上 |

探针关键实测（原文摘录，非推测）：

- `first_open title=Some("第1章 保留") text="Z"`
- `retry_current ok=true title=Some("第1章 保留") text="X"`（同一章节、同一规则集，首次打开正文被替换为 `Z`，刷新/重试后作用域失效退回 `X`）
- `order_before names=["乙变丙", "甲变乙"] text="乙丙"`
- `order_mid_disabled names=["甲变乙", "乙变丙"]`
- `order_after names=["甲变乙", "乙变丙"] enabled=[("甲变乙", true), ("乙变丙", true)] text="丙丙"`（停用「甲变乙」再启用后启用集合仍为两条，但生效顺序从 `乙变丙→甲变乙` 变为 `甲变乙→乙变丙`，正文 `乙丙` 变 `丙丙`）
- `empty_literal_text="X甲X乙X" chars=5`（原文「甲乙」2 字，历史/外部空字面量 rule 经 `store().save_replace_rule` 直写后膨胀到 5 字）
- `literal_and_empty_regex_text="YXYAYXYBYXY"`（空正则与空字面量共同作用，边界插入 `Y`/`X`）
- `capture_text="[123]结束"`（`编号(\d+)` → `[$1]` 捕获替换通过）
- `filtered offset=4 char_at_offset='B' text="AAAABBBB"`；`after_disable resume offset=4 char_at_offset='A' text="广告AAAABBBB"`（规则删除「广告」后保存过滤坐标偏移 4，停用规则重开仍按 raw 偏移 4 落到「A」而非「B」；符合记录“过滤后坐标 clamp”口径但存在续读漂移 → OBS-025）

条件与限制：测试编译输出 `tests/support` 的 `dead_code` warning（未用辅助方法 `fail`/`fetches`），不影响结果；未跑全 workspace 全量（主机 A 4 GiB 资源按前序口径只跑定向回归与门禁）；未构建当前基线桌面壳真实 UI（主机 A 只读轻量，无当前桌面构建产物；现有旧构建仅为 2026-12-26 旧壳，不当作当前基线 UI 证据）；Android NDK、私有 fixture 语料、托管 CI 未执行，不声称通过；无真实外网源依赖（替换执行器不触网）。

## 4. 缺口（GAP）

> 编号续既有：上一片 VS-09 到 `GAP-029`、`OBS-023`。`XY-AUDIT-001`（旧审计）10-1/10-2/10-3 分别对应当前登记 GAP-033/GAP-032/OBS-026，均已独立复核确认。

| 编号 | 级别/类别 | 位置 | 问题与证据 | 修复方向 |
|---|---|---|---|---|
| **GAP-030** | P2 / D+B（应用行为，主路径刷新/重试） | `crates/xy-reader-app/src/features/reader/feature.rs:522-525` `begin_retry_current`；`reader/usecases/load_chapter.rs:114-122`；`store/src/reader/replace_filter.rs:56,90-104` | 首次打开时 `LoadChapter` 用原目录章节的 `chapter.title` 评估包含/排除作用域，并把 `display_chapter.title` 改为过滤后标题存回 `ReaderFeature.chapter`；用户点「刷新」或调用 `retry_current` 时 `begin_retry_current` 复用这个已过滤的 `chapter`，`filter_chapter` 的 `scope_matches` 用过滤后标题重判，导致作用域规则失效（首次 `text="Z"`，刷新后 `text="X"`，标题仍 `"第1章 保留"`）。直接违背 `XY-IMPL-011 §3`「包含/排除范围按章节标题判断」与「改规则重开按当前规则重算」的可重复性。 | 过滤前保留原始章节对象/原始标题（例如 `ReaderChapterTask` 或 `ReaderFeature` 保留 catalog `Chapter` 作为过滤输入；`display_chapter` 仅作展示投影）；`retry_current`/刷新用原始 `chapter` 传给 `LoadChapter`，作用域始终基于原章标题；补集成测试覆盖「标题净化改变标题 + 作用域规则」首次/刷新/重试结果一致。 |
| **GAP-031** | P2 / D+B（规则生效顺序不稳定） | `crates/xy-reader-store/src/database/stores/rule_store.rs:83-87` `list_rules(Replace)`、`:305-317` `set_rule_enabled`、`:121-149` 更新；`apps/reader-desktop/src/bindings/rule.rs:74-99` 默认排序 `0` | 替换规则列表/执行 SQL 次级排序为 `updated_at DESC`，而默认/新建排序均为 `0`，启停与编辑都会刷新 `updated_at`。探针实测：同 `sort_order=0` 的「甲变乙」「乙变丙」初始执行 `乙丙`；仅停用再启用「甲变乙」后两条仍启用，但顺序变为「甲变乙→乙变丙」，正文变 `丙丙`。同一启用规则集仅因一次开关动作输出不同，用户无法从列表/文案获知顺序已变，链式净化结果不可预测。`XY-IMPL-011` 记录了该 tie-break 但未覆盖此副作用。 | 确定稳定次级排序：建议 `sort_order ASC, created_at ASC, id ASC`（或只保留 `sort_order ASC, name ASC`，与产品确认），不要用可变的 `updated_at` 决定执行顺序；列表与执行共用同一稳定排序；启停仅改 `is_enabled`，编辑保存不改变生效次序（除非用户改 `sort_order`）；补「同 sort_order 启停/编辑后输出不变」测试；规则页原型若展示自定义顺序需同步文案/控制。 |
| **GAP-032** | P2 / B+D（历史/外部数据防护） | `crates/xy-reader-store/src/reader/replace_filter.rs:59-81`；`migrations/0008_create_rules.sql` `replace_rules.pattern` 无 CHECK；`save_rule.rs` 仅新写入 `trim().is_empty()` 拒绝 | 保存校验拦新写入的空 pattern，但数据库无 CHECK、备份恢复/历史/外部直写可含空 pattern；运行期字面量 `str::replace("", repl)` 在每个字符边界插入替换串（探针 `"甲乙"`→`"X甲X乙X"` 5 chars），空正则 `Regex::new("")` 同样导致膨胀（探针 `"YXYAYXYBYXY"`）。可造成正文长度/分页/内存异常膨胀且无跳过/报错（旧审计 10-2 已指出，本轮实测确认）。 | `apply_replace_rules` 对 `pattern.is_empty()`（或字面量 `trim` 后为空需区分合法空白字面量语义）明确跳过并返回可观测告警；正则空模式优先按无效规则跳过；必要时备份恢复校验/规则导入清洗并补迁移 CHECK（若改 schema 须按规范另立计划/不得本轮擅改）；补历史空模式不膨胀测试。 |
| **GAP-033** | P2 / D+E（错误吞没/可观测性） | `crates/xy-reader-model/src/reader/ports/chapter_text_filter_port.rs` 返回非 `Result`；`replace_filter.rs:30-35` | `filter_chapter` 读取规则表失败时 `let Ok(rules) = … else { return 未过滤正文 }` 静默降级：无日志、无状态、无 UI 提示，用户以为规则生效但正文实际未净化；违反 `XY-ENG-001 §7.3`「禁止空 catch、吞异常、只打日志继续执行」与技术异常到端口错误的翻译要求（旧审计 10-1 已指出，本轮复核确认当前代码未改）。 | 端口返回 `Result<FilteredChapterText, FilterError>` 或在 `FilteredChapterText` 增加 `warnings`；`LoadChapter` 对过滤失败选择明确策略（保留章节可读同时输出结构化告警/状态），UI 阅读页可提示「替换净化未生效」且不阻断阅读；结构化日志含规则类型/错误类别不含正文/隐私；补失败注入测试。 |
| **GAP-034** | P2 / D+UI（偏离最新整合原型） | `apps/reader-desktop/ui/pages/ReaderPage.slint:909-915` 阅读菜单；`docs/design/ui-prototype-paper-ink-integrated-v1.html:6174-6180,6211-6214`；`bindings/reader.rs` 无净化回调 | 最新整合原型「阅读选项」列出 7 项，其中「替换净化」副标题「应用 2 条已启用净化规则，过滤广告与乱码」，点击执行 `purifyReaderChapter()` 并 toast「已应用 2 条替换净化规则，正文已重新净化」；当前阅读页 `ReaderPage` 三点菜单 6 项无「替换净化」，无对应 `ReaderUi` 属性/回调或后端手动重净用例。当前仅在新加载章节自动过滤；用户在规则页修改/删改规则后，已加载章节保持旧净化文本，无手动重净入口（只能退出重开或「刷新」，而「刷新」会触发 GAP-030）。`XY-IMPL-011 §1` 仅声明规则管理后重新打开生效，未覆盖最新原型的阅读内手动净化入口。 | 按最新整合原型在阅读菜单/阅读选项增加「替换净化」项：显示真实启用条数（不得写死原型 2 条）、调用新的手动重净用例（从原文内容重新执行当前启用规则并重排，保留当前章节/偏移按规则 clamp，成功 toast 使用真实应用条数「已应用 N 条替换净化规则，正文已重新净化」，0 条/失败给诚实提示）；补 `ReaderUi` 回调绑定与 Feature/集成测试；1280×800 与 720×520 真实 UI 截图；其余原型动作（分享/全屏/书内搜索）归属另片/另项核对，不在本片扩改。 |

## 5. 观察项（OBS）与边界（C）

- **OBS-025（续读坐标口径，产品确认）**：进度保存的是「过滤后正文」字符偏移（`LoadChapter::execute` 对过滤后 `content.char_len()` clamp，`save_progress` 直接存 `reader.offset`），而原始缓存是未过滤原文。探针：原文 `广告AAAABBBB` 应用「删除广告」后过滤文本 `AAAABBBB`，偏移 4 指向 `B`；停用规则重开时偏移 4 指向原文 `A`。`XY-IMPL-011 §3` 已声明按过滤后长度 clamp，本片不按缺陷重复登记；建议产品确认是否接受「规则变更后位置可能偏移」，或后续规划「原文章节锚点/过滤映射」方案并写入 `XY-SPEC` 契约。
- **OBS-026（性能，旧审计 10-3）**：`ReplaceRuleTextFilter` 每次章节加载都对每条启用规则重新 `Regex::new`（主表达式 + 包含范围 + 排除范围最多 3 次编译），无进程内缓存/按规则指纹复用；`i_rule_application` 功能通过但长章节 + 多规则场景存在可避免开销。建议后续按规则 `id + updated_at` 或内容哈希缓存已编译正则（注意不改变 GAP-031 顺序语义），并设缓存上限。
- **OBS-022（沿用 VS-09 登记）**：`timeout_ms` 在模型/表单/校验/存储均存在，但 `ReplaceRuleTextFilter` 未消费；Rust `regex` 线性时间；是否移除展示或接入超时预算待产品确认，不重复编号。
- **C 边界**：`XY-IMPL-011 §5` 明确替换净化只作用于阅读章节标题与正文，不含书源搜索/发现字段与订阅文章；TXT 目录规则应用归 VS-13，词典规则应用归 VS-21；Legado 替换规则导入导出、规则调试/正则测试器、高亮标签、规则订阅不在本片；`XY-IMPL-011` 写于旧壳阶段，路径已映射到当前 `crates/xy-reader-*` / `apps/reader-desktop`，不因旧路径记缺陷；最新整合原型「阅读选项」中的分享/全屏/书内搜索等其它项不归 VS-10 本片，仅将「替换净化」登记 GAP-034；无 schema/依赖改动，未碰暂停项 OBS-003/OBS-004②/GAP-004 及 GAP-012（已移交 VS-16）。
- **文档漂移提示**：`XY-IMPL-011 §2` 表仍写 `apps/reader-slice`/`bootstrap.rs`（历史路径），当前实现已随 M5-6 迁移到 `apps/reader-desktop`；本片仅记录不改历史实现记录，建议后续文档同步批次加迁移注记。

## 6. UI 与原型对照摘要（本片相关）

- 最新整合原型（`docs/design/ui-prototype-paper-ink-integrated-v1.html`）「阅读选项」弹层：`刷新当前章 / 换源 / 缓存与下载 / 书内搜索 / 分享当前章 / 全屏阅读 / 替换净化`，关闭按钮 + 阅读设置按钮（`:6170-6181`）；「替换净化」行 `:6180`，动作 `purifyReaderChapter()` `:6211-6214`。
- 当前 `ReaderPage.slint` 阅读菜单（`:878-917` 区域）：标题「阅读菜单」+「换源 / 刷新 / 离线缓存 / 添加或移除书签 / 重新分段（暂未提供） / 日志」；后端 `on_refresh_current_chapter` 为当前唯一重载当前章入口，且走 `begin_retry_current`（GAP-030）。
- 规则页与替换字段 UI 差异（GAP-028/029）已在 VS-09 登记，不重复；本片仅确认规则编辑保存成功后无阅读页即时刷新/手动净化入口（GAP-034）。
- 本片主机 A 未构建当前基线桌面壳、未取得当前基线真实 UI 截图；以上为当前源码 + 最新整合原型静态对照，最终以主机 B 当前基线 1280×800 / 720×520 真实 UI 复核为准。

## 7. 主机 B 可转发提示词（VS-10 只读复核）

> 状态：主机 B 当前仍不可用，恢复后转发以下提示词即可；不要修改业务代码/UI/schema/依赖。

```text
请基于主机 A 已推送的 `origin/task/vs10-audit-a` 新建独立工作树与分支 `task/vs10-audit-b`（若远端存在同名分支先确认，禁止 force push/改写历史/推 main）。这是 XY-PLAN-017 阶段 2 的 VS-10「替换净化应用」只读复核任务，禁止修改业务代码、UI、schema、迁移或依赖，只允许在 `docs/test/evidence/ui-backend-audit-20261227/` 下新增 `remote-vs10-b.md` 与 `remote-vs10-b*` 证据文件，并提交推送 `task/vs10-audit-b`。

请先读：`docs/test/evidence/ui-backend-audit-20261227/12_vs10_audit.md`（主机 A 初检报告）、`01_slice_audit_matrix.md`、`02_ui_delta_matrix.md`、`03_gap_register.md`、`04_evidence_index.md`、`docs/plan/XY-PLAN-017*`、`docs/engineering/XY-IMPL-011*`、`XY-IMPL-010*`、`XY-ENG-001 §7.3`、`XY-ARCH-005/007/008/009`、`XY-SPEC-006 replace_rules`、`XY-SPEC-007`、`docs/design/XY-DESIGN-004/005/006*` 与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` 的阅读选项/替换净化段落。遵守只读排查：不改业务代码/UI/schema/依赖/迁移，不碰 OBS-003/OBS-004②/GAP-004 暂停项与 GAP-012（已移交 VS-16）。

复核目标：
1. 静态核对 `chapter_text_filter_port.rs`、`load_chapter.rs`、`replace_filter.rs`、`assemble.rs`、`bootstrap.rs`、`features/reader/feature.rs`、`bindings/reader.rs`、`ReaderPage.slint`、`rule_store.rs`、`rule_repository.rs`，确认主机 A 链路描述、行号与过滤注入路径（生产/测试装配同路）。
2. 在当前基线构建的桌面壳真实 UI（1280×800 宽屏与 720×520 窄屏）中复核：
   - 新建两条替换净化规则（字面量删除/正则捕获 `$1`/标题或正文范围）后打开一本书，确认正文与标题净化生效、原始章节缓存未被改写、重启保持；停用/删除/修改规则后重新打开章节确认即时重算；清缓存后重算仍正确；
   - GAP-030：构造「标题净化规则（如 `^第一章`→`第1章`）」+「包含范围 `第一章` 的正文净化规则」，首次打开观察正文被净化（预期 `Z`），点阅读菜单「刷新」（或触发重试当前章）后观察正文退回未净化（`X`）、标题仍为 `第1章`；确认当前基线真实 UI 是否复现，截图留证；
   - GAP-031：创建同 `sort_order=0` 的链式规则（如 `甲→乙`、`乙→丙`），观察列表顺序与打开正文（预期初始 `乙丙`）；仅停用再启用其中一条后重开，确认启用条数不变但输出可能变 `丙丙`/顺序改变；截图/日志留证；
   - GAP-032：若可在隔离数据目录通过备份恢复/外部写入构造历史空字面量或空正则规则（不修改生产代码），确认打开章节是否出现正文边界插入膨胀；若无法在不改代码前提下构造，如实说明仅静态/探针确认并记录；
   - GAP-033：尝试静态确认规则读取失败静默降级路径（无日志/无状态/无 UI 提示），真实 UI 不强行注入故障，可用探针/代码证据；检查阅读页是否在规则未生效时给出任何提示；
   - GAP-034：打开阅读页右上 ⋮ 菜单，对照最新整合原型「阅读选项」核对是否有「替换净化」入口及启用条数/手动重净/真实 toast（预期当前缺失）；记录 1280×800 与 720×520 菜单截图；另核对原型其它项与当前差异仅做记录不扩判；
   - OBS-025：应用删除类规则后保存进度（如原文 `广告AAAABBBB` 定位过滤后偏移 4 字符 `B`），停用规则重开确认续读落到原文偏移 4 字符 `A`（续读漂移），截图/DB 留证；OBS-022：规则编辑保存超时字段后确认执行无超时计时（静态即可）。
3. 复跑定向验证（4 GiB/单线程约束可用 `--offline -j 1`，记录真实数字）：`cargo test -p xy-reader-app --test i_rule_application --offline -j 1`、`--test h_rules --offline -j 1`、`cargo test -p xy-reader-app --lib --offline -j 1`、`python3 tools/ui_gate.py`、`python3 tools/engine_gate.py`、`cargo fmt --check`（必要时在桌面壳目录追加同命令）；受限未执行项如实写明，不得把旧构建截图当当前基线证据。
4. 若发现新问题按 GAP-035+ / OBS-027+ 续编号，并同步更新报告、01/02/03/04（仅新增/更新 VS-10 复核结论，不改写主机 A 证据）；交付 `remote-vs10-b.md` 含：环境与时间、构建/启动方式、测试真实结果表、每条 GAP/OBS 的验证结论（确认/否定/需补充）、真实 UI 截图清单与观察、新增问题、受限未执行项、提交哈希与推送分支。完成后把分支与证据路径回报给用户/主机 A。
```

## 8. 本轮文档同步

- 新增：`12_vs10_audit.md`、`host-a/vs10_probe.txt`、`vs10_i_rule_application.txt`、`vs10_h_rules.txt`、`vs10_app_lib.txt`、`vs10_format_and_gates.txt`。
- 同步：`01_slice_audit_matrix.md`（VS-10 状态、§3.9、§13）、`02_ui_delta_matrix.md`（§1.8、§14）、`03_gap_register.md`（GAP-030～034、OBS-025～026）、`04_evidence_index.md`（§19）、`docs/plan/XY-PLAN-017*`（切片表、§8.6、状态/基线/changelog）、`README.md`、`00-项目文档总索引.md`（v5.03）、`docs/guide/XY-OVERVIEW-001*`（补记 24）。
- 未改：生产代码、UI、迁移/schema、依赖、`Cargo.lock`。
## 9. 单轨轻量复核（2026-12-28，当前审计链 `task/stage3-audit-a @ ef4a702`）

- 背景：按 `XY-PLAN-017 §6` 单轨策略，不再等待 `task/vs10-audit-b` 双轨复核；当前 4 GiB 主机在最新审计链做静态/源码/轻量自动化复核，真实 UI 与桌面壳/根全量进待大内存集中补证清单。
- 基线/范围：`task/stage3-audit-a @ ef4a702`；仅改审计文档/证据，不改业务代码/UI/schema/依赖。核对 `XY-IMPL-011`、`XY-ENG-001 §7.3`、`XY-ARCH-005/007/008/009`、`XY-SPEC-006 replace_rules`、`XY-SPEC-007`、`XY-DESIGN-004/005/006` 与最新整合原型阅读选项/替换净化段落。
- 轻量自动化（日志 `host-a/vs10_single_tests.txt`）：`i_rule_application` **4/0**；`h_rules` **3/0**；`xy-reader-app --lib` **30/0**（均 0 failed / 0 ignored）。
- 门禁/静态（日志 `host-a/vs10_single_fmt_gates.txt`）：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（0001～0011，无 0012+）。
- 当前源码复核（日志 `host-a/vs10_single_source_checks.txt`）：
  - **GAP-030 仍存在**：`begin_retry_current`（`features/reader/feature.rs:522-526`）仍 `self.chapter.clone()` 复用已过滤标题的 `display_chapter`；`load_chapter.rs:121-122` 仍以 `filtered.title` 覆盖 `display_chapter.title`；`replace_filter.rs:90-104` `scope_matches` 仍按传入 `chapter.title` 重判，刷新/重试作用域仍可能失效。
  - **GAP-031 仍存在**：`rule_store.rs:86/96` 替换/TXT 列表排序仍 `ORDER BY sort_order ASC, updated_at DESC, name ASC`；`set_rule_enabled`（`:316`）仍更新 `updated_at`，同 `sort_order` 启停/编辑仍会改变执行顺序。
  - **GAP-032 仍存在**：`replace_filter.rs:59-81` 仍无空 `pattern` 防护；字面量 `str::replace("", repl)` 与空正则仍会在字符边界插入替换串导致膨胀。
  - **GAP-033 仍存在**：`ChapterTextFilterPort::filter_chapter` 仍返回非 `Result` 的 `FilteredChapterText`；`replace_filter.rs:30-35` 读取规则失败仍 `let Ok(rules) = … else { return 原文 }`，无日志/状态/UI 提示。
  - **GAP-034 仍存在**：`ReaderPage.slint` 三点菜单仍为 6 项（换源/刷新/离线缓存/书签/重新分段/日志），无「替换净化」；`apps/reader-desktop/src`、`ReaderPage.slint`、`features/reader`、`reader` 下无 `purify`/手动重净回调或 `ReaderUi` 投影。
  - **OBS-025 仍存在**：`load_chapter.rs` 仍对过滤后 `content.char_len()` clamp 并保存过滤后偏移，原缓存未过滤，规则变更后续读偏移可能漂移。
  - **OBS-026 仍存在**：`replace_filter.rs` 每次加载仍对每条规则 `Regex::new` 重编译（主表达式/范围/排除），无缓存/指纹失效。
  - **OBS-022 仍存在（沿用 VS-09）**：`timeout_ms` 仍未在 `xy-reader-store/src/reader`、`xy-reader-app/src/reader` 消费。
- 结论：无新增 GAP/OBS，后续新编号仍自 **GAP-085 / OBS-052** 起；GAP-030～034 与 OBS-025/026 状态不变（待用户确认修复批次）；**VS-10 单轨轻量复核完成，暂不判 A**，真实 UI 待大内存集中补证。
- 待大内存补证清单（VS-10）：桌面壳构建/测试、根全量、Xvfb+openbox 1280×800/960×700/720×520 真实 UI——新建替换规则后章节标题/正文净化与缓存原文不变、停用/删除/改规则重开重算、清缓存重算、标题净化+包含范围规则首次打开与点「刷新」复现 GAP-030、同 `sort_order` 链式规则启停顺序漂移、历史空模式膨胀（隔离数据目录构造）、阅读页 ⋮ 菜单缺少「替换净化」入口对照最新原型、OBS-025 过滤后偏移续读漂移、窄屏/深色布局、DB 快照。
