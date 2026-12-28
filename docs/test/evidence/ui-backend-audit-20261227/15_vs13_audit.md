# VS-13 本地导入与添加 URL · 阶段 2 垂直切片复核（主机 A 初检）

- 审计日期：2026-12-27
- 排查计划：`XY-PLAN-017`（UI 改造后端闭环与垂直切片复核排查）
- 切片：`VS-13 本地导入与添加 URL`（`XY-IMPL-014` 本地导入与添加 URL 实现记录；叠加核对 TXT 目录规则执行、本地书籍 `is_volume` 消费与最新整合原型“添加本地书籍”链路；遵守 `XY-ARCH-005/007/008/009`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3` 与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` 书架导入段落）
- 主机 A 分支：`task/vs13-audit-a`（基线 `task/vs12-audit-a @ 8305bac`；工作树 `/home/user/Doubao/chats/38461405970773506-vs13-audit-a-20261227`）
- 主机 B：当前仍不可用，本片完成后提供可转发提示词（§7），待主机 B 恢复后依次复核 VS-05～VS-13
- 本轮范围：**只读审计**——未改业务代码、UI、schema、依赖；新增审计文档与 `host-a/vs13_*` 证据
- 初检结论：**暂不判 A**；新增 `GAP-046`～`GAP-053`、`OBS-031`～`OBS-032`，待主机 B 真实 UI/自动化复核与用户确认修复批次；`OBS-003/OBS-004②/GAP-004` 暂停未动，`GAP-012` 仍移交 VS-16

## 1. 范围与不变量核对

`XY-IMPL-014` 分两条入口：本地 TXT 导入（路径输入、编码识别、启用 TXT 目录规则顺序尝试、失败回退内置规则/全文单章、同路径重导事务更新并重定位进度书签、删除书保留源文件）与添加 URL（`scheme://` 校验、`resolve_book_url` 发现源解析目录/详情、`AddBookToShelf` 加书架、重复添加幂等更新目录）。`XY-DESIGN-004 §1.2` 将本地导入/添加 URL 列为 P1 可延后但需诚实提示，当前已实现入口；最新整合原型 `:2113-2114,3637-3653` 把本地书改为书架菜单「添加本地书籍」模态（TXT/EPUB 多选、按文件名生成、自动归入现有「文学」优先分组、关闭模态并 toast）。EPUB、系统原生文件选择器、多选、云上传（明确不上传）为实现记录/平台边界，不直接判 D；本片重点核对当前已实现链路是否满足后端闭环、安全错误文案、异步边界与原型行为差异。

| 不变量 / 原型语义 | 源码 / 实测 | 结论 |
|---|---|---|
| 本地 TXT 仅收 `.txt`，空路径/非文件/空文件/编码失败给出明确错误且不落半成品书 | `import_local_txt_book.rs:56-71` 空路径/扩展名/空章节拒绝；`local_txt.rs:35-47,60-63` metadata/read/decode 严格 UTF-8→GB18030→Big5，错误为 `InvalidInput` 中文；`l_local_import::import_txt_falls_back_to_single_chapter_and_rejects_bad_inputs` 通过；探针空路径/坏扩展/缺失文件均 Err 且无书落库 | 校验和事务满足；**错误文案直出 `invalid input:` 与英文 OS 错误，见 GAP-047** |
| 启用 TXT 目录规则按 `sort_order` 尝试，坏正则跳过，回退内置/全文单章 | `import_local_txt_book.rs:164-202` 过滤启用且含 chapter/volume 的规则、稳定按 `sort_order` 排序、`Err(_) => continue`；`l_local_import::import_txt_applies_enabled_toc_rule_and_reads_chapters`、`import_txt_falls_back_to_single_chapter...` 6/0；探针保存坏正则规则 `sort_order=0` 后导入成功跳过坏规则并由下一条有效规则解析（`rule_name=卷章规则`） | 基本满足；**卷标题 `is_volume` 未在阅读/TOC/计数端正确消费，见 GAP-050；无效规则无诊断见 OBS-031** |
| 同路径重复导入命中同书，事务更新目录并重定位旧进度/书签 | `import_local_txt_book.rs:73-152` 用 `local-txt://{path}` 查 `find_by_source_url`，`relocate_progress`/`relocate_bookmarks` 后单事务 `replace_book_with_chapters`；`l_local_import::reimport_relocates_progress_and_bookmarks_to_new_catalog` 通过 | 同一原始字符串路径下满足；**路径未规范化，同文件不同写法重复建书，见 GAP-051** |
| 删除本地书级联删 `local_book_files` 关系但保留源 TXT 文件；备份可往返映射 | `0009_create_local_books.sql:1-2` `book_id PRIMARY KEY REFERENCES books(id) ON DELETE CASCADE`；`l_local_import::deleting_local_book_cascades_file_record_but_keeps_source_file`、`backup_round_trips_local_book_file_mapping` 通过 | 满足（本片删除保留源文件；移出/硬删进度缓存语义冲突归 VS-12 GAP-040，不重复编号） |
| 章节读取按区间返回正文，支持 UTF-8/GB18030/Big5 | `local_txt.rs:142-161` 按 `local-txt://{start}-{end}` 重读原文件并解码，按解码后文本 char boundary 切片；`l_local_import` 读取验证；探针分卷章节可打开 | 功能满足；**每次读章整本重读+全量解码、导入按规则重复整本解码，大文件风险，见 GAP-046/OBS-031** |
| 添加 URL 校验 `scheme://`，经发现源解析后加书架，重复添加幂等更新目录 | `add_book_by_url.rs:35-57` 校验 scheme/空白后调用 `resolve_book_url` → `AddBookToShelf`；`book_discovery_port.rs` 真实/示例发现源；`l_local_import::add_book_by_url_uses_discovery_and_is_idempotent` 通过；探针重复添加 `created=false`、章数不变 | 创建/更新幂等满足；**旧进度/书签 `chapter_id` 在更新目录时被置空未重定位，见 GAP-049** |
| URL 与本地导入网络/文件 IO 不在 Slint UI 线程执行，不阻塞 | `apps/reader-desktop/src/bindings/import_book.rs:43-79` 两个回调直接调用 `host.import_mut().import_txt` / `add_by_url`；`AddBookByUrl` 同步走发现源抓取；对照同目录搜索/书架/阅读 Binder 走 `AsyncTasks`/后台回调；`XY-ARCH-008 §5.2`「长耗时任务（抓取、解析、导入、备份等）不在 UI 线程直接执行」 | **不满足 → GAP-046（P1）** |
| 失败/成功反馈安全、明确、不串联旧状态 | `features/import_book/feature.rs:25-69` 成功写 `message` 清 `last_error`；失败只写 `last_error=error.user_message()`，不清 `message`；`ImportPage.slint:60-93` 同时按 `message`/`error` 显示两天条 | **不满足 → GAP-047（错误原文）、GAP-048（成功提示残留）** |
| UI 入口/态与最新整合原型一致（书架菜单「添加本地书籍」模态/「导入导出」分开） | 最新原型 `:2113-2114,3637-3653`；当前 `BookshelfPage.slint:581-604` 菜单为「导入 / URL」，`ImportPage.slint:1-167` 为独立页、两个固定路径/URL 表单卡片、页内成功/错误条 | **不一致 → GAP-052**；导入导出入口归 VS-15（C 边界，不判） |
| 导入本地书自动归入书架现有分组（优先「文学」），关闭模态并 toast | 最新原型 `:3639-3652` `fallbackGroup=文学或第一个分组`、按文件名生成、`已添加 N 本本地书籍`；当前 `import_local_txt_book.rs:80-97` `Book::new` 未写 `book_group_members`，落默认组；成功停留页面显示 `已导入《…》` | **不一致 → GAP-053**；多文件/EPUB/系统选择器归 C 边界 |
| 不改 schema/依赖/业务代码 | 本轮只增 `15_vs13_audit.md` 与 `host-a/vs13_*`；迁移仍 `0001`～`0011`，`LATEST_SCHEMA_VERSION=11`；`git status` 仅证据/文档 | 满足（只读审计） |

