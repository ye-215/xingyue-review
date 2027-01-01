# XY-IMPL-102：阅读页页眉页脚视觉减重实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-102 |
| 日期 | 2027-01-01 |
| 状态 | **已实施 · Linux 构建与四主题实测通过（Windows 真机待验）** |
| 依据 | `XY-DESIGN-005 §16`、`XY-PLAN-034 §12`、`XY-ARCH-008`、`XY-DESIGN-006`、`XY-ENG-001/002` |
| 提交 | `671cb24`（`fix(desktop): lighten reader header and footer chrome`） |
| 构建 | GitHub Actions `linux-build` run `53119028363` / release `linux-build-53119028363`，commit `671cb2411eda45ffd21b4af36ba76bd2de0d5feb`，built_at `2027-01-01T09:34:14Z` |

## 1. 实现范围

- **A 高度与字号**（`apps/reader-desktop/ui/pages/ReaderPage.slint`）：
  - 固定页眉 `44→40px`、页脚 `36→32px`；`page-area-y: 44→40px`、`page-area-height: height-80px → height-72px`；选区外空白点击清除区域改用 `root.page-area-y` / `root.page-area-height`。
  - 页眉返回/菜单热区保持 `32×32px`，可见底色内缩为 `28×28px`、圆角 `8px`；图标 `18→16px`。
  - 页眉书名 `Theme.font-item (15px) → Theme.font-body (14px)`，保留衬线单行 `elide`。
  - 页脚字数/页码保持 `Theme.font-micro`（11px）；页脚按钮文字核对源码本就为 `Theme.font-micro`（11px），本次不变；按钮热区保持 `26px`，可见底色高 `22px`、宽“文字宽 + 8px”、圆角 `6px`。
  - 进度条 `4→3px`、圆角 `1.5px`。
- **B 对比度、字重与按钮底色**：
  - `apps/reader-desktop/ui/theme.slint` 新增 `reader-chrome-ink(theme)`：米白 `#4A4237`、护眼 `#514536`、墨夜 `#C2BCB0`、豆沙 `#6F5650`；页眉书名改用该 token，返回/菜单图标 `tint` 改用 `reader-muted`；页眉书源名与页脚文字保持 `reader-muted`，不降低既有弱化色。
  - 书名字重 `700→600`。
  - `ReaderPage.slint` 增加局部派生色 `reader-chip-soft = root.reader-chip.with-alpha(0.6)`；页眉按钮悬停/菜单打开铺该底色，菜单打开态加 `1px reader-border` 描边；页脚按钮悬停铺该底色（仅 `22px` 高）。页面未新增硬编码颜色/字号。
- **未改动**：业务模型、Route/Overlay/页面 ID/global/回调签名/schema/依赖、原型文件。

## 2. 与登记口径的差异修正

- **页眉按钮尺寸**：原 §16.1 写 `32→30px`，§16.2 同时写“点击区保持 32、可见底色 28×28”；实际按后者落地（热区 32、可见底色 28×28、图标 16），避免缩小点击目标。
- **页脚按钮尺寸**：原 §16.1 写按钮高 `26→24px`，§16.2 写“点击高度保持 26、可见底色约 22px”；实际按后者落地（热区 26、可见底色 22）。
- **页脚按钮字号**：原登记 `12→11px` 误将通用 `ReaderTextButton` 的 `Theme.font-caption` 当成页脚按钮；`ReaderFooterButton` 实际已是 `Theme.font-micro`（11px），本次保留不改。

## 3. 验证

- `cargo fmt --all -- --check`：通过。
- `python3 tools/ui_gate.py`：`app.slint=760 行；errors=0 warnings=1`（既有冻结上限提示，未抬高基线）。
- `python3 tools/engine_gate.py`：`members=15 target_crates=11/11 errors=0 warnings=0`。
- 根 `cargo check --workspace --tests --offline`：通过（仅既有 `xy-reader-model` 未使用导入 warning）。
- 桌面 `cargo check --offline`（含 Slint 编译）：通过（8 个既有 warning，无新增）。
- 对比度核算（`reader-chrome-ink` 对 `reader-bg`）：米白 `8.63:1`、护眼 `7.66:1`、墨夜 `9.76:1`、豆沙 `5.32:1`，四主题均 ≥`4.5:1`。既有 `reader-muted` 在豆沙主题约 `3.69:1`，本轮未改，作为既有观察记录。
- **Linux 构建产物**：`xingyue-reader-desktop-linux-x86_64.tar.gz` `21,936,709` 字节，解压二进制 `56,307,624` 字节；SHA-256 `eca54e4deac3aa913cf63b1faf550e3086be57cf091b1145dff22ca174948359` 与 `SHA256.txt` 一致。
- **Linux GUI 实测**（`1050×660`，Xvfb `:99`，`SLINT_BACKEND=winit-software`，提交 `671cb24`）：
  - 由书架双击示例书进入阅读页，固定页眉/页脚无悬浮，页眉 `40px`、页脚 `32px`，书名更小且字重/颜色减弱，返回与 `⋯` 图标为弱化色；
  - 页眉 `⋯` 悬停显示 `28×28px` 软底色；点击打开菜单，打开态显示软底色 + `1px` 描边；菜单“阅读设置”可打开设置面板及“阅读主题”子页；
  - 依次切换米白/护眼/墨夜/豆沙并关闭面板，四主题页眉书名、图标、页脚文字与背景正常；
  - 点击页脚“下一页”由 `第 1/3 页` 到 `第 2/3 页`，进度条约 `1/3→2/3` 同步；页脚“上一章”悬停显示收紧后的 `22px` 高浅底色；
  - 本地示例章节不显示“在浏览器打开”的既有行为未回归。

## 4. 证据

`docs/test/evidence/linux-gui-20270101-readerchrome/`：

- `阅读页_页眉页脚_米白_第1页_1050x660.png`
- `阅读页_翻页第2页_1050x660.png`
- `阅读页_页眉悬停_1050x660.png`
- `阅读页_菜单打开_1050x660.png`
- `阅读页_页脚按钮悬停_1050x660.png`
- `阅读页_主题_护眼_1050x660.png`
- `阅读页_主题_墨夜_1050x660.png`
- `阅读页_主题_豆沙_1050x660.png`

## 5. 未验项与边界

- Windows 真机、Windows 字体回退未验；Linux 实测不能替代 Windows 真机验收。
- `font-scale > 1.0`、`720×520` 窄窗、滚动模式、隐藏页眉页脚后的恢复入口未在本轮 GUI 实测。
- `XY-DESIGN-009` 图标/字体统一（含未注册 glyph）不在本批范围；菜单中既有空白 glyph 问题保持原状。
- 既有 `reader-muted` 在豆沙主题对比度约 `3.69:1`，本轮未改；如需提升需另行登记确认。
