# 22 阶段 3：UI 改造增量专项追溯（主机 A 只读初检）

- 审计基线：`task/vs21-audit-a @ 01472e3`（含 VS-06 主机 B 复核 GAP-080～082 与 VS-21 初检文档；未改 `main`）
- 审计分支/工作树：`task/stage3-audit-a` / `/home/user/Doubao/chats/38461405970773506-vs21-audit-a-20261228`
- 审计方式：只读静态追溯 + 轻量门禁（主机 A 2 vCPU / 3.9 GiB，未跑桌面壳构建/全量测试/真实 UI）；仅新增/修改审计文档、证据，**未改业务代码/UI/schema/依赖**
- 依据文档：`XY-PLAN-017`（阶段 3：UI 改造增量专项追溯）、`XY-PLAN-016`（Phase 0–7）、`XY-IMPL-041`（页面数据边界）、`XY-IMPL-050`（Phase 6A 阅读设置子页）、`XY-IMPL-051`（Phase 6B 搜索/缓存/日志浮层）、`XY-IMPL-052`（Phase 7 回归与 §5 边界）、`XY-IMPL-053`（滚动模式）、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006 §1.4/§4.7/§4.8`、`XY-SPEC-003 v1.5 §2.13.4`、`XY-SPEC-004`、`XY-SPEC-007 v2.0/v2.1`、`XY-ENG-001/002`、最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`
- 编号：避让已登记 GAP-077～082 / OBS-045～048；本阶段新增 **GAP-083～084 / OBS-049～051**；后续主机 B（阶段 3 复核或切片复核）新问题统一自 **GAP-085 / OBS-052** 起。

## 1. 结论摘要

**阶段 3 核心增量（Phase 6A/6B/7）主链路静态成立，暂不判定整体 A，登记 2 个 P2 缺口与 3 组观察项，交主机 B 真实 UI/慢章与异常路径复核。**

- 通过：Phase 6A 设置子页、Phase 6B 搜索/缓存/日志浮层、Phase 7 滚动模式均已真实接线，无新增 Route/global/表/迁移（schema v11）；`ReaderPage` 等页面层 0 处直读 `*Ui` global，数据由 `routes/*` 装配层注入（`app.slint=742`，`ReaderPage=1489`，搜索/日志/缓存/设置组件 388/256/335/625 行）；三浮层均登记 `Overlay`（`ReaderSearch/ReaderLog/ReaderCache` priority 1）并写入 `XY-ARCH-008`/`XY-SPEC-003 v1.5 §2.13.4`；面板有 `TouchArea` 拦截（与 GAP-077 词典浮层形成对比）；`ui_gate`/`engine_gate`/根与桌面壳 fmt 全绿。
- **GAP-083（D+E，P2，源码确认，待 host-b 复现）**：阅读页阶段 3 相关失败路径仍直出 `ReadingError` Display / `last_error` 原始文本：搜索跳转失败写 `跳转搜索结果失败：{error}`（`reader_open_error` 取 `last_error` 且未做安全映射）、刷新当前章失败把原 `error` 同时写入日志与全局错误条（`刷新当前章失败：{error}`）、刷新成功后保存进度失败写 `保存阅读进度失败：{error}`（`reader.rs` 6 处，含 555/630/1163/1336/1554/1973），以及日志中缓存清理失败使用原始 `message`；`ReadingError::user_message()` 仅对 `SourceFailed` 映射，其余返回 `to_string()`，因此会向用户暴露 `chapter content unavailable:`/`storage error:`/`invalid input:` 等英文前缀及内部细节；与 GAP-016/019/024/079 同族。
- **GAP-084（D+UI，P2，源码确认，待 host-b 真实 UI）**：搜索浮层空态/未加载/纯空白输入状态混淆。`ReaderSearchSheet.has-query = query != ""`，而 Binder `run_reader_search` 对 query 做 `trim()`：输入纯空格时 count_text 为空但 has-query=true、results 为空，于是显示「没有找到匹配内容」+「换一个关键词试试」；当当前章正文未加载时 Binder 置 count_text「当前章节正文尚未加载，暂无法搜索。」且 results 为空，浮层同时再显示「没有找到匹配内容」空态，自相矛盾。另空态主文案实现为「没有找到匹配内容」，`XY-DESIGN-006 §1.4` 规定「没有找到相关内容」。
- **OBS-049（P3，性能观察，待 host-b 长章实测）**：搜索 `<input>.edited` 每次击键都同步调用 `on_reader_search_requested → run_reader_search → find_text_hits`；`find_text_hits` 将整章转成 `Vec<char>` 并对每个位置逐字符 `to_lowercase()` 比对，复杂度约 O(章长×关键词长)，在 UI 线程执行、无防抖/代次/上限；普通章节应无感，超长章+IME 连续输入可能掉帧，建议后续防抖/后台或长度上限，不在本轮定性为行为缺口。
- **OBS-050（P3，文档/原型口径滞后，建议随阶段 3 文档收口）**：① 最新整合原型存在两套日志实现：旧模态行 `ui-prototype-paper-ink-integrated-v1.html:5827` 写「最多保留最近 80 条」、阅读浮层 `irLogEntries` `:7544` `slice(0,20)`；`XY-DESIGN-006 §1.4` 与实现/`XY-IMPL-051 §6` 为 30 条，`XY-IMPL-051 §6` 只记「原型 20 条」未提旧模态 80 条，原型两处也需统一清理；② `XY-IMPL-050` 仍写「上下滚动为弱化项/toast 待 Phase 7」，未像 `XY-IMPL-052 §5` 那样加后续状态注记，读者易误判当前滚动模式未实现；③ 本阶段已更新 `02_ui_delta_matrix` 阶段 3 待复核行，其他实现记录保持原文。
- **OBS-051（P3，VS-21 OBS-048 事实更正，跨任务仍成立）**：`AsyncTasks::spawn` 在作业队列满（256）时**不是直接返回 false**，而是溢出到一次性 OS 线程 `xy-ui-task-overflow` 并返回 `spawn().is_ok()`；仅一次性线程创建失败、线程池已关闭（Disconnected）或工作线程 `results.send(callback)` 失败时回调会丢失。调用方统一忽略 `spawn` bool（词典、导入、缓存、诊断等）仍成立，但 OBS-048 原文「队列满返回 false 不执行/队列满永久 loading」应更正为「溢出线程创建失败/池关闭/结果回传失败时无错误态」。
- 通过项边界：代码/配置中未发现 Phase 6A/6B/7 生产写死演示数据（搜索/日志/缓存/设置均取真实 Host/Feature）；`app.slint` 742 ≤760；`ui_gate` 0/0；`engine_gate` v1.6 0/0；schema v11；`let _ =` 生产仅用于非关键/边界路径（`async_tasks` 线程 spawn/结果 send、`rule_bridge` weak 设置、`native_source/cache` 最佳努力 upsert、`reader_render` 预取缓存），已归 OBS-051 或 C 边界，未另立缺口。

