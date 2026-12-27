# GAP-005～007 修复：主机 A 实现与轻量验证记录

- 日期：2026-12-27
- 分支：`task/vs03-gap-fix-a`（基于 `main 540aea0`）
- 环境：2 vCPU / 3.9 GiB RAM / 无 swap；`CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target`；全部 `--offline -j 1` 串行执行。
- 范围：按 `XY-PLAN-018` 实施 GAP-005/006/007；未改 schema/迁移/依赖/`app.slint`；未改业务边界（书源 JSON 兼容、网络/文件导入边界不变）。

## 1. 改动摘要

- **GAP-005（写后稳定 id 重定位）**
  - 新增 `apps/reader-desktop/src/bindings/source_selection.rs`（74 行，含单测）：`source_index_by_id` / `source_id_at`；
  - 新增 `apps/reader-desktop/src/bindings/source_projection.rs`（128 行）：从 `source.rs` 拆出原有纯投影/筛选/规则胶囊状态函数以抵消 `source.rs` 行数；
  - `source.rs`（737 → 677 行）：保存/再导入/行内启停写后先按稳定 `source_id` 更新 `editing_index` 再 `apply_source_snapshot`，可见则按新下标重选，被筛出/不存在则收起；保存 toast 使用写前捕获的 `edit.name.trim()`；
  - 保存/导入失败保持原编辑下标与表单输入，不重选。
- **GAP-006（错误文案与清错）**
  - `source_store.rs`：`update_book_source` 捕获 SQLite 唯一约束扩展码（`SQLITE_CONSTRAINT_UNIQUE`）→ `DataError::Invalid("书源地址已存在，请更换后重试")`；`changed==0` → `DataError::Invalid("书源不存在或已被删除，请刷新后重试")` 并只向 stderr 记录源 id；其他 SQLite 错误保留 Storage 细节；
  - `import_adapter.rs`：非法 JSON → 固定中文「JSON 解析失败，请检查书源 JSON 格式」，serde 细节只写 stderr；
  - `import_book_sources.rs`：写入失败摘要使用安全中文原因，原始错误只写日志；
  - `features/source/mod.rs`：加载/保存/导入按动作映射安全中文文案，不再透传 `error.user_message()` 的英文前缀/SQL；
  - `bindings/source.rs`：`clear_source_error` 统一清理 Feature + 窗口错误（重置、搜索、筛选、选择、打开/关闭导入、重新校验、关闭/取消编辑）；保存/导入/启停失败日志记录原始错误，UI 只显示 Feature 的安全文案；不再在成功路径强制清掉 reload 错误。
- **GAP-007（toast 避让与不拦截）**
  - `apps/reader-desktop/ui/pages/SourcePage.slint`（268 → 276 行）：新增 `modal-top/modal-height/editor-open/toast-y`；详情打开时 toast 位于底部 56px 操作行上方 8px（窄屏按模态几何、宽屏按右栏底边）；移除 toast 的 `TouchArea`，保留 4s 自动消失，对齐整合原型 `.toast{pointer-events:none}`；不改颜色/字号/布局 token。
- **测试**
  - 新增 `crates/xy-reader-app/tests/a_source_error_messages.rs`（230 行，2 项）；
  - `a_source_ready.rs` 新增 `updating_source_reorders_list_but_source_identity_stays_stable`（该文件 271 行，3 项）。

## 2. 本机实际运行结果

| 检查 | 命令 | 结果 | 日志 |
|---|---|---|---|
| 应用层书源测试 | `cargo test -p xy-reader-app --test a_source_error_messages --test a_source_ready --offline -j 1` | `a_source_error_messages` **2 passed / 0 failed**；`a_source_ready` **3 passed / 0 failed**；exit 0 | `gap005_006_a_source_tests.txt` |
| 应用层 lib | `cargo test -p xy-reader-app --lib --offline -j 1` | **25 passed / 0 failed / 0 ignored**；exit 0 | `gap005_006_app_lib.txt` |
| 诊断壳 | `cargo test -p xy-doctor --offline -j 1` | **7 passed / 0 failed / 0 ignored**；exit 0 | `gap005_006_xy_doctor.txt` |
| fmt | `cargo fmt --all -- --check` | exit 0 | `gap005_006_fmt_check.txt` |
| UI 门禁 | `python3 tools/ui_gate.py` | `app.slint=741 行；errors=0 warnings=0`；exit 0 | `gap005_006_ui_gate.txt` |
| 引擎门禁 | `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']`，`errors=0 warnings=0`；exit 0 | `gap005_006_engine_gate.txt` |
| 桌面壳类型检查（不链接） | `cargo check --manifest-path apps/reader-desktop/Cargo.toml --tests --offline -j 1` | exit 0；`Finished dev profile ... 2m 26s`；仅既有 `ReaderPage.slint` 未使用组件告警 | `gap005_006_desktop_check.txt` |
| 文件长度 | `wc -l` | `source.rs=677`（≤737 棘轮基线）、新 `source_projection.rs=128`、`source_selection.rs=74`、`SourcePage.slint=276`、`feature/mod.rs=198`、`source_store.rs=273`、新测试 230/271 均 ≤400 | 见下 |

## 3. 夹具

- `gap005_006_source_fixture.json`：两条测试书源（甲启用/探索关，乙停用），用于宽屏保存/再导入/行内启停/错误文案/窄屏。
- `gap005_006_source_reexport_fixture.json`：同 URL 再导入夹具（更新名称/规则，保留用户启停/探索/分组）。

## 4. 主机 A 未执行项（交主机 B）

- 桌面壳链接/运行 `cargo test --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1`（2 vCPU/3.9 GiB 无 swap，易链接 OOM）；
- 根 workspace `cargo test --workspace --no-fail-fast --offline -j 1` 与非 root 复验；
- Xvfb/openbox 真实 UI 复验 GAP-005/006/007 与截图（重点：宽屏保存靠后书源 toast/详情/基准一致；再导入保持；行内启停；重复 URL/空名称中文错误；重置后立即筛选/搜索不重现；720×520 重置 toast 不遮按钮且点一次保存即生效）；
- 受限项：Android NDK check、`corpus/private/unique.json` 的 fixture 200 源未执行；无托管 GitHub Actions 实跑。

结论：主机 A 实现与轻量验证完成（exit 0），待主机 B 全量/真实 UI 复核；不得在主机 B 回传前宣称最终验收通过。