## 2. 五层链路静态核查

1. **Model / 端口**：`crates/xy-reader-model/src/library/local_txt.rs` 定义 `LocalTxtParserPort`（`parse(path, chapter_rule, volume_rule)`、`parse_whole`）、`ParsedLocalTxt`、`LocalTxtChapterDraft { title,is_volume,start,end }` 与 `parse_local_txt_chapter_url`；`LocalBookStore` 端口及 `LocalBookFile { book_id,file_path,encoding,file_len }`；`Chapter.is_volume`；`BookDiscoveryPort::resolve_book_url`；`BookRepository::replace_book_with_chapters`；`ReadingError` 的 `InvalidInput`/`ContentUnavailable` `user_message()` 保留英文 code 前缀（`error.rs`）。
2. **UseCase**：`crates/xy-reader-app/src/library/usecases/import_local_txt_book.rs`（203 行）：trim 路径→扩展名校验→`parse_with_rules`→`Book::new`/已存在书更新→`local-txt://{path}` 幂等键→回读旧进度/书签→`relocate_progress`/`relocate_bookmarks`→生成 `Chapter`（`is_volume` 透传）→单事务 `replace_book_with_chapters(..., Some(&local_file))`；`add_book_by_url.rs`（60 行）校验 `scheme://`、无空白/控制字符→`BookDiscoveryPort::resolve_book_url`→`AddBookToShelf::execute`；`add_book_to_shelf.rs:28-110` 查同 `source_key/source` URL 已有书，已存在时仍 `replace_book_with_chapters(&book, &chapters, None, &[], None, now_ms)`，不重定位进度书签；`load_shelf_book_info.rs:34` 统计章节数已过滤 `!is_volume`，但 `ImportLocalTxtBook` 的 `total_chapter_count` 与成功 message 未过滤。
3. **Data / Store**：`book_store.rs:83-105` `replace_book_with_chapters` 单事务 `upsert_book`→`insert_chapters_tx`（先 `DELETE FROM chapters WHERE book_id=?` 再以**新 UUID** 重插，`:243-280`）→可选 `save_local_file_tx`→可选 `save_progress_tx`→`update_bookmarks_tx`（只 UPDATE 传入行，不删除/清旧）；`0001` 的 `read_progress.chapter_id REFERENCES chapters(id) ON DELETE SET NULL`、`0007` 的 `bookmarks.chapter_id REFERENCES chapters(id) ON DELETE SET NULL` 使旧进度/书签在目录替换后 `chapter_id` 被 FK 置空；`0009` `local_book_files` 级联；`LocalTxtFileSource::fetch_text`（`local_txt.rs:142-161`）每次读章 `std::fs::read` + `decode_text` 整本再切片。
4. **Host / 装配**：`xy-reader-local` 提供生产 `LocalTxtParser`/`LocalTxtFileSource`；`ReaderSliceHost` 暴露 `import()/import_mut()`、`rules_mut()` 与 `ChapterSourceAdapter` 组合 `CompositeDiscovery`（内置示例源或真实书源，取决于启用源）；`TypedChapterSource` 将本地书路由到 `LocalTxtFileSource`；`l_local_import` 6/0、`xy-reader-app --lib` 30/0 验证装配。
5. **Binder / UI**：`apps/reader-desktop/src/bindings/import_book.rs`（81 行）`on_import_local_txt`（:43-58）与 `on_add_book_url`（:64-79）直接同步执行用例、读 `snapshot()` 回填 `import_message/import_error`、成功后清输入并 `refresh_shelf_view`；路由 `ShelfUi.import-or-url`→`Route::Import`（`navigation.rs`）、`ImportPage.slint`（167 行）两卡片：TXT 绝对路径输入 + 按钮、URL 输入 + 按钮，顶部返回「← 书架」，中部成功/错误两个独立条；`page_ui.slint`/`app.slint:383-412` 接线；书架菜单入口在 `BookshelfPage.slint:590-604`。

## 3. 验证与证据（全部真实执行）

证据目录：`docs/test/evidence/ui-backend-audit-20261227/host-a/`

