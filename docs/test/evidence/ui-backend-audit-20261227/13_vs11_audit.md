# VS-11 换源 · 阶段 2 垂直切片复核（主机 A 初检）

- 审计日期：2026-12-27
- 排查计划：`XY-PLAN-017`（UI 改造后端闭环与垂直切片复核排查）
- 切片：`VS-11 换源`（`XY-IMPL-012` 换源实现记录、`XY-IMPL-044` 阅读页换源弹层完整交互实现记录，叠加 `XY-DESIGN-006 §4.1–§4.9`、`XY-ARCH-005/007/008/009`、`XY-ENG-001 §7.3`、`XY-SPEC-007` 与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` 换源弹层/选项/分组/顶部菜单段落）
- 主机 A 分支：`task/vs11-audit-a`（基线 `task/vs10-audit-a @ 5009d83`；工作树 `/home/user/Doubao/chats/38461405970773506-vs11-audit-a-20261227`）
- 主机 B：当前仍不可用，本片完成后提供可转发提示词（§7），待主机 B 恢复后依次复核 VS-05～VS-11
- 本轮范围：**只读审计**——未改业务代码、UI、schema、依赖；新增审计文档与 `host-a/vs11_*` 证据
- 初检结论：**暂不判 A**；新增 `GAP-035`～`GAP-039`、`OBS-027`～`OBS-028`，待主机 B 真实 UI/自动化复核与用户确认修复批次；`OBS-003/OBS-004②/GAP-004` 暂停未动，`GAP-012` 仍移交 VS-16

## 1. 范围与不变量核对

`XY-IMPL-012`（旧记录，旧路径 `apps/reader-slice`）范围：基于当前书搜索候选书源、排除当前源、选择目标后在单事务内切换 `source_key/source_name/book_url/toc_url`、替换目录章节、保留 `book_id` 与阅读进度（标题精确匹配优先，否则按旧章节序号尾章裁剪）、重定位书签、失败回滚。`XY-IMPL-044` 补齐阅读页换源完整弹层交互：顶部 `⋮` 四选项菜单 + 书源管理入口、换源选项 8 项、书源分组二级弹层、候选初始 3 条、520ms 逐条校验与暂停/完成计数。`XY-DESIGN-006 §4.9` 明确把「换源选项、分组筛选、顶部菜单勾选、校验进度与状态」记为**会话级 UI 状态**、后端合并语义后续接线；按本轮「UI 改造是否落到后端」的排查口径，凡界面以真实设置/动作呈现而实际仅本地状态或无后端支撑者，登记为 D（后端缺口/假闭环），并在条目中标注文档已登记边界，供用户确认修复批次。

| 不变量 / 原型语义 | 源码 / 实测 | 结论 |
|---|---|---|
| 候选搜索排除当前源；仅返回可换候选 | `FindBookSourceCandidates::execute` 按 `source_key + book_url` 排除当前书，再逐条 `load_book_detail`；`j_book_switch` 断言候选仅「星阅备用源」1 条 | 满足；详情失败的候选静默丢弃 → OBS-027 |
| 切换保留 `book_id`、替换目录、事务失败回滚 | `SwitchBookSource::execute` 校验空 `detail_key`/同源同 URL/目录为空/目标不存在；`replace_book_with_chapters` 单事务 upsert 书、删旧章插新章、保存进度、重定位书签；`j_book_switch` 2/0 通过；探针 `source_preserved=true` | 满足 |
| 阅读进度保留：标题精确匹配优先，其次旧序号 clamp 至末章 | `library/content_relocation.rs:target_chapter`；`j_book_switch` 断言 `chapter_index=0/offset=4/title=第一章 山雨欲来` 且 `chapter_id` 指向新章；探针 `progress chapter=0 offset=4 title="第一章 山雨欲来"` | 满足 |
| 书签随目录替换重定位到新章节 ID | `relocate_bookmarks` 在 `replace_book_with_chapters` 事务内；探针 `bookmark chapter_id_matches_new=true chapter_index=0 offset=4` | 满足 |
| 换源选项 8 项（进度/分组排序/自定义封面/分类标签/备注简介/作者/阅读设置/删除已下载章节）驱动后端切换合并语义 | 当前仅 `AppState.book_switch_options`（默认 `95`）本地位掩码；`on_confirm_switch_options` 仅 `options & 0xFF` 写回状态 + toast「换源选项已保存 · 已启用 N 项」，无 Host/Core 调用/日志；`SwitchBookSource::execute(book_id, detail_key, now_ms)` 无选项参数；模型 `Book` 无自定义封面/标签/备注/每书阅读设置字段；`replace_book_with_chapters` 不清理章节缓存 | **不满足** → GAP-035、GAP-039 |
| 顶部 `⋮` 菜单：校验作者/加载详情/加载目录/显示更多信息；每次切换写阅读日志 | `bindings/book_switch.rs`: 仅 `SHOW_MORE`/`LOAD_CATALOG` 控制卡片附加行展示；`CHECK_AUTHOR`/`LOAD_DETAIL` 从未读取，`on_toggle_switch_menu_option` 仅翻转位并重投影、不写日志；候选始终对全部条目 `load_book_detail` 并按需 `fetch_chapters`；仅换源成功在 `:846` `record_reader_log("换源", …)` | **不满足** → GAP-036 |
| 逐条校验、实时结果、暂停/进度、真实可用/失败判定 | `bindings/book_switch.rs` 520ms 定时器仅按初次候选 `chapter_count > 0` 标「可用」、`==0` 标「校验失败」；不发新请求/不调后端校验；`FindBookSourceCandidates` 对详情失败直接 `continue` 丢弃、目录抓取失败 `unwrap_or(0)` 无原因 | **不满足** → GAP-037、OBS-027 |
| 错误提示安全中文、不得直出技术细节（`XY-ENG-001 §7.3`） | 探针：同源 `same_err_display="invalid input: 目标书源与当前书源相同"`、缺失 `missing_err_display="book not found: missing-source"`，`snapshot_error` 同值；失败时 `snapshot_message=Some("正在切换书源…")` 与错误并存；Binder `error.user_message()` / `format!("换源成功，但打开新目录失败：{error}")` / 会话结束失败 `{error}` 直出；`ReadingError::user_message` 除 `SourceFailed` 外返回 `to_string()` | **不满足** → GAP-038、OBS-028 |
| 换源成功后旧章节缓存/删除已下载章节语义 | `content_cache_entries` 无外键；`replace_book_with_chapters` 不删除缓存；探针 `cache_before count=1` → `after_switch old_chapter_exists=false cache_count=1 orphan_chapter_id_in_cache=true` | **不满足** → GAP-039（并入 GAP-035 的「删除已下载章节」选项语义说明） |
| 不改 schema/依赖；范围限换源 | schema v11 无新增；`Cargo.lock` 未改；本轮未改业务代码/UI/依赖 | 满足（C 边界） |

补充核对：迁移仍 `0001`～`0011`、`LATEST_SCHEMA_VERSION=11`；`j_book_switch` 现有 2 tests 仅覆盖正常换源与非法目标回滚，未覆盖选项、逐条校验、缓存清理、顶部菜单。

## 2. 五层链路静态核查

1. **Model / 端口**：`crates/xy-reader-model/src/library/book.rs` `Book` 字段含 `source_key/source_name/book_url/toc_url/cover_url/intro/author/book_type/total_chapter_count` 等，无自定义封面/分类标签/备注/每书阅读设置字段（GAP-035 的结构原因）；`SourceDiscoveryPort` 提供 `search_books/load_book_detail/fetch_chapters`；`CacheStore::list_all_cache_entries` 可枚举缓存；`ReaderError/DataError` 见 `crates/xy-reader-model/src/error.rs`（`user_message` 对非 `SourceFailed` 直接用 Display）。
2. **UseCase**：`crates/xy-reader-app/src/library/usecases/switch_book_source.rs`（132 行）`SwitchBookSource::execute(book_id, detail_key, now_ms)` 不接收选项：读当前书→拒绝空 key/同源同 URL→`load_book_detail`→目标不存在报错→`fetch_chapters`→空目录拒绝→按既有规则重定位进度（`target_chapter` 标题精确匹配或旧 index clamp 末章）→`books.replace_book_with_chapters(book, new_chapters, relocated_progress, relocated_bookmarks)`；全程事务失败由 Store 回滚并保旧数据。`find_book_source_candidates.rs`（62 行）搜索后逐条 `load_book_detail`，`let Ok(detail) = … else { continue; }`（`:30-32`）丢弃详情失败候选；`fetch_chapters(...).unwrap_or(0)`（`:44-46`）把目录失败记 0 章且无日志/错误原因（OBS-027）。`library/content_relocation.rs`（57 行）`target_chapter`、`relocate_progress`、`relocate_bookmarks`。
3. **Data / Store**：`crates/xy-reader-store/src/database/stores/book_store.rs`（365 行）`replace_book_with_chapters`（`:83-105`）事务内 `upsert_book_tx`、`insert_chapters_tx`、进度保存/书签更新；`upsert_book_tx`（`:200-241`）不更新 `manual_order` 保留分组排序，按目标详情覆盖 `cover_url/intro`（简介/封面来自新源）、始终覆盖 `author`（非空）与 `book_type`；未删除 `content_cache_entries`（GAP-039）；`0001_reader_slice_baseline.sql:103-120` 缓存表 `book_id/chapter_id` 无外键，换源后旧 `chapter_id` 缓存行成为孤儿。schema v11 无自定义封面/标签/备注/每书阅读设置列（GAP-035）。
4. **Host / 装配**：`crates/xy-reader-app/src/features/book_switch/feature.rs`（168 行）`BookSwitchFeature` 持 `candidates/current_detail_key/message/error`；`load_candidates` 错误走 `error.user_message()`；`prepare_switch`/`switch_to` 仅传 `detail_key/now_ms`，无选项/验证参数；`apply_switch_result` 失败只写 `last_error` 不清 `message`（OBS-028 根因）。`state.rs` 10 行；`assemble.rs` 经 Host health 装配同链路。
5. **Binder / UI**：`apps/reader-desktop/ui/pages/ReaderPage.slint`（1489 行）换源主弹层约 `:1330-1390`：顶部 `⋮`/齿轮/刷新校验/分组筛选、状态条、筛选框、候选卡；按钮回调接入 `bindings/book_switch.rs`（907 行）。`book_switch.rs`：常量 `MENU_CHECK_AUTHOR=1/MENU_LOAD_DETAIL=2/MENU_LOAD_CATALOG=4/MENU_SHOW_MORE=8`（`:9-12`）；`apply_book_switch_snapshot`（`:123-196`）把 `snapshot.message/error` 原样投影到 `switch_message/switch_error`；`on_toggle_switch_menu_option`（`:395-418`）只翻转 `state.book_switch_menu_options` 位并重投影；`on_confirm_switch_options`（`:453-470`）只 `options & 0xFF` 写回 `book_switch_options` + toast，无 Host/Core/日志；`on_tick`（约 `:657-744`）520ms 定时器按候选 `chapter_count` 本地推进校验状态；确认切换（约 `:770-876`）调用 `host.book_switch_mut().prepare_switch(&candidate.detail_key, now)` 后异步 `task.run()`，错误 `window.set_switch_error(error.user_message())`（`:801`），打开新目录失败 `format!("换源成功，但打开新目录失败：{error}")`（`:862-865`），结束旧会话失败 `format!("换源成功，但结束旧阅读会话失败：{error}")`（`:850`）；仅成功路径 `record_reader_log(state, window, "换源", switch_log)`（`:846`）。`app_state.rs:98-99` 两个会话位掩码，`main.rs:135-136` 初始化 `11/95`；换源主弹层顶栏「书源管理」`ReaderPage.slint:1357-1358` 调用 `close-book-switch` + `open-sources`（接线存在，不归本片缺口）。

## 3. 验证与证据（全部真实执行）

证据目录：`docs/test/evidence/ui-backend-audit-20261227/host-a/`

| 检查 | 命令/对象 | 真实结果 | 日志 |
|---|---|---|---|
| 换源集成回归 | `cargo test -p xy-reader-app --test j_book_switch --offline -j 1` | **2 passed / 0 failed / 0 ignored**（正常换源保留 book_id/进度/书签/新目录可读；非法同源/缺失目标回滚保旧源） | `vs11_j_book_switch.txt` |
| App 层单测 | `cargo test -p xy-reader-app --lib --offline -j 1` | **30 passed / 0 failed / 0 ignored** | `vs11_app_lib.txt` |
| 临时只读探针 | 临时 `crates/xy-reader-app/tests/vs11_probe.rs`（已删源码，仅留日志） | **1 passed / 0 failed**；实测换源成功、进度/书签重定位、旧章节缓存孤儿、非法目标错误前缀与快照消息残留 | `vs11_probe.txt` |
| 格式 | 根 workspace `cargo fmt --check`；`apps/reader-desktop` 同命令 | 均 exit 0（临时探针删除后复跑根 fmt） | `vs11_format_and_gates.txt` |
| UI 门禁 | `python3 tools/ui_gate.py` | `app.slint=742 行；errors=0 warnings=0` | 同上 |
| 引擎门禁 | `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']`，errors=0 warnings=0 | 同上 |
| Schema | 迁移目录 + `LATEST_SCHEMA_VERSION` | `0001`～`0011`，`LATEST_SCHEMA_VERSION=11`，无 `0012+` | 同上 |

