# 20 VS-19 应用外观基础设置审计（阶段 2，主机 A 只读初检）

- 日期：2026-12-28
- 基线：`task/vs18-audit-a @ 68520ef`（基于 VS-17 审计链）；分支 `task/vs19-audit-a`；工作树 `/home/user/Doubao/chats/38461405970773506-vs19-audit-a-20261228`。
- 编号避让：`main` 已由 VS-05 主机 B 复核占用 **GAP-072/073**（见 `main d378c6a`、`remote-vs05-b.md`），本片新缺口从 **GAP-074** 起、观察项从 **OBS-043** 起，避免全局重号。
- 范围：`XY-IMPL-024` VS-19「应用外观基础设置」：`AppearanceSettings`（`version=1`、`ThemeMode{System,Light,Dark}`、`FontScale{Small,Normal,Large}`、`show_covers`、`ShelfDensity{Comfortable,Compact}`）、`appearance.settings` 与 `reader.settings` 隔离、`SystemThemeSource`/`resolve_dark_mode`、`AppearanceFeature` 保存/失败保留旧值/损坏加载、`ReaderSliceHost` 启动与恢复重载、Binder `bindings/appearance.rs`、`Theme` 全局 token（浅/深 + `font-scale`）、维护页「应用外观」区块、书架封面显示/密度投影、全局侧栏主题切换、备份恢复外观重载、最新整合原型「我的 → 外观」模态对照；叠加 VS-06 初检（GAP-016/017、OBS-012～014）与 VS-18 初检（GAP-068～071、OBS-040～042），同口径项不重复编号。
- 规范依据：`XY-IMPL-024 v1.0`、`XY-IMPL-007/016/023/051`、`XY-ARCH-005 v1.2 §2.6/§3/§4`、`XY-ARCH-007 v2.0`、`XY-ARCH-008 v1.0 §5.1/§11.1`、`XY-ARCH-009 v1.0 §2.4`、`XY-ARCH-011 v1.1 §1.2/§5/§6`、`XY-DESIGN-004 v1.2 §4.2/§5`、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0`、`XY-SPEC-003 v1.5 §2.12`、`XY-SPEC-004 v0.1 S14/S21 范围注记`、`XY-SPEC-007 v2.0/v2.1`、`XY-PLAN-016`、`XY-ENG-001 §7.3`、`XY-ENG-002`（`ui_gate` 上限 760），最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`（`:3413-3434` 外观模态、`:2486` 我的→外观入口、`:3389` 账户菜单「外观」）。
- 约束：只读审计；未修改业务代码/UI/schema/依赖；未构建当前基线桌面壳真实 UI（主机 A 2 vCPU/3.9 GiB 不跑真实桌面构建，交主机 B）；本片不重复 VS-06 GAP-016（外观错误文案/JSON 细节同口径）、GAP-017（跨进页瞬态消息）、OBS-013（外观错误态高度归其核对项）与 VS-18 GAP-069（同族同步 I/O 但不同代码路径，见 GAP-075）。

## 1. 结论摘要

- **主链路静态/轻量通过**：主题三档（System/Light/Dark，System 仅明确 Dark 判深，Unknown 按浅色）、`font-scale` 三档（0.90/1.00/1.15 固定）、`show_covers`、`appearance.settings` 独立 JSON 持久化与 `reader.settings` 隔离、保存失败保留旧值、损坏 JSON 不覆盖存储并显示错误、备份恢复重载外观且保留阅读设置、根 `Theme` 注入浅/深两套语义色与 `font-*` token、页面/组件除 `theme.slint` 外无硬编码色值/字号（`ui_gate` 通过）、全局侧栏主题切换经 `MaintenanceUi` 回调写入 `AppearanceFeature` 而非仅改 UI、维护页四组 setter 走 Binder → Feature → Store 均真实接线。
- **测试全绿（主机 A 轻量）**：`r_appearance` **5/0**、`s_vs20_home_goal` **7/0**、`xy-reader-app --lib` **30/0**、`xy-reader-model settings` **14/0**、`xy-reader-store --lib` **20/0**、`xy-reader-platform system_theme` **2/0**；根/桌面 fmt exit 0；`ui_gate` 742 行 0/0；`engine_gate` v1.6 0/0；schema v11 无 `0012+`。
- **暂不判 A**：新增 3 个 P2 缺口（**GAP-074～076**，源码/静态确认）与 2 个观察项（**OBS-043～044**）：
  - **GAP-074（D+UI-P2）**：「书架密度：舒适/紧凑」实际无效——`compact` 已从 Store/Feature/Binder 一路传到 `ShelfBookCard`，但卡片/网格/封面/标题布局从未引用，切换只改勾选与 DB 值，书架视觉/列数/高度完全不变；`XY-IMPL-024 §1` 仍写紧凑高度规则，文档与实际实现漂移。
  - **GAP-075（D+E-P2，同 GAP-069 族）**：书架本地封面在 `shelf_items_with_query` 中对每本书同步 `slint::Image::load_from_path`，由 `refresh_shelf_view` 在约 25+ 处 UI 回调同步调用，无后台任务/代次/缓存，且`show_covers=false` 仍无条件加载本地封面，违反 `XY-ARCH-011 §1.2`「UI 线程不阻塞」。
  - **GAP-076（D+UI-P2）**：侧栏/底栏全局主题切换保存失败时错误只写入 `maintenance-appearance-error`（仅维护页显示），在书架/发现/订阅/首页点击主题图标失败时无任何可见反馈，主题不变、用户误以为按钮失灵。
  - **OBS-043（待 host-b）**：维护页应用外观区块固定高度/行高/标签宽 92px + `PaperButton` preferred 38px 置于 34px 行，115% 大字号下「书架显示封面」6 字估算 ~96.6px 超 92px、按钮可能压缩；`appearance-error` 单行 elide 截断长 JSON 错误；需实测 1280/960/720 × 100%/115%。
  - **OBS-044（原型/文档口径待确认）**：最新整合原型外观模态含「实时预览、主题色（4 色）、显示首页开关、恢复默认」，当前实现是维护页顶部内联基础区块（主题模式/字体缩放/书架封面/书架密度），无预览/主题色/显示首页/恢复默认；`XY-SPEC-004` VS-19 范围注记与 `XY-IMPL-024 §8` 明确列为不做项/基础子集，故按 C 边界不判 D，但最新原型与当前 UI 形态/字段集合不一致，建议补原型/设计注记或另立切片，用户需确认是否按最新原型全量落地。

