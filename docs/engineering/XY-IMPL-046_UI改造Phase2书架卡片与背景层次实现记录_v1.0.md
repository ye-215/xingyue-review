# XY-IMPL-046：UI 改造 Phase 2 书架卡片与背景层次实现记录 v1.0

| 字段 | 内容 |
|---|---|
| 文档编号 | XY-IMPL-046 |
| 版本 | v1.0 |
| 日期 | 2026-12-26 |
| 状态 | 已完成（Phase 2；Phase 3–7 待执行） |
| 直接依据 | `XY-ARCH-008`、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0（补充 4）`、`XY-PLAN-016 v1.0（补充 5）` |
| 目标原型 | `docs/design/ui-prototype-paper-ink-integrated-v1.html`（书架 v10 紧凑化；release `7723474089730559198`） |
| 证据 | `docs/test/evidence/ui-redesign-20261226/phase2_shelf.md`、`phase2-shelf/*.png` |

## 1. 背景与目标

按 `XY-PLAN-016` Phase 2，以整合原型书架 v10 为视觉基准，修正卡片偏大、封面比例与页面/卡片/封面层次，同时保留书架全部交互与真实数据边界；只改 UI/Slint 本地表现，不涉及后端、Core/Data/持久化与路由。

## 2. 实现内容

| 文件 | 变更 |
|---|---|
| `apps/reader-slice/ui/pages/BookshelfPage.slint` | 页面 padding 对齐原型（桌面 14/30/44，窄屏 12/16/36）；网格按内容宽对齐 `auto-fill minmax(168px,1fr)` 并去掉 210px 卡宽上限；`ShelfBookCard` 改 3:4 封面、圆角 14、padding 10、标题 14px/作者 10px，高度 `cover+78px`；删除 `cover-mat` 纸托，封面改圆角 10 + 描边 + 独立阴影；页头去副标题并压到 38px；分组页签新增 `ShelfGroupTab` 下划线式（13px、间距 24、选中加粗+2px accent 下划线）；更多按钮用 `primary` 变体并收紧菜单；占位标签改「星阅」；空态文案缩短。 |
| `apps/reader-slice/ui/components/PaperControls.slint` | `PaperIconButton` 新增 `primary: bool` 变体：主色底、白色图标、1px 主色描边，悬停加深；原 active/tonal 行为不变。 |
| `apps/reader-slice/ui/theme.slint` | 书架卡面 token 对齐原型：`shelf-card` 浅 `#FBF9F4` / 深 `#1C211C`，`shelf-card-hover` 浅 `#FFFDF9` / 深 `#242B25`；删除不再使用的 `cover-mat` token。 |

**保留项**：搜索、选择模式（全选/取消全选）、批量移动/删除、分组筛选、分组管理、导入/URL、书源管理、规则中心、卡片点击阅读、右键/更多菜单、书籍信息、换源、置顶与拖拽排序；`ShelfBookItem` 不新增伪造字段（无阅读进度/状态）。

## 3. 验证

- `python3 tools/ui_gate.py`：通过，`app.slint=715 行；errors=0 warnings=0`。
- `cargo test --manifest-path apps/reader-slice/Cargo.toml`：22 passed / 0 failed / 2 ignored。
- `cargo build --manifest-path apps/reader-slice/Cargo.toml`：成功（仅既有 `ReaderPage.slint` `ReaderAction` 未使用警告）。
- Xvfb `:101` 实测 1280×800 / 880×640 / 720×520 书架截图：见 `docs/test/evidence/ui-redesign-20261226/phase2-shelf/`；夹具数据声明同 Phase 1（`/tmp/ui-p0-data`，非用户真实数据）。

## 4. 口径与边界

- `XY-PLAN-016` 验收文字原写“720×520 两列不溢出”。按原型 `auto-fill minmax(168px,14px)` 与 `XY-DESIGN-005` 在 720×520 保留 80px Rail（内容宽 640）实际为 3 列约 196px；原型 720×520 无侧栏同为 3 列。因此以原型 auto-fill 规则 + DESIGN-005 Rail 为准，不强行固定 2 列；Compact（<600）落 2 列。已在计划与证据中回填该口径。
- 原型占位封面为深色渐变；本轮未替换现有 `cover-color` 占位色板，保留真实/占位逻辑，仅调整尺寸、圆角、层次；如用户需要可另做色板对齐。
- 未涉及后端/Core/Data/路由/返回栈改动；Phase 3 发现、Phase 4 订阅、Phase 5 书源、Phase 6A/6B 阅读设置与浮层、Phase 7 全量回归仍待执行。