| 检查 | 命令/对象 | 真实结果 | 日志 |
|---|---|---|---|
| 本地导入/URL 集成回归 | `cargo test -p xy-reader-app --test l_local_import --offline -j 1` | **6 passed / 0 failed / 0 ignored**（TXT 规则导入与读章、回退全文单章/坏输入、重导重定位进度书签、URL 导入幂等、本地映射备份往返、删书保留源文件） | `vs13_tests.txt` |
| Local crate 单测 | `cargo test -p xy-reader-local --lib --offline -j 1` | **0 passed / 0 failed**（该 crate 无单元测试目标；功能由 `l_local_import` 覆盖） | `vs13_tests.txt` |
| App 层单测 | `cargo test -p xy-reader-app --lib --offline -j 1` | **30 passed / 0 failed / 0 ignored** | `vs13_tests.txt` |
| 临时只读探针 | 临时 `crates/xy-reader-app/tests/vs13_probe.rs`（已删源码，仅留日志） | **1 passed / 0 failed**；实测错误文案、成功提示残留、URL 重导后进度/书签 `chapter_id=None`、分卷章节空白页、同文件变体路径重复建书、坏正则跳过 | `vs13_probe.txt` |
| 格式 | 根 workspace `cargo fmt --check`；`apps/reader-desktop` 同命令 | 均 exit 0（临时探针删除后执行） | `vs13_format_and_gates.txt` |
| UI 门禁 | `python3 tools/ui_gate.py` | `app.slint=742 行；errors=0 warnings=0` | 同上 |
| 引擎门禁 | `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']`，errors=0 warnings=0 | 同上 |
| Schema | 迁移目录 + `LATEST_SCHEMA_VERSION` | `0001`～`0011`，`LATEST_SCHEMA_VERSION=11`，无 `0012+` | 同上 |

探针关键实测（原文摘录，非推测）：

- `err_blank_path=Some("invalid input: TXT 文件路径不能为空")`、`err_bad_ext=Some("invalid input: 仅支持导入 .txt 文件")`
- `err_missing=Some("invalid input: 无法读取 TXT 文件：No such file or directory (os error 2)")`
- `err_unknown_fixture_url=Some("chapter content unavailable: 当前内置示例源未收录该 URL：fixture://nope（可用示例：fixture://yanhai）")`
- `err_bad_url=Some("invalid input: URL 格式无效，应包含 scheme://")`
- `after_ok message=Some("已导入《残留提示》：1 章 · UTF-8 · 内置目录规则") error=None` → 随后空路径失败：`after_fail_keeps_message message=Some("已导入《残留提示》：…") error=Some("invalid input: TXT 文件路径不能为空")`（两条同时存在）
- `url_readd created=false chapters_before=3 chapters_after=3 old_ch1=… new_ch1=…`（ID 不同）；`url_readd_progress chapter_id=None chapter_url=fixture://yanhai/1 chapter_index=1 title=第二章 渡口`；`url_readd_bookmarks count=1 chapter_id=None chapter_index=1 title=第二章 渡口`
- `volume_import result_chapters=3 total_chapter_count=3 snapshot_message=Some("已导入《分卷书》：3 章 · UTF-8 · 卷章规则")`；`volume_chapter idx=0 title=第一卷 风起 is_volume=true`、`idx=1 第一章 开端 false`、`idx=2 第二章 灯下 false`
- `volume_open status=Ready title=Some("第一卷 风起") text_len=0 text_contains_vol_heading=false text="" can_next_chapter=true`（卷条被当正文打开为空白页且可继续下一章）
- `dup_path first_created=true second_created=true same_book=false shelf_before=3 shelf_after=5`、`dup_path local_file_exists=true`（绝对路径 `…/重复同文件.txt` 与 `…/sub/../重复同文件.txt` 生成两本）
- `bad_rule_fallback created=true chapters=1 rule_name=卷章规则`（`sort_order=0` 的坏正则规则被跳过，未阻断导入，由下一条有效规则命中）

条件与限制：`vs13_tests.txt` 中测试编译出现 `tests/support` 的 `dead_code` warning（未用辅助方法），不影响测试结论；主机 A 2 vCPU/3.9 GiB 单线程 `--offline -j 1`（本轮 `l_local_import + xy-reader-local + app lib` 联合命令实际约 3 分钟编译 + 1.46s 运行，探针增量约 35s），未跑全 workspace 全量，未构建当前基线桌面壳真实 UI（无当前桌面构建产物；旧构建截图不作当前基线证据）；Android NDK、真实外网书源 URL 抓取、系统文件选择器、真实桌面 UI 未执行，不声称通过。

## 4. 缺口（GAP）

> 编号续既有：上一片 VS-12 到 `GAP-045`、`OBS-030`。本片新增 `GAP-046`～`GAP-053`、`OBS-031`～`OBS-032`。`XY-IMPL-014` 写于旧壳/旧路径阶段，旧路径/旧测试位置不记缺陷；系统原生文件选择器、EPUB 导入、多文件、流式大文件索引为实现记录/平台边界，已在 §5 说明。