探针关键实测（原文摘录，非推测）：

- `cache_before count=1 items=[(Some("01a2b810-5443-71a0-b733-5f378a5ff6e0"), Some("01a2b810-5443-71a0-b733-5f3840ab042e"), "chapter")]`
- `candidates=[("星阅备用源", 5, "fixture-cangqiong-alt")]`
- 非法目标（已先打开换源候选）：
  - `same_err_display="invalid input: 目标书源与当前书源相同" snapshot_message=Some("正在切换书源…") snapshot_error=Some("invalid input: 目标书源与当前书源相同")`
  - `missing_err_display="book not found: missing-source" snapshot_message=Some("正在切换书源…") snapshot_error=Some("book not found: missing-source")`
  - `source_preserved=true`（失败不改变当前书源）
- `switch_ok source=星阅备用源 chapters=5`
- `after_switch old_chapter_exists=false cache_count=1 orphan_chapter_id_in_cache=true items=[(Some("01a2b810-5443-71a0-b733-5f378a5ff6e0"), Some("01a2b810-5443-71a0-b733-5f3840ab042e"), "chapter")]`（旧章节已从目录删除，但缓存行仍保留旧 `chapter_id` 且无外键/清理）
- `progress chapter=0 offset=4 title="第一章 山雨欲来"`；`bookmark chapter_id_matches_new=true chapter_index=0 offset=4`（换源保留进度与书签重定位正常）

