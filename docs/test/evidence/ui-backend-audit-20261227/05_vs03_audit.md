# 05 VS-03 书源就绪阶段 2 审计记录（主机 A 静态与轻量验证）

- 日期：2026-12-27
- 基线：`main bb9ba88`（工作树分支 `task/vs03-audit-a`）
- 范围：`XY-PLAN-017` 阶段 2 第一片 VS-03「书源就绪」；只读审计，未改业务代码/UI/schema/依赖，仅补 1 项测试与证据文档。
- 结论：主机 A 静态链路与轻量测试通过；host-b 初检真实 UI 与自动化复核主链路通过，但发现 `GAP-005`/`GAP-006`/`GAP-007`（均为 P2；见 §7）。**三项已由 `XY-IMPL-059` 修复、主机 B 复核通过并合入 `main`（见 §8），VS-03 最终判 A**；另登记 `GAP-004`（E-P2 文档旧路径/旧环境变量名）及 `OBS-003`/`OBS-004` 等经用户确认三项一起暂停（2026-12-27，保留登记、不纳入当前范围；下一片 VS-04 找书加书架）。
- 当前状态（2026-12-27 修复完成）：GAP-005/006/007 按 `XY-PLAN-018` 完成实施与主机 B 复核，实施记录 `XY-IMPL-059`；主机 B 复核初期发现桌面壳 `cargo fmt -- --check` 失败，主机 A 以 `9f9ad46` 仅格式修正并复跑通过；随后在独立干净集成工作树合入 `task/vs03-gap-fix-a` 与 `task/vs03-gap-fix-b` 并推送 `main`。证据 `docs/test/evidence/vs03-gap-fix-20261227/`（`host-a/`、`remote-b.md`、25 张截图）。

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
| 书源列表、基础编辑、分组、启用/停用、探索开关、重启持久化 | `BookSourceFeature` → `UpdateBookSource` → SQLite；新增 `book_source_changes_persist_across_disk_restart`：磁盘 DB 写入后关闭重开，断言名称/URL/分组/启停/探索/规则保留，空名称被拒且不破坏快照；初检 host-b 49 张截图主链路/重启通过，修复后 `XY-IMPL-059` 主机 B 复核 25 张截图含重排/错误/窄屏/重启 | A（轻量 + host-b 真实 UI 通过；GAP-005/006 修复后复核通过） |
| UI 双栏/窄屏、本地筛选与 chips、行内启停脏态确认、导入模态错误/成功 | `SourcePanels.slint`/`SourcePage.slint`/`bindings/source.rs`；`XY-IMPL-049` 曾记录旧壳真实 UI 实测；host-b 初检 49 张截图发现缺口，修复后 `XY-IMPL-059` 主机 B 25 张截图复核通过（见 §7/§8） | **A（GAP-005/006/007 已修复关闭）**：修复后保存/再导入/行内启停按稳定 `source_id` 不串源；错误文案安全且清错；窄屏 toast 避让并支持一次点击保存；详见 §8 与 `03_gap_register.md` |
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
- **OBS-004（host-b 实测更新，见 §7）**：静态担心①“保存失败清空表单”真实 UI **未复现**（输入保留，撤销）；②“未保存编辑时导入成功未确认即丢弃”**已确认**（DB 无脏写），建议与 GAP-005 一并决定是否复用「放弃修改？」确认，不判 D。
- 主机 A 静态未发现 D 级缺口；host-b 初检真实 UI 新发现 GAP-005/006/007（P2，详见 §7）；三项已按 `XY-PLAN-018` 修复并由主机 B 复核关闭（见 §8）。

## 6. 主机 B 初检复核清单（历史；真实 UI + 桌面/全量）