## 2. 五层链路复核

| 层 | 位置 | 核对结果 |
|---|---|---|
| 模型/端口 | `crates/xy-reader-model/src/settings/{appearance_settings,theme_mode,font_scale,shelf_density}.rs`、`ports/{settings_repository,system_theme_source}.rs` | `AppearanceSettings` 默认 `version=1/System/Normal/true/Comfortable`，`#[serde(default)]` 缺字段默认，`validated()` 拒未知版本，`from_json` 拒非法枚举/类型；`resolve_dark_mode` 仅 `System+Dark` 深色，`Unknown` 按浅色；`SettingsRepository` 含 `load/save_appearance`，未另造专用 Repository |
| 数据/平台 | `crates/xy-reader-store/src/settings/settings_repository.rs:8-53`、`crates/xy-reader-platform/src/system_theme/desktop.rs` | `DefaultSettingsRepository` 读写 `app_settings["appearance.settings"]`，不存在默认、损坏返回错误不覆盖、`updated_at` 由 `Clock` 写入；与 `reader.settings` key 隔离；Windows `AppsUseLightTheme` DWORD `0=>Dark/非0=>Light/缺失=>Unknown`，非 Windows/读取失败 `Unknown`，不监听系统事件（已登记边界） |
| Feature/Host | `crates/xy-reader-app/src/features/settings/appearance.rs`、`crates/xy-reader-app/src/lib.rs`/组合根 | `AppearanceFeature::load()` 先刷新系统主题再加载；失败保留默认/旧值、status=Error、error=user_message 不清存储；4 个 setter 保存成功才更新并清 error，失败保留旧值；`effective_dark()` 纯解析；备份恢复 `refresh_after_restore()` 重载外观与阅读设置 |
| Binder/投影 | `apps/reader-desktop/src/bindings/appearance.rs:29-159`、`bindings/maintenance.rs:188-191,376-382`、`main.rs:194,226-227`、`bindings/bookshelf.rs:36-47,120-127` | 启动/打开维护页/恢复后调 `apply_appearance_to_window`；`apply_appearance_to_window` 写 `window.theme_dark/font_scale`、`ShelfUi.shelf_show_covers/shelf_density`、`MaintenanceUi` 6 个外观属性；4 回调走 `AppearanceFeature` 并重投影；`toggle-theme` 经 `MaintenanceUi.set-maintenance-appearance-theme-mode` 全局回调走 Binder，保存失败仅 stderr + 维护页错误（GAP-076）；封面 `load_cover_image` 同步逐本加载（GAP-075）；错误经 `clean_error_text` 去前缀仍保留 JSON 解析细节（GAP-016 同口径不重复） |
| UI/原型 | `apps/reader-desktop/ui/theme.slint`、`ui/app.slint:38-42,148-156,485-504,723`（742 行）、`ui/pages/MaintenancePage.slint:125-251`（527 行）、`ui/pages/BookshelfPage.slint:95-315,510-575`（703 行）、`ui/components/AppNavigation.slint:262-282`（283 行） | `Theme` 浅/深语义色与 `font-*` token 全量替换；根 `changed theme-dark/font-scale` 注入；维护页外观区主题三档/字体三档/封面开关/密度两档与错误/实际明暗提示；书架 `show-covers` 有/无封面两态；`compact`/`density` 仅声明并投影到卡片（`:104,553`）但卡片布局无引用（GAP-074）；侧栏主题按钮只读 `theme-dark` 并调用回调，不直接改主题；原型差异见 OBS-044，窄屏/大字号实测交 host-b（OBS-043） |

## 3. 轻量测试、门禁与静态核对

- `cargo test -p xy-reader-app --test r_appearance --offline -j 1`：**5 passed / 0 failed**（1.61s）——默认/Ready/Unknown 浅色、跨重启持久化且 `reader.settings` 不变、损坏 appearance 保留原存储并报错、备份恢复重载外观且保留阅读设置、`BookSummary.cover_url` 透传。
- `cargo test -p xy-reader-app --test s_vs20_home_goal --offline -j 1`：**7 passed / 0 failed**（1.89s）——含 `goal_persists_across_restart_without_overwriting_appearance_or_reader_settings` 验证与外观/阅读设置互不覆盖。
- `cargo test -p xy-reader-app --lib --offline -j 1`：**30 passed / 0 failed**——含 AppearanceFeature 4 项（持久化/仅 System 跟随、Unknown 浅色+刷新、保存失败保留旧值、损坏加载不覆盖）与 `safe_error_text`。
- `cargo test -p xy-reader-model settings --offline -j 1`：**14 passed / 0 failed**（合计过滤 12）；`cargo test -p xy-reader-platform --lib system_theme --offline -j 1`：**2 passed / 0 failed**（注册表映射、非 Windows Unknown）；`cargo test -p xy-reader-store --lib --offline -j 1`：**20 passed / 0 failed**（0.35s）。
- 门禁/格式（`host-a/vs19_format_and_gates.txt`）：根 `cargo fmt --all -- --check` exit 0；桌面 `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml -- --check` exit 0；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 members=15 target_crates=11/11 0/0；迁移仅 `0001`～`0011`，`LATEST_SCHEMA_VERSION=11` 无 `0012+`。
- 静态核对（`host-a/vs19_static_checks.txt`）：
  - `compact`/`density`：`appearance.rs:22-60,145-156` → `ShelfUi.shelf-density` → `app.slint:195` → `BookshelfPage.slint:104,321,553`，全文件除声明与传递外 **0 处引用**；卡片高度 `:123-124` 仅依赖 `show-covers`/`cover-height`/`font-scale`，列数/间距 `:385-393` 仅依赖宽度/布局类。
  - 封面加载：`bookshelf.rs:38-47 load_cover_image` 在 `shelf_items_with_query:126` 无条件调用；`refresh_shelf_view:266-286` 同步调用 `shelf_items_with_query:274`；`load_cover_image` 路径/`file://` 的 `slint::Image::load_from_path` 无异步、无缓存、无 `show_covers` 判定；`rg refresh_shelf_view(` 命中绑定文件 25+ 处 UI 回调。
  - 侧栏切换：`app.slint:156` 调用 `MaintenanceUi.set-maintenance-appearance-theme-mode` 回调 → `bindings/appearance.rs:99-109 on_set_maintenance_appearance_theme_mode` → `run_appearance_action:71-86`；失败仅 `eprintln!`，`appearance-error` 只在 `MaintenancePage.slint:154-156` 渲染，Shelf/Explore/Home/AppTopBar 无同源错误投影。
  - `r_appearance` 损坏用例只断言 `state.error.unwrap().contains("外观设置")`，未断言无英文 `invalid input:`/serde 细节或 UI 截断（归 GAP-016/OBS-043 同口径）。