条件与限制：测试编译输出 `tests/support` 的 `dead_code` warning（未用辅助方法 `fail`/`fetches`），不影响结果；未跑全 workspace 全量（主机 A 4 GiB 资源按前序口径只跑定向回归与门禁）；未构建当前基线桌面壳真实 UI（主机 A 只读轻量，无当前桌面构建产物；现有旧构建仅为 2026-12-26 旧壳，不当作当前基线 UI 证据）；Android NDK、私有 fixture 语料、托管 CI 未执行，不声称通过；无真实外网源依赖（换源探针基于夹具源）。

## 4. 缺口（GAP）

> 编号续既有：上一片 VS-10 到 `GAP-034`、`OBS-026`。本片新增 `GAP-035`～`GAP-039`、`OBS-027`～`OBS-028`。`XY-DESIGN-006 §4.9` 已将换源选项/菜单/校验写为「会话级 UI 状态（后续后端接线）」，但按本轮 UI 改造后端闭环排查口径，界面以真实设置/动作呈现且失败/成功 toast 声称已生效者仍登记为 D 级后端缺口/假闭环，供用户确认修复批次，不因文档已登记而视为 A。

| 编号 | 级别/类别 | 位置 | 问题与证据 | 修复方向 |
|---|---|---|---|---|
| **GAP-035** | P2 / D+UI（换源选项假闭环） | `apps/reader-desktop/src/app_state.rs:98-99`；`apps/reader-desktop/src/main.rs:135-136`；`apps/reader-desktop/src/bindings/book_switch.rs:453-470`；`crates/xy-reader-app/src/library/usecases/switch_book_source.rs:36`；`book_store.rs:83-105,200-241`；`crates/xy-reader-model/src/library/book.rs`；`XY-DESIGN-006 §4.4/§4.9`；原型 `ui-prototype-paper-ink-integrated-v1.html:6038-6052` | 顶部齿轮「换源选项」8 项（阅读进度/分组和排序/自定义封面/分类与标签/备注和自定义简介/作者/阅读设置/删除已下载章节，默认掩码 95 即 6 项勾选）在 UI 完整展示并允许勾选确认，`on_confirm_switch_options` 仅把位掩码写回 `AppState.book_switch_options` 并 toast「换源选项已保存 · 已启用 N 项」，没有 Host/Core 调用、没有日志、退出重开恢复默认。`SwitchBookSource::execute(book_id, detail_key, now_ms)` 不接收 options；实际切换永远执行固定语义：保留 progress（标题精确匹配/旧 index clamp）、保留分组 manual_order 与分组关系、目标详情非空则覆盖 `cover_url/intro`、始终覆盖非空 `author/book_type`、不清章节缓存；`Book` 模型无自定义封面/分类标签/备注/每书阅读设置字段，因此自定义封面、分类标签、备注简介、作者、阅读设置、删除已下载章节 6 项均无对应后端路径（部分默认效果与「保留进度/分组排序/封面信息」仅部分重合，且无法按选项关闭/合并）。用户勾选/取消选项并 toast 成功会误以为已生效（GAP-039 另证实删除已下载章节/旧缓存无动作）。 | 设计并落库 `SwitchOptions`（与 8 位 UI 掩码一一对应，默认 95）：Feature/Binder 把确认后的选项随 `prepare_switch/execute` 传入 UseCase；按项落地语义：①阅读进度：关则按新目录合理落点/不保留偏移；②分组和排序：关则重置/不保留 `manual_order`；③自定义封面：保留当前自定义封面或应用目标封面；④分类与标签：持久化并保留标签/分类映射；⑤备注和自定义简介：持久化并在目标简介为空/有值策略下保留自定义备注简介；⑥作者：默认不勾选表示不覆盖，勾选才合并/采用目标作者；⑦阅读设置：沿用当前每书阅读版式（无字段则补模型/表，schema 变更另立规范/计划）；⑧删除已下载章节：清除该书画缓存/下载记录。会话中需持久化已保存选项或明确按产品确认默认策略，不能只写 `AppState`；补集成测试覆盖各选项开/关对照；同步更新 `XY-IMPL-012/044`/`XY-DESIGN-006` 与原型说明；若暂不接后端，至少把 toast 改为诚实提示并标注未生效（修复目标仍为接后端）。 |
| **GAP-036** | P2 / D+UI+E（顶部菜单无实际行为/不写日志） | `apps/reader-desktop/src/bindings/book_switch.rs:9-12,148-171,395-418`；`crates/xy-reader-app/src/library/usecases/find_book_source_candidates.rs:30-46`；`XY-DESIGN-006 §4.3/§4.9`；原型 `ui-prototype-paper-ink-integrated-v1.html:5947,7286,6038-6067` | 顶部 `⋮` 菜单 4 项勾选：`MENU_CHECK_AUTHOR=1`（校验作者）与 `MENU_LOAD_DETAIL=2`（加载详情）**从未被任何逻辑读取**，`on_toggle_switch_menu_option` 仅翻转掩码并重投影；候选加载始终对全部候选调用 `load_book_detail` 并 `fetch_chapters`，无法反映两项勾选。`MENU_LOAD_CATALOG` 仅控制卡片是否显示已预取的 `共 N 章`，`MENU_SHOW_MORE` 仅控制分组/元信息附加行；开关切换均不调用 `record_reader_log`，违背 `XY-DESIGN-006 §4.3`「校验时校验作者信息（原型记录选项并写入日志）」「加载书源详情（原型记录选项并写入日志）」「每次切换写入阅读日志」。选项确认同样不写日志（GAP-035 同源）。 | 把顶部菜单 4 项作为真实 `CandidateLoadOptions`/校验选项传入 UseCase：`CHECK_AUTHOR` 控制校验流程是否核对作者并产出不一致标记/原因；`LOAD_DETAIL` 控制是否加载详情（关闭时应以搜索结果轻量展示且不伪造详情字段）；`LOAD_CATALOG` 控制是否拉取目录并显示真实章数；`SHOW_MORE` 仅展示层。补齐每次切换/确认/校验的阅读日志（`record_reader_log`，不含敏感信息/技术细节），并补 Binder/Feature 单测；日志字段与现有阅读日志规范一致。 |
| **GAP-037** | P2 / D（逐条校验纯本地计时模拟） | `apps/reader-desktop/src/bindings/book_switch.rs` `on_tick` 约 `:657-744`；`apps/reader-desktop/src/bindings/book_switch.rs:148-171`；`crates/xy-reader-app/src/features/book_switch/feature.rs`（无校验用例）；`XY-IMPL-044` §4/§6；`XY-DESIGN-006 §4.9` | 换源弹层点 `↻` 校验后，520ms 定时器只按初次 `FindBookSourceCandidates` 返回的 `chapter_count > 0` 标「可用」、`==0` 标「校验失败」并累加进度；校验阶段不调用任何后端用例/网络重新校验、不校验作者、不获取失败原因；运行中 `⏸` 暂停仅停本地定时器。`FindBookSourceCandidates` 本身对详情失败候选直接 `continue` 丢弃（OBS-027）、目录抓取失败统一记 0 章，因此「校验失败」也不能覆盖详情失败候选。`XY-IMPL-044` 已登记「校验以真实 chapter_count > 0 判可用、不含 Core/Data 新能力」，但 UI 仍呈现为真实逐条校验/失败态，属于 UI 改造未落到后端的假闭环。 | 新增后端校验用例（如 `VerifySwitchCandidates`/`VerifyCandidate`，按候选 `detail_key` 真实重新拉取/校验作者/目录，输出 `可用/校验失败/原因/耗时/可用章数`，支持取消/暂停与单候选事件回传）；Binder 订阅真实进度与状态事件而非 520ms 伪计时；详情失败候选应保留并显示失败原因（与 OBS-027 同批）；若网络受限无法真实校验需明确提示「未校验/仅本地统计」，不得把本地枚举显示为已完成校验；补后端校验集成测试（成功/章节为 0/详情失败/取消）与 UI 宽窄屏验证。 |
| **GAP-038** | P2 / D+E（换源错误文案直出技术前缀/内部 ID） | `crates/xy-reader-app/src/features/book_switch/feature.rs`（`error.user_message()`）；`apps/reader-desktop/src/bindings/book_switch.rs:194,801,850,862-865`；`crates/xy-reader-model/src/error.rs:36-41`；`XY-ENG-001 §7.3`；探针 `host-a/vs11_probe.txt` | 探针实测：同源目标 `same_err_display="invalid input: 目标书源与当前书源相同"`；缺失目标 `missing_err_display="book not found: missing-source"`，`snapshot_error` 原值投影到 `switch_error` → 状态条/错误条直接展示英文前缀 `invalid input:`/`book not found:` 与内部 detail_key（`missing-source`）。`BookSwitchFeature` 用 `error.user_message()`（除 `SourceFailed` 外返回 Display 全文），Binder `prepare_switch` 失败同路径；换源后结束旧会话/打开新目录失败用 `format!("…：{error}")` 直接 Display。与 GAP-011/014/016/019/024/026 同族，未走 `safe_error_text` 安全中文映射（`shared/error_text.rs` 已有基础设施但换源未用）；发现源失败的结构化 `SourceFailure::user_message` 本身安全，但其它错误类别/底层存储错误仍直出。 | 在 `BookSwitchFeature`（加载候选/切换/校验失败投影）与 Binder（prepare/打开新目录/结束会话失败）统一走 `safe_error_text`/错误文案映射：`InvalidInput` 中文业务提示、`Storage/BookNotFound` 等映射为「换源失败，请稍后重试」「目标书源不存在或已失效」等安全中文，不暴露 `invalid input:`/`storage error:`/`book not found:`/detail_key/UUID/源内部错误；保留结构化日志供诊断；补错误文案单测与同源/缺失/打开失败场景探针或 UI 回归。 |
| **GAP-039** | P2 / B+D（换源后旧章节缓存孤儿 & 删除已下载章节无后端） | `crates/xy-reader-store/src/database/migrations/0001_reader_slice_baseline.sql:103-120`（`content_cache_entries` 无外键）；`crates/xy-reader-store/src/database/stores/book_store.rs:83-105`（`replace_book_with_chapters` 不删缓存）；`crates/xy-reader-app/src/library/usecases/switch_book_source.rs:115`；`XY-DESIGN-006 §4.4`「删除已下载章节：切换书源时清除已缓存章节」；探针 `host-a/vs11_probe.txt` | 探针实测：打开旧章节写入缓存后 `cache_before count=1`；换源成功 `old_chapter_exists=false`（旧章节已删）但 `cache_count=1 orphan_chapter_id_in_cache=true`，缓存行仍挂原书 `book_id` 且 `chapter_id` 指向已不存在章节；`replace_book_with_chapters` 仅更新书/目录/进度/书签，未清 `content_cache_entries`，缓存统计/清理/存储空间仍计入无主章节；同时「删除已下载章节」选项（未勾选默认）无任何后端路径，勾选也不会执行（与 GAP-035 语义联动）。 | 明确换源缓存语义并落地：默认至少清理旧目录中已不存在 `chapter_id` 的缓存行（在 `replace_book_with_chapters` 同事务或紧邻事务内按 `book_id` 清理旧章条目，避免孤儿；若产品有「保留可复用缓存」需求需按稳定章节 URL 映射而非旧 ID 保留，先补模型/规则）；`删除已下载章节` 勾选时清理该书画缓存/下载记录并返回清理计数；补集成测试：先缓存旧章再换源，断言旧缓存清除/无孤儿、勾选删除时计数清零；同步清理/缓存统计口径（VS-18/VS-06 维护页如依赖总缓存计数需回归）。 |