- 使用本地夹具（无需真实外网书源）：`host-a/vs03_source_fixture.json`、`host-a/vs03_source_reexport_fixture.json`、`host-a/vs03_source_invalid_fixture.json`。
- 真实 UI：空库进入书源页空态；导入非法 JSON/非法夹具错误保留弹窗并本地化；导入合法夹具新增 2、计数/列表/五行校验胶囊正确；选中编辑名称/备注/分组/启停/探索并保存 toast；行内启停滞空态/已停用筛选与当前编辑移出列表后详情收起；重置恢复已保存值；重新校验/更多提示；再次导入 reexport 夹具更新 2 且保留本地启停/探索/分组；关闭应用重启后全部状态保留；窄屏 720×520 模态可滚动不溢出；覆盖 OBS-003/OBS-004 观察并截图。
- 自动化：`cargo test --workspace --no-fail-fast --offline -j 1`（root 权限既有项按 `nobody` 复验登记）、`apps/reader-desktop cargo test --offline -j 1`、`cargo test -p xy-doctor --offline -j 1`、`cargo test -p xy-reader-app --test a_source_ready --offline -j 1`、fmt/`ui_gate`/`engine_gate`；证据回传 `task/vs03-audit-b`，仅新增 `docs/test/evidence/ui-backend-audit-20261227/remote-vs03-*`。


## 7. 主机 B 复核回传（2026-12-27，task/vs03-audit-b @ 1d44a75）