- 日志：`host-a/vs19_tests.txt`、`host-a/vs19_model_store_platform.txt`、`host-a/vs19_store_tests.txt`、`host-a/vs19_static_checks.txt`、`host-a/vs19_format_and_gates.txt`。
- 未执行：桌面壳完整测试/桌面构建/根 workspace 全量、当前基线真实 UI 截图/交互（1280×800、960×700、720×520）、大书架本地封面性能压测、Windows 实机系统主题读取、Android、托管 CI；均交主机 B 或如实登记。

## 4. 缺口与观察项

### GAP-074（D+UI，P2，源码确认）：书架密度「舒适 / 紧凑」仅持久化与勾选，不改变书架布局

- **关联切片/UI**：VS-19 应用外观基础设置 → `MaintenancePage` 应用外观「书架密度」两档 → 书架页 `ShelfBookCard`。
- **文档声明**：`XY-IMPL-024 §1` 明示「舒适/紧凑卡片高度 `show_covers ? (compact ? 108 : 152) : (compact ? 92 : 132)`，大字号额外 `+14px`」；`XY-SPEC-004` VS-19 范围注记将「书架密度两档（舒适/紧凑）」列为已落地基础子集；`XY-ARCH-008/009` 将外观控件投影到书架。
- **实际链路（当前基线）**：
  - `AppearanceFeature::set_shelf_density` → `appearance.settings` (`shelf_density`) 写入成功；
  - `bindings/appearance.rs:54` `shelf.set_shelf_density(density_index)` → `page_ui.slint:24 shelf-density` → `app.slint:195 density: ShelfUi.shelf-density` → `BookshelfPage.slint:553 compact: root.density == 1`；
  - `ShelfBookCard` 的 `in property <bool> compact: false`（`BookshelfPage.slint:104`）在卡片高度 `:123-124`（只看 `show-covers`/`cover-height`/`font-scale`）、封面区 `:185-246`、标题/作者/副标题位置 `:247-275`、无封面行 `:276-308`、网格列数/间距 `:385-393` 中均未使用；`rg compact` 仅命中声明、传递与 `PaperButton { compact: true }`（按钮自身属性，非密度）。
- **影响**：用户在维护页点击「紧凑 ✓」后，DB `appearance.settings` 值变为 `compact`、维护页勾选切换、重启后仍保持 `compact`，但书架卡片尺寸/间距/列数/文字布局与「舒适」完全一致（无封面行固定 `84px`、有封面高度 `cover-height + 78px (+20px 大字号)`）；视觉上「紧凑」选项没有任何效果。与 `XY-IMPL-024` 记录的已验收结果矛盾。
- **修复方向（未实施）**：按最新整合原型/`XY-DESIGN-006` 书架规范与 `XY-IMPL-024 §1` 明确密度语义，在 `ShelfBookCard` 实际使用 `compact`（更紧凑卡片高度/封面内边距/信息行高、必要时网格间距/列宽；保持 `show-covers=false` 列表态协调），并同步更新 `XY-IMPL-024`/`XY-ARCH-008`（若设计口径变化）；补 UI 回归/真实 UI 截图（1280×800、960×700、720×520 × 有/无封面 × 100%/115%）。不改 schema/依赖，`app.slint` 仍 ≤760，不新增硬编码颜色/字号（`ui_gate` 规则 6）。
- **验证约束**：不得仅改按钮文案或仅写 DB；真实 UI 需对比舒适/紧凑卡片高度/布局并重启保持；不破坏 VS-17 分组/编辑态/拖拽布局。

### GAP-075（D+E，P2，源码确认；同 GAP-069 族）：书架本地封面在 UI 线程同步逐本读取/解码，且关闭封面仍加载

- **关联切片/UI**：VS-19 应用外观基础设置「书架显示封面」/书架投影 → `bindings/bookshelf.rs:38-47,98-127,266-290`。
- **文档/规范声明**：`XY-ARCH-011 §1.2` 硬约束 1「UI 线程不阻塞：任何可能超过一帧（目标 16ms）的操作必须移到后台任务或异步执行」；`XY-IMPL-024 §1` 只说明仅本地路径/`file://` 可加载、远程不抓取，未把同步加载列为支持边界。
- **实际链路（当前基线）**：
  - `shelf_items_with_query`（`bookshelf.rs:98-130`）在每本 `BookSummary` 投影时无条件 `cover_image: load_cover_image(book.cover_url.as_deref().unwrap_or(""))`（`:126`）；`load_cover_image:38-47` 同步 `Path::is_file()` + `slint::Image::load_from_path(path)`；不检查 `show_covers`、不缓存、不按路径/mtime 失效、无代次。
  - `refresh_shelf_view:266-290` 同步调用 `shelf_items_with_query:274`，该函数被书架/分组/置顶/删除/移动/换源/导入/搜索加架/订阅恢复/备份恢复/阅读进度页等大量 UI 回调直接调用（`rg refresh_shelf_view(` 25+ 处）。
  - 书架/封面库规模当前通常很小，短时可能低于 16ms；但本地封面数量/分辨率增长（如 100～300 本、每张 1～3MB）时，每次进入书架、筛选、置顶、删除、分组切换、从阅读页返回、备份恢复都会同步重读并解码全部封面，UI 主线程卡顿；关闭「书架显示封面」后仍加载全部本地图片，浪费 IO/内存。
