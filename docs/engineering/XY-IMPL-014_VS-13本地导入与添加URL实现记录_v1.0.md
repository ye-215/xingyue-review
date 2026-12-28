# XY-IMPL-014：VS-13「本地导入与添加 URL」实现记录 v1.0

> **当前路径与语义注记（2026-12-28，OBS-032/P5-C）**：本文旧路径 `apps/reader-slice`、`crates/xy-reader-host/...` 为当时实现，当前归 `xy-reader-local`/`xy-reader-app`/`apps/reader-desktop`；新增路径规范化查重、现有「文学」归组、卷条跳过、重导进度书签重定位与添加页成功回书架口径见 `XY-PLAN-021 §13`。


> 依据：`XY-ARCH-005` v1.1 §2.2 / §8.1、`XY-DESIGN-004` v1.1 §1.2、`XY-SPEC-006` v1.0 `books` / `chapters` / `local_book_files`、`XY-SPEC-007` v2.0 §8、`XY-ARCH-007` v1.1、`XY-ENG-001` v1.0。
> 范围：新基线 `crates/xy-reader-*` 与 `apps/reader-slice`；不触碰旧 `apps/android`、旧 `xy-storage`。

## 1. 本切片范围

- **本地 TXT 导入**：输入 TXT 文件路径 → 检测编码 → 按已启用的 TXT 目录规则依次分章 → 回退内置规则 → 仍无标题则全文单章 → 书籍与目录写入书架；
- **TXT 目录规则应用**：启用规则按 `sort_order` 顺序尝试，`chapter_rule` 匹配章标题、`volume_rule` 匹配卷标题并标记 `is_volume`；单条规则正则无效时跳过并尝试下一条；
- **本地正文阅读**：正文来源按 `source_key = local-txt` 路由到本地文件适配器，按章节 URL 中的解码文本字节区间读取原文件；替换净化与排版链路沿用现有实现；
- **添加 URL**：校验 URL 格式后经 `BookDiscoveryPort::resolve_book_url` 解析详情，再走统一 `AddBookToShelf` 加入书架；重复添加幂等更新目录；
- **持久化与备份**：新增迁移 `0009_create_local_books` 与 `local_book_files` 表；备份/恢复包含该数据集；删书级联删除映射记录但不删除用户原文件；
- **UI**：书架页新增「导入 / URL」入口，导入页提供本地 TXT 路径与书籍 URL 两个表单、结果/错误提示，操作后刷新书架。

不做：系统原生文件选择器（当前桌面壳为路径输入）、EPUB 导入、大文件流式按需索引（当前按需读取时整体解码）、真实网络书源 URL 抓取（`resolve_book_url` 当前由内置示例发现源实现，示例 `fixture://yanhai`）、详情页本地导入入口。

## 2. 分层落位

| 层 | 新增/修改 |
|---|---|
| Core | `library/local_txt.rs`（`LOCAL_TXT_SOURCE_KEY`、章节 URL 区间编解码、`LocalBookFile` 等模型）；端口 `LocalTxtParserPort`、`LocalBookFileRepository`；用例 `ImportLocalTxtBook`（规则选择、回退、书籍/目录/文件映射写入）；`BookDiscoveryPort` 增加 `resolve_book_url`；用例 `AddBookByUrl`；`lib.rs` / 模块导出。 |
| Data | `LocalBookStore` 端口与 `DefaultLocalBookFileRepository`；`RoutingChapterSourceAdapter` 按 `Book.source_key` 把本地书路由到本地正文适配器、其余走原适配器；`FixtureBookDiscovery` 增加 `resolve_book_url`（匹配夹具 `book_url`，未收录给出示例提示）。 |
| Platform | `local/txt.rs`：`LocalTxtParser`（复用 `xy-local::decode_text` 识别编码，`regex` 扫描标题行并按卷/章标记，支持内置规则/自定义规则/全文单章）与 `LocalTxtFileSource`（按区间读取原文件）；迁移 `0009_create_local_books`；`SqliteReaderStore` 实现 `LocalBookStore`；`backup_store` 数据集加入 `local_book_files`。 |
| Feature | 新增 `import_book/{state,feature}.rs`：`BookImportFeature` 统一封装 `import_txt` / `add_by_url`，输出成功消息与错误。 |
| Host | `bootstrap` 注入本地文件仓储、解析器、`ImportLocalTxtBook`、`AddBookByUrl`；用 `RoutingChapterSourceAdapter` 包装调用方传入的正文适配器；提供 `import()` / `import_mut()`。 |
| UI | `app.slint` 书架页新增「导入 / URL」按钮与导入页；`main.rs` 接入 `open-import`、`close-import`、`import-local-txt`、`add-book-url`，成功后刷新书架并显示消息/错误。 |