## 2. 阶段 3 追溯范围与结果表

| 追溯对象 | 关键位置 | 结论 | 依据/说明 |
|---|---|---|---|
| Phase 0 基线/token/门禁 | `ui/theme.slint`、`tools/ui_gate.py`、`tools/engine_gate.py` | 通过 | `app.slint=742`；`ui_gate` errors=0 warnings=0；`engine_gate` v1.6 0/0；组件使用 `Theme.*` token；无新硬编码色/字号被门禁漏过 |
| Phase 1 根壳/首页/共享控件 | `ui/app.slint`、`ui/routes/*`、`ui/pages/*` | 通过（既有切片已覆盖） | 页面层直读 global 计数 0；装配只集中在 `routes/*.slint`；本轮未把旧切片问题重复编号 |
| Phase 6A 阅读设置子页 | `ReaderSettingsSheet.slint`、`ReaderLayoutSettings.slint`、`ReaderFontSettings.slint`、`ReaderScriptSettings.slint` | 主链路通过；文档注记滞后 OBS-050 | 设置子页真实回调到 `bindings/settings.rs`；对齐/页边距/自动翻页有「界面预览/未接真实翻页」诚实标注；恢复默认同时复位本地预览状态与真实设置；上下滚动已真实接线（`turn-mode-index == 2`）；`XY-IMPL-050` 仍记旧弱化/toast |
| Phase 6B 搜索浮层 | `ReaderSearchSheet.slint`、`bindings/reader.rs:924-1040,1685-1775` | 主链路通过；GAP-083/GAP-084/OBS-049 | 仅当前章真实正文匹配最多 6 条，页码来自真实 `ChapterLayout::page_for_offset`，点击结果走 `ReaderOpenTarget::Anchor`；范围/未接全书显式标注；面板 `TouchArea` 拦截、`focus-anchor` 可达 Esc；空白/未加载空态错误与同步逐键扫描见缺口/观察 |
| Phase 6B 日志浮层 | `ReaderLogSheet.slint`、`bindings/reader.rs:811-855` 及各 `record_reader_log` 调用 | 主链路通过；GAP-083/OBS-050 | 会话内倒序最多 30 条、不写库、不写死演示条目；清空按钮仅非空显示并清空+toast；行高 46px 含 34px 两行文本（长错误会被 elide）；刷新失败日志/缓存清理失败日志带原始错误 |
| Phase 6B 缓存浮层 | `ReaderCacheSheet.slint`、`bindings/reader.rs:864-920,1660-1695` | 既有 VS-18 结论沿用 | 复用 `CacheOverview` 章节汇总/当前章 `cached`/二次确认清理；GAP-068/069/071 已登记，不重复编号；面板 `TouchArea` 拦截与 toast 位置计算已检查 |
| Phase 6B 浮层栈/路由/焦点 | `shell/overlay.rs`、`README`、`XY-ARCH-008`、`XY-SPEC-003` | 通过 | `Overlay::ReaderSearch/ReaderLog/ReaderCache` priority 1；与 `Confirm(0)`、BookSwitch、Settings/Font、Dictionary、More、Toc 顺序一致；无新 Route/global/表；Esc/遮罩路径静态成立 |
| Phase 7 滚动模式 | `ReaderSettingsSheet.slint`、`bindings/reader.rs`、`XY-IMPL-053`、`XY-DESIGN-006 §1.3` | 通过（既有切片已覆盖） | 翻页子页上下滚动卡片真实可选并驱动后端；`ReaderPage` 滚动渲染/选区已由 VS-21 与既切片核验；无新增问题；仅文档注记 OBS-050 |
| 页面数据边界（XY-IMPL-041） | `ui/pages/*.slint`、`ui/routes/*.slint`、`app.slint` | 通过 | `grep` 页面目录直接 `*Ui.` 使用为 0；数据经 routes 注入，Binder 做投影/回调；阅读页新增属性均来自 Binder 投影，无页面直读 Feature/Host |
| 异步/取消/主线程阻塞（XY-ARCH-011） | `async_tasks.rs`、`bindings/reader.rs`、`reader_render.rs` | 边界通过；OBS-049/OBS-051 | 主要重 I/O 走 `AsyncTasks`/代次（既有 GAP-046/055/069/075/078 登记）；搜索逐键扫描为 OBS-049；`AsyncTasks` 溢出行为更正见 OBS-051；`ReaderRender` 预取 `let _ =` 属最佳努力不判缺口 |
| 错误安全文案（XY-ARCH-011 §1.2） | `bindings/reader.rs`、`crates/xy-reader-model/src/error.rs` | **不通过（GAP-083）** | `ReadingError::user_message()` 非 `SourceFailed` 返回 `to_string()`；reader 搜索跳转/刷新/保存进度/日志路径直接拼 `{error}`/原 `message` |
| 生产写死演示数据/伪造成功态 | `ReaderSearchSheet/ReaderLogSheet/ReaderCacheSheet/ReaderSettingsSheet` 及 Binder | 通过 | 搜索/日志/缓存均真实 Host/Feature 投影；预览项有明确「界面预览」说明；日志/缓存空态有真实说明；未发现演示条目写入 |
| 文档/最新原型一致性 | `XY-DESIGN-006`、`XY-IMPL-050/051/052/053`、整合原型 | 存在滞后（OBS-050） | 原型日志上限 80/20 两套；`XY-IMPL-050` 未加滚动模式后续注记；搜索空态文案与设计规范不一致（并入 GAP-084） |