- **影响**：长书架/大封面时点击/筛选/返回卡顿与瞬时内存峰值；违反横切 UI 线程不阻塞约束；与 VS-18 GAP-069（缓存清理同步）、VS-13 GAP-046（导入同步）、VS-15 GAP-055（诊断/备份同步）同族但不同代码路径，单独编号。
- **修复方向（未实施）**：Binder 封面加载改为后台任务/有界工作池 + `RequestGenerations` 代次丢弃过期结果，或按 `(path, mtime, len)` 小缓存复用已解码图像；`show_covers == false` 时跳过本地封面加载（仍保留纸墨占位/文字行）；投影 `cover_url`/占位与已加载 image 分离，避免 UI 对象跨线程（只在 UI 线程更新 Slint model）；远程 http(s) 仍不抓取（C 边界）。补大书架压测/耗时记录与 UI 回归；不改 schema/依赖，不把 Slint image 传跨线程。
- **验证约束**：不得以缩小封面尺寸/删除功能规避；真实 UI 在 100～300 本本地封面下测进入/筛选/返回耗时与内存峰值；确认 `show_covers=false` 不读取封面文件；保持 `r_appearance`/书架测试全绿。

### GAP-076（D+UI，P2，源码确认）：侧栏/底栏全局主题切换保存失败时，当前页面无可见错误反馈

- **关联切片/UI**：VS-19 应用外观基础设置 → `AppNavigation` 底部/侧栏主题切换按钮（`AppNavigation.slint:262-282`）→ `app.slint:156` → `bindings/appearance.rs:71-86,99-109`。
- **实际链路（当前基线）**：
  - 用户点击全局 `AppNavigation` 主题图标 → `toggle-theme()` 调用 `MaintenanceUi.set-maintenance-appearance-theme-mode(root.theme-dark ? 1 : 2)` → Rust `on_set_maintenance_appearance_theme_mode` → `run_appearance_action` → `AppearanceFeature::set_theme_mode`。
  - 保存失败（DB 只读/磁盘满/锁）时 `AppearanceFeature` 保留旧值并设置 `error`；`run_appearance_action:71-86` 仅 `eprintln!("外观设置保存失败：{error}")` 并 `apply_appearance_to_window`。
  - `apply_appearance_to_window:61` 只把错误写 `maintenance.set_maintenance_appearance_error(...)`，该属性仅在 `MaintenancePage.slint:154-156` 渲染；`ShelfUi`/`ExploreUi`/`SubscriptionUi`/`HomeUi`/`AppTopBar`/`AppNavigation` 无对应错误槽，且无全局 toast/错误条。
- **影响**：在书架/发现/订阅/首页点击主题切换，保存失败时界面不换主题、无错误提示、无日志入口可见；用户只会看到按钮无反应（且若之后进维护页才看到错误）。与 GAP-016（错误文案技术串）不同，本项是错误投影路由缺失，导致操作失败静默。
- **修复方向（未实施）**：在 `run_appearance_action` 失败时，除维护页属性外按当前路由给出可见反馈（例如导航级 toast/当前页错误条或全局 `error_text`，但避免在阅读页浮层打开时覆盖/遮挡，遵循 GAP-071 的教训），统一经 `safe_error_text` 输出安全中文（GAP-016 同口径），成功后清理旧外观错误；维护页继续显示原有错误槽；确保不覆盖其他模块的 shelf/explore 错误或阅读页 `reader-cache-error`。补只读 DB/失败注入真实 UI 测试（当前页可见错误、旧值保持、成功操作清除错误），1280×800/720×520 不遮挡关键按钮。
- **验证约束**：不得伪造成功提示；失败保留旧值；不改 `ReadingError::user_message()` 全局语义（按动作映射），不改 schema/依赖。

### VS-19 观察项

