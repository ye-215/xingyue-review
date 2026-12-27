# 05 VS-03 书源就绪阶段 2 审计记录（主机 A 静态与轻量验证）

- 日期：2026-12-27
- 基线：`main bb9ba88`（工作树分支 `task/vs03-audit-a`）
- 范围：`XY-PLAN-017` 阶段 2 第一片 VS-03「书源就绪」；只读审计，未改业务代码/UI/schema/依赖，仅补 1 项测试与证据文档。
- 结论：**主机 A 静态链路与轻量测试通过，未发现 D 级后端缺口；列入 A（待 host-b 真实 UI 复核）**。另登记 `GAP-004`（E-P2 文档旧路径/旧环境变量名）和非阻断观察项 `OBS-003`/`OBS-004`。

## 1. 文档依据

- `XY-IMPL-003 v1.0`：VS-03 验收点（导入解析、幂等 upsert、分组、基础编辑、启停/探索、持久化；不含规则抓取执行）。
- `XY-ARCH-005 v1.2 §7.A`：书源就绪主路径与边界（兼容解析在 Data/Adapter、按 `source_url` 幂等、失败不写半条、页面不直接调用网络/解析）。
- `XY-DESIGN-004 v1.2 §4.2/§5`：书源管理 P0，导入/启停/分组/基础编辑。
- `XY-ARCH-008 v1.0`、`XY-DESIGN-005`、`XY-IMPL-049`、`XY-IMPL-050`：UI/Binder 投影、双栏与导入模态、规则校验胶囊/重新校验/更多边界、未保存确认。
- `XY-PLAN-016 Phase 5`、`XY-PLAN-017`。

## 2. 当前基线五层链路

| 层 | 入口/文件 | 事实核对 |
|---|---|---|
| 导航/UI | `apps/reader-desktop/ui/app.slint`、`ui/routes/SourceRoute.slint`、`ui/pages/SourcePage.slint`、`ui/components/SourcePanels.slint` | 书架/头像账户菜单 `open-sources` 进入 `Route::Source`；双栏/窄屏单列、列表搜索/状态 chips/行内启停、详情表单、五校验胶囊+重新校验、导入模态；`SearchUi` 30/30 回调已绑定（`host-a/ui_callback_inventory_20261227.txt`） |
| Binder | `apps/reader-desktop/src/bindings/source.rs` | `on_open_sources`/`on_close_sources`/`on_open_import_sources_modal`/`on_import_sources`/`on_save_source_edit`/`on_toggle_source_enabled` 等调用 `host.sources_mut().load/import_json/update_source`；本地搜索/筛选/脏态确认；导入错误本地化，成功 toast 摘要；保存失败重投影错误 |
| Feature/用例 | `crates/xy-reader-app/src/features/source/mod.rs`、`src/source/usecases/{import_book_sources,list_book_sources,update_book_source}.rs` | `BookSourceFeature` 持有 `ListBookSources`/`ImportBookSources`/`UpdateBookSource`；`UpdateBookSource` 校验名称/URL 非空；导入先经 `BookSourceImportPort` 解析，再逐条 upsert；错误保留且 `clear_error` 清理 |
| 端口/仓储/解析 | `crates/xy-reader-model/src/source/ports/*`、`crates/xy-reader-store/src/source/{import_adapter,repository/source_repository}.rs`、`database/stores/source_store.rs`、`mappers/source_mapper.rs` | `LegadoBookSourceImport` 支持单对象/数组/`bookSources` 数组、中英文逗号分组、类型映射与必填校验；`DefaultSourceRepository` 不依赖网络；SQLite `source_url` 唯一，单条 import 事务写源+分组，`update_source` 事务校验存在并重写成员分组；再次导入保留本地启停/探索/分组 |
| 持久化/诊断 | `migrations/0003_create_source_management.sql`（至 schema v11）、`apps/xy-doctor/src/sources.rs` | `book_sources`、`book_source_groups`、`book_source_group_members`；`xy-doctor sources` 只读查询且不输出书源 URL；无 schema 变更 |

迁移对照：`XY-IMPL-003/049` 写于旧壳阶段，文中 `apps/reader-slice`、旧 `crates/xy-reader-*` 与 `XINGYUE_SLICE_SEED_SOURCES_DEMO` 当前分别对应 `apps/reader-desktop`、`xy-reader-app/store/model` 与 `XINGYUE_DESKTOP_SEED_SOURCES_DEMO`；属文档历史路径漂移，不判功能缺口（见 `GAP-004`）。

## 3. 验收点核对