## 3. 缺口与观察项

### GAP-083（D+E，P2，源码确认，待 host-b 真实 UI/异常路径复现）：阅读搜索/刷新/保存进度/日志失败直出原始错误前缀与内部细节

- **事实/位置**：
  - `apps/reader-desktop/src/bindings/reader.rs:740-748` `reader_open_error()` 取 `ReaderFeature::last_error()` 原字符串（缺省「打开书籍失败」），无安全映射；
  - `:1769` 搜索跳转失败：`window.set_error_text(format!("跳转搜索结果失败：{error}").into())`（`error` 来自 `open_reading_async` → `reader_open_error`）；
  - `:1995-2007` 刷新当前章失败：`last_error` 原字符串同时成为 `error_text` 与 `record_reader_log("刷新", format!("刷新当前章失败：{error}"))`；刷新后保存进度失败 `:1973` 写 `保存阅读进度失败：{error}`；
  - 其余保存进度失败路径 `:555/:630/:1163/:1336/:1554` 同样直接拼 `{error}`；
  - 缓存清理失败写日志的 `message` 来自 `MaintenanceFeature` 原始错误（GAP-016 已登记其含缓存 key/阶段/OS 错误，日志浮层再展示一次）；
  - `crates/xy-reader-model/src/error.rs:36-41` `ReadingError::user_message()` 仅 `SourceFailed` 映射，其余 `other.to_string()`：`ContentUnavailable → "chapter content unavailable: ..."`、`Storage → "storage error: ..."`、`InvalidInput → "invalid input: ..."`（VS-07 GAP-019/VS-06 GAP-016/VS-08 GAP-024/VS-21 GAP-079 已证同口径）。
- **影响**：用户可在搜索跳转失败横幅、刷新失败错误条、保存进度失败错误条、阅读日志行中看到英文前缀、SQLite/存储细节、路径或原始内部消息；阅读日志是会话历史，会被后续操作反复看到，暴露面比单次 toast 更持久；`LogRow` 消息区 34px `elide` 可能截断但不改变泄漏事实。违反 `XY-ARCH-011 §1.2`/安全中文错误同族口径。
- **修复方向（未实施）**：在 Binder/Feature 统一按动作语义映射安全中文（跳转搜索结果失败→「跳转搜索结果失败：章节暂不可用，请重试」；刷新当前章失败→「刷新当前章失败，请检查书源或网络后重试」；保存进度失败→「保存阅读进度失败，请稍后重试」；缓存清理失败沿用 GAP-016 映射），原始 `ReadingError` 仅 `eprintln!`/诊断日志；阅读日志仍记录用户可读摘要，不写原始 `Display`；`reader_open_error()` 统一输出安全文案或返回结构化错误；补单测覆盖 `ContentUnavailable/Storage/InvalidInput` 无英文前缀且日志条目无内部细节；注意与 GAP-016/019/024/079 共用映射避免重复实现。
- **验收最小集（host-b）**：构造刷新失败（断网/坏源/只读 DB）、搜索跳转失败（删除/损坏当前章缓存/正文不可读）、刷新成功后进度保存失败（只读 DB）、缓存清理失败（只读/占用文件），分别截图错误条/日志浮层；确认无 `storage error:`/`chapter content unavailable:`/`invalid input:`/路径/SQLite 细节，日志与错误条中文且一致；成功路径日志仍正常新增/清空。

### GAP-084（D+UI，P2，源码确认，待 host-b 真实 UI 复现）：搜索浮层空白输入/正文未加载误判「没有找到匹配内容」且与设计口径不符

- **事实/位置**：
  - `apps/reader-desktop/ui/components/ReaderSearchSheet.slint:126` `property <bool> has-query: root.query != "";`，`:348-375` 只要 `has-query && results.length == 0` 就渲染空态块：主文案「没有找到匹配内容」+「换一个关键词试试，例如『星阅』『章节』『阅读进度』。」；
  - `apps/reader-desktop/src/bindings/reader.rs:1003-1020` `run_reader_search` 先 `query.trim()`：trim 为空时返回 `(Vec::new(), String::new())`，但 `:1037-1043` 把原始 `query`（纯空格）写入 `reader_search_query` 并回填 `reader_search_query` 给输入框 → `has-query=true`、results 空、count_text 空 → 浮层显示「没有找到匹配内容」；
  - 正文 `reader.content()` 为 `None` 时返回 `(Vec::new(), "当前章节正文尚未加载，暂无法搜索。")`，同样满足 `has-query && results.length == 0`，因此同一屏同时出现「当前章节正文尚未加载，暂无法搜索。」与「没有找到匹配内容」两个矛盾状态；
  - `docs/design/XY-DESIGN-006_纸墨阅读界面设计规范_v1.0.md:131` 规定无结果空态主文案为「没有找到相关内容」，当前章未加载时显示「当前章节正文尚未加载，暂无法搜索。」；实现文案与状态分支均不符。