- **OBS-043（P3，UI 布局/可读性，待 host-b 真实 UI）**：`MaintenancePage.slint:127` 应用外观卡片固定 `height: 256px + (appearance-error != "" ? 30px : 0px)`；四行 `HorizontalLayout` 固定 `height: 34px`，左侧标签固定 `width: 92px`；`PaperButton` 默认高度 38px（`PaperControls.slint:12`）置于 34px 行会被压缩；115% 大字号下 `Theme.font-body=16.1px`，6 字「书架显示封面」约 96.6px > 92px 可能被裁切；错误文本 `:154-160` 单行 `height: 22px; overflow: elide` 会把 `外观设置 JSON 无效：expected value at line 1 column 1` 截断。历史 `vs-19` 20 张截图基于早期版本（`app.slint=648`），当前合并后需 host-b 在 1280×800/960×700/720×520、100%/115%、无错误/损坏错误态实拍核对，若确认裁切/压缩再定级或并入 GAP-016/OBS-040 布局批次。
- **OBS-044（P3，最新原型/实现/文档口径不一致，待用户确认）**：最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html:3413-3434` 的「外观」模态包含：实时预览（预览卡/主按钮）、主题模式三档（跟随系统/纸墨浅色/墨夜深色）、主题色 4 色（松绿/靛青/琥珀/绛红）、显示首页开关、说明、底部「恢复默认/完成」；入口为「我的→外观」/账户菜单「外观」（`:2486,3389`）。当前实现为 `MaintenancePage` 顶部内联「应用外观」区（主题模式/字体缩放三档/书架显示封面/书架密度），额外有字体缩放/封面/密度而缺少预览、主题色、显示首页、恢复默认，且入口是维护页顶部而非独立外观模态。`XY-SPEC-004` VS-19 范围注记（2026-12-25）已将预览/恢复默认/动态取色/6 强色/对比度/布局列数等列为「不包含」，`XY-IMPL-024 §8` 亦登记基础子集，故按已登记 C 边界不判 D；但若以「最新整合原型」为验收唯一依据，则上述差异是未实现项而非边界，且原型中「显示首页」与 `XY-PLAN-016` 的首页可达/隐藏口径需统一。建议：在最新原型/`XY-DESIGN-006`/`XY-IMPL-024` 中标注 VS-19 基础子集边界并更新原型旧版外观模态，或另立切片实现预览/主题色/显示首页/恢复默认；需用户确认口径后再决定是否纳入修复。
- **C 已登记边界（不判 D）**：Windows 注册表系统主题读取仅映射单测/非 Windows `Unknown`（不伪装深色）；不监听系统主题变化，仅启动/打开维护页/恢复备份后刷新；远程封面不抓取、仅本地路径/`file://` 加载；仅 S14/S21 基础子集，不含预览/恢复默认/动态取色/6 强色/对比度/布局列数/封面比例/排序/未读角标；字体缩放只作用于应用壳层，阅读正文/页脚由 `ReaderSettings` 独立控制；外观设置挂 `MaintenancePage` 临时 E2 区块，不新增 Route/页面/迁移，schema v11；外观 `app.settings`/`reader.settings` 隔离、`serde_json` 纯可移植依赖；外观错误文案细节归 GAP-016 同口径，跨进页瞬态消息归 GAP-017，错误态卡片高度核对归 OBS-013（本片不重复）。

## 5. UI/验收矩阵

| 验收点 | 代码/文档证据 | 主机 A 判定 | host-b 待测 |
|---|---|---|---|
| 主题三档（System/Light/Dark）即时生效、System 仅 Dark 判深、Unknown 浅色 | `AppearanceFeature::{set_theme_mode,effective_dark}`、`resolve_dark_mode`、4+2 单测、`apply_appearance_to_window`、根 `changed theme-dark`、`Theme` 浅/深 token | **A（静态/测试）** | 真实 UI 主题切换、侧栏图标 ☀/☾、重启保持、System 实际明暗文案 |
| 字体缩放三档（0.90/1.00/1.15）只影响应用壳层、不覆盖阅读正文 | `FontScale::factor`、`Theme.font-* = px * font-scale`、`ui_gate` 规则 6 仅 `theme.slint` 可写字号/颜色、`ReaderPage` 正文仍需 `ReaderSettings` | **A（静态/测试）+ OBS-043（115% 维护页固定宽高裁切风险）** | 1280/960/720 下 90%/100%/115% 标题/按钮/行标签/错误条是否裁切重叠；阅读正文/页脚仍按 `ReaderSettings` |
| 书架封面显示开关：本地路径/`file://` 显示、远程/缺失占位、关闭隐藏封面 | `load_cover_image`、`ShelfBookCard` `show-covers` 两态、`cover-image`/`cover-url`、`r_appearance` cover_url 透传 | **A（静态/测试）+ GAP-075（本地封面同步加载/开关关闭仍加载）** | 有封面/无封面/远程 URL/缺失文件/`file://` 空间路径；切换开关即时生效、重启保持、关闭不读封面（GAP-075） |
| 书架密度舒适/紧凑即时生效、重启保持 | `ShelfDensity`、`shelf-density` → `compact` 属性（仅声明/传递，无布局引用） | **D+UI-P2 → GAP-074** | 切换舒适/紧凑前后截图对比高度/间距/列数，确认无效复现，1280/960/720 × 有/无封面 |
| 侧栏/底栏主题切换按钮 | `AppNavigation.toggle-theme` → `app.slint:156` → `MaintenanceUi` 回调 → `AppearanceFeature::set_theme_mode` | **A（静态接线）+ GAP-076（保存失败无当前页反馈）** | 点击侧栏/底栏主题按钮即时切换并写 DB/重启保持；只读 DB/失败注入验证当前页可见中文错误、旧值保持 |
| 损坏 `appearance.settings` 不覆盖、默认/旧值、错误提示 | `from_json` 拒绝、`AppearanceFeature::load` 保留默认+error、`r_appearance` corrupt 测试、`appearance-error` | **A（行为）+ GAP-016 同口径（文案含英文细节）+ OBS-043（错误单行截断/高度）+ OBS-013（错误态高度）** | 启动/进维护页错误态、错误文案安全中文与卡片高度、点击任一选项恢复保存并清错 |
| 保存失败保留旧值、4 个 setter 重投影 | `AppearanceFeature::update` 失败保留旧值；Binder 重投影；Feature 单测 `save_failure_keeps...` | **A（Feature/Binder 静态）** | 只读 DB 注入保存失败：维护页四控件回弹旧值+错误；侧栏切换失败反馈见 GAP-076 |
| `appearance.settings` 与 `reader.settings` 隔离、备份恢复重载 | `DefaultSettingsRepository` key 隔离、`r_appearance` 跨重启/备份恢复、`s_vs20_home_goal` 隔离用例 | **A（测试）** | 修改外观与阅读设置→重启→各自保持；导出/改外观/恢复后外观与阅读设置均恢复 |
| 最新整合原型「我的→外观」模态与维护页布局/入口 | 原型 `:2486/:3389/:3413-3434` 与当前 `MaintenancePage.slint:125-251`/`app.slint:723` | **OBS-044（原型/范围口径冲突待确认）+ OBS-043（布局待测）** | 真实 UI 外观区宽窄屏布局、账户菜单「外观」入口定位、原型差异核对 |

## 6. 主机分工与下一步