## 5. 观察项（OBS）与边界（C）

- **OBS-027（候选详情失败静默丢弃 & 目录抓取失败无原因，P3）**：`find_book_source_candidates.rs:30-32` `let Ok(detail) = self.discovery.load_book_detail(&result.detail_key, &ctx) else { continue; };` 使详情加载失败的搜索结果从候选列表完全消失（无失败卡、无日志/错误原因）；`:44-46` `fetch_chapters(...).unwrap_or(0)` 将目录抓取错误吞成 `chapter_count=0`，UI 只能显示「校验失败」而无法告知失败原因。建议保留失败候选并携带安全失败原因/结构化日志，与 GAP-037 校验状态同批处理；不在本片重复编号为 GAP。
- **OBS-028（换源失败后旧消息与错误并存，P3）**：`BookSwitchFeature` 在 `switch_to` 失败时只写 `last_error` 不清 `message`；探针 `snapshot_message=Some("正在切换书源…") snapshot_error=Some("invalid input: 目标书源与当前书源相同")`，`apply_book_switch_snapshot` 同时把 `switch_message`/`switch_error` 投影到 UI，状态条可能长期显示「正在切换书源…」+错误并存；与 OBS-021（规则旧成功条与错误并存）同族。建议失败分支清空 progress message 或状态条按错误优先互斥显示，随 GAP-038 清理。
- **C 边界（不判 D）**：`XY-IMPL-012` 写于旧壳 `apps/reader-slice` 阶段，当前路径已迁移到 `crates/xy-reader-*`/`apps/reader-desktop`，不因旧路径记缺陷；`XY-IMPL-044` 明确当前换源弹层不含单源 `⋮` 置顶/禁用/详情（占位提示）、不显示最新章节/匹配章节/字数/失败原因；分组筛选为会话级本地筛选，不落库；`XY-DESIGN-006 §4.9` 已登记换源选项/菜单勾选/校验进度为会话级 UI 状态与后端合并语义后续接线，但本片仍按 UI 后端闭环口径登记 GAP-035～037/039 供用户确认修复批次；`OBS-003/OBS-004②/GAP-004` 暂停未动，`OBS-005/006/007` 未纳入，`GAP-012` 移交 VS-16。