| 编号 | 级别/类别 | 位置 | 问题与证据 | 修复方向 |
|---|---|---|---|---|
| **GAP-046** | **P1 / D+E（UI 线程同步执行网络/文件导入，违反长任务异步规范）** | `apps/reader-desktop/src/bindings/import_book.rs:43-79`；`crates/xy-reader-app/src/search/usecases/add_book_by_url.rs:35-57`；`crates/xy-reader-app/src/library/usecases/import_local_txt_book.rs:68,164-202`；`crates/xy-reader-local/src/local_txt.rs:35-47,142-161`；`XY-ARCH-008 §5.2`；对照 `bindings/bookshelf.rs`/`search.rs`/`reader.rs` 的 `AsyncTasks` | 两个 Slint 回调直接同步调用 `import_txt`/`add_by_url`，未走后台任务/请求代号。`add_by_url` 会同步调用发现源 `resolve_book_url`（真实书源时将进行网络详情+目录抓取，受超时/重试影响）；`import_txt` 对每条启用 TXT 规则各 `std::fs::read`+整本解码一次，失败再回退内置/全文，导入大文件会阻塞 UI；导入后 `LocalTxtFileSource::fetch_text` 每章又整本读取解码（内部已知增强边界）。现无 loading/按钮禁用/过期结果取消，用户在等待期间窗口无响应、可能重复点击。 | 在 `import_book.rs` 走既有 `AsyncTasks`（或专用 Import 请求代号）：把 `import_txt`/`add_by_url` 放到后台任务，完成后回 UI 线程应用 snapshot/刷新书架/设置 `import-busy`；在途时禁用两按钮并忽略重复提交；切页/关闭时作废结果或回填前校验路由；补异步完成/失败/切页竞态测试。若本轮不做异步，至少必须将网络 `add_by_url` 异步并把 TXT 解析移出 UI 线程，不能保留同步两入口。 |
| **GAP-047** | P2 / D+E（导入/URL 错误文案直出英文前缀、OS 错误与示例 URL） | `crates/xy-reader-app/src/features/import_book/feature.rs:39-41,64-66`；`apps/reader-desktop/src/bindings/import_book.rs:53-54,74-75`；`apps/reader-desktop/ui/pages/ImportPage.slint:78-93`；`crates/xy-reader-local/src/local_txt.rs:35-45`；`crates/xy-reader-app/src/test_support/native_source/discovery.rs:159-165`；`XY-ENG-001 §7.3`；探针 `host-a/vs13_probe.txt` | Feature `error.user_message()` 对 `InvalidInput`/`ContentUnavailable` 仍保留英文 code 前缀；探针实测 `invalid input: TXT 文件路径不能为空`、`invalid input: 仅支持导入 .txt 文件`、`invalid input: 无法读取 TXT 文件：No such file or directory (os error 2)`、`invalid input: URL 格式无效，应包含 scheme://`、`chapter content unavailable: 当前内置示例源未收录该 URL：fixture://nope（可用示例：fixture://yanhai）`；`ImportPage` 直接显示 `root.error`，未走 `safe_error_text`。与 GAP-019/024/026/038/043 同族。 | 在 `BookImportFeature`/Binder 统一走 `safe_error_text`（动作级中文兜底：导入 TXT 失败/添加 URL 失败），保留业务中文原因，对 OS/底层原因固定为“文件无法读取，请检查路径与权限”等安全文案，最多给出扩展名冲突等明确业务字段；不得显示 `invalid input:`、`chapter content unavailable:`、`os error` 与示例 URL 细节；技术细节写 stderr/日志；补错误文案单测（空路径/坏扩展/缺失文件/坏 URL/未知 URL/缺源）。 |
| **GAP-048** | P2 / D+UI（成功提示在后续失败后残留，成功/错误条同时显示） | `crates/xy-reader-app/src/features/import_book/feature.rs:25-69`（错误分支 39-41、64-66 未清 `message`）；`apps/reader-desktop/ui/pages/ImportPage.slint:60-93`；探针 `host-a/vs13_probe.txt` | 任一动作成功后 `message` 置值；随后另一动作失败时只写 `last_error`，不清旧 `message`。探针先成功导入《残留提示》，再空路径失败，snapshot 同时返回 `message=Some("已导入《残留提示》…")` 与 `error=Some("invalid input: …")`，UI 渲染绿色成功条 + 红色错误条，用户会误以为后一动作也成功或不知道哪条对应当前操作。 | `import_txt`/`add_by_url` 失败分支同步 `self.message = None`（或统一改为单一 `Feedback { kind, text }` 状态，成功/失败互斥）；成功/失败交替操作后 `snapshot()` 只保留当前反馈；补 Binder 投影与真实 UI 回归（成功→失败不残留、失败→成功清错误）。 |
| **GAP-049** | P2 / D+B（URL 重复添加更新目录后旧进度/书签 `chapter_id` 被置空，未重定位） | `crates/xy-reader-app/src/library/usecases/add_book_to_shelf.rs:50-53,98`；`crates/xy-reader-store/src/database/stores/book_store.rs:83-105,243-250,343-364`；`0001_reader_slice_baseline.sql:92-95`；`0007_create_bookmarks.sql:6`；`XY-SPEC-007`“更新目录不清空 read_progress；已有进度由章节 ID/URL 重新关联”；探针 `host-a/vs13_probe.txt` | `AddBookToShelf` 对已存在书仍调用 `replace_book_with_chapters(&book, &chapters, None, &[], None, now_ms)`：`insert_chapters_tx` 先删旧 `chapters` 再以新 UUID 重插；`read_progress.chapter_id`、`bookmarks.chapter_id` 为 `ON DELETE SET NULL`，旧行未被重定位更新。探针重复 `add_by_url("fixture://yanhai")` 得 `created=false`、`chapters_before=3 chapters_after=3` 但 `old_ch1`≠`new_ch1`，`read_progress.chapter_id=None`、`bookmark.chapter_id=None`（`chapter_url/index/title` 仍在）；本地 TXT 重导已有 `relocate_progress`/`relocate_bookmarks`，URL 路径缺失。当前阅读续读可按 `chapter_url`/索引兜底，但稳定 ID 关联丢失，后续目录顺序变化/书签按 chapter_id 操作会错位。 | 让 `AddBookToShelf` 在 `existing.is_some()` 时复用/抽取公共的 `relocate_progress`/`relocate_bookmarks`（先读旧进度与旧书签，再与新目录按 URL/标题/序号匹配）并传给 `replace_book_with_chapters`；或抽 `replace_catalog_with_relocation` 单事务用例供本地/URL 共用。补集成测试：URL 导入→读章存进度+书签→重复 `add_by_url`→断言 `chapter_id` 指向新章且 URL/顺序一致、重启仍续读/书签可跳；覆盖源目录变更/删除章边界。 |
| **GAP-050** | P2 / D+B+UI（TXT 卷规则 `is_volume` 卷条被当普通章节：可打开空白页、计入章数/提示、参与前后章） | `crates/xy-reader-local/src/local_txt.rs:73-101`；`crates/xy-reader-app/src/library/usecases/import_local_txt_book.rs:98,158`；`crates/xy-reader-app/src/library/usecases/load_shelf_book_info.rs:34`；`crates/xy-reader-app/src/features/reader/feature.rs`（章节列表/`can_next_chapter`/前后章未过滤 `is_volume`）；读章 `local_txt.rs:142-161` 对卷区间返回空串；最新原型无分卷说明但 `XY-IMPL-014` 明列 `volume_rule`；探针 `host-a/vs13_probe.txt` | 探针保存 `chapter_rule` + `volume_rule` 后导入含「第一卷 风起 / 第一章 开端 / 第二章 灯下」文件：`result_chapters=3 total_chapter_count=3`、`message=已导入《分卷书》：3 章…`，章节表 `is_volume=true` 的卷条 idx0 保留；`open_at(id,0,0)` 返回 `Ready`、`title=Some("第一卷 风起")`、`text_len=0`（空白页）、`can_next_chapter=true`；`load_shelf_book_info` 按 `!is_volume` 算 2 章，与 `total_chapter_count=3`、导入提示 3 章不一致；阅读目录/上下章未跳过卷条。 | 统一卷语义：1）计数/导入提示/`total_chapter_count` 只算正文章（或显示总条目同时给正文章数，文档定口径）；2）阅读目录若展示卷行，必须标为卷且不可点开、`open_at` 防御性拒绝/跳到下一正文章，上下章/自动翻页跳过 `is_volume`；或 3）若暂不支持卷展示，导入时不要把卷条写入 `chapters`（作为前置标题并入首章文本），并在 `XY-IMPL-014` 明示。补 `volume_rule` 集成测试：卷数/章数/目录/前后章/空白页/重导重定位。 |
| **GAP-051** | P2 / D+B（同文件不同路径写法重复建书，幂等键未规范化） | `crates/xy-reader-app/src/library/usecases/import_local_txt_book.rs:56,73-76`；`crates/xy-reader-app/src/library/usecases/add_book_to_shelf.rs`（URL 键按源 URL）；`XY-IMPL-014 §1`“按 `local-txt://{path}` 幂等查找”；探针 `host-a/vs13_probe.txt` | 幂等键直接拼接用户输入 `path.trim()`，未做绝对化/规范化；UI 文案要求绝对路径，但后端未拒绝相对路径、未消解 `.`/`..`/重复分隔符/符号链接。探针同一文件先以绝对路径导入、再以 `…/sub/../重复同文件.txt` 导入：`first_created=true second_created=true same_book=false`，书架 3→5（另含前序书），产生两本相同内容、各自 `local_book_files` 映射的书，破坏“同文件重导幂等”。 | 导入前把路径规范化为绝对路径并尽可能 `canonicalize`（不存在则报错；保留原显示路径策略需与 `book_url` 分开），以规范化路径作 `local-txt://` 幂等键与 `local_book_files.file_path`；`..`/`.`/相对路径统一折叠；补测试：相对/绝对、带 `..`、重复分隔符、符号链接、大小写（平台相关）都命中同一本；已有旧键迁移策略需评估（无 schema 变化，重导找旧键可兼容）。 |
| **GAP-052** | P2 / D+UI+E（导入入口/页面形态与最新整合原型不一致） | 最新整合原型 `ui-prototype-paper-ink-integrated-v1.html:2108-2115,3637-3653`；当前 `apps/reader-desktop/ui/pages/BookshelfPage.slint:581-604`（菜单「导入 / URL」）；`apps/reader-desktop/ui/pages/ImportPage.slint:1-167`；`apps/reader-desktop/src/navigation.rs`（`Route::Import` 独立页）；`XY-DESIGN-004 §1.2`；`XY-ARCH-008/009` | 最新原型书架菜单为「分组管理 / 书架管理 / 导入导出 / 添加本地书籍」；「添加本地书籍」打开模态（dropzone 选择本地 TXT/EPUB、单/多选、说明不上传云端），本地书导入后关闭模态并 toast。当前入口叫「导入 / URL」，进入独立页 `ImportPage`（两固定高度卡片：本地 TXT 路径输入框 + 添加 URL 输入框），无模态/拖放选择，成功停留页面显示页内消息且 URL 入口不在最新原型中；`XY-ARCH-008` 旧口径写“Import 临时独立页”，与最新原型 modal 口径冲突。原生文件选择器、多选、EPUB 为平台/范围边界（C，不判），但入口命名/形态/反馈路径差异是真实 UI 偏差。 | 产品先确认 VS-13 的目标交互口径并同步 `XY-DESIGN-004`/原型/`XY-ARCH-008`：**方案 A（对齐最新原型）**：书架菜单改「添加本地书籍」→模态，优先用原生选择器（平台不支持时用路径输入 fallback 并在模态内诚实说明），成功后关闭模态+toast+按 GAP-053 归组；URL 添加另设「添加网络书籍」入口或明确保留扩展区，不影响原型模态主路径。**方案 B（保留当前独立页）**：修订原型/设计文档登记当前独立页为 P1 落地形态并统一命名（避免「导入 / URL」与原型菜单不一致），至少把成功反馈改为离页/关闭+toast以统一反馈。补主机 B 宽/窄屏真实 UI 对照。修复前需确认系统文件选择器是否在本轮平台能力边界内。 |
| **GAP-053** | P2 / D+B+UI（导入本地书未按原型归入现有分组，优先「文学」） | 最新整合原型 `:3639-3652`（`fallbackGroup=state.shelfGroups.includes('文学')?'文学':(state.shelfGroups[0]||'未分组')`）；`crates/xy-reader-app/src/library/usecases/import_local_txt_book.rs:78-106`（未写分组）；`add_book_to_shelf.rs:28-110`；`book_group_store.rs` 默认组逻辑；`bindings/import_book.rs` | 最新原型明确本地书“按文件名生成书名，归入书架现有分组（优先「文学」），并以 0% 进度出现”；当前 `ImportLocalTxtBook` 只 `Book::new`/更新 books+chapters+local_file，未调用 `BookGroupRepository`/移动分组，导入书不在「文学」而在「默认」；若用户有现有「文学」分组，导入后仍需手动移动，与原型不符。`AddBookToShelf` 同样无分组参数（URL 书是否需默认组可另议）。 | 产品确认本地导入归组规则后实现：在导入事务前解析目标组（现有「文学」优先，否则默认/第一个可用分组；不得为演示创建不存在的「文学」组，按当前真实分组表），将 `book_id` 写入 `book_group_members`（单事务或 `BookGroupRepository::assign/move` 原子化）；重导同书幂等不重复/不改已手动移组（仅在首次创建时套默认组）；补测试：存在/不存在「文学」、已有手动分组后重导不覆盖、书架当前分组切换可见。若原型该行为仅演示，则在原型/文档降级为 OBS，不算 D。 |