- **影响**：输入空格/纯空白即出现「没有找到匹配内容」和错误的换词建议；正文未加载（失败/切换瞬间）时错误告知“没找到”，用户无法区分“没匹配到”与“尚未可搜索”；空态文案与设计规范/截图验收不一致。
- **修复方向（未实施）**：区分三态——无有效关键词（`trim().is_empty()`：不显示结果/空态，可保持 chips 提示）、正文未加载（显示明确「当前章节正文尚未加载，暂无法搜索。」且不叠加空结果卡片）、有效关键词无命中（「没有找到相关内容」，措辞对齐 `XY-DESIGN-006 §1.4`）；`has-query` 改按 trimmed 非空或由 Binder 传显式 `search-status`（idle/empty/no-content/no-match/has-results）；`reader_search_query` 可保留原输入（体验偏好）但 UI 状态必须由有效词判定；补组件/投影单测或静态断言并在 host-b 三视口截图验证。
- **验收最小集（host-b）**：输入空格/多空格/Tab 后观察浮层不出现“没有找到匹配内容”；输入不存在词显示“没有找到相关内容”+计数；在正文未加载/加载失败时打开搜索确认只显示“当前章节正文尚未加载，暂无法搜索。”；搜索结果/跳转/重开保留查询回归正常。

### OBS-049（P3，性能观察，待 host-b 长章实测）：搜索逐字符同步全章扫描，无防抖/后台

- `ReaderSearchSheet.slint:252` `TextInput.edited` 每次内容变化都发出 `search-requested(text)`；`bindings/reader.rs:1717-1725` 直接同步 `run_reader_search`；`find_text_hits:924-949` 先把整章复制为 `Vec<char>`，再在每个索引对每个字符调用 `to_lowercase()` 与 `Iterator::eq`。复杂度约 O(章长×关键词长)，随输入实时在 UI 线程执行，无防抖、无异步/代次、无最大扫描长度；`build_search_snippet` 仅对前 6 条构造片段。
- 影响评估：常规 2k–10k 字章节单次扫描为毫秒级至十几毫秒，通常无感；超长章节（如 >50 万字）或 IME 连续组合输入时可能造成输入卡顿。建议后续按“防抖 120–200ms + 后台任务/代次 + 预计算小写或字符表”优化，不阻塞本轮只读审计；host-b 用 10 万/50 万字章节与连续输入测帧/耗时并记录，若明显卡顿再升级定级。
- 与 GAP-078/OBS-048 关系：搜索不在 `AsyncTasks` 池内，不占 4 worker，不会造成任务池饥饿；属主线程耗时观察。

### OBS-050（P3，文档/原型口径滞后，建议随阶段 3 文档收口）

1. 最新整合原型日志上限存在两套：旧模态 `ui-prototype-paper-ink-integrated-v1.html:5827` 提示「最多保留最近 80 条」，阅读浮层 `irLogEntries` `:7544` 只渲染 `slice(0,20)`；`XY-DESIGN-006 §1.4` 与实现/`XY-IMPL-051` 统一为 30 条，`XY-IMPL-051 §6` 只写「原型展示上限 20 条」，未涵盖旧模态 80 条；建议原型清理旧日志实现并注明以 `XY-DESIGN-006 §1.4` 30 条为准。
2. `XY-IMPL-050` §「翻页模式子页」/验收仍写「上下滚动为弱化项，点击 toast『上下滚动将在后续阶段提供』」，未加后续状态注记；`XY-IMPL-052 §5` 已加 `XY-IMPL-053` 后续说明，`XY-DESIGN-006` 头注已含补充 7；建议在 `XY-IMPL-050` 对应段补一行「后续状态（2026-12-27）：已由 XY-IMPL-053 实现并接入，本条为 Phase 6A 当时边界」。
3. `XY-IMPL-051 §6` 的已知边界已记录「打开后初始焦点在面板焦点锚点而非搜索输入框」、搜索仅当前章原文、日志 30 条不持久化，本轮确认与实现一致，属 C 边界不判缺口。

### OBS-051（P3，VS-21 OBS-048 事实更正，跨任务仍成立）

- `apps/reader-desktop/src/async_tasks.rs:21,85-96`：作业队列满（256）时 `TrySendError::Full(job)` 分支创建一次性线程 `xy-ui-task-overflow` 并执行 job，返回 `spawn(...).is_ok()`；不是队列满直接失败。`:92-95` 仅线程池 `Disconnected` 返回 false；`with_workers:42` 忽略 worker 线程创建失败；`:81` 忽略 `results.send(callback)` 失败；这些情况下发布方已投影 loading 且无回调，仍可能永久 loading/无错误。
- 更正：OBS-048 的“队列满（256）/关闭返回 false 不执行”应改为“池关闭/溢出线程创建失败/结果回传失败会静默丢失回调”；调用方忽略 `spawn` 返回值仍为系统性问题，建议 `XY-ARCH-011` 横切批次统一在 `false`/失败时回退可读错误或拒绝新任务并提示；`VS-21` 复核提示词与 `09_vs07_audit.md §7` 的编号避让同步更新为 GAP-085/OBS-052 起。
- 另：`native_source/cache.rs:88` `let _ = store.upsert_cache_entry(&entry)` 仅丢弃索引写失败（blob 已写），属缓存最佳努力路径，未发现用户可见错误，暂不另立编号；`reader_render.rs:283` 预取缓存丢弃渲染错误，仅影响下一次滚动冷启动，属性能边界。

### C 边界（不判缺口）

- 搜索仅当前章原文、最多显示 6 条、繁体转换开启时搜索当前显示繁体字可能不命中（`XY-IMPL-051 §6`/`XY-DESIGN-006 §1.4` 已登记）；日志仅会话内存 30 条不持久化；缓存仅章节汇总、无逐章明细/缓存全部章节；对齐/页边距/自动翻页仅本地预览且界面标注；上下滚动已真实实现，旧 `XY-IMPL-050` 记录仅作历史。
- 打开搜索浮层初始焦点在 `focus-anchor` 而非输入框（`XY-IMPL-051 §6` 已登记），保证菜单/底栏打开后 Esc 可立即关闭；本轮未重开设计口径。
- 仅审计文档/证据，未改业务代码/UI/schema/依赖；主机 A 未执行桌面壳构建/真实 UI/桌面全量/慢章压测/Windows/Android/CI。

## 4. 轻量门禁与证据

