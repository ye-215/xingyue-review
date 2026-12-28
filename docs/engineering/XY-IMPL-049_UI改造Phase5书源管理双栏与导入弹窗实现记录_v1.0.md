# XY-IMPL-049：UI 改造 Phase 5 书源管理双栏与导入弹窗实现记录 v1.0

> **历史路径/当前映射注记（2026-12-28，GAP-004/OBS-005 恢复修复）**：本记录写于旧壳阶段，以下旧名称仅作历史变更说明，不改写当时的验收结论与测试数字：
> - `apps/reader-slice` → `apps/reader-desktop`；
> - `xy-reader-core`（剩余用例）+ `xy-reader-feature` + `xy-reader-host` → `xy-reader-app`；
> - `xy-reader-data` → `xy-reader-store`；`xy-reader-platform` 保留，但具体实现由壳层组合根注入；
> - 环境变量 `XINGYUE_SLICE_SEED_SOURCES_DEMO` → `XINGYUE_DESKTOP_SEED_SOURCES_DEMO`；
> - 旧测试命令中的 `xy-reader-core/feature/host` 对应 `cargo test -p xy-reader-app`，`xy-reader-data` 对应 `cargo test -p xy-reader-store`，`reader-slice` 工作目录对应 `apps/reader-desktop`；schema 仍为 v11。