## 5. 观察项（OBS）与边界（C）

- **OBS-031（大文件整体解码/逐规则重复读盘、坏规则静默跳过，P3/已登记部分增强边界）**：`local_txt.rs:35-47` 每次 `parse`/`parse_whole`/`fetch_text` 都 `std::fs::read`+`decode_text` 整本；`import_local_txt_book.rs:179-201` 每条启用 TXT 规则各调用一次 `parser.parse`（无文件内容复用），全失败后再内置/全文各读一次；有 N 条启用规则时导入最坏 O(N) 次整本读取+解码，每章阅读再各一次整本读取+解码。`XY-IMPL-014` 已把“大文件流式按需索引（当前按需读取时整体解码）”列为后续增强，但未量化该边界对 UI 阻塞的叠加影响。另 `import_local_txt_book.rs:188-190` 的 `Err(_) => continue` 对坏正则/文件读取错误全部静默跳过，无日志/无提示；探针坏正则规则跳过符合记录，但用户无法知道哪条规则失效（`XY-IMPL-014` 已声明单条无效规则跳过，不判 D；建议在修复 GAP-046 时一并改为记录日志/给出“规则无效已跳过”诊断，并复用一次解码文本/使用现有流式 TXT 索引）。
- **OBS-032（`XY-IMPL-014` 文档路径/能力描述滞后，P3/E）**：记录仍写 `apps/reader-slice`、`crates/xy-reader-host/tests`、`crates/xy-reader-host/src/platform/local/txt.rs` 等旧路径，实际生产实现位于 `crates/xy-reader-app/src/{features/import_book,library/usecases,search/usecases}`、`crates/xy-reader-local/src/local_txt.rs`、`apps/reader-desktop/src/bindings/import_book.rs`、`crates/xy-reader-app/tests/l_local_import.rs`；记录“真实网络书源 URL 抓取（`resolve_book_url` 当前由内置示例发现源实现，示例 `fixture://yanhai`）”也已滞后：当前 `CompositeDiscovery`/native `resolve_book_url` 在启用真实书源时支持真实发现源解析，示例源仅本地模式。建议文档同步时更新路径与能力说明，不单独判 GAP。
- **C 边界（不判 D）**：
  - `XY-IMPL-014` 旧路径/旧测试位置、旧验收数字（旧 11 passed 等）属历史写法，不因旧路径/历史计数记缺陷；本片以当前 `l_local_import` 6/0 与 `app lib` 30/0 为准。
  - 系统原生文件选择器（当前为路径文本输入）、一次多选、EPUB 导入、拖放文件、云端上传（明确本地不上传）、流式大文件索引/更高性能解码：`XY-IMPL-014 §2/§4` 已登记为后续增强或不做，`XY-ARCH-008/009` 平台能力矩阵把文件选择列为缺口/后续；不按假闭环判 D，但 GAP-052 只就入口/形态/反馈与最新原型的差异要求确认口径。
  - 删除本地书保留源文件（`l_local_import` 覆盖）满足 `XY-IMPL-014`；书架“移出书架/删除保留进度缓存”语义冲突归 VS-12 GAP-040，不重复编号。
  - TXT 规则管理页面（新建/编辑/验证/保存/启停/删除）归 VS-09 GAP-025～029；替换净化规则归 VS-10；本片只核对导入时规则消费与 `is_volume` 下游。
  - 真实外网源 URL 解析、网络超时/重试/取消、Android 分享导入/文件权限未执行，归主机 B/后续平台验收；不声称通过。
  - `OBS-003/OBS-004②/GAP-004` 暂停未动，`OBS-005/006/007` 未纳入，`GAP-012` 仍移交 VS-16。