- **主机 A（本机，2 vCPU / 3.9 GiB）已完成**：五层静态核对、轻量测试（`r_appearance` 5/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、`model settings` 14/0、`platform system_theme` 2/0、`store lib` 20/0）、fmt/两门禁、静态引用核对与证据落盘；未改业务代码/UI/schema/依赖；未跑真实桌面 UI/根全量/桌面全量。
- **主机 A（修复批次若确认）**：可承担 **GAP-074/076** 小改与测试（`ShelfBookCard` 使用 `compact` + 错误投影到当前路由；约 0.5～1.5h、内存 <2 GiB、不跑真实桌面构建用轻量测试+门禁）；**GAP-075** 后台封面加载/缓存涉及 `bindings/bookshelf.rs`/`AsyncTasks`/代次与 model 投影（约 1～2h、内存 <2.5 GiB），建议与 VS-18 GAP-069、VS-13 GAP-046、VS-15 GAP-055 等 UI 线程 I/O 批次统一设计；OBS-043/044 文档/原型同步由主机 A 做，真实 UI 验证交主机 B。
- **主机 B（5 vCPU / 8.2 GiB，当前队列执行 VS-06；VS-19 排在 VS-18 之后）**：先完成 VS-05～VS-13、VS-15、VS-16、VS-17、VS-18 复核队列，再基于 `origin/task/vs19-audit-a` 建 `task/vs19-audit-b` 做本片复核；真实 UI 构建/测试单任务约 3.0～3.9 GiB/20～40 分钟，禁止并行多桌面构建。
- **编号规则**：本片已用 **GAP-074～076 / OBS-043～044**；主机 B 若新增缺口从 **GAP-077** 起、观察项从 **OBS-045** 起（`main` 已占用 GAP-072/073，不重号）。
- **建议顺序**：先由用户确认是否按最新原型补齐外观全量（OBS-044 口径）及修复批次；如确认修复，优先小改 GAP-074（密度）+ GAP-076（错误反馈），GAP-075 与同步 I/O 族合并后台化；OBS-043 由 host-b 实测后决定是否并入文案/布局批次。若继续只读排查，下一片为 **VS-20 首页补缺**（VS-14/VS-20 已随 VS-07 综合初检覆盖，可按 `XY-PLAN-017` 核对是否补做独立收口）或 **VS-21 词典查词**（待确认）。

## 7. 可直接转发主机 B 提示词（VS-19；排在 VS-18 后执行）