- `host-a/stage3_format_and_gates.txt`：`git rev-parse --short HEAD` → `01472e3`；`cargo fmt --all -- --check` → `fmt-root-ok`；`cargo fmt --manifest-path apps/reader-desktop/Cargo.toml -- --check` → `fmt-desktop-ok`；`python3 tools/ui_gate.py` → `ui_gate: app.slint=742 行；errors=0 warnings=0`；`python3 tools/engine_gate.py` → `[engine_gate] v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor'] errors=0 warnings=0`；`crates/xy-reader-store/src/database/migrations` 仅 `0001`～`0011`（schema v11，无 `0012+`）。
- `host-a/stage3_static_checks.txt`：搜索 `has-query`/空态/未加载计数/`edited` 同步搜索、`ReadingError::user_message`、`bindings/reader.rs` 全部直拼错误行、`Overlay` 与 `XY-ARCH-008`/`XY-SPEC-003` 登记、页面层直读 global 计数 0、组件行数、`AsyncTasks` 溢出实现、`XY-IMPL-050/051` 与原型日志上限、`let _ =` 清单、`02_ui_delta_matrix` 阶段 3 行。
- 主机 A 未运行 `cargo test`/桌面构建：本轮为文档/静态增量与门禁，不涉及生产代码变更；相关既有单测状态见 `host-a/vs21_tests.txt`/`vs19_*` 与主机 B 复核记录。

## 5. 主机分工与下一步

- **主机 A（2 vCPU / 3.9 GiB，本机）**：已完成阶段 3 只读初检、GAP-083/084、OBS-049～051 登记、本报告与 01～04/`XY-PLAN-017`/README/总索引/OVERVIEW 同步；继续承担文档同步、编号避让、轻量门禁与后续修复方案整理，不跑真实桌面壳/全量/慢章压测。
- **主机 B（5 vCPU / 8.2 GiB）**：
  1. 当前队列保持 **VS-07→VS-08→VS-09→VS-10→VS-11→VS-12→VS-13→VS-15→VS-16→VS-17→VS-18→VS-19→VS-21**（每片基于对应 `origin/task/vsXX-audit-a` 新建 `task/vsXX-audit-b`，只新增证据；新编号自 GAP-085/OBS-052 起）。
  2. 阶段 3 复核排在 **VS-21 复核之后**（无需等修复批次）：基于 `origin/task/stage3-audit-a` 新建 `task/stage3-audit-b`，只新增 `remote-stage3-b*` 证据；复核 GAP-083（刷新/跳转/进度保存/缓存清理失败文案与日志）、GAP-084（空白词、无结果、正文未加载三态与 1280×800/960×700/720×520 + 115% 截图）、OBS-049（10 万/50 万字章连续输入耗时）、OBS-050/OBS-051 文档/源码核对；不修代码、不推 main。
- **用户确认事项**：GAP-083/GAP-084 是否纳入修复批次与优先级（建议 GAP-084 改动小且纯 UI 状态可先修；GAP-083 与 GAP-016/019/024/079 合并为统一安全错误文案批次）；OBS-050 是否随下轮文档收口；OBS-051 仅更正记录不改行为。此前 OBS-003/OBS-004②/GAP-004 保持暂停，GAP-012 仍移交 VS-16 待修，GAP-016/017/080～082 与各切片修复批次仍待用户确认。
- **阶段 3 出口条件**：主机 B 真实 UI/慢章复核回传后，若无新增 P1/P2 或已登记，阶段 3 判 A 并转入修复批次/最终汇总；若回传纠正定级或新增缺口，按新编号登记后更新本报告与 `XY-PLAN-017 §8.17`。

## 6. 文档约束（本次审计遵守）

- 架构：`XY-ARCH-005`（分层职责/页面不直读 Feature）、`XY-ARCH-007`（分层与 Feature 模块化）、`XY-ARCH-008`（UI 架构/Route/Overlay/global/页面数据边界）、`XY-ARCH-009`（依赖方向）、`XY-ARCH-011`（异步/取消/主线程不阻塞/错误文案/诊断）、`XY-PLAN-016`（Phase 0–7 验收与范围）、`XY-PLAN-017`（阶段 3 追溯要求）。
- UI/规范/原型：`XY-DESIGN-004`（纸墨 token）、`XY-DESIGN-005`（响应式布局与焦点/Esc）、`XY-DESIGN-006`（§1.3 滚动模式、§1.4 搜索/缓存/日志、§4.7 浮层栈、§4.8 词典与选区）、`XY-SPEC-003 v1.5 §2.13.4`（ReaderUi 投影/回调/浮层契约）、`XY-SPEC-004`（VS-21/范围注记）、`XY-SPEC-007 v2.0/v2.1`（数据模型/schema v11）、`XY-ENG-001/002`（规则/错误/清洗约束）、最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`。
- 协作约束：只读审计不改业务代码/UI/schema/依赖；不改 `main`、不推 `main`、不 force/重写历史，只推 `task/stage3-audit-a`；修复批次由用户确认后再启动；每轮同步 `01_slice_audit_matrix.md`、`02_ui_delta_matrix.md`、`03_gap_register.md`、`04_evidence_index.md`、`XY-PLAN-017`、`README.md`、`00-项目文档总索引.md`、`docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v1.7.md`。

## 7. 可直接转发主机 B 提示词（阶段 3 复核；排在 VS-21 复核之后）

```text
你在主机 B（5 vCPU / 8.2 GiB，Ubuntu）执行星阅《XY-PLAN-017》阶段 3「UI 改造增量专项追溯」只读复核。仓库：/home/user/Doubao/chats/<clean-git>（origin git@gitee.com:liangjiahe-gitee/xingyue-review.git；以当前主机实际 clean-git 路径为准）。先 fetch origin，基于最新 origin/task/stage3-audit-a 新建独立 worktree 和分支 task/stage3-audit-b；禁止修改 main、禁止 push main、禁止 force/重写历史，只允许推送 task/stage3-audit-b。只读复核：不要改业务代码/UI/schema/依赖，只新增 docs/test/evidence/ui-backend-audit-20261227/remote-stage3-b* 证据（报告 remote-stage3-b.md、日志 remote-stage3-b-*.txt、截图 remote-stage3-b-screenshots/、DB 快照 remote-stage3-b-db-*.txt）。先读 docs/test/evidence/ui-backend-audit-20261227/22_stage3_audit.md、23_ui_increment_trace_matrix.md、02_ui_delta_matrix.md、03_gap_register.md、04_evidence_index.md、docs/engineering/XY-IMPL-041/050/051/052/053、docs/design/XY-ARCH-008、XY-ARCH-011、XY-DESIGN-006 §1.3/§1.4/§4.7/§4.8、docs/spec/XY-SPEC-003 v1.5 §2.13.4、docs/spec/XY-SPEC-004、docs/spec/XY-SPEC-007、XY-ENG-001/002、XY-PLAN-016/017、最新整合原型 docs/design/ui-prototype-paper-ink-integrated-v1.html（搜索/日志/缓存/设置浮层段落）。遵守 XY-ARCH-005/007/008/009/011、XY-DESIGN-004/005/006、XY-SPEC-003/004/007、XY-ENG-001/002 与最新原型；新问题编号自 GAP-085 / OBS-052 起，不重复已有 GAP-001～084/OBS-001～051。

