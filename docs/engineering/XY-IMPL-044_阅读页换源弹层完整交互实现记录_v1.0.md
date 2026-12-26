# XY-IMPL-044：阅读页换源弹层完整交互实现记录 v1.0

| 字段 | 内容 |
|---|---|
| 文档编号 | XY-IMPL-044 |
| 版本 | v1.0 |
| 日期 | 2026-12-26（当日补充：逐条校验实时状态与点击穿透修复） |
| 状态 | 已完成（UI 会话级交互恢复；不含 Core/Data 新能力与持久化） |
| 直接依据 | `XY-ARCH-008 v1.0`、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0（补充 4）`、`XY-PLAN-016 v1.0（补充 2）` |
| 关联记录 | `XY-IMPL-043`（整合原型对齐记录，其中“换源保留 §4.9 简化边界”的旧口径由本记录取代） |

---

## 1. 背景与目标

用户确认按旧完整纸墨原型与 `XY-DESIGN-006 §4.1–§4.6` 恢复换源弹层完整交互：

1. 顶部 `⋮` 菜单 4 项真实可勾选（校验作者 / 加载详情 / 加载目录 / 显示更多信息）+ 书源管理；
2. 齿轮「换源选项」8 项圆形勾选二级弹层、底部说明、取消/确定；
3. `☰` 「选择书源分组」二级弹层：全部书源、分组/书源页签、筛选、多选、✓ 确认、空态；
4. `↻` 逐条校验 / 暂停 / 进度条 / 计数 `已完成 / 总数 · 可用` / 状态标签；
5. 候选卡初始只显示前 3 条，开始校验后逐条显露；筛选或分组过滤激活时在全部候选中过滤；
6. 换源选项、分组筛选为**会话内 UI 本地状态**，不落库；缺失的后端字段不伪造。

## 2. 实现内容

### 2.1 Slint 组件与页面

| 文件 | 变更 |
|---|---|
| `apps/reader-slice/ui/components/ReaderSourceOptionSheet.slint` | 新增；8 项换源选项二级弹层，草稿在打开时复制、确定回传掩码；位状态用 `Math.mod(draft, bit*2) >= bit` 计算（Slint 不支持 `&`/`^`/`|`，`/` 为浮点除法） |
| `apps/reader-slice/ui/components/ReaderSourceGroupSheet.slint` | 新增；导出 `SourceGroupFilterItem` / `SourceFilterSourceItem` 与组件；全部书源、分组/书源页签、筛选框、多选、✓ 确认、空态 |
| `apps/reader-slice/ui/pages/ReaderPage.slint` | 换源主弹层改为完整版：顶部 `⋮` / `⚙` / 居中「换源」/ `↻`（运行态 `⏸`）/ `☰`、进度条与计数、状态提示条、筛选框、候选卡（来源/可用性/元信息/共 N 章/图钉/单源 `⋮`）、520ms `Timer`、挂载两个二级弹层；`sheet-height = max(220px, min(height-32px, 124 + 候选数×92 + 进度 30 + 提示条 36))`，宽度/距底按 `>760 / 641–760 / ≤640` 断点（min(720, w-64)/底 16、w-24/底 12、全宽/底 0） |
| `apps/reader-slice/ui/page_ui.slint`、`ui/app.slint` | `ReaderUi` / `ReaderPage` 增加换源选项、分组、校验相关属性与回调绑定；`app.slint=715`（门禁 ≤760） |

### 2.2 Binder / 状态

| 文件 | 变更 |
|---|---|
| `apps/reader-slice/src/app_state.rs`、`src/main.rs` | 新增 `BookSwitchGroupDraft` / `BookSwitchGroupFilter` 与 AppState 字段：`book_switch_menu_options=11`、`book_switch_options=95`、`book_switch_verify_running/done/ok`、`book_switch_verify_status`、`book_switch_group_draft/filter` |
| `apps/reader-slice/src/ui_model.rs` | 补 15 个属性 setter/getter 与 14 个回调注册转发 |
| `apps/reader-slice/src/bindings/book_switch.rs` | 重写完整交互投影与回调：候选筛选/分组过滤/初始 3 条与校验显露；候选卡实时显示当前校验项 `校验中…`、已完成项 `可用/校验失败`（`format_source_line` 纯函数 + 单测）；菜单掩码切换；选项草稿确认；分组草稿多选/全选/页签/筛选/确认；校验启动/暂停/逐条推进/完成汇总；切换沿用既有异步 `prepare_switch` + `open_reading_async` |
| `apps/reader-slice/src/bindings/reader.rs` | `sync_reader_overlays` 增加 `switch_options_open` / `switch_groups_open` 投影与菜单/选项/校验状态投影；换源主弹层关闭时停止校验运行态 |

### 2.3 位掩码与交互口径

- 顶部菜单位：`校验作者=1`、`加载详情=2`、`加载目录=4`、`显示更多信息=8`，默认 `11`。勾选「加载目录」后候选卡追加 `共 N 章`；关闭「显示更多信息」隐藏分组等附加行。
- 换源选项位：`阅读进度=1`、`分组和排序=2`、`自定义封面=4`、`分类与标签=8`、`备注和自定义简介=16`、`作者=32`、`阅读设置=64`、`删除已下载章节=128`，默认 `95`（6 项勾选）。确定后写入会话状态并 toast `换源选项已保存 · 已启用 N 项`。
- 分组筛选：草稿支持「全部书源」与具体分组/书源互斥多选；取消/关闭丢弃草稿，✓ 确认写回筛选并 toast `已应用书源分组筛选：…`，`☰` 图标进入激活色；分组来源为当前候选中书源名与书源列表 `group_names` 的真实匹配。
- 校验：`chapter_count > 0` 判为可用（真实候选中进入列表前已加载详情/目录），`chapter_count == 0` 判为校验失败且切换时禁止；不伪造失败原因、最新章节、匹配章节、字数等后端未提供字段。**逐条推进时实时显示状态**：启动后待校验的当前项显示「校验中…」，每 520ms 完成一条并立即改为「可用 / 校验失败」，进度条与 `已完成 / 总数 · 可用` 同步刷新；完成后再次点击从第一条重新开始；关闭主弹层停止运行态。
- 点击拦截：换源主弹层、顶部菜单、换源选项、选择书源分组四个面板均加空白区 `TouchArea {}` 拦截，点进度区/留白不会穿透到遮罩误关弹层；只有遮罩区域、`Esc`、取消按钮会关闭。
- 关闭顺序：`Esc` 先关闭顶部 `⋮` 菜单或二级弹层，再关闭换源主弹层（`XY-DESIGN-006 §4.7`）。

## 3. 验证

| 项 | 结果 |
|---|---|
| `python3 tools/ui_gate.py` | 通过：`app.slint=715` 行，errors=0 warnings=0 |
| `cargo check --manifest-path apps/reader-slice/Cargo.toml` | 通过 |
| `cargo test --manifest-path apps/reader-slice/Cargo.toml` | 22 passed / 0 failed / 1 ignored（live network）；新增 `source_line_shows_live_verify_states` |
| `cargo build --manifest-path apps/reader-slice/Cargo.toml` | 通过 |
| 实机走查（Xvfb 1280×800，空候选示例） | 换源主弹层、顶部菜单 4 项勾选态（11 → 校验作者/加载详情/显示更多信息 ✓）、换源选项默认 6 项勾选、切「作者」后确定 toast 7 项、重开保持 7 项、分组弹层分组/书源页签、空态、确认 toast、Esc 先回主弹层再回阅读页，均正常 |
| 实机走查（Xvfb 1280×800，真实 2 候选夹具：书名改为《苍穹剑录》，发现夹具返回「星阅示例源」「星阅备用源」） | 候选正常加载 2 条；点击 `↻` 后 0/2 时第一条显示「校验中…」；约 520ms 后 1/2·1，第一条变「可用」、第二条变「校验中…」；再约 520ms 后 2/2·2，两条均「可用」；随后点击进度区留白弹层不再误关（修复前会穿透关闭）；顶部 `⋮` 菜单正常开关 |
| 证据目录 | `docs/test/evidence/ui-source-full-20261226/`：`source-main.png`、`source-topmenu.png`、`source-options.png`、`source-options-confirmed.png`、`source-groups-empty.png`、`source-groups-sources-tab.png`、`source-groups-confirmed.png`、`source-esc-back-to-main.png`、`source-esc-reader.png`、`source-candidates-2.png`、`source-verify-0of2.png`、`source-verify-1of2.png`、`source-verify-2of2.png`、`source-topmenu-2cand.png` |

## 4. 已知边界与后续

1. 真实候选实测为 2 条（星阅示例源 / 星阅备用源），覆盖逐条「校验中… → 可用」、2/2 完成与进度刷新；>3 条候选的初始 3 条显露、筛选、分组多选与失败候选（`chapter_count == 0`）尚未用真实多源数据做实机验收，后续以更多候选/回环夹具补齐证据。
2. 换源选项 8 项与分组筛选仅会话内 UI 状态，不落库，也未改变 Core 的实际上书源切换合并语义（如章节不足时的进度调整、删除已下载章节）；后端接线归后续切片。
3. 候选卡图钉、单源 `⋮` 操作仍为占位提示；最新章节/匹配章节/字数/失败原因等后端未提供字段不显示、不伪造。
4. `ReaderPage.slint` 增至 1686 行，超出 `XY-PLAN-016` 原“行数不增长”约束；后续可把换源主弹层整体抽为组件以回落，本次不改动已验收交互。
5. 整合原型 HTML 已含完整换源交互，但线上短链仍为旧 release；需要时按 `html/SKILL.md` 重新发布。