## 6. UI 与原型对照摘要（本片相关）

- 最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`：换源弹层顶部 `⋮` 菜单（`rows 5947 / 7286` 附近）、候选切换与初筛（`6029-6030` 附近）、换源选项 rows `6038-6052` / `7348-7362`、打开选项/保存写日志 `pushReaderLog('换源', '打开换源选项')`（`:6038` / `:7348`）、保存选项与 toast（`:6066-6067`）；分组筛选与候选卡由真实候选/书源分组构建。
- 当前 `ReaderPage.slint`（1489 行）换源主弹层与 `bindings/book_switch.rs`（907 行）已实现顶部菜单/齿轮选项/分组筛选/候选卡/筛选/校验进度/切换异步与 toast 的视觉与本地状态，点击拦截/暂停/初始 3 条等交互静态与 `XY-DESIGN-006 §4.9` 一致；差距集中在**选项未传后端、菜单两项无行为/不写日志、校验为本地计时模拟、错误文案直出与旧缓存未清**（GAP-035～039/OBS-027～028）。
- 本片主机 A 未构建当前基线桌面壳、未取得当前基线真实 UI 截图；以上为当前源码 + 最新整合原型静态对照，最终以主机 B 当前基线 1280×800 / 720×520 真实 UI 复核为准。

## 7. 主机 B 可转发提示词（VS-11 只读复核）

> 状态：主机 B 当前仍不可用，恢复后转发以下提示词即可；不要修改业务代码/UI/schema/依赖。

```text
请基于主机 A 已推送的 `origin/task/vs11-audit-a` 新建独立工作树与分支 `task/vs11-audit-b`（若远端存在同名分支先确认，禁止 force push/改写历史/推 main）。这是 XY-PLAN-017 阶段 2 的 VS-11「换源」只读复核任务，禁止修改业务代码、UI、schema、迁移或依赖，只允许在 `docs/test/evidence/ui-backend-audit-20261227/` 下新增 `remote-vs11-b.md` 与 `remote-vs11-b*` 证据文件，并提交推送 `task/vs11-audit-b`。