- 证据：`remote-vs03-b.md`、`remote-vs03-b-*.txt` 与 49 张截图（`remote-vs03-b-screenshots/`）；仅新增证据，父提交 `8e12cd1`，无业务/UI/schema/依赖改动。
- 自动化全绿：`a_source_ready` 2/0、`xy-reader-app --lib` 25/0、`xy-doctor` 7/0、桌面壳 27 passed / 2 ignored、根 workspace 407 passed / 1 failed（唯一失败为既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`，同二进制 `nobody` 复跑 7/7，有效 408/0）、fmt 与 `ui_gate`/`engine_gate` 通过，schema v11。
- 真实 UI 通过项：空态/入口/返回、非法 JSON 与非法夹具本地化错误且无脏写、合法导入 2 条、规则胶囊（A 初始 4✓+发现—，开启探索后 5✓；B 停用全—、启用后仅搜索✓）、编辑/重置/脏态确认、筛选/搜索与详情自动收起、再导入幂等且保留本地启停/探索/分组、重新校验/更多提示、完全重启保持、720×520 窄屏单列与模态滚动导入适配。
- **新发现 GAP-005（F1，P2，D，建议优先修）**：宽屏保存或再导入后若列表因 `updated_at DESC` 重排，Binder 用保存前旧列表 index 重选，导致详情与 toast 错指另一条书源（数据库正确）；修复应按稳定 `source_id` 定位、toast 用已提交名称，并补列表重排回归测试。截图 `21_a_saved_5checks.png`、`33_reexport_success_toast.png`。
- **新发现 GAP-006（F2，P2，D/E）**：保存校验/唯一键失败显示 `invalid input: 书源名称不能为空`、`storage error: UNIQUE constraint failed: book_sources.source_url`（英文前缀与 SQLite 表列名）；且错误后「重置」未清 Feature 错误，切换筛选/搜索会重新投影旧横幅。应映射中文用户文案、技术细节仅写日志，并在重置/筛选/切换时统一 `clear_error()`。截图 `24`、`25`、`26_filter_enabled`、`27`、`47`。
- **新发现 GAP-007（F3，P2，体验/UI）**：720×520 下 toast 固定覆盖详情模态底部「重置/保存修改」，toast 的命中区吞掉第一次点击。应调整窄屏模态下 toast 位置或点击穿透，并补窄屏回归。截图 `44_narrow_reset_toast.png`、`45_narrow_after_save.png`。
- **OBS 更正**：OBS-004 ①（保存失败清空表单）真实 UI **未复现**，输入会保留；OBS-004 ②（未保存编辑时导入成功未确认即丢弃）**已确认**，数据库无脏写，建议与 GAP-005 一起决定是否复用「放弃修改？」确认。OBS-003 返回描述与占位文案已确认非阻断，留阶段 3/5 文案清理。分组读取按库排序、「玄幻」旧分组成为无成员记录属非阻断观察，不影响列表/详情。
- 受限项：Android NDK/`aarch64-linux-android` 未执行；`corpus/private/unique.json` 缺失导致 fixture 200 源 `--check` exit 2；真实联网书源未使用（按设计仅本地夹具，规则校验不联网）。
- 初检结论（历史）：VS-03 主链路/持久化通过，但存在 3 个 P2；初检阶段暂不关闭为 A。修复后最终结论见 §8：三项 P2 已关闭，VS-03 最终判 A。


## 8. GAP-005/006/007 修复与最终关闭（2026-12-27，XY-IMPL-059）

- 实施依据：`XY-PLAN-018`；实施记录：`docs/engineering/XY-IMPL-059_VS03书源缺口GAP-005至007修复实施记录_v1.0.md`；执行基线 `main 540aea0`。
- 分支与提交：主机 A `task/vs03-gap-fix-a`（`f08b3bd` 修复实现、`a7c481e` 实施记录/主机 A 证据、`9f9ad46` 修正主机 B 指出的桌面壳格式差异）；主机 B `task/vs03-gap-fix-b` @ `d35cab4`（仅新增复核证据）；主机 A 在独立干净集成工作树合并（`5278e42`）并推送 `main`。
- 主机 B 自动化实测：`a_source_error_messages` 2/0、`a_source_ready` 3/0、`xy-reader-app --lib` 25/0、`xy-doctor` 7/0、桌面壳 **28 passed / 0 failed / 2 ignored**、根 workspace **410 passed / 1 failed / 0 ignored**（唯一失败为既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`；同二进制 `nobody` 复跑 7/7，有效 **411 passed / 0 failed**，不宣称 root 全绿）、桌面 build exit 0、根 fmt、`ui_gate` 741 0/0、`engine_gate` v1.6 0/0；初检桌面壳 `cargo fmt -- --check` 失败（仅 3 处空白差异），主机 A `9f9ad46` 修正后根/桌面壳 fmt 均 0，集成工作树复跑 fmt/两门禁 0/0。
- 主机 B 真实 UI（25 张截图，`remote-b.md` / `remote-b-screenshots/`）：GAP-005 保存重排、再导入重排、行内启停+脏态确认均保持稳定 `source_id` 且详情/toast 不串源；GAP-006 空名称/重复 URL 仅安全中文、无 SQL 细节、DB 不变，重置/筛选/搜索/切换/关闭导入/重新校验不重现旧错，非法 JSON 固定中文；GAP-007 720×520 toast 位于操作行上方（约 y=410–443）、显示期间单击一次保存即成功（无需二次点击）、4s 自动消失、宽屏不遮挡；导入/再导入幂等、重启保持、窄屏导入弹窗、返回书架入口回归通过。
- 范围核对：schema 仍 v11（0001–0011，无 0012+）；未改 `Cargo.toml`/`Cargo.lock`/依赖/迁移/`app.slint`；`app.slint=741`、`SourcePage.slint=276`、`source.rs=677`（棘轮 737 未增长）、`source_projection.rs=128`、`source_selection.rs=70`、`a_source_ready.rs=287`；未改全局 `ReadingError::user_message()`。
- 受限项：Android NDK/`aarch64-linux-android` check 未执行（缺 NDK/目标，离线缺 `android-activity v0.6.2`）；fixture 200 源缺 `corpus/private/unique.json`（exit 2）；无托管 CI 实跑。
- **最终结论**：GAP-005/006/007 修复关闭，无新增 D/E；**VS-03 书源就绪最终判定 A**（保留 GAP-004、OBS-003、OBS-004② 等非阻断观察/文档项；经用户 2026-12-27 确认三项一起暂停、保留登记、不纳入当前范围）。