| 验收点 | 链路/证据 | 判定 |
|---|---|---|
| Legado JSON 导入（单对象/数组/`bookSources` 包装）、缺失 URL/规则校验、非法 JSON 不写脏数据 | `import_adapter.rs`；`a_source_ready` 两项测试覆盖数组、`bookSources` 包装、单对象、非法 JSON、缺 URL/规则、混合批量部分成功 | A（轻量测试通过） |
| 按 `source_url` 幂等 upsert；再次导入保留用户启停/探索/分组 | `source_store.rs::upsert_book_source_draft` + 现有/新增测试；`book_source_import_update_and_preserve_user_state` 与磁盘重启测试断言更新规则/名称/备注但保留用户状态 | A（轻量测试通过） |
| 书源列表、基础编辑、分组、启用/停用、探索开关、重启持久化 | `BookSourceFeature` → `UpdateBookSource` → SQLite；新增 `book_source_changes_persist_across_disk_restart`：磁盘 DB 写入后关闭重开，断言名称/URL/分组/启停/探索/规则保留，空名称被拒且不破坏快照 | A（轻量测试通过；host-b 真实 UI 待复核） |
| UI 双栏/窄屏、本地筛选与 chips、行内启停脏态确认、导入模态错误/成功 | `SourcePanels.slint`/`SourcePage.slint`/`bindings/source.rs`；`XY-IMPL-049` 曾记录旧壳真实 UI 实测，当前新桌面壳真实 UI 待 host-b 复核 | A-（静态通过；待 host-b） |
| 五项规则校验/重新校验/更多按钮 | 仅按已保存字段推导配置完整性、不联网；重新校验只清错误重投影；更多按钮 toast 明确无可用操作；`XY-IMPL-049 §5` 已登记边界，界面有说明 | C（已登记合法边界，不判 D） |
| 文件/网络导入 | 不接入；导入弹窗底部明确写「当前支持 Legado JSON 数组或单对象；文件/网络导入暂未接入。」 | C（已登记边界；占位文案见 `OBS-003`） |
| 页面不直接调用网络解析实现；UI 不接触 DB | `bindings/source.rs` 只调用 Feature/Host，`ui/**` 纯 Slint；无 `rusqlite`/`reqwest`/解析器直连 | A（静态通过） |
| 只读诊断 `xy-doctor sources` | `apps/xy-doctor/src/sources.rs`；`cargo test -p xy-doctor` 7 passed（含 `sources_smoke_reports_source_without_url`、只读不修改库） | A |

## 4. 主机 A 实际执行

| 检查 | 结果 | 证据 |
|---|---|---|
| `cargo test -p xy-reader-app --test a_source_ready --offline -j 1` | **2 passed / 0 failed / 0 ignored**（原 1 项 + 新增磁盘重启 1 项），exit 0 | `host-a/vs03_a_source_ready.txt` |
| `cargo test -p xy-reader-app --lib --offline -j 1` | **25 passed / 0 failed / 0 ignored**，exit 0 | `host-a/vs03_app_lib.txt` |
| `cargo test -p xy-doctor --offline -j 1` | **7 passed / 0 failed / 0 ignored**，exit 0 | `host-a/vs03_xy_doctor.txt` |
| `cargo fmt --all -- --check` | exit 0 | `host-a/vs03_fmt_check.txt` |
| `python3 tools/ui_gate.py` | `app.slint=741 行；errors=0 warnings=0` | `host-a/vs03_ui_gate.txt` |
| `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11`，errors=0 warnings=0 | `host-a/vs03_engine_gate.txt` |

未在主机 A 执行：桌面壳完整测试与根 workspace 全量（4 GiB 主机链接内存限制，交 8 GiB host-b）；Android NDK 与 fixture 200 源仍受环境限制未执行。

## 5. 缺口/观察项

- **GAP-004（E-P2，文档）**：`XY-IMPL-003 v1.0`/`XY-IMPL-049 v1.0` 仍保留旧 `apps/reader-slice`、旧 crate 路径及旧环境变量 `XINGYUE_SLICE_SEED_SOURCES_DEMO`；当前对应 `apps/reader-desktop`、`xy-reader-app/store/model`、`XINGYUE_DESKTOP_SEED_SOURCES_DEMO`。建议阶段 5 文档收口统一加旧→新映射注记，不改历史验收结论。
- **OBS-003（非阻断，文案/可访问性）**：`SourcePage.slint` 返回图标 `description` 仍写「返回发现」，实际从书架/账户菜单进入后返回书架；导入弹窗 textarea 占位写「或输入书源文件 / 网络地址」，虽底部已明确「文件/网络导入暂未接入」，仍建议阶段 3 文案清理时同步。
- **OBS-004（非阻断，待 host-b 确认真实交互）**：静态阅读 `bindings/source.rs` 可见：①保存校验/存储失败时 `apply_source_snapshot` 会重新套用已保存基准，可能清空未保存表单输入；②导入成功时 `on_import_sources` 会重置编辑基准并关闭详情，若存在未保存编辑，未走「放弃修改？」确认。数据库状态正确、无脏写；作为体验观察，待 host-b 真实 UI 复核后决定是否单列 UX 优化，不判 D。
- 未发现新的 D 级后端缺口；无业务修复候选。

## 6. 主机 B 待复核清单（真实 UI + 桌面/全量）

- 使用本地夹具（无需真实外网书源）：`host-a/vs03_source_fixture.json`、`host-a/vs03_source_reexport_fixture.json`、`host-a/vs03_source_invalid_fixture.json`。
- 真实 UI：空库进入书源页空态；导入非法 JSON/非法夹具错误保留弹窗并本地化；导入合法夹具新增 2、计数/列表/五行校验胶囊正确；选中编辑名称/备注/分组/启停/探索并保存 toast；行内启停滞空态/已停用筛选与当前编辑移出列表后详情收起；重置恢复已保存值；重新校验/更多提示；再次导入 reexport 夹具更新 2 且保留本地启停/探索/分组；关闭应用重启后全部状态保留；窄屏 720×520 模态可滚动不溢出；覆盖 OBS-003/OBS-004 观察并截图。
- 自动化：`cargo test --workspace --no-fail-fast --offline -j 1`（root 权限既有项按 `nobody` 复验登记）、`apps/reader-desktop cargo test --offline -j 1`、`cargo test -p xy-doctor --offline -j 1`、`cargo test -p xy-reader-app --test a_source_ready --offline -j 1`、fmt/`ui_gate`/`engine_gate`；证据回传 `task/vs03-audit-b`，仅新增 `docs/test/evidence/ui-backend-audit-20261227/remote-vs03-*`。