```text
你负责星阅项目 VS-19「应用外观基础设置」阶段 2 只读复核（主机 B）。仓库 git@gitee.com:liangjiahe-gitee/xingyue-review.git，先 fetch，基于 origin/task/vs19-audit-a 最新提交创建 task/vs19-audit-b；只允许推送 task/vs19-audit-b，禁止 force push、改写已推送历史或推送 main。若主机 B 复核队列 VS-05～VS-13、VS-15、VS-16、VS-17、VS-18 尚未完成，按顺序先完成它们再执行本片。

先读：docs/plan/XY-PLAN-017_UI改造后端闭环与垂直切片复核排查方案_v1.0.md、docs/test/evidence/ui-backend-audit-20261227/20_vs19_audit.md、03_gap_register.md（GAP-074～076、OBS-043～044；注意 main 已有 VS-05 主机 B 占用的 GAP-072/073，不重号）、01_slice_audit_matrix.md、02_ui_delta_matrix.md、04_evidence_index.md、08_vs06_audit.md（GAP-016/017、OBS-012～014 不重复）、19_vs18_audit.md（GAP-069/070 同族不重复）、docs/engineering/XY-IMPL-024_VS-19应用外观基础设置实现记录_v1.0.md、XY-IMPL-007/023/051、XY-ARCH-005/007/008/009/011、XY-DESIGN-004/005/006、XY-SPEC-003 v1.5 §2.12、XY-SPEC-004 v0.1 S14/S21 范围注记、XY-SPEC-007 v2.0/v2.1、XY-PLAN-016，以及最新整合原型 docs/design/ui-prototype-paper-ink-integrated-v1.html（我的→外观 :2486、账户菜单外观 :3389、外观模态 :3413-3434、维护页/书架外观相关 :1023-1093 等）。遵守只读排查：不改业务代码/UI/schema/依赖/迁移，不碰 OBS-003/OBS-004②/GAP-004 暂停项和 GAP-012；当前队列中其他片未完成的 GID/编号不重复。

本轮目标：验证 VS-19 主链路（主题三档/跟随系统、字体缩放 90/100/115、书架显示封面、书架密度舒适/紧凑、persistence 隔离、备份恢复重载、侧栏/底栏主题切换、损坏设置错误态、最新原型外观模态差异），重点复核：
- GAP-074（D+UI-P2）：书架「舒适/紧凑」切换后只改勾选/DB 值，卡片高度/间距/列数/布局完全不变（`ShelfBookCard` 的 `compact` 未被布局引用）；真实 UI 对比 1280×800/960×700/720×520、有/无封面、100%/115% 截图，确认复现并核对重启保持值 vs 视觉无变化；
- GAP-075（D+E-P2）：书架本地封面同步逐本 `Image::load_from_path`、`show_covers=false` 仍加载、UI 回调同步阻塞；造 100～300 本本地封面（1～3MB 图片或复用大图）测进入书架/筛选/返回/置顶删除耗时与无响应现象；关闭封面后验证是否仍读文件（strace/文件 atime/日志或耗时对比）；记录是否超过 16ms 目标，不要求修代码；
- GAP-076（D+UI-P2）：在书架/发现/订阅/首页点击侧栏/底栏主题切换，只读 DB 或失败注入（chmod/触发器/锁）令 `appearance.settings` 保存失败，确认主题保持旧值且当前页无任何可见错误（仅 stderr），之后进维护页才看到 `maintenance-appearance-error`；截图并记录；
- GAP-016 同口径（外观错误 JSON 细节英文/长串）+ OBS-043（维护页应用外观卡片固定 256px/行 34px/标签 92px、PaperButton 38px 压缩、115% 六字标签裁切、appearance-error 单行 elide）：在 1280×800、960×700、720×520 与 100%/115% 截图实测，写 `appearance.settings` 损坏 JSON（含 expected value line/column）核对错误文案/截断/卡片高度；
- OBS-044（最新原型外观模态含实时预览/主题色 4 色/显示首页开关/恢复默认，当前维护页内联仅主题模式/字体缩放/封面/密度）：截图对照当前 UI 与原型，按 `XY-SPEC-004` 注 record 为已登记边界还是未实现，提交事实与建议不擅自定级；如新问题按 GAP-077 起/OBS-045 起编号。

环境：5 vCPU / 8.2 GiB，CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target，PATH="$HOME/.cargo/bin:$PATH"，cargo 一律 --offline -j 1；真实 UI 用 Xvfb+openbox，宽 1280×800 / 窄 720×520 / 960×700，独立隔离数据目录，不访问外网（本地封面用 `/tmp` 生成图片）。

自动化（真实运行并保存日志）：
- 桌面壳：cd apps/reader-desktop && cargo test --offline -j 1；桌面壳 cargo build --offline -j 1；
- 根 workspace：cargo test --workspace --no-fail-fast --offline -j 1；记录当前是否 root；若既有 root 权限项 e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails 失败，用同一二进制 nobody 复验并如实登记，不宣称 root 全绿；
- 目标：cargo test -p xy-reader-app --test r_appearance --offline -j 1；s_vs20_home_goal；cargo test -p xy-reader-app --lib --offline -j 1；cargo test -p xy-reader-model settings --offline -j 1；cargo test -p xy-reader-platform --lib system_theme --offline -j 1；cargo test -p xy-reader-store --lib --offline -j 1；
- fmt：根 cargo fmt --all -- --check 与桌面壳 --manifest-path apps/reader-desktop/Cargo.toml -- --check；python3 tools/ui_gate.py；python3 tools/engine_gate.py；核对 schema 仍 v11 无 0012+。

真实 UI（至少 30～40 张截图 + DB 快照 + 报告）：
1) 外观主链路：1280×800 启动浅色默认→维护页「应用外观」四组控件；切深色/浅色/跟随系统（Linux Unknown 应显示实际浅色且不伪装深色），核对根背景/卡片/文字/按钮/导航图标 ☀/☾、DB `appearance.settings` 值与 `reader.settings` 未被创建/改写；重启后首屏恢复；切字体 90/100/115，检查维护页/书架/首页/发现/订阅/设置等壳层字号与布局，阅读页正文/页脚仍按 `ReaderSettings` 不变。
2) 书架显示封面：插入含本地 `file://` 真实图片、路径无 `file://`、缺失本地路径、远程 `https://` 的书；100% 舒适显示封面时本地图显示、远程/缺失纸墨占位；关闭封面→卡片切无封面行、无残留封面图/大空白；重启保持；切回恢复。
3) 书架密度（GAP-074）：100% 舒适 vs 紧凑截图对比卡片高度/封面/文字/列数/间距，并在 1280/960/720、有封面/无封面、115% 下核对是否完全无变化；记录 DB `shelf_density` 已变（紧凑）但布局未变，作为 GAP-074 真实复现证据。
4) 性能（GAP-075）：准备 100/300 本带本地 1～3MB 封面书（可用脚本生成 PNG/JPEG），测启动进书架、筛选搜索、返回书架、置顶/取消/删除、切分组/全量重载耗时与 UI 响应（前台窗口截取/时间戳对比，若阻塞>1s 截图/记录）；关闭「显示封面」重复测，核对是否仍读取/解码封面文件（可对比耗时/atime/内存）；记录数据规模、耗时与内存，不吹毛求疵要求修复。
5) 主题切换按钮：在书架/发现/订阅/首页/维护页点侧栏或底栏 ☀/☾，确认主题即时切换、DB 写入 new mode、重启保持、不是仅改维护页勾选；再以只读 DB/失败注入点击，核对 GAP-076（当前页无可见错误、主题保持旧值、stderr 有日志、进维护页才显示错误）。
6) 损坏/保存失败：写入 `appearance.settings` 非法 JSON（`{broken`、未知 version=2、非法枚举）重启→进维护页核对错误文案/截断/卡片高度/旧值/不覆盖存储；点击任一主题/字号等选项恢复保存并清错；只读 DB 令保存失败，核对维护页控件回弹旧值+错误提示；核对外观错误是否含英文 `invalid input:`/JSON 细节（GAP-016 同口径）。
7) 备份恢复隔离：设置外观（深色/大/紧凑/无封面）与阅读设置（字号 21/墨夜等）→导出备份→修改外观与阅读设置→恢复备份确认，核对外观与阅读设置均回到备份值、缓存清理不误伤外观；重启后保持。
8) 窄屏/原型：720×520 与 960×700 外观区块/错误态/按钮文字/大字号裁切；账户菜单「外观」进入维护页顶部定位；对照最新原型外观模态（实时预览/主题色 4 色/显示首页/恢复默认）记录当前实现差异（OBS-044）与边界。
9) 观察项：OBS-043 固定尺寸/行高/标签宽/按钮压缩/错误 elide；如有新问题（状态残留、遮挡、焦点、键盘操作、重启）单列现象/截图/复现/根因初判，新编号从 GAP-077 / OBS-045 起（避开 GAP-072/073）。