请先读：`docs/test/evidence/ui-backend-audit-20261227/13_vs11_audit.md`（主机 A 初检报告）、`01_slice_audit_matrix.md`、`02_ui_delta_matrix.md`、`03_gap_register.md`、`04_evidence_index.md`、`docs/plan/XY-PLAN-017*`、`docs/engineering/XY-IMPL-012*`、`XY-IMPL-044*`、`docs/design/XY-DESIGN-006*`（§4.1–§4.9）、`XY-ENG-001 §7.3`、`XY-ARCH-005/007/008/009`、`XY-SPEC-007` 与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` 的换源段落。遵守只读排查：不改业务代码/UI/schema/依赖/迁移，不碰 OBS-003/OBS-004②/GAP-004 暂停项与 GAP-012（已移交 VS-16）。

复核目标：
1. 静态核对 `switch_book_source.rs`、`find_book_source_candidates.rs`、`content_relocation.rs`、`library/book.rs`、`features/book_switch/feature.rs`、`book_store.rs`、`bindings/book_switch.rs`、`app_state.rs`、`main.rs`、`ReaderPage.slint` 与 schema `0001_reader_slice_baseline.sql`，确认主机 A 链路描述、行号与五层调用关系。
2. 在当前基线构建的桌面壳真实 UI（1280×800 宽屏与 720×520 窄屏）中复核：
   - 正常换源：打开书籍→阅读页菜单「换源」→候选列表（初始 3 条）→选另一源→确认；核对 toast/新源名/章数、进度/书签保留、原书与分组保留，重启后书源持久化；记录宽窄屏截图与 DB/日志；
   - GAP-035：打开齿轮「换源选项」，确认 8 项与默认勾选（默认 95=6 项），切换若干项并确定观察 toast「已启用 N 项」；退出重开确认选项恢复默认（仅会话状态）；切换到目标源观察作者是否始终覆盖、目标有简介/封面是否覆盖、勾选「删除已下载章节」是否无效果；结合源码/DB 确认 `SwitchBookSource` 不接收 options、模型无自定义封面/标签/备注/每书设置字段；
   - GAP-036：打开顶部 `⋮` 菜单，逐项切换「校验作者」「加载详情」「加载目录」「显示更多信息」，观察候选卡/请求/日志变化：确认前两项无实际行为、不写阅读日志；「加载目录」仅显示预取章数、候选仍全量加载详情；检查日志中心在选项确认/菜单切换后无「换源」日志（仅成功换源有）；
   - GAP-037：退出换源重进后点 `↻` 校验，观察 520ms/条推进、暂停/继续/完成 toast，确认无新后端请求/校验接口、仅按初次 `chapter_count > 0/==0` 标可用/失败；截图校验中/完成态；若可构造 0 章或详情失败候选（隔离夹具源或 DB 准备，不改生产代码），确认失败候选表现与 OBS-027；
   - GAP-038/OBS-028：真实 UI 中触发换源失败（如同源卡片点击 toast、或隔离数据目录构造失效 detail_key/打开新目录失败场景，不强行改生产代码）；若 UI 难以触发则用只读探针/代码确认，记录 `invalid input:`/`book not found:` 前缀与失败后「正在切换书源…」+错误并存（截图/日志/探针）；
   - GAP-039：隔离数据目录打开旧章产生章节缓存→记录 `content_cache_entries` 计数→换源成功→确认旧 `chapter_id` 已不在新目录但缓存行仍存在（孤儿）、缓存统计仍计入；勾选删除已下载章节再换源确认无清理效果；用 sqlite 查询与截图/日志留证；
   - 静态核对换源主弹层点击拦截/暂停/初始 3 条/分组筛选/书源管理跳转是否与 `XY-DESIGN-006` 和最新原型一致，差异只记录不扩判。
3. 复跑定向验证（4 GiB/单线程约束可用 `--offline -j 1`，记录真实数字）：`cargo test -p xy-reader-app --test j_book_switch --offline -j 1`、`cargo test -p xy-reader-app --lib --offline -j 1`、`python3 tools/ui_gate.py`、`python3 tools/engine_gate.py`、`cargo fmt --check`（必要时在桌面壳目录追加同命令）；受限未执行项如实写明，不得把旧构建截图当当前基线证据。
4. 若发现新问题按 GAP-040+ / OBS-029+ 续编号，并同步更新报告、01/02/03/04（仅新增/更新 VS-11 复核结论，不改写主机 A 证据）；交付 `remote-vs11-b.md` 含：环境与时间、构建/启动方式、测试真实结果表、每条 GAP/OBS 的验证结论（确认/否定/需补充）、真实 UI 截图清单与观察、新增问题、受限未执行项、提交哈希与推送分支。完成后把分支与证据路径回报给用户/主机 A。
```