## 6. UI 与原型对照摘要（本片相关）

- 最新整合原型书架菜单（`:2108-2115`）包含「分组管理 / 书架管理 / 导入导出 / 添加本地书籍」；「添加本地书籍」模态（`:3637-3653`）：dropzone 标题「选择本地书籍」、说明「支持 TXT / EPUB，可一次选择单个或多个文件；本地书籍不会上传云端」、`input type=file accept=".txt,.epub" multiple`；成功回调 `addLocalBooks` 按文件名生成书名、本地导入作者、自动归组（「文学」优先，否则第一个分组/未分组）、0% 进度、关闭模态、toast「已添加 N 本本地书籍」；菜单省略导出导入（属 VS-15）和书架管理弹层差异见 VS-12 OBS-029，不重复编号。
- 当前 `ImportPage.slint`（167 行）为独立路由页：顶部 44px 返回「← 书架」+ 标题「导入 / URL」；两个固定高度 178/190px 卡片「导入本地 TXT」（说明填写绝对路径、支持章节规则；输入框 + 按钮）与「添加网络地址」（说明填写书籍页面或文本链接、添加后对应书源解析；输入框 + 按钮）；顶部两个独立消息条 `message`/`error`；无文件选择器、无模态/拖放、无多选、无「文学」自动归组、无关闭+toast。`BookshelfPage.slint:581-604` 菜单项为「导入 / URL」（触发 `open-import`），不是最新原型「添加本地书籍」。
- 与原型一致的已有能力：TXT 路径文本输入 fallback（平台边界内）、编码识别 UTF-8/GB18030/Big5、TXT 规则与内置/全文回退、同路径重导保进度书签、删除书保留源文件、错误/成功反馈条均有真实 Binder 接线（非假状态）；差异集中在 **异步线程边界 GAP-046、错误反馈安全与互斥 GAP-047/048、URL 重导关联 GAP-049、卷条消费 GAP-050、路径幂等 GAP-051、入口形态 GAP-052、原型归组 GAP-053**。
- 本片主机 A 未构建当前基线桌面壳、未取得当前基线真实 UI 截图；以上为当前源码 + 最新整合原型静态对照，最终以主机 B 当前基线 1280×800 / 720×520 真实 UI 复核为准。

## 7. 主机 B 可转发提示词（VS-13 只读复核）

> 状态：主机 B 当前仍不可用，恢复后转发以下提示词即可；不要修改业务代码/UI/schema/依赖。