回传要求：仅提交并推送 task/vs19-audit-b（基于 origin/task/vs19-audit-a），只新增 docs/test/evidence/ui-backend-audit-20261227/remote-vs19-b* 证据（报告 remote-vs19-b.md、日志 remote-vs19-b-*.txt、截图 remote-vs19-b-screenshots/、DB 快照 remote-vs19-b-db-*.txt）；报告中逐条给出自动化命令真实结果、GAP-074/075/076 确认或未复现、OBS-043/044 实测结果、新增问题（现象/截图/复现/根因初判）、受限未执行项（Windows 实机系统主题注册表、Android、托管 CI、真实外网封面如实登记）。不要修代码、不要推 main、不要假称未执行项通过。
```

## 8. 文档同步清单

- 新增：`20_vs19_audit.md`、`host-a/vs19_tests.txt`、`host-a/vs19_model_store_platform.txt`、`host-a/vs19_store_tests.txt`、`host-a/vs19_static_checks.txt`、`host-a/vs19_format_and_gates.txt`。
- 同步：`01_slice_audit_matrix.md`（标题/顶部状态/表行/§3.17/§21）、`02_ui_delta_matrix.md`（标题/顶部状态/§1.16/§22）、`03_gap_register.md`（顶部同步/GAP-074～076/OBS-043～044/优先级）、`04_evidence_index.md`（标题/顶部/§27）、`XY-PLAN-017`（状态/基线/切片表/§8.14/changelog）、`README.md`、`00-项目文档总索引.md` v5.11、`XY-OVERVIEW-001` 补记 32。
## 9. 单轨轻量复核（2026-12-28，当前审计链 `task/stage3-audit-a @ f4ba64e`）

- 背景：按 `XY-PLAN-017 §6` 单轨策略，不再等待 `task/vs19-audit-b`；当前 4 GiB 主机在最新审计链完成静态/源码/轻量自动化复核，真实 UI/桌面壳/根全量列入待大内存集中补证清单。
- 基线/范围：`task/stage3-audit-a @ f4ba64e`；只读审计，不改业务代码/UI/schema/依赖。核对 `XY-IMPL-024`、`XY-IMPL-007/016/023/051`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003/004/007`、`XY-PLAN-016`、`XY-ENG-001 §7.3/002` 与最新整合原型外观模态/入口段落；注意 GAP-072/073 已由历史 VS-05 主机 B 占用，本片沿用既有 GAP-074～076 / OBS-043～044，不重号。
- 轻量自动化（日志 `host-a/vs19_single_tests.txt`）：`r_appearance` **5/0**（1.99s）、`s_vs20_home_goal` **7/0**（2.62s）、`xy-reader-app --lib` **30/0**、`xy-reader-model settings` **14/0**、`xy-reader-platform --lib system_theme` **2/0**、`xy-reader-store --lib` **20/0**（0.31s）。
- 门禁/静态（日志 `host-a/vs19_single_fmt_gates.txt`）：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（0001～0011，无 0012+）。
- 当前源码复核（日志 `host-a/vs19_single_source_checks.txt`）：
  - **GAP-074 仍存在**：`BookshelfPage.slint` 中 `ShelfBookCard` 仍声明 `in property <bool> compact: false` 且仅由 `:553 compact: root.density == 1` 传入；全文件其余 `compact` 命中均为 `PaperButton { compact: true }`，卡片高度/封面/文字/网格仍未引用该属性；切换舒适/紧凑只改 DB/勾选与属性值，布局视觉不变。`XY-IMPL-024` 密度规则记录仍与实现漂移。
  - **GAP-075 仍存在**：`bindings/bookshelf.rs:38-47 load_cover_image` 仍同步 `path.is_file()` + `slint::Image::load_from_path`，`:126 shelf_items_with_query` 对每本书无条件调用、不检查 `show_covers`、无缓存/代次/后台任务；`:266-290 refresh_shelf_view` 同步调用该函数，无异步化。
  - **GAP-076 仍存在**：`bindings/appearance.rs:71-115` `run_appearance_action` 失败仅 `eprintln!` 后 `apply_appearance_to_window`；`:25-66` 只把错误投影到 `maintenance-appearance-error`；`grep appearance-error` 仅 `MaintenancePage.slint:31/127/154-156` 与 `app.slint:489` 维护页绑定，书架/发现/订阅/首页/导航无错误槽，侧栏/底栏全局主题切换失败仍无当前页可见反馈。
  - **OBS-043 仍存在**：`MaintenancePage.slint:127` 外观卡片固定 `height: 256px + (appearance-error != "" ? 30px : 0px)`；`:158-160` 四行固定 `height: 34px`、标签固定宽 `92px`、`PaperButton` preferred 38px 放 34px 行；`:154-160` `appearance-error` 单行 `height: 22px; overflow: elide`，115% 标签裁切/按钮压缩/长错误截断风险仍在（待真实 UI）。
  - **OBS-044 仍存在**：最新整合原型 `ui-prototype-paper-ink-integrated-v1.html:3413-3434` 仍为外观模态（实时预览、主题色 4 色、显示首页开关、恢复默认/完成）；当前仍为维护页内联四组基础控件，入口/形态/字段差异仍在，按已登记 C 边界待用户确认口径。
  - **VS-06 GAP-016 同口径仍存在**：外观错误经 `clean_error_text` 后仍可能保留 JSON/解析细节，长串单行 elide；跨进页瞬态消息（GAP-017）等继续沿用 VS-06 编号，不重复。
- 结论：无新增 GAP/OBS（GAP-072/073 为历史 VS-05 主机 B 编号，后续新编号仍自 **GAP-085 / OBS-052** 起）；GAP-074～076、OBS-043～044 状态不变（待用户确认修复批次/OBS-044 口径）；**VS-19 单轨轻量复核完成，暂不判 A**，真实 UI 待大内存集中补证。
- 待大内存补证清单（VS-19）：桌面壳构建/测试、根全量、Xvfb+openbox 1280×800/960×700/720×520 真实 UI——主题三档（含 Linux Unknown 实际浅色文案）、字体 90/100/115 壳层与阅读正文独立、书架封面本地/缺失/远程占位与开关、舒适/紧凑截图对比与重启保持（GAP-074）、100～300 本本地大封面进入/筛选/返回/置顶删除耗时及关闭封面仍读文件（GAP-075）、书架/发现/订阅/首页侧栏/底栏主题切换写 DB/重启保持/失败注入当前页反馈（GAP-076）、损坏/保存失败外观设置错误文案/截断/卡片高度（GAP-016/OBS-043/013）、外观与阅读设置隔离与备份恢复重载、账户菜单外观入口/维护页布局/原型差异（OBS-044）；宽窄屏/深色/115% 与 DB 快照。