## 8. 本轮文档同步

- 新增：`13_vs11_audit.md`、`host-a/vs11_probe.txt`、`vs11_j_book_switch.txt`、`vs11_app_lib.txt`、`vs11_format_and_gates.txt`。
- 同步：`01_slice_audit_matrix.md`（标题、状态行、VS-11 行、§3.10、§14）、`02_ui_delta_matrix.md`（标题、§1.9、§3、§15）、`03_gap_register.md`（GAP-035～039、OBS-027～028、优先级建议）、`04_evidence_index.md`（§20）、`docs/plan/XY-PLAN-017*`（切片表、状态/适用基线、§8.7、changelog）、`README.md`、`00-项目文档总索引.md`（v5.04）、`docs/guide/XY-OVERVIEW-001*`（补记 25）。
- 未改：生产代码、UI、迁移/schema、依赖、`Cargo.lock`。

## 9. 单轨轻量复核（2026-12-28，当前审计链 `task/stage3-audit-a @ 3c05f0f`）

- 背景：按 `XY-PLAN-017 §6` 单轨策略，不再等待 `task/vs11-audit-b` 双轨复核；当前 4 GiB 主机在最新审计链做静态/源码/轻量自动化复核，真实 UI 与桌面壳/根全量进待大内存集中补证清单。
- 基线/范围：`task/stage3-audit-a @ 3c05f0f`；仅改审计文档/证据，不改业务代码/UI/schema/依赖。核对 `XY-IMPL-012`、`XY-IMPL-044`、`XY-DESIGN-006 §4.1–§4.9`、`XY-ARCH-005/007/008/009`、`XY-ENG-001 §7.3`、`XY-SPEC-007` 与最新整合原型换源弹层/选项/分组/顶部菜单段落。
- 轻量自动化（日志 `host-a/vs11_single_tests.txt`）：`j_book_switch` **2/0**；`xy-reader-app --lib` **30/0**（均 0 failed / 0 ignored）。
- 门禁/静态（日志 `host-a/vs11_single_fmt_gates.txt`）：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（0001～0011，无 0012+）。
- 当前源码复核（日志 `host-a/vs11_single_source_checks.txt`）：
  - **GAP-035 仍存在**：`on_confirm_switch_options`（`book_switch.rs:453-470`）仍仅写 `AppState.book_switch_options = options & 0xFF` + toast，无 Host/Core/日志；`SwitchBookSource::execute(book_id, detail_key, now_ms)` 仍不接收 options；`app_state.rs:98-99` 与 `main.rs:135-136` 仍会话默认 `11/95`，无持久化；8 项合并语义仍无后端落地。
  - **GAP-036 仍存在**：`MENU_CHECK_AUTHOR`/`MENU_LOAD_DETAIL` 仍无读取逻辑；`on_toggle_switch_menu_option` 仍只翻转位不写日志；`book_switch.rs` 仍仅成功换源（`:846`）一处 `record_reader_log`；候选仍全量预取详情/目录。
  - **GAP-037 仍存在**：`on_switch_verify_tick`（`:685-735`）仍本地计时按 `candidate.chapter_count > 0` 标可用/失败，校验阶段无后端校验用例/网络复核/作者校验/失败原因；`FindBookSourceCandidates` 仍无校验接口。
  - **GAP-038 仍存在**：`BookSwitchFeature` 仍 `error.user_message()`（`:100/143`）；Binder `:801` 仍 `error.user_message()`，`:850`「换源成功，但结束旧阅读会话失败：{error}」与 `:863`「换源成功，但打开新目录失败：{error}」仍直拼 `{error}`；未走 `safe_error_text`。
  - **GAP-039 仍存在**：`switch_book_source.rs` / `book_store.rs` 换源路径仍无 `content_cache_entries` 清理（`grep content_cache|delete_cache` 无命中）；`replace_book_with_chapters` 仍只更新书/目录/进度/书签，旧 `chapter_id` 缓存行成为孤儿；「删除已下载章节」选项仍无后端路径。
  - **OBS-027 仍存在**：`find_book_source_candidates.rs:30-32` 详情失败仍 `continue` 静默丢弃；`:44-46` 目录失败仍 `unwrap_or(0)` 无原因/日志。
  - **OBS-028 仍存在**：`BookSwitchFeature::apply_switch_result` 失败分支（`:140-145`）仍只写 `last_error` 不清 `message`；旧「正在切换书源…」可与错误并存。
- 结论：无新增 GAP/OBS，后续新编号仍自 **GAP-085 / OBS-052** 起；GAP-035～039 与 OBS-027/028 状态不变（待用户确认修复批次）；**VS-11 单轨轻量复核完成，暂不判 A**，真实 UI 待大内存集中补证。
- 待大内存补证清单（VS-11）：桌面壳构建/测试、根全量、Xvfb+openbox 1280×800/960×700/720×520 真实 UI——换源主弹层/候选/初始 3 条/分组筛选/书源管理跳转/换源成功 toast 与新目录/进度书签保留/重启持久化；8 项换源选项默认 95、切换确认 toast、退出重开恢复默认与作者/简介/封面覆盖行为；顶部 `⋮` 四项切换无行为/无日志；`↻` 校验 520ms 本地计时/暂停/完成与失败候选表现；同源/缺失/打开新目录失败文案直出 `invalid input:`/`book not found:` 及旧「正在切换书源…」残留；打开旧章缓存→换源→DB 查 `content_cache_entries` 孤儿与「删除已下载章节」无效果；宽窄屏/深色/115% 布局与 DB 快照。