```text
请基于主机 A 已推送的 `origin/task/vs13-audit-a` 新建独立工作树与分支 `task/vs13-audit-b`（若远端存在同名分支先确认，禁止 force push/改写历史/推 main）。这是 XY-PLAN-017 阶段 2 的 VS-13「本地导入与添加 URL」只读复核任务，禁止修改业务代码、UI、schema、迁移或依赖，只允许在 `docs/test/evidence/ui-backend-audit-20261227/` 下新增 `remote-vs13-b.md` 与 `remote-vs13-b*` 证据文件，并提交推送 `task/vs13-audit-b`。

请先读：`docs/test/evidence/ui-backend-audit-20261227/15_vs13_audit.md`（主机 A 初检报告）、`01_slice_audit_matrix.md`、`02_ui_delta_matrix.md`、`03_gap_register.md`、`04_evidence_index.md`、`docs/plan/XY-PLAN-017*`、`docs/engineering/XY-IMPL-014*`、`docs/design/XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-ARCH-005/007/008/009`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3` 与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`（菜单约 2108-2115、添加本地书籍模态约 3637-3653、书架空态/管理段）。遵守只读排查：不改业务代码/UI/schema/依赖/迁移，不碰 OBS-003/OBS-004②/GAP-004 暂停项与 GAP-012（移交 VS-16）；`ImportPage`/`Route::Import` 与 `l_local_import` 属 VS-13，TXT 规则管理页归 VS-09 不重复全量。

复核目标：
1. 静态核对当前基线 `crates/xy-reader-local/src/{local_txt.rs,txt.rs}`、`crates/xy-reader-app/src/library/usecases/{import_local_txt_book.rs,add_book_to_shelf.rs,load_shelf_book_info.rs}`、`crates/xy-reader-app/src/search/usecases/add_book_by_url.rs`、`crates/xy-reader-app/src/features/import_book/{feature.rs,state.rs}`、`crates/xy-reader-app/src/{composite_discovery.rs,test_support/native_source/discovery.rs}`、`book_store.rs`/`book_repository.rs`/`0001/0007/0009` 迁移、`bindings/import_book.rs`、`ui/pages/ImportPage.slint`、`ui/pages/BookshelfPage.slint` 菜单入口、`navigation.rs`/`window.rs`/`app.slint`，确认主机 A 的行号、五层链路与卷/URL 重导口径。
2. 在当前基线构建的桌面壳真实 UI（1280×800 宽屏与 720×520 窄屏）复现：
   - 主链路：书架更多菜单打开「导入 / URL」→ 返回；准备隔离 TXT（UTF-8 多章、GB18030 中文、空文件、非 txt 扩展、缺失路径、单章无标题）依次导入并核对书架出现/消息条/编码/章节数/阅读能否打开；保存 TXT 规则（可选卷规则）后导入含卷文件验证分卷与章数；同路径重导检查进度书签是否保；删除本地书确认源文件仍在；添加 `fixture://yanhai` 及无效 URL/未知 URL，重复添加同一 URL 核对幂等提示与目录更新；记录全部点击耗时与窗口是否卡顿（GAP-046）。
   - GAP-046：真实 UI 操作大 TXT（如 10–50MB 或尽量大）与真实/示例 URL 添加时窗口是否无响应（可观察转圈/点击无响应/延迟），并静态核对 `bindings/import_book.rs` 是否同步调用；不修改业务代码做延迟注入，只用隔离大数据文件或真实源超时观察，并在报告写清限制。
   - GAP-047：触发空路径、非 txt、缺失文件、空文件、坏 URL、未知示例 URL，截图记录 `ImportPage` 错误条是否含 `invalid input:`/`chapter content unavailable:`/`No such file or directory (os error…)`/示例 URL/内部 ID；对照 `safe_error_text` 安全文案标准。
   - GAP-048：先成功导入一本再触发空路径/坏扩展失败，截图确认页内是否同时残留绿色成功条与红色错误条。
   - GAP-049：用 `fixture://yanhai` 导入→打开第二章保存进度并添加书签→再次添加同一 URL 触发目录更新→查隔离 DB（只读 sqlite/导出）`read_progress.chapter_id`、`bookmarks.chapter_id` 是否被置空、`chapter_url/index/title` 是否仍在，并验证阅读续读/书签跳转是否仍正常；记录 DB 快照与截图。
   - GAP-050：保存 `chapter_rule`+`volume_rule` 规则导入含“第一卷/第一章/第二章”TXT→核对导入消息章数、书籍详情/书架章数、打开卷条是否空白页、前后章/目录是否把卷当正文；截图记录。
   - GAP-051：同一文件用绝对路径与 `dir/sub/../file.txt` 两种写法各导入一次→确认书架是否出现两本同名同内容书、DB `local_book_files` 是否两行；若 UI 只能输入绝对路径仍可输入含 `..` 的绝对路径验证。
   - GAP-052/053：对照最新原型截图/结构：当前菜单是否叫「导入 / URL」而非「添加本地书籍」、是否独立页而非模态、是否缺文件拖放/选择器/多选（区分 C 边界：原生选择器/EPUB/多选列为平台边界不判 D）、导入后是否停留页面而非关闭+toast、是否自动归入现有「文学」分组（先建「文学」分组再导入验证）、页内固定高度卡片在 1280×800/720×520 与长文案/长错误下是否溢出或截断；同时核对 `BookshelfPage.slint` 菜单是否仍无「导入导出」（归 VS-15 OBS-029，不重复判）。
   - OBS-031/032 与 C：确认大文件按规则重读次数/坏规则静默跳过现象（可用只读代码+探针/耗时记录）、核对 `XY-IMPL-014` 旧路径/“仅 fixture”描述是否与当前不符；不把旧路径、系统选择器/EPUB/多选/流式索引边界直接判 D。
