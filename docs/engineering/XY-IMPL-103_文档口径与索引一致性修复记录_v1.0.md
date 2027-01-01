# XY-IMPL-103：文档口径与索引一致性修复记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-103 |
| 日期 | 2027-01-01 |
| 范围 | 只读审计后的文档口径清理、索引归档链接修复、设置文案校正与书架选择态行内更新 |
| 约束 | 遵守 `XY-ARCH-008`、`XY-DESIGN-005`、`XY-SPEC-003 v2.3`、`XY-ENG-001`/`XY-ENG-002`；不改 Route/Overlay/global/业务回调签名/schema/依赖，不抬门禁基线 |

## 1. 修复背景

只读审计发现：`XY-DESIGN-005`、`XY-PLAN-035` 等文档仍把已落地的 §10.4/§12.6 虚拟化标为“待实施”，部分“当前缺口/未修改代码”段落已过时；`XY-DESIGN-005` 书架列表列数规则、大字号卡片增量与 `row_grid.rs`/`BookshelfPage.slint` 实际实现不一致；`XY-SPEC-003 §2.13.4 补充`仍引用已移除的 `DiscoverPanels.slint` 列数属性；总索引 5 处历史规范链接未指向归档目录；`show_covers` 实际为全页面“显示封面”，但设置页文案为“书架显示封面”；书架选择/全选/清空选择仍重建整个外层行模型。

## 2. 本次修改

### 2.1 文档状态与参数口径

- `docs/design/XY-DESIGN-005_桌面自适应界面设计_v1.0.md`：
  - 头部版本/状态明确 §10.4/§12.6 已实施（`XY-IMPL-101`）、§11 已被 §12.4 取代、§15 决策已落地；§10.4/§12.6 标题补充“已实施”；
  - §10.3.2 书架列表列数改为与 Binder 一致的 1–6 列断点（`≥1638/1338/1038/738/438px → 6/5/4/3/2`，低于 `438px` 为 1 列），删除与代码/单测冲突的 `<532px` 单列及 `/312` 公式表述；
  - §10.3.4 大字号卡片增量由 `20px` 校正为实际实现 `18px`；§10.3.4/§12.4.3/§12.5.4 过时“当前缺口/未修改代码”段落改为已落地说明；
  - §10.4 更新时机改为“封面到达与选择状态变化只更新变化条目/行；分组/筛选/删除/置顶排序等结构变化重建行模型”。
- `docs/plan/XY-PLAN-035_搜索发现与桌面UI交互流畅度优化方案_v1.0.md`：上位依据升级为 `XY-SPEC-003 v2.3`；关联 `XY-PLAN-034` 标为已实施；§3 契约冲突行改为 P2 直接替换行模型；§6 P2 行标为已实施（`XY-IMPL-101`）；§10 历史修订记录标注为历史并由后续完成。
- `docs/plan/XY-PLAN-034_已登记页面改版整合方案_v1.0.md`：范围边界与 §9 标题改为已落地口径，说明实现见 `XY-IMPL-100`/`XY-IMPL-102`。
- `docs/spec/XY-SPEC-003_内部接口契约_v2.3.md`：§2.13.4 补充的列数归属改为指向 `apps/reader-desktop/src/bindings/row_grid.rs`，移除对已删除 `DiscoverPanels.slint grid-columns/list-columns` 的引用。
- `docs/design/XY-ARCH-008_多平台UI架构规范_v1.0.md`：§11.1 补充注记与更新时机表述对齐实际实现；配套 `XY-SPEC-003` 更新为 v2.3；头部版本/日期与修订表记录本次口径校正。
- `docs/design/XY-ARCH-011_横切与非功能架构规范_v1.2.md`：同步依据 `XY-SPEC-003` 由 v1.7 更新为 v2.3。

### 2.2 索引链接修复

- `00-项目文档总索引.md`：将 5 处已归档的 `XY-SPEC-003 v1.9/v2.0/v2.1` 与 `XY-ADR-0000 v1.9` 链接改为指向 `docs/archive/spec/`、`docs/archive/adr/` 对应文件；追加 v6.48 索引记录。

### 2.3 代码修正

- `apps/reader-desktop/ui/pages/MaintenancePage.slint`：设置项文案“书架显示封面”改为“显示封面”，与 `show_covers` 全页面封面开关语义及 `XY-DESIGN-006`/`XY-PLAN-023` 一致。
- `apps/reader-desktop/src/bindings/bookshelf/bookshelf_rows.rs`：新增 `update_shelf_selection_rows`，按下钻后的行模型仅对 `selected` 变化的条目调用 `set_row_data`，不重建外层 `VecModel`；行模型不可下钻时返回 false。
- `apps/reader-desktop/src/bindings/bookshelf.rs`：`toggle_shelf_select`、`shelf_select_all`、`shelf_clear_selection` 优先执行行内选择态更新，失败时回退既有 `refresh_shelf_view`，随后刷新选择模式投影；未改回调签名/业务状态/schema。

## 3. 验证

- `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml`：通过。
- `python3 tools/ui_gate.py`：`app.slint=760`，errors=0，warnings=1（冻结上限提示）。
- `python3 tools/engine_gate.py`：errors=0，warnings=0。
- `CARGO_BUILD_JOBS=1 cargo check --offline --tests --manifest-path apps/reader-desktop/Cargo.toml`：exit 0，编译通过（存在既有 warning，无 error）。
- 编辑文档本地 Markdown 链接检查：0 处失效。
- `git diff --check`：通过。

## 4. 未验项与边界

- 本次未重新执行 Linux GUI/截图实测；书架选择/全选/清空选择的增量更新仅完成编译与静态检查，GUI 下选择态显示、滚动位置与批量选择尚未复验。
- Windows 真机未验；性能阈值仍待实测冻结，不宣称达标。
- 封面到达仍会遍历当前书架行条目后只更新变化条目，未做更细粒度索引优化；该项保留为后续性能优化候选。
