# UI 改造 Phase 1 实施与截图记录（根壳、共享控件与首页回归校准，2026-12-26）

依据：`XY-PLAN-016 v1.0（补充 4）` Phase 1；视觉对照：`docs/design/ui-prototype-paper-ink-integrated-v1.html`（release `7723474089730559198`）与 `XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0（补充 4）`。

## 1. 完成内容

| 项 | 落地 |
|---|---|
| Token 审计 | 复核 `ui/theme.slint`：页面底、卡面、柔和面、描边、阴影、强调色、danger/success、字号阶梯、圆角、间距均已覆盖；本轮未新增 token，页面未写入 `#hex`/字号字面量。 |
| 侧栏导航 | `AppNavigation.slint` 去掉与整合原型冲突的「阅读」分组标题；Large+ 侧栏 padding `22/14/18`、品牌区印章 40×40 + 名称、导航组 `padding-top 20 / bottom 6 / gap 12`、导航项高 46 / 字号 15 / 左右 padding 13 / 间距 12、选中条 `left 4 / top 12 / height 22`；Medium/Expanded Rail 铺品牌印章（居中 40×40）、导航仅图标居中、选中条 `left -2 / top 14 / height 18`；侧栏底部主题切换改为 38×38 tonal 图标按钮，去掉「切换到深色」文字。 |
| 顶栏与账户菜单 | 核对 `XY-DESIGN-005` 与整合原型：顶栏是「面包屑左对齐 + 右上头像」，不是标题居中（修正 `XY-PLAN-016` 原歧义表述）。`AppTopBar.slint` 的 `AccountMenuItem` 增加左侧图标位；`app.slint` 9 项菜单补齐图标，菜单项高 40→36、面板高 456→370，9 项与原型一致；720×520 下菜单完整不出屏。 |
| 共享控件 | `PaperControls.slint`：`PaperIconButton` 补 tonal 1px 描边、图标字号由 22 调为 20（对齐 `.ic-btn.tonal`）；`PaperButton`/`PaperPill`/`PaperPanel` 变体保持现状，未新增未使用控件。 |
| 页面标题与页头 | 统一页面标题为 26px（桌面/Medium，对齐原型 `.page-title`）；修改 `HomePage`/`BookshelfPage`/`DiscoverPage`/`SearchPage`/`SourcePage`/`SubscriptionArticlesPage`/`SubscriptionSourcesPage`/`MaintenancePage`/`RulePage`；`HomePage` 去掉原型不存在的副标题「今天也读一点」，页头高度 62→52，标题垂直居中，继续阅读卡片顶部与原型对齐。 |
| 首页回归 | 继续阅读、三统计卡（今日阅读/阅读目标/数据概览）、最近阅读、本地读者、今日一句、编辑推荐六区块全部保留；继续使用真实空态/真实模型数据，不写死原型演示指标。 |

## 2. 门禁与测试

| 项 | 结果 |
|---|---|
| `python3 tools/ui_gate.py` | 通过：`app.slint=715 行；errors=0 warnings=0`（≤760） |
| `cargo test --manifest-path apps/reader-slice/Cargo.toml` | `22 passed; 0 failed; 2 ignored` |
| `cargo build --manifest-path apps/reader-slice/Cargo.toml` | 构建成功；仅既有 `ReaderPage.slint` 中 `ReaderAction` 未使用警告（非本轮引入） |

## 3. 三尺寸实测截图（12 张 + 账户菜单 2 张）

环境：隔离临时数据目录 `/tmp/ui-p0-data`（含本地示例书，属显式验收夹具数据；非用户真实数据目录），`Xvfb :101` 1920×1080 + openbox，通过临时 `window-state.conf` 控制尺寸与路由；`import -window` 抓客户区。

| 页面 | 1280×800 | 880×640 | 720×520 |
|---|---|---|---|
| 书架 | `phase1-shell/shelf-1280x800.png` | `phase1-shell/shelf-880x640.png` | `phase1-shell/shelf-720x520.png` |
| 首页 | `phase1-shell/home-1280x800.png` | `phase1-shell/home-880x640.png` | `phase1-shell/home-720x520.png` |
| 发现 | `phase1-shell/discover-1280x800.png` | `phase1-shell/discover-880x640.png` | `phase1-shell/discover-720x520.png` |
| 订阅 | `phase1-shell/subscription-1280x800.png` | `phase1-shell/subscription-880x640.png` | `phase1-shell/subscription-720x520.png` |

账户菜单：`phase1-shell/account-1280x800.png`、`phase1-shell/account-720x520.png`（点击顶栏头像展开，9 项完整显示）。

## 4. 验收观察与遗留

- 1280×800：展开侧栏 248px、头像账户菜单 300×370，导航间隔/选中条/品牌区与整合原型结构一致。
- 880×640、720×520：80px Rail 显示品牌印章、图标导航、底部主题按钮；顶栏面包屑与头像正常；720×520 账户菜单完整显示、不溢出窗口。
- 首页标题与卡片起始位置已对齐原型；空态与真实数据均正常。
- 发现/订阅/书架仍是旧内容结构（原计划分别归 Phase 3/4/2），本轮只完成全局壳层、共享控件与首页校准。
