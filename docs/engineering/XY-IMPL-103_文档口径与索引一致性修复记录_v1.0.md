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

- 本次本地静态检查阶段未执行 Linux GUI/截图实测；该缺口已由 §5 的 GitHub Linux 构建与 Xvfb GUI 实测补验（选择态显示、逐项点选/全选/取消全选与滚动位置保持均通过）。
- Windows 真机未验；性能阈值仍待实测冻结，不宣称达标。
- 封面到达仍会遍历当前书架行条目后只更新变化条目，未做更细粒度索引优化；该项保留为后续性能优化候选。


## 5. GitHub Linux 构建、下载核对与 GUI 实测（2027-01-01 补充）

### 5.1 构建与产物核对

- 触发：向 `github` 推送标签 `build-linux-impl103-20270101`，由 `.github/workflows/linux-build.yml` 执行（commit `394446d6c82050d1267beb27bd2e8c72fe3a25eb` / ref `394446d`）。
- 运行：GitHub Actions run `53126113634` 成功，release tag `linux-build-53126113634`。
- 下载：`xingyue-reader-desktop-linux-x86_64.tar.gz`、`SHA256.txt`、`VERSION.txt` 至本地构建验证目录并解压。
- 核对：`VERSION.txt` 的 `commit` 为 `394446d6c82050d1267beb27bd2e8c72fe3a25eb`、`built_at_utc` 为 `2027-01-01T10:40:12Z`；解压二进制为 ELF x86-64 stripped（54 MB），SHA-256 `7cc3e9b488b91b6c47e81b44a8398598665dc3f8ad663c1a9a2214acf2698304` 与 `SHA256.txt` 一致；压缩包 SHA-256 `8e87b662cd192463b37e081a02ed8ba6aad0b22d4c4c3d7072fad3cd524f531b`。

### 5.2 运行条件

- 环境：Linux 云主机 Xvfb `:99`（1920×1080，openbox），`SLINT_BACKEND=winit-software`，应用窗口 `1050×660`，浅色主题。
- 数据：由现有 `linux-build/testdata` 复制到独立目录，通过 Python `sqlite3` 在 `books` 表追加 121 本合成书（`合成书 001`~`合成书 121`），合计 122 本，用于触发 6 列卡片、滚动与批量选择路径。
- 启动日志仅见 xdg-desktop-settings 连接警告，全程无 panic/error。

### 5.3 实测结果

| 验证项 | 操作 | 结果 | 证据 |
|---|---|---|---|
| 设置页文案 | “读”菜单→外观→设置与维护 | 外观区显示“显示封面”，原“书架显示封面”已替换 | `docs/test/evidence/linux-gui-20270101-impl103/设置_显示封面文案_1050x660.png` |
| 显示封面开关 | 设置页点击“显示封面” | 状态变为“已关闭”；返回书架变为 3 列列表视图，缩略图为书名竖排小封面 | `设置_显示封面关闭_1050x660.png`、`书架列表视图_关闭封面_1050x660.png` |
| 书架选择模式 | 书架 `...`→书架管理 | 进入选择模式，顶部“已选 0 项”，卡片左上显示复选框 | `书架选择模式_已选0项_1050x660.png` |
| 选择模式滚动 | 鼠标滚轮下滚 8 次 | 滚动到中部（可见 `合成书 103` 至 `086`），滚动位置稳定 | `书架选择模式_滚动后_已选0项_1050x660.png` |
| 单项点选 | 中部点击`合成书 097`、`合成书 095` | “已选 0 项→1 项→2 项”，对应卡片出现选中边框与对勾，其余卡片未变，滚动位置保持在原处（未跳回顶部） | `书架选择模式_点选一本_已选1项_1050x660.png`、`书架选择模式_点选两本_已选2项_1050x660.png` |
| 取消全选 | 已选 2 项时点击右上“取消全选” | “已选 2 项→0 项”，所有可见卡片恢复未选中，滚动位置保持中部 | `书架选择模式_取消全选_已选0项_1050x660.png` |
| 全选 | 已选 0 项时点击右上“全选” | “已选 0 项→122 项”，全部可见卡片显示选中边框/对勾，滚动位置仍保持中部（未重置到顶部） | `书架选择模式_全选_已选122项_1050x660.png` |
| 退出选择模式 | 点击顶部“取消”后进入其他页面再返回书架 | 退出选择模式，界面正常无报错 | 同轮运行日志 |

结论：本次修复的两个核心点已在 Linux 版 GUI 中复验通过——设置页文案为“显示封面”且开关可切换书架卡片/列表视图；书架逐项选择、全选、取消全选在滚动到列表中部后执行，计数与勾选态即时正确更新，滚动位置保持不变，验证了 `update_shelf_selection_rows` 行内 `set_row_data` 增量更新未重建外层行模型。

### 5.4 边界与未验项

- 本轮仅验证 Linux x86_64 Xvfb 软件渲染环境下的 UI 行为与视觉状态，未做帧率/耗时采集，不宣称性能阈值达标。
- Windows 真机未复验（本轮无 Windows 运行环境）。
- 封面到达时的行条目更新索引优化（`XY-IMPL-103 §4` 保留项）仍未实施。