3. 复跑定向验证（4 GiB/单线程约束可用 `--offline -j 1`，记录真实数字）：`cargo test -p xy-reader-app --test l_local_import --offline -j 1`、`cargo test -p xy-reader-local --lib --offline -j 1`、`cargo test -p xy-reader-app --lib --offline -j 1`、`python3 tools/ui_gate.py`、`python3 tools/engine_gate.py`、`cargo fmt --check`（必要时在桌面壳目录追加同命令）；受限未执行项如实写明，不得把旧构建截图当当前基线证据。
4. 若发现新问题按 GAP-054+ / OBS-033+ 续编号，并同步更新报告、01/02/03/04（仅新增/更新 VS-13 复核结论，不改写主机 A 证据）；交付 `remote-vs13-b.md` 含：环境与时间、构建/启动方式、测试真实结果表、每条 GAP/OBS 的验证结论（确认/否定/需补充）、真实 UI 截图清单与观察、新增问题、受限未执行项、提交哈希与推送分支。完成后把分支与证据路径回报给用户/主机 A。
```

## 8. 本轮文档同步

- 新增：`15_vs13_audit.md`、`host-a/vs13_tests.txt`、`host-a/vs13_probe.txt`、`host-a/vs13_format_and_gates.txt`。
- 同步：`01_slice_audit_matrix.md`（标题/状态行/VS-13 行/§3.12/§4/§16）、`02_ui_delta_matrix.md`（标题/状态/§1.11/§3/§17）、`03_gap_register.md`（GAP-046～053、OBS-031～032、优先级建议）、`04_evidence_index.md`（§22）、`docs/plan/XY-PLAN-017*`（状态/适用基线/切片表/§8.9/changelog）、`README.md`、`00-项目文档总索引.md`（v5.06）、`docs/guide/XY-OVERVIEW-001*`（补记 27）。
- 未改：生产代码、UI、迁移/schema、依赖、`Cargo.lock`。

## 9. 单轨轻量复核（2026-12-28，当前审计链 `task/stage3-audit-a @ 05016bd`）

- 背景：按 `XY-PLAN-017 §6` 单轨策略，不再等待 `task/vs13-audit-b` 双轨复核；当前 4 GiB 主机在最新审计链做静态/源码/轻量自动化复核，真实 UI 与桌面壳/根全量进待大内存集中补证清单。
- 基线/范围：`task/stage3-audit-a @ 05016bd`；仅改审计文档/证据，不改业务代码/UI/schema/依赖。核对 `XY-IMPL-014`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-ARCH-005/007/008/009`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3` 与最新整合原型「添加本地书籍」段落。
- 轻量自动化（日志 `host-a/vs13_single_tests.txt`）：`l_local_import` **6/0**；`xy-reader-local --lib` **0/0**（无单测目标）；`xy-reader-app --lib` **30/0**（均 0 failed / 0 ignored）。
- 门禁/静态（日志 `host-a/vs13_single_fmt_gates.txt`）：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（0001～0011，无 0012+）。
- 当前源码复核（日志 `host-a/vs13_single_source_checks.txt`）：
  - **GAP-046 仍存在（P1）**：`bindings/import_book.rs:42-80` 两个回调仍同步调用 `host.import_mut().import_txt`/`add_by_url`，未走 `AsyncTasks`/请求代号/loading/禁用；`add_by_url` 仍同步走发现源抓取，`import_txt` 仍同步按规则重复读盘解码。
  - **GAP-047 仍存在**：`BookImportFeature` 失败仍 `error.user_message()`；Binder/ImportPage 仍原样投影 `snapshot.error`，无 `safe_error_text`；`invalid input:`/`chapter content unavailable:`/OS 错误/示例 URL 仍可直出。
  - **GAP-048 仍存在**：`BookImportFeature` 两个失败分支仍只写 `last_error`、不清 `message`；`ImportPage` 仍同时渲染 `message`/`error` 两条，成功条可与新错误并存。
  - **GAP-049 仍存在**：`AddBookToShelf::execute_with_group` 对已存在书仍直接调用 `replace_book_with_chapters(..., None, &[], None, now_ms)`，未读旧进度/书签做重定位；`insert_chapters_tx` 重插新 UUID + FK `ON DELETE SET NULL` 仍会把 `read_progress.chapter_id`/`bookmarks.chapter_id` 置空。
  - **GAP-050 仍存在**：`is_volume` 只用于部分计数/定位（`load_shelf_book_info` 等），阅读 Feature/`ReaderPage`/`load_chapter` 无 `is_volume` 过滤；卷条仍进入章节表并可被 `open_at` 打开空白页、参与上下章；`ImportLocalTxtBook` 的 `total_chapter_count`/成功消息仍按 `parsed.chapters.len()` 计含卷条。
  - **GAP-051 仍存在**：`ImportLocalTxtBook::execute` 仍直接 `path.trim()` 拼 `local-txt://{path}`，无绝对化/规范化/`canonicalize`，`sub/../file.txt` 与绝对路径仍生成不同幂等键与两本书。
  - **GAP-052 仍存在**：书架菜单位置仍为「导入 / URL」（`BookshelfPage.slint:601`），`ImportPage.slint` 仍为独立页（标题「导入 / URL」+ 两固定卡片），非最新原型「添加本地书籍」模态/关闭+toast；原生选择器/EPUB/多选仍为 C 边界。
  - **GAP-053 仍存在**：`ImportLocalTxtBook` 仍无分组写入/`assign_book`/「文学」优先逻辑；`AddBookToShelf::execute`（URL 入口）仍传 `None` group；导入书仍落默认组。
  - **OBS-031/032 仍存在**：`local_txt.rs:41/151` 仍每次 `std::fs::read`+`decode_text` 整本；`parse_with_rules` 仍按规则重读、`Err(_) => continue` 静默跳过；`XY-IMPL-014` 旧路径/示例源描述未同步。
- 结论：无新增 GAP/OBS，后续新编号仍自 **GAP-085 / OBS-052** 起；GAP-046～053 与 OBS-031/032 状态不变（待用户确认修复批次）；**VS-13 单轨轻量复核完成，暂不判 A**，真实 UI 待大内存集中补证。
- 待大内存补证清单（VS-13）：桌面壳构建/测试、根全量、Xvfb+openbox 1280×800/960×700/720×520 真实 UI——书架更多菜单「导入 / URL」→返回；UTF-8 多章/GB18030/空文件/坏扩展/缺失路径/单章 TXT 导入与阅读；TXT 规则/卷规则导入分卷与章数；同路径重导保进度书签、删书保留源文件；`fixture://yanhai`/坏 URL/未知 URL/重复添加幂等；大 TXT（10–50MB）与 URL 添加时窗口卡顿/无响应复现 GAP-046；空路径/缺失/坏 URL 错误条直出英文/OS/示例 URL；成功→失败后绿+红双条并存；URL 重导后查 DB `chapter_id` 置空与续读/书签；卷条打开空白页/章数不一致/前后章；绝对路径 vs `sub/../file` 双书；当前独立页 vs 原型模态/菜单名/反馈/「文学」归组；宽窄屏/深色/115% 与 DB 快照。
