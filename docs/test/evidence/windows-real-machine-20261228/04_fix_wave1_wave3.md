# Windows 真机问题统一修复进展（2026-12-28 第一批）

参考方案：`docs/plan/XY-PLAN-022_Windows真机问题与网页到前端链路缺口统一修复方案_v1.0.md`。

## 本轮已实现（待 Windows 真机复核）

| 编号 | 状态 | 实现摘要 |
| --- | --- | --- |
| WIN-001 | 已实现·待真机复核 | `main.rs` 增加 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`，release 启动不再弹出控制台。 |
| WIN-002 | 已实现·待真机复核 | 新增 `ui/components/PaperIcon.slint`（24×24 网格矢量 Path，按原 glyph 字符串映射）；替换 `PaperIconButton`、账户/书架/阅读/发现/书源/订阅/设置/搜索页等 Uni​​code 符号图标，中文单字徽标保留。 |
| WIN-003 | 已实现·待真机复核 | `ReaderPage` 顶栏返回改走独立 `reader-exit-to-shelf()`，直接绑定 `reader_back_to_shelf()`；系统返回/Esc 仍走 `reader_back()`。 |
| WIN-004 | 已实现·待真机复核 | `DiscoverSourcesPanel` 的 `ScrollView` 收敛为单一 `VerticalLayout`，循环内按 `compact-list` 切换紧凑行/手风琴卡片。 |
| WIN-005 | 已实现·待真机复核 | 新增 `composition/native_source/explore.rs`：`NativeExploreSource` + `CompositeExploreSource` 接入 `SyncSource::explore_categories/explore_books`；`fixture://` 走夹具，`http(s)` 走真实引擎，真实失败不回落夹具；`bootstrap.rs` 替换单夹具注入。 |
| WIN-006 | 已实现·待真机复核 | 书架搜索按钮与 Ctrl+F 统一触发 `SearchUi.open-search()` 进入全局搜索并递增聚焦脉冲；移除书架内联搜索行、本地过滤入口与 `query` 空态分支；`app.slint` 降至 758 行。 |
| WIN-007 | 已实现·待真机复核 | 导入弹窗增加「选择文件」并更新能力提示；新增 `xy-reader-platform::files`（`pick_text_file`/`read_text_limited`/`decode_text`，≤10 MiB，UTF-8/BOM、UTF-16 LE/BE BOM）；`bindings/source_import.rs` 支持粘贴 JSON、本地路径/`file://`、`http(s)` URL（`NetHttpFetcher` 15s、10 MiB、仅 http(s)），统一送既有 `parse_legado_json`。 |
| WIN-008 | 已实现·待真机复核 | `SourceDetailPane` 顺序调整为标题/状态 → 基本设置 → 发现分类 → 重置/保存 → 规则校验（含重新校验与五枚状态胶囊）。 |
| WIN-010 | 已实现首版·待真机复核 | 平台新增内置 OFL 许可证文本兜底，在线许可证抓取失败不再阻断安装/不再只报未知原因；源宋体增加经实测可达的 jsDelivr 镜像；失败文案改为中文安全提示并将技术细节写日志；单源超时调为 60s。 |

## 本轮未完成（后续继续）

- WIN-009：书源管理右栏六页签（基本/搜索/发现/详情/目录/正文）规则表单、`rule_*_json` 未知键保留合并与草稿/未保存确认，尚未实施。
- CHAIN-01/02（真实订阅文章正文、远程封面缓存）及 CHAIN-04/05 后续阶段未纳入本轮。
- WIN-007 拖拽文件（标注“后续完善”）未接；文件读取/网络抓取当前在 Binder 回调同步执行，后续按 XY-ARCH-011 迁至后台任务并加忙态。

## 验证记录

- `cargo check --offline`（`apps/reader-desktop`）：通过，无 warning。
- `python3 tools/ui_gate.py`：`app.slint=758 行；errors=0 warnings=0`。
- `python3 tools/engine_gate.py`：`errors=0 warnings=0`（G5 迁移文件行数均未超基线）。
- `cargo fmt --check`（根与 `apps/reader-desktop`）：通过；`git diff --check`：通过；`Cargo.lock` 无变更；迁移止于 `0011`。
- 未执行：Windows release 构建、Windows 真机复验、全量 `cargo test`（标“待真机/待全量复核”，不关闭问题）。
