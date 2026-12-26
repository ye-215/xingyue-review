# UI 改造 Phase 2 实施与截图记录（书架卡片与背景层次，2026-12-26）

依据：`XY-PLAN-016 v1.0（补充 5）` Phase 2；视觉对照：`docs/design/ui-prototype-paper-ink-integrated-v1.html` 书架 CSS v10 与 `XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0（补充 4）`。

## 1. 完成内容

| 项 | 落地 |
|---|---|
| 页面与网格 | `BookshelfPage.slint` 桌面 padding `14/30/44`、窄屏 `12/16/36`；按可用宽度对齐原型 `auto-fill minmax(168px,1fr)` 计算列数；gap 桌面 14px / 窄屏 10px；去掉卡片最大宽 210px 上限。 |
| 封面与卡片 | `ShelfBookCard` 封面改 3:4，卡面左右内边距 10px、封面圆角 10px；卡片圆角 14px；标题 14px、作者与副信息 10px；卡片高 `cover + 78px`（字号放大时 +20px），列表模式保留 84px。 |
| 背景层次 | 删除旧 `cover-mat` 双层纸托；卡面改 `shelf-card`（浅 `#FBF9F4` / 深 `#1C211C`）、悬停 `shelf-card-hover`（浅 `#FFFDF9` / 深 `#242B25`）；封面以圆角、描边与独立阴影从卡面浮起，形成「页面底 → 卡面 → 封面」三层。 |
| 页头与页签 | 移除页头副标题，页头高 38px；分组页签改原型下划线式（13px 文字 + 计数、间距 24、选中加粗 + 2px 强调下划线，无固定 104px 胶囊）；更多按钮改 `PaperIconButton.primary`（主色底白图标），菜单尺寸/位置同步收紧。 |
| 共享控件与 Token | `PaperControls.slint` 的 `PaperIconButton` 新增 `primary` 变体（主色底、白色图标）；`theme.slint` 调整书架卡面 token 并删除 `cover-mat`。 |
| 功能保留 | 搜索、选择模式/全选/取消、批量移动/删除、分组筛选、分组管理、导入/URL、书源管理、规则中心、卡片点击阅读/右键/信息/换源/置顶/拖拽排序全部保留；未改动任何 Binder/Core/持久化逻辑。 |
| 空态与占位 | 占位封面顶栏标签改为「星阅」，保留真实书名/作者；空态说明缩短，搜索无结果与空书架分别提示，保留「去发现」入口。 |

## 2. 门禁与测试

| 项 | 结果 |
|---|---|
| `python3 tools/ui_gate.py` | 通过：`app.slint=715 行；errors=0 warnings=0`（页面无硬编码色值/字号） |
| `cargo test --manifest-path apps/reader-slice/Cargo.toml` | `22 passed; 0 failed; 2 ignored` |
| `cargo build --manifest-path apps/reader-slice/Cargo.toml` | 构建成功；仅既有 `ReaderPage.slint` 中 `ReaderAction` 未使用警告（非本轮引入） |

## 3. 三尺寸实测截图（fixture）

环境：隔离临时数据目录 `/tmp/ui-p0-data`（含本地示例书，验收夹具，非用户真实数据），`Xvfb :101` 1920×1080 + openbox，以 `window-state.conf` 控制尺寸与路由。

| 尺寸 | 布局实测 | 截图 |
|---|---|---|
| 1280×800 | Large 侧栏 248px，内容区宽 1032；5 列，单卡约 183px（对齐原型 5 列 183px） | `phase2-shelf/shelf-1280x800.png` |
| 880×640 | 80px Rail，内容区宽 800；4 列，单卡约 185px（原型无侧栏 4 列 195px） | `phase2-shelf/shelf-880x640.png` |
| 720×520 | 80px Rail，内容区宽 640；按 auto-fill 为 3 列，单卡约 196px | `phase2-shelf/shelf-720x520.png` |

## 4. 验收观察与口径说明

- 卡片封面 3:4 无拉伸，卡面为单一浅纸面，封面圆角/描边/阴影形成清晰层次，不再出现旧版双层纸托与米黄大卡。
- 1280×800 下 5 列与原型一致；880×640 因 `XY-DESIGN-005` 保留 80px Rail，列数为 4；720×520 同按原型 `auto-fill` 规则与 Rail 约束落 3 列（原型 720 无侧栏同为 3 列），未强行固定 2 列；Compact（<600）才落 2 列。
- 原型占位封面为深色渐变；本轮计划未要求替换既有封面占位色板，保留现有 `cover-color` 真实/占位逻辑，仅调整尺寸、圆角与层次。
- 卡片无阅读进度/状态字段，未伪造进度条与百分比；保留真实 `subtitle`（章数/来源/置顶）。
