# XY-IMPL-045：UI 改造 Phase 1 根壳、共享控件与首页回归校准实现记录 v1.0

| 字段 | 内容 |
|---|---|
| 文档编号 | XY-IMPL-045 |
| 版本 | v1.0 |
| 日期 | 2026-12-26 |
| 状态 | 已完成（Phase 1；Phase 2–7 待执行） |
| 直接依据 | `XY-ARCH-008`、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0（补充 4）`、`XY-PLAN-016 v1.0（补充 4）` |
| 目标原型 | `docs/design/ui-prototype-paper-ink-integrated-v1.html`（release `7723474089730559198`） |
| 证据 | `docs/test/evidence/ui-redesign-20261226/phase1_shell.md`、`phase1-shell/*.png` |

## 1. 背景与目标

按 `XY-PLAN-016` Phase 1 校准全局骨架与共享视觉：token 审计、桌面 4 项导航 + 窄屏 5 项、侧栏/Rail 导航与顶栏账户菜单、共享控件变体、页面标题与空态规范、首页回归；不改变返回栈与后端逻辑。

## 2. 实现内容

| 文件 | 变更 |
|---|---|
| `apps/reader-slice/ui/components/AppNavigation.slint` | 隐藏「阅读」分组标题；展开侧栏按原型校准 padding/品牌区/导航项高 46、字号 15、间距 12、选中指示条；Rail 增加品牌印章、导航仅图标、主题按钮居中；侧栏底部主题切换改 38×38 tonal 图标按钮（去掉「切换到深色」文字）；新增本地 `BrandSeal`。 |
| `apps/reader-slice/ui/components/AppTopBar.slint` | `AccountMenuItem` 增加 `glyph` 图标位；项高 40→36，对齐原型菜单项密度；保留面包屑左对齐 + 头像右布局（核实与 `XY-DESIGN-005`/原型一致）。 |
| `apps/reader-slice/ui/app.slint` | 账户菜单 9 项补图标（▤/☰/▣/⚙/⇧/◐/▦/◈/ⓘ）；面板高 456→370；`app.slint=715`，未超 760 门禁。 |
| `apps/reader-slice/ui/components/PaperControls.slint` | `PaperIconButton` 补 tonal 描边与 20px 图标字号。 |
| `apps/reader-slice/ui/pages/HomePage.slint` | 页面标题改 26px；移除原型不存在的「今天也读一点」副标题；页头 62→52，保持六区块与真实数据边界。 |
| 其他页面标题 | `BookshelfPage`/`DiscoverPage`/`SearchPage`/`SourcePage`/`SubscriptionArticlesPage`/`SubscriptionSourcesPage`/`MaintenancePage`/`RulePage` 主标题统一 26px（移除桌面 `font-hero` 34px 分支）。 |

**Token 审计**：`ui/theme.slint` 已覆盖原型需要的语义 token，本轮未新增；页面未写硬编码色值/字号。

## 3. 验证

- `python3 tools/ui_gate.py`：通过，`app.slint=715 行；errors=0 warnings=0`。
- `cargo test --manifest-path apps/reader-slice/Cargo.toml`：22 passed / 0 failed / 2 ignored。
- `cargo build --manifest-path apps/reader-slice/Cargo.toml`：成功（仅有既有 `ReaderPage.slint` `ReaderAction` 未使用警告）。
- Xvfb `:101` 实测：1280×800 / 880×640 / 720×520 书架、发现、订阅、首页共 12 张截图，+ 1280×800 / 720×520 账户菜单 2 张；见 `docs/test/evidence/ui-redesign-20261226/phase1-shell/`。
- 夹具声明：`/tmp/ui-p0-data` 含本地示例书（验收夹具，非用户真实数据）。

## 4. 文档同步与边界

- 修正 `XY-PLAN-016` 中与原型/`XY-DESIGN-005` 冲突的表述：顶栏为「面包屑左对齐 + 头像右」，不是标题居中；页面标题按原型桌面 26px（原写约 22px 是 ≤900px 响应式值），当前统一 26px。
- 未涉及后端/Core/Data/路由/返回栈改动；Phase 2 书架、Phase 3 发现、Phase 4 订阅、Phase 5 书源、Phase 6A/6B 阅读设置与浮层、Phase 7 全量回归仍待执行。