## 3. 数据与不变量

- 本地书固定 `source_key = local-txt`、`source_name = 本地 TXT`、`book_type = local`、`book_url = local-txt://{path}`；同路径重复导入命中同一本书，`book_id` 不变，只替换目录与元数据；
- 章节 `url` 为 `local-txt://chapter/{start}-{end}`，区间是解码后 UTF-8 文本字节偏移；原文件路径、编码、长度存 `local_book_files`；
- 导入不复制、不移动、不修改用户原 TXT 文件；删除书籍只删 `books` 行及映射（外键级联），原文件保留；
- 解析规则顺序：启用 TXT 规则（按 `sort_order`）→ 内置目录规则 → 全文单章；空白文件、非 `.txt`、不存在文件、空路径明确拒绝；
- 添加 URL 要求包含 `scheme://` 且不含空白/控制字符；重复加入由 `AddBookToShelf` 幂等处理；
- 备份导出包含 `local_book_files`；恢复后本地书映射与正文读取链路可用。

## 4. 验证

- 新增 `crates/xy-reader-host/tests/l_local_import.rs`（5 项）：
  - `import_txt_applies_enabled_toc_rule_and_reads_chapters`：无规则回退全文单章；启用自定义规则后重导入分 2 章、复用同一 `book_id`、登记文件映射、可打开第二章读到正文；
  - `import_txt_falls_back_to_single_chapter_and_rejects_bad_inputs`：无标题正文单章可读；空路径/非 TXT/不存在/空文件均拒绝；
  - `add_book_by_url_uses_discovery_and_is_idempotent`：`fixture://yanhai` 加入书架、重复添加幂等、非法/未知 URL 拒绝；
  - `deleting_local_book_cascades_file_record_but_keeps_source_file`：删书级联删除映射与原文件保留；
  - `backup_round_trips_local_book_file_mapping`：备份 manifest 包含 `local_book_files`，删除后恢复映射并读到正文。
- 全量测试：**56 项通过**（Core 10 + Platform 6 + Host 40），无失败；
- UI 构建：`cargo build --manifest-path apps/reader-slice/Cargo.toml` 通过（仅既有未使用导入告警）；
- 既有测试同步：schema 版本断言由 8 更新为 9。

## 5. 交付与后续

- 本记录与 `00-项目文档总索引.md` v4.3、`XY-SPEC-006` 的 `local_book_files` 小节一并交付；
- 下一步：**VS-14 首页补全**；
- 后续增强：原生文件选择器、大文件流式区间读取、真实网络书源按 URL 解析、EPUB 导入。

## 后续口径同步（2026-12-28，`XY-PLAN-021 §10`，GAP-046）

- 桌面 Binder 导入本地 TXT/添加 URL 改为 `AsyncTasks` 后台任务 + `import_busy` 防重 + `RequestGenerations.import` 代次；Feature 新增 `ImportLocalTxtTask`/`AddBookByUrlTask` 与 prepare/apply/fail 入口，原同步入口保留供测试复用同一任务；`ImportPage` busy 禁用与“处理中…”文案；提交失败写安全中文并复位 busy。真实 UI/超大文件耗时待大内存复核。

## 补充注记（2026-12-28）

- P5-C 导入（GAP-049/050/051/052/053）：重导前进度/书签重定位；路径 canonicalize 查重并兼容旧记录；首次导入归入现有「文学」组；卷条跳过、不计可读章；添加页成功返回书架+toast，菜单/标题统一“添加书籍”，原型模态注记保留（`XY-PLAN-021 §13`）。

## 第十批补充（2026-12-28，OBS-031）

- `LocalTxtParserPort` 新增 `parse_import`（`LocalTxtRuleCandidate`/`LocalTxtImportParse`），真实解析器整本只读取/解码一次，依次复用同一正文尝试启用 TXT 规则；无效规则不再静默跳过，收集为 `skipped_rules` 诊断，全部未命中回退内置规则/全文单章，避免逐规则重复解码大文件。
- `ImportLocalTxtResult` 暴露 `skipped_rules`，导入成功消息在存在跳过规则时追加「已跳过 N 条无效目录规则」，同时 stderr 记录规则名；规则保存期校验见 `XY-IMPL-011`。