主机 A 阶段 3 初检结论（待你真实 UI/异常路径复核）：Phase 6A/6B/7 主链路静态通过，暂不判定整体 A，登记：
- GAP-083（D+E-P2，源码确认，待真实 UI/异常路径复现）：bindings/reader.rs 阅读页残余失败路径直出原始错误：搜索跳转失败 `跳转搜索结果失败：{error}`（reader_open_error 取 last_error 原字符串）、刷新当前章失败把原 error 写入全局错误条与日志 `刷新当前章失败：{error}`、刷新后保存进度失败及多处 `保存阅读进度失败：{error}`（约 555/630/1163/1336/1554/1973 行）、缓存清理失败日志用原始 message；ReadingError::user_message 仅 SourceFailed 映射，其余 Display 为 `chapter content unavailable:`/`storage error:`/`invalid input:` 等。请构造：刷新失败（断网/坏源/只读 DB）、搜索跳转失败（删除/损坏当前章缓存或正文不可读）、刷新成功后进度保存失败（只读 DB）、缓存清理失败（只读/占用文件），分别截图错误条与日志浮层，确认是否出现英文前缀/路径/SQLite 细节；记录复现/不可达原因并分级。
- GAP-084（D+UI-P2，源码确认，待真实 UI）：ReaderSearchSheet `has-query = query != ""`，Binder 对 query `trim()`：输入纯空格/空白时 results 空、count_text 空但 has-query=true → 显示「没有找到匹配内容」+「换一个关键词试试」；当前章正文未加载时 count_text「当前章节正文尚未加载，暂无法搜索。」同时仍渲染「没有找到匹配内容」空态；设计规范无结果主文案为「没有找到相关内容」。请真实 UI 测：空格/多空格/Tab、不存在关键词、正文未加载/加载失败时打开搜索、正常结果与重开保留查询，1280×800/960×700/720×520 × 100%/115% 截图，确认现象与文案、是否需调级。
- OBS-049（P3，性能观察，待长章实测）：ReaderSearchSheet TextInput.edited 每次击键同步 search-requested → find_text_hits 整章 Vec<char>+逐字符 to_lowercase 比较，无防抖/后台/上限；请用 10 万/50 万字章节连续输入/IME 组合输入测输入响应与耗时，记录是否明显卡顿；不要求改代码，明显卡顿再建议升级。
- OBS-050（P3 文档/原型口径，仅核对）：整合原型旧模态日志上限 80 条 vs 阅读浮层 20 条 vs 设计规范/实现 30 条；XY-IMPL-050 仍写上下滚动弱化 toast 未加 Phase 7 后续注记；请记录事实与同步建议，不改文档。
- OBS-051（P3 OBS-048 事实更正，仅核对）：AsyncTasks::spawn 队列满 256 时溢出到一次性线程 xy-ui-task-overflow，仅溢出线程创建失败/池关闭/结果回传失败丢回调；调用方忽略 bool 仍成立。请核对源码并记录；不修代码。
- Phase 0–5 UI 专项项（`23_ui_increment_trace_matrix.md §4`，不新增切片）：UI-P1-01 根壳桌面4项/窄屏5项导航、账户菜单9项（书源管理→VS-03、规则/字典规则→VS-09/21、设置/备份/外观/缓存/诊断/应用信息6项→维护页）逐项点击落点与三尺寸截图；UI-P4-01 订阅资源详情 Route16→内容舞台 Route17 宽/窄屏逐级进入/返回保留筛选/视图/重启恢复/Alt+Left/Alt+Right/115%；UI-P6-01 目录书签抽屉、三点菜单6项、换源主弹层/菜单/选项/分组、字体详情、词典六态各走一次主路径与 Esc/遮罩；UI-P7-01 汇总 Phase7 未逐项重放项（订阅四类舞台/书源导入/账户菜单其他子页/词典六态）由本次与既有 VS-05/06/21 证据覆盖情况，未执行项如实登记，不伪造通过。
- 回归通过项：Phase 6A 设置五子页/恢复默认/滚动模式可选/自动翻页与对齐页边距诚实预览；搜索当前章真实匹配最多 6 条/Anchor 跳转/重开保留；日志会话倒序 30 条/清空/不持久化；缓存真实概览/二次确认/既有 GAP-068/069/071 边界；三浮层 Esc/遮罩/面板拦截/窄屏响应式/115%；确认无生产演示数据、`app.slint≤760`、schema v11。
- 证据格式沿用主机 B 既有规范（日志含精确命令 exit code，截图按 01… 命名并报告列出对应场景，DB/配置快照隔离目录，不改业务代码/UI/schema/依赖/不推 main）。
```
## 8. 逐项 callback / 属性 / Overlay 静态核对补充（baseline `a54fe7e`）

> 目的：补齐阶段 3 方案要求的「Phase 0–7 新增/变更 UI callback、属性、Route、Overlay 逐项链路」静态证据；仅静态核对，不替代主机 B 真实 UI 交互验收；证据 `host-a/stage3_callback_wiring.txt`。

- **ReaderPage 根回调**：`ReaderPage.slint` 共声明 78 个回调名，其中 77 个业务回调全部在 `app.slint` 的 `ReaderPage { ... }` 装配块有对应 `=> { ...Ui.*(); }` 处理（`app.slint` 中 `*Ui.*` 回调处理器 178 行，含其他页面）；唯一未在 `app.slint` 映射的 `clicked` 为 ReaderPage 内部通用事件，不是漏接。覆盖：搜索 `open-reader-search/search-requested/search-result-clicked`、日志 `open-reader-log/clear-reader-log`、缓存 `open-reader-cache/clear-chapter-cache`、设置 `open-reader-settings/set-reader-settings-page/reset-settings/...`、字体 `open-reader-font/select-font/download-font/import-font/delete-font/close-reader-font`、滚动 `scroll-reader-by/to/line/end`、翻页/章节、书签/刷新、换源菜单/选项/分组/逐条校验、选区/词典；未发现公开回调悬空。
- **ReaderPage 属性**：`ReaderPage.slint` 共 168 个属性声明；`app.slint` 将搜索/日志/缓存/设置/字体/换源/选区/词典状态全部从 `ReaderUi`/`BookmarkUi`/`MaintenanceUi`/`SearchUi` 投影注入，其中 `search-query`、`switch-query`、`switch-group-query`、`source-pop-open` 为显式双向 `<=>`，其余为只读投影；无页面直读 `*Ui` global（页面目录直读计数 0）。属性数量较多但均为 ViewModel 字段，不构成业务缺口。
- **子浮层回调**：`ReaderSearchSheet`(4 声明，含内部结果行 `picked`)、`ReaderLogSheet`(2)、`ReaderCacheSheet`(3)、`ReaderSettingsSheet`(20，含内部 `toggled`)、`ReaderSourceGroupSheet`(7)、`ReaderDictionarySheet`(3) 均在 `ReaderPage.slint` 内实例化并接线；`ReaderLayoutSettings`/`ReaderFontSettings`/`ReaderScriptSettings`/`ReaderSourceOptionSheet` 的嵌套回调由各自父组件内部接线（静态 grep 在 ReaderPage 直接找子组件内部回调的漏项均为内部事件误报，逐项归属父组件；组件实现内已有 `root.*` 调用）。未发现公开 callback 声明后无消费者。
- **overlay 栈**：`shell/overlay.rs` 枚举含 `ReaderCache/ReaderLog/ReaderSearch/ReaderDictionary` 等；`ReaderCache|ReaderLog|ReaderSearch` priority=1，`ReaderDictionary` priority=7，与 `XY-DESIGN-006 §4.7` 对齐；`ReaderSearchSheet/ReaderLogSheet/ReaderCacheSheet/ReaderSettingsSheet/ReaderDictionarySheet` 均在 `ReaderPage.slint` 引用，`close-requested/backdrop-clicked/close` 路径分别落到 `reader-dismiss-overlay/reader-search/reader-log/reader-cache/dictionary-close` 回调；无新增独立 Route 或新 Overlay 枚举（既有枚举登记完整）。
- **结论**：静态逐项 callback/属性/Overlay 核验未新增缺口；与 §1～§3 的 GAP-083/084、OBS-049～051 一并作为阶段 3 初检结果，交主机 B 真实 UI 复核。


## 9. 补充：Phase 0–7 全量 UI 增量矩阵与 UI 专项项（2026-12-28）

- 为补齐 `XY-PLAN-017` 阶段 3「对 Phase 0–7 与 XY-IMPL-044/050/051/053 新增/变更的每个 UI callback、属性、Route、Overlay 建立逐项链路；无切片归属的登记为 UI 专项项」要求，新增 `23_ui_increment_trace_matrix.md` 与 `host-a/stage3_ui_increment_checks.txt`。
- 完成 Phase 0–5 与各切片的逐项映射：Phase 1 根壳/账户菜单/共享控件与首页、Phase 2 书架、Phase 3 发现、Phase 4 订阅含 Route16/17 与资源详情/舞台、Phase 5 书源管理，以及 Phase 6A/6B/7 回归项；18 个 Route（0～17）与 14 个 Overlay 枚举/priority 静态核对通过；页面直读 `*Ui` 计数 0；`app.slint=742`、`ui_gate` 0/0、`engine_gate` 0/0、schema v11。
- 登记 4 个无单切片归属/需跨切片收口的 UI 专项项（不占用 GAP/OBS 编号）：`UI-P1-01` 根壳导航/账户菜单 9 项/共享控件、`UI-P4-01` 订阅资源详情与舞台路由 16/17、`UI-P6-01` 阅读回归浮层（目录书签/三点菜单/换源/字体详情/词典）、`UI-P7-01` Phase 7 未逐项重放清单；本补充未新增 GAP/OBS，后续新问题仍自 **GAP-085 / OBS-052** 起。
- 主机 B 阶段 3 复核提示词已在本文件 §7 追加 `23_ui_increment_trace_matrix.md §4` 的 UI-P1-01/UI-P4-01/UI-P6-01/UI-P7-01 复核清单；阶段 3 暂不判定整体 A，待 host-b 真实 UI 补证与用户确认修复批次。

## 10. 单轨轻量复核（2026-12-28，当前审计链 `task/stage3-audit-a @ 3ee8ac9`）

- 背景：按 `XY-PLAN-017 §6` 单轨策略，不再等待 `task/stage3-audit-b`；当前 4 GiB 主机在最新审计链对阶段 3（Phase 6A/6B/7 增量与 `23_ui_increment_trace_matrix.md` 静态矩阵）完成静态/源码/轻量自动化复核，真实 UI/桌面壳/根全量/慢章压测仍列入待大内存集中补证清单。
- 基线/范围：`task/stage3-audit-a @ 3ee8ac9`；只读审计，不改业务代码/UI/schema/依赖。核对 `XY-PLAN-017` 阶段 3、`XY-PLAN-016` Phase 0–7、`XY-IMPL-041/050/051/052/053`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006 §1.3/§1.4/§4.7/§4.8`、`XY-SPEC-003 §2.13.4`、`XY-SPEC-004/007`、`XY-ENG-001/002` 与最新整合原型搜索/日志/缓存/设置浮层段落。
- 轻量自动化（日志 `host-a/stage3_single_tests.txt`）：`xy-reader-app --lib` **30/0**、`t_vs21_dictionary` **2/0**（0.57s）、`u_p4_dictionary_feed_host` **2/0**（0.79s）、`q_cache_maintenance` **3/0**（1.08s）。
- 门禁/静态（日志 `host-a/stage3_single_fmt_gates.txt`）：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（0001～0011，无 0012+）。
- 当前源码复核（日志 `host-a/stage3_single_source_checks.txt`）：
  - **GAP-083 仍存在**：`bindings/reader.rs` 仍保存进度直拼 `保存阅读进度失败：{error}`（:555/:630/:1163/:1336/:1554/:1973）、结束会话 `结束阅读会话失败：{error}`（:1167）、搜索跳转 `跳转搜索结果失败：{error}`（:1769）、刷新失败将 `last_error` 原串写错误条（:1952-1954/:1997-2005）与日志 `刷新当前章失败：{error}`（:2003）；`reader_open_error`（:740-745）取 `last_error` 原字符串；`ReadingError::user_message`（`error.rs:36-41`）仍仅 `SourceFailed` 映射、其余 `to_string()`，英文前缀/内部细节泄漏路径未改。
  - **GAP-084 仍存在**：`ReaderSearchSheet.slint:126 has-query: root.query != ""`，`:365` 空态仍「没有找到匹配内容」+`:375`「换一个关键词试试…」；`run_reader_search` 对 `query.trim()` 为空时返回空 hits/空计数但仍把原始输入回写 `reader_search_query`（`reader.rs:1003-1043`），正文未加载仍写「当前章节正文尚未加载，暂无法搜索。」而 UI 因 has-query 仍渲染无结果卡片，三态未区分、文案未对齐规范「没有找到相关内容」。
  - **OBS-049 仍存在**：`ReaderSearchSheet.slint:252` `TextInput.edited` 每次变化发 `search-requested`，Binder 同步 `run_reader_search`；`find_text_hits`（`reader.rs:920-955`）仍整章 `Vec<char>` + 每个位置逐字符 `to_lowercase()` 比较，无防抖/后台/代次/最大扫描长度上限（仅命中显示前 6 条）。
  - **OBS-050 仍存在**：最新整合原型 `:5827` 旧模态仍写「最多保留最近 80 条」、`:7544` 阅读浮层仍 `slice(0,20)`；`XY-DESIGN-006:140/190` 与 `XY-IMPL-051` 仍 30 条；`XY-IMPL-050:30` 仍写「上下滚动为弱化项，点击 toast…」无 Phase 7 后续状态注记（`XY-IMPL-052:66` 已有后续注记）。
  - **OBS-051 仍存在（事实不变）**：`async_tasks.rs:68-100` 队列满 256 时溢出一次性线程 `xy-ui-task-overflow` 并返回 `spawn().is_ok()`，仅池 `Disconnected`/线程创建失败返回 false；调用方忽略 bool 仍成立；`results.send(callback)` 失败被 `let _` 忽略。
  - **Phase 6 静态接线复核通过**：`ReaderSearchSheet`/`ReaderLogSheet`/`ReaderCacheSheet` 面板内均有拦截 `TouchArea { }`（:152/:109/:91），`ReaderDictionarySheet` 仍缺（GAP-077 不重复）；`Overlay` 登记 `ReaderCache/ReaderLog/ReaderSearch` priority 1、`ReaderDictionary` priority 7；`ui/pages/` 直读 `ReaderUi/ShelfUi/SearchUi` global 计数 0；`app.slint` 742、`ui_gate`/`engine_gate` 0/0、schema v11 未变。
  - **UI 专项项/矩阵**：`23_ui_increment_trace_matrix.md` 的 Phase 0–7 静态映射与 `UI-P1-01/UI-P4-01/UI-P6-01/UI-P7-01` 结论未受本轮影响，仍需真实 UI 逐项点击补证（待大内存集中补证）。