- **日期**：2026-12-26
- **状态**：已完成（Phase 5；下一步 Phase 6A 阅读设置拆分子页）
- **依据**：`XY-PLAN-016 v1.0（补充 8）`、`XY-ARCH-008`、`XY-DESIGN-005`、`XY-DESIGN-006`、`XY-SPEC-003`（VS-23）、整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`
- **证据**：`docs/test/evidence/ui-redesign-20261226/phase5_sources.md`、`docs/test/evidence/ui-redesign-20261226/phase5-sources/`

## 1. 目标与范围

按整合原型定稿书源管理页：页头返回 +「书源」+「导入书源」；左栏搜索框、全部/已启用/已停用计数 chips 与书源行列表（行内启停开关）；右栏详情头（图标/名称/状态 pill/更多）、五项规则校验胶囊 + 重新校验、基本设置表单、发现分类开关、重置/保存修改；窄屏改为单列列表 + 详情模态；导入改为模态弹窗并保留错误反馈。

只改 UI/Slint、路由装配、Binder 投影与本地筛选状态，以及应用层一处错误清理辅助；不改 Core/Data/Feature 业务语义与 schema，不写死原型演示值，演示数据仅由隔离环境变量注入。

## 2. 布局与交互口径

- **断点**：与 `XY-DESIGN-005` 一致，`layout-class >= 2`（Expanded 及以上，≥840，如 1280×800 / 880×640）使用双栏；`layout-class < 2`（Medium/Compact，如 720×520）使用单列列表 + 居中详情模态（带返回箭头、点击遮罩关闭、内部可滚动、底部按钮可达）。
- **页头**：返回按钮（窄屏模态另带返回箭头）、标题「书源」、右侧主按钮「导入书源」。
- **左栏**：搜索框占位「搜索书源名称、分组或地址…」，本地按名称/地址/分组（含分组名列表）忽略大小写匹配；chips 显示真实 `全部 N / 已启用 N / 已停用 N`；行卡片展示图标首字、名称、`分组 · 类型` 副标题与右侧启停开关；列表超出高度时在左栏内部滚动。
- **右栏/模态详情**：头部展示书源首字图标、名称、`已启用/已停用` 状态 pill、更多按钮；规则校验区五枚胶囊（搜索/详情/目录/正文/发现）+「重新校验」；基本设置为名称/分组两列、书源地址/备注整行；「发现分类」开关带一行说明；底部「重置」「保存修改」。
- **五项规则校验（仅按已保存书源配置推导，不发网络请求）**：
  - 停用或规则缺失 → `—`（中性）；
  - 搜索：`search_url` 或 `rule_search_json` 有值 → `✓`；
  - 详情：`rule_book_info_json` 有值 → `✓`；
  - 目录：`rule_toc_json` 有值 → `✓`；
  - 正文：`rule_content_json` 有值 → `✓`；
  - 发现：发现开关关闭 → `—`；开启且 `explore_url` 或 `rule_explore_json` 有值 → `✓`；开启但缺少入口 → `部分`（warn）。
- **筛选联动**：状态 chip 或搜索词变化后重新投影过滤列表；若当前正在编辑的书源被移出可见列表（含保存/启停后移出当前筛选），自动收起详情并清除选中基准，避免右侧残留列表外的书源。
- **行内启停**：即时保存（`update_source` 翻转 `is_enabled`），成功后重投影列表计数/状态 pill/五项校验并刷新当前编辑基准，toast「已启用/已停用「名称」」；若存在未保存编辑，先走既有「放弃修改？」确认，确认后再执行。
- **编辑保存/重置**：重置恢复当前书源已保存值并 toast「已重置为已保存内容」；保存沿用 `update_source`，成功后刷新列表与详情基准并 toast「已保存「名称」」；宽屏保存后仍停留当前详情，窄屏保存后关闭模态。
- **重新校验/更多**：重新校验清除旧错误后重投影已保存字段并 toast「已重新校验「名称」」；更多按钮暂无真实菜单项，点击 toast「当前书源暂无可用的更多操作」，不伪造菜单动作。
- **导入弹窗**：复用既有 `import_json`（Legado 单对象、对象数组或 `bookSources` 数组）；空内容 →「导入内容为空」；非法 JSON →「JSON 解析失败：…」（去掉内部 `invalid input:` 前缀）；失败保持弹窗打开；成功清空输入、关闭弹窗、刷新列表/计数并 toast「导入完成：新增 N，更新 N，失败 N」。
- **错误状态清理**：新增 `SourcesFeature::clear_error()`，关闭导入弹窗、重新打开导入、切换书源、重新校验时清除上一次失败记录，避免旧错误横幅被后续快照重新投影。

## 3. 变更文件

| 类型 | 文件 | 说明 |
|---|---|---|
| 新增 | `apps/reader-slice/ui/components/SourcePanels.slint` | 定义并导出 `SourceItem` 与 `SourceListPane`（搜索/计数 chips/行卡片/行内开关/空态）、`SourceDetailPane`（头部/校验胶囊/表单/发现开关/底部操作/模态滚动）、`SourceImportDialog`（遮罩/textarea/错误条/取消与开始导入） |
| 重写 | `apps/reader-slice/ui/pages/SourcePage.slint` | 页头、双栏/单列切换、`SourceDetailPane` 模态、错误条、空态引导、导入弹窗与 4s 自动消失/可点击关闭 toast |
| 新增 | `apps/reader-slice/ui/routes/SourceRoute.slint` | 路由 4 装配层：把 `SearchUi` 书源投影注入 `SourcePage` 并转发全部回调 |
| 修改 | `apps/reader-slice/ui/page_ui.slint` | `SearchUi` 新增 10 个书源投影属性与 9 个书源管理回调；`SourceItem` 改从 `components/SourcePanels.slint` 导入 |
| 修改 | `apps/reader-slice/ui/app.slint` | 路由 4 改挂 `SourceRoute`；保持 703 行（≤760 门禁） |
| 修改 | `apps/reader-slice/src/ui_model.rs` | 补齐 `SearchUi` 新增属性 getter/setter 与回调 on/invoke 实现 |
| 修改 | `apps/reader-slice/src/bindings/source.rs` | 重写投影与回调：五项校验 tone、过滤匹配、选中/编辑基准、行内启停、重置/保存/重新校验/更多、导入错误本地化与陈旧错误清理 |
| 修改 | `apps/reader-slice/src/form_state.rs` | `SourceNavAction` 新增 `ToggleEnabled(usize)` |
| 修改 | `apps/reader-slice/src/composition/bootstrap.rs` | 新增仅 `XINGYUE_SLICE_SEED_SOURCES_DEMO=1` 且库内无书源时写入的 5 条演示书源（示例书源/本地测试源/墨香书阁/旧站快照/备用书源），标记 `bootstrap.source_demo_seeded` |
| 修改 | `crates/xy-reader-app/src/features/source/mod.rs` | 新增 `SourcesFeature::clear_error()`：清空 `last_error`，错误态回到 Ready |
| 修改 | `docs/design/XY-ARCH-008_多平台UI架构规范_v1.0.md` | §11.1 增 VS-23 书源管理补充（路由 4 装配、组件拆分、双栏断点与模态、无新 Route） |
| 修改 | `docs/spec/XY-SPEC-003_内部接口契约_v1.5.md` | §2.13.4 增 VS-23 `SearchUi` 书源投影属性/回调、`SourceItem` 字段与投影语义 |

## 4. 实测发现与修复

- **垂直居中问题**：Slint 固定高度 `HorizontalLayout` 对显式高度子项按顶部对齐，导致详情头部文字被裁切、行卡片图标/文字/开关贴顶；改为固定高度容器内定位 `HorizontalLayout y:h height:...` 并用 `VerticalLayout alignment:center` 包裹图标/文字/开关后居中正常。
- **筛选后详情残留**：过滤条件排除当前编辑书源时右侧仍显示旧详情；在 `apply_source_snapshot` 中检测编辑项是否仍在过滤结果内，不在则收起详情并清空编辑索引/基准；宽屏保存后仅当仍可见时才重选刷新基准。
- **导入错误英文前缀**：原投影直接显示 `ReadingError::InvalidInput` 的 Display，带 `invalid input:` 前缀；导入失败回调现按 `InvalidInput(detail)` 取中文 detail，其余错误加「导入失败：」。
- **旧错误横幅残留**：导入失败后关闭弹窗/切换书源/重新校验，`last_error` 仍被快照反复投影；新增 `clear_error()` 并在上述入口清理。
- **720×520 双栏挤压**：初版以 `layout-class >= 1` 判宽屏，导致 Medium（720）仍双栏、右栏字段被裁切；按 `XY-DESIGN-005` 改为 `>= 2`（≥840 双栏），Medium/Compact 走单列 + 模态，且保存后的宽/窄屏分支与 UI 判断一致。

## 5. 验证与证据

- `python3 tools/ui_gate.py`：通过，`ui_gate: app.slint=703 行；errors=0 warnings=0`。
- `taskset -c 0 cargo build -j 1 --manifest-path apps/reader-slice/Cargo.toml`：通过（最终构建 3m54s；仅既有 `ReaderPage.slint ReaderAction` 未使用警告）。
- `taskset -c 0 cargo test -j 1 --manifest-path apps/reader-slice/Cargo.toml`：`23 passed; 0 failed; 2 ignored`。
- Xvfb 实测（fixture 数据目录 `/home/user/ui-p5-data`，`XINGYUE_SLICE_SEED_SOURCES_DEMO=1`，启动后经头像账户菜单进入「书源管理」）：
  - 1280×800：初始双栏（全部 6/已启用 5/已停用 1，含导入后夹具；初始 seed 为 5/4/1）与空态 → 选中示例书源（搜索/详情/目录/正文 ✓，发现 部分）→ 行内停用（计数变 4→3、3→2，状态 pill 已停用、五项变 —，toast「已停用「示例书源」」）→ 恢复启用 → 切「已停用」筛选后详情收起 → 选中墨香书阁（正文 —）→ 导入弹窗：空内容错误「导入内容为空」、非法 JSON 错误「JSON 解析失败：…」、合法 Legado JSON 导入成功（新增 1、计数 6/5/1、toast）→ 保存 toast、重新校验 toast、更多提示 toast → 搜索 `local` 过滤出本地测试源并收起详情。
  - 880×640（`window-state.conf` width=880/height=640 启动）：双栏并回，左栏列表内部滚动；右栏详情内容可滚动到底部操作按钮。
  - 720×520（`window-state.conf` width=720/height=520 启动）：单列全宽列表 → 点击书源弹出版模态（带返回、内部可滚动到底部「重置/保存修改」）→ 返回关闭模态 → 导入弹窗尺寸适配不溢出。
  - 截图共 22 张归档 `docs/test/evidence/ui-redesign-20261226/phase5-sources/`，步骤说明见 `phase5_sources.md`。

## 6. 取舍与已知边界

- 规则校验仅表示**已保存配置完整性**，不等于真实抓取/搜索成功；不发起网络请求，也不声称已验证书源可用。
- 更多按钮暂无书源级操作（删除/复制/导出等）设计依据，点击仅提示，不新增假菜单。
- 行内启停为即时保存；有未保存编辑时复用既有「放弃修改？」确认，不新增第二套确认样式。
- 左栏搜索/计数为本地过滤当前已加载书源列表，不引入额外查询接口；搜索与状态筛选可叠加。
- 演示书源仅在 `XINGYUE_SLICE_SEED_SOURCES_DEMO=1` 且库为空时写入一次；生产默认空库空态，不注入演示数据。
## 后续变更注记（2026-12-27，`XY-IMPL-059` / GAP-007）

- 本文记录的“toast 4s 自动消失、点击可关闭”为 Phase 5 旧实现口径；GAP-007 修复后已按最新整合原型 `.toast{pointer-events:none}` 移除点击拦截，并增加详情/模态打开时对底部操作行的避让（见 `XY-IMPL-059`、`XY-PLAN-018 §3.3`）。历史截图与旧验收口径保留作历史记录。
- 导入非法 JSON 的用户文案由旧“JSON 解析失败：…（serde 细节）”收口为固定中文「JSON 解析失败，请检查书源 JSON 格式」，技术细节仅写日志（GAP-006）。