- 结论：无新增 GAP/OBS（后续新编号仍自 **GAP-085 / OBS-052** 起）；GAP-083/084、OBS-049～051 状态不变（待用户确认修复批次/OBS-050 文档收口）；**阶段 3 单轨轻量复核完成，整体暂不判 A**，真实 UI/异常路径/慢章压测待大内存集中补证。
- 待大内存补证清单（阶段 3）：桌面壳构建/测试、根全量、Xvfb+openbox 1280×800/960×700/720×520 × 100%/115% 真实 UI——Phase 6A 设置五子页/恢复默认/上下滚动可选/自动翻页与对齐页边距诚实预览；Phase 6B 搜索当前章真实匹配≤6 条/Anchor 跳转/重开保留查询/空白与未加载与无结果三态（GAP-084）/跳转失败与刷新失败与保存进度失败与缓存清理失败错误条及日志安全文案（GAP-083）/逐键输入 10 万与 50 万字长章耗时（OBS-049）；日志浮层倒序 30 条/清空/不持久化/长行 elide/错误日志；缓存浮层概览/二次确认/失败路径（沿用 GAP-068/069/071）；三浮层 Esc/遮罩/面板拦截/焦点与窄屏；Phase 7 滚动模式与选区；UI 专项项 `UI-P1-01` 根壳导航与账户菜单 9 项、`UI-P4-01` 订阅 Route16/17 进退栈与重启恢复、`UI-P6-01` 目录书签抽屉/三点菜单 6 项/换源浮层族/字体详情/词典六态、`UI-P7-01` Phase 7 未逐项重放清单；深色/115% 与 DB 快照。
