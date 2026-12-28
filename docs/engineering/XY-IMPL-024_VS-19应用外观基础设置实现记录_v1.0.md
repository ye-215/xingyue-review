# XY-IMPL-024：VS-19 应用外观基础设置实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-IMPL-024 v1.0 |
| 日期 | 2026-12-25 |
| 切片 | VS-19 应用外观基础设置（P1，主路径 E1/E2） |
| 依据 | `XY-PLAN-006 v1.1 §4 VS-19`、`XY-PLAN-007 v1.3 §4`、`XY-ARCH-005 v1.2`、`XY-ARCH-007 v1.2`、`XY-ARCH-008 v1.0`、`XY-ARCH-009 v1.0`、`XY-ARCH-011 v1.0`、`XY-SPEC-003 v1.4`、`XY-SPEC-004 v0.1 S14/S21/§5`、`XY-SPEC-006 v1.0`、`XY-SPEC-007 v2.1`、`XY-DESIGN-004 v1.2 §4.2`、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0`、`XY-ENG-002 v1.0` |
| 结论 | 主题模式（跟随系统/浅色/深色）、全局字体缩放三档（0.90/1.00/1.15）、封面显示开关、书架密度（舒适/紧凑）、`app_settings["appearance.settings"]` 独立持久化与 `ReaderSettings`/`"reader.settings"` 隔离全部闭环；无新表、无新迁移（schema 仍 v11）；五 crate **106 passed**、根 workspace **244 passed**、切片 **12 passed**，两个 workspace `cargo fmt --check` 与构建通过（切片零告警），`ui_gate.py` 通过（`app.slint=648`，上限 760）；Xvfb 720×520 / 960×700 / 1280×800 实测通过，证据 `docs/test/evidence/vs-19/` 共 20 张 |

## 1. 范围与交付

- **Core 外观域（`settings/`）**：
  - `ThemeMode { System, Light, Dark }`（serde snake_case，默认 `System`）；
  - `FontScale { Small, Normal, Large }`（固定倍率 0.90/1.00/1.15，不接受任意浮点）；
  - `ShelfDensity { Comfortable, Compact }`（默认 `Comfortable`）；
  - `AppearanceSettings { version, theme_mode, font_scale, show_covers, shelf_density }`，默认 `version=1 / System / Normal / true / Comfortable`；缺字段用默认值，未知版本/非法枚举/类型错误返回 `InvalidInput` 且不静默覆盖；
  - `SettingsRepository` 端口只含 `load_appearance()` / `save_appearance(&settings)`（不另造 `AppearanceSettingsRepository`，VS-20 再扩展阅读目标方法）；
  - `SystemThemeSource` 端口 + `resolve_dark_mode(mode, system_theme)`：`System` 仅在系统明确为 `Dark` 时深色，`Light/Unknown` 均浅色（不猜测）；
  - 用例 `LoadAppearanceSettings`、`SaveAppearanceSettings`（写前校验）。
- **Data**：`DefaultSettingsRepository { ReaderSettingsStore, Clock }` 读写 `"appearance.settings"`；不存在返回默认；存在但损坏/非法返回错误、不回落覆盖；`updated_at` 由注入 `Clock` 写入；与 `DefaultReaderSettingsRepository` 的 `"reader.settings"` 互不覆盖。
- **Platform**：`DesktopSystemThemeSource` 检测系统主题；Windows 读取 `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme`（`0 => Dark`，非 0 `=> Light`），读取失败或非 Windows 返回 `Unknown`。
- **Feature**：`AppearanceFeature` 状态含 `settings/status/error/system_theme`；`load()` 刷新系统主题并加载；四个 `set_*` 命令保存成功才更新当前值，失败保留旧值并记录可读错误；加载失败保留默认/旧值且不写存储；状态机与 `ReaderSettingsFeature` 并列、互不依赖。
- **Host**：启动加载外观并调用 `appearance.load()`；`ReaderSliceHost` 暴露 `appearance()/appearance_mut()`；`refresh_after_restore()` 同时重载外观与阅读设置；新增集成测试 `r_appearance.rs`。
- **UI**：
  - `ui/theme.slint` 改为可注入全局 `Theme`（`theme-dark` / `font-scale`），提供浅/深两套语义色、遮罩/阴影与统一字号 token；页面/组件除 `theme.slint` 外不得出现 `#hex` 或 `font-size: Npx` 字面量；
  - `app.slint` 根暴露 `theme-dark` / `font-scale`；因 Slint 1.19.1 直接写 `Theme.theme-dark: root.theme-dark;` 报 Parse error，采用 `changed theme-dark => { Theme.theme-dark = root.theme-dark; }` 与 `changed font-scale => ...` 运行时赋值；
  - `MaintenancePage.slint` 在维护页顶部新增临时 E2「应用外观」区块：主题三选一、字体三档、封面显示开关、书架密度二选一、错误提示与实际明暗提示；`MaintenanceUi` 由 12 属性/11 回调扩为 **18 属性/15 回调**；
  - `BookshelfPage.slint`：`ShelfUi` 新增 `shelf-show-covers` / `shelf-density`；`ShelfBookItem` 新增 `cover-url` 与 `cover-image`（Slint 1.19.1 实测 `Image.source` 只接受 `image`，不能直接接收 string）；有本地封面时用 `slint::Image::load_from_path` 加载显示，无封面或远程 URL 显示纸墨占位（不伪造图片）；舒适/紧凑卡片高度 `show_covers ? (compact ? 108 : 152) : (compact ? 92 : 132)`，大字号（`font-scale > 1.0`）额外 `+14px`，显式 `height` 避免 Flexbox 拉伸；
  - `ReaderPage.slint` 只把壳层按钮/面板字号换为 `Theme.font-*`；正文颜色/字号仍由 `ReaderSettings` 投影（`root.page-font-size`），不绑定 `Theme.theme-dark` / `Theme.font-scale`。
- **门禁**：`tools/ui_gate.py` 增加规则 6：除 `ui/theme.slint` 外禁止硬编码颜色与 `font-size: <number>px`；用负向 lookbehind 避免误伤 `page-font-size`。

## 2. 改动文件

**Core**（`crates/xy-reader-core/`）
- 新增 `src/settings/{mod.rs,theme_mode.rs,font_scale.rs,shelf_density.rs,appearance_settings.rs}`、`src/settings/ports/{mod.rs,settings_repository.rs,system_theme_source.rs}`、`src/settings/usecases/{mod.rs,load_appearance_settings.rs,save_appearance_settings.rs}`；
- 修改 `src/lib.rs` 导出；`src/library/book.rs` 的 `BookSummary` 新增 `cover_url: Option<String>`；
- `Cargo.toml` 新增 `serde_json = "1"`（纯可移植库，用于外观 JSON 校验/往返）。

**Data**（`crates/xy-reader-data/`）
- 新增 `src/settings/{mod.rs,settings_repository.rs}`：`DefaultSettingsRepository`、`APPEARANCE_SETTINGS_KEY = "appearance.settings"`；`src/lib.rs` 导出；未改 `DefaultReaderSettingsRepository`。

**Platform**（`crates/xy-reader-platform/`）
- 新增 `src/system_theme/{mod.rs,desktop.rs}`：`DesktopSystemThemeSource` 与注册表映射/非 Windows 降级单测；`src/lib.rs` 导出；
- `Cargo.toml` 新增 `[target.'cfg(windows)'.dependencies] windows-sys = { version = "0.61", features = ["Win32_System_Registry"] }`。

**Feature**（`crates/xy-reader-feature/`）
- 新增 `src/settings/appearance.rs`：`AppearanceFeature` / `AppearanceState` / `AppearanceStatus` 与 4 项单测；
- `src/settings/mod.rs`、`src/lib.rs` 导出。

**Host**（`crates/xy-reader-host/`）
- `src/bootstrap.rs`：装配 `DefaultSettingsRepository` + `DesktopSystemThemeSource` + `AppearanceFeature`，启动 `load()`，`refresh_after_restore()` 同时重载外观与阅读设置；`src/lib.rs` 暴露字段/访问器；
- 新增 `tests/r_appearance.rs`（5 项集成测试）。

**App（`apps/reader-slice/`）**
- 新增 `src/bindings/appearance.rs`：`apply_appearance_to_window` / `run_appearance_action` / 四个回调接线；
- 修改 `src/bindings/mod.rs`、`src/bindings/bookshelf.rs`（`load_cover_image`、`cover_url/cover_image` 投影、`clean_error_text` 提升 `pub(crate)`）、`src/bindings/maintenance.rs`（打开维护页刷新系统主题、投影、恢复备份后重投影）、`src/main.rs`；
- UI：`ui/theme.slint`、`ui/app.slint`（648 行）、`ui/page_ui.slint`（371 行）、`ui/pages/MaintenancePage.slint`（536 行）、`ui/pages/BookshelfPage.slint`（622 行）、`ui/pages/ReaderPage.slint`；其余 `ui/**/*.slint` 完成字号 token 与硬编码色值批量替换；
- `tools/ui_gate.py` 增加规则 6。

## 3. 接口登记

- **模型**：`ThemeMode { System, Light, Dark }`（`code()/from_code()`）；`FontScale { Small, Normal, Large }`（`factor() = 0.90/1.00/1.15`、`FONT_SCALE_SMALL/NORMAL/LARGE`）；`ShelfDensity { Comfortable, Compact }`；`AppearanceSettings`（`version=1`、`validated()`、`from_json/to_json`）；`SystemTheme { Light, Dark, Unknown }`。
- **端口**：`SettingsRepository::load_appearance()` / `save_appearance(&AppearanceSettings)`；`SystemThemeSource::current_theme()`；`resolve_dark_mode(ThemeMode, SystemTheme) -> bool`。
- **用例**：`LoadAppearanceSettings::execute()`、`SaveAppearanceSettings::execute(settings)`。
- **Feature/Host 命令**：`AppearanceFeature::load/refresh_system_theme/set_theme_mode/set_font_scale/set_show_covers/set_shelf_density`；状态 `settings/status/error/system_theme/effective_dark`。
- **数据/迁移**：无新表、无新迁移，schema 仍 **v11**；`app_settings` 新增 key `"appearance.settings"`（value 为 JSON），与 `"reader.settings"` 隔离；整表随备份/恢复进入 manifest，无 schema 变更。
- **UI 属性/回调**：`MaintenanceUi` 18 属性/15 回调；`ShelfUi` 34 属性/33 回调（其中 `ShelfBookItem` 字段见 §1）；根壳新增 `theme-dark` / `font-scale` 两个注入属性。
- **文档同步**：`XY-SPEC-003 §2.12`、`XY-ARCH-005 §2.6/§3/§4.1/§4.2`、`XY-ARCH-009 §1/§2`、`XY-ARCH-007 §1/§2.3`、`XY-ARCH-008 §5/§11.1`、`XY-SPEC-004` 范围注记、`XY-SPEC-007 §6`、`XY-PLAN-006 §2/§3/§4`、`XY-PLAN-007 §4/§9`、`XY-IMPL-020 §14`、`XY-ENG-002`、`XY-OVERVIEW-001`、总索引升 v4.33、`README.md`。

## 4. 主题 token 与对比度

**浅色 / 暖墨暗色 token（`ui/theme.slint`）**

| 语义 | 浅色 | 深色 | 用途 |
|---|---|---|---|
| `paper-bg` | `#F7F4EE` | `#171412` | 页面底 |
| `paper-warm` | `#EFE8D9` | `#241F1A` | 纸墨暖底/封面占位底 |
| `surface` | `#FFFFFF` | `#221E1A` | 卡片/面板 |
| `surface-soft` | `#F2EEE5` | `#2C2722` | 悬停/次级面 |
| `ink` | `#1A1917` | `#EDE4D3` | 主文字 |
| `ink-secondary` | `#4C463E` | `#D2C7B4` | 次文字 |
| `muted` | `#6E675D` | `#B8AC99` | 辅助/占位提示 |
| `border` | `#E4DED3` | `#3A332B` | 边框/分割 |
| `accent` | `#2F5D50` | `#D7B377` | 主色/选中/链接 |
| `accent-soft` | `#E4EFEA` | `#332B21` | 主色浅底 |
| `danger` | `#B3261E` | `#F2B8B5` | 错误文字/危险 |
| `danger-soft` | `#F7E6E4` | `#3B211E` | 错误浅底 |
| `overlay-soft/medium/strong` | `#33000000/#55000000/#66000000` | `#66000000/#88000000/#99000000` | 遮罩叠层 |
| `shadow` | `#33000000` | `#66000000` | 浮层阴影 |

对比度（按 WCAG 相对亮度计算，纸底/表面）：浅色 `ink` 16.0/17.6、`ink-secondary` 8.5/9.3、`muted` 5.1/5.6、`accent` 6.8/7.5、`danger` 6.0/6.5；深色 `ink` 14.5/13.1、`ink-secondary` 11.0/9.9、`muted` 8.2/7.4、`accent` 9.3/8.4、`danger` 10.7/9.7，均 ≥4.5:1。

**全局字体 token（基值 × `font-scale`）**

| token | 基值 | token | 基值 |
|---|---:|---|---:|
| `font-tiny` | 10px | `font-caption` | 12px |
| `font-micro` | 11px | `font-small` | 13px |
| `font-body` | 14px | `font-item` | 15px |
| `font-subtitle` | 16px | `font-section` | 17px |
| `font-heading` | 18px | `font-icon` | 19px |
| `font-icon-lg` | 20px | `font-page` | 22px |
| `font-display` | 24px | `font-title` | 26px |

- 三档倍率：Small 0.90、Normal 1.00、Large 1.15；
- 阅读页 `ReaderPage` 正文与页脚仍使用 `ReaderSettings` 派生的 `page-font-size`，不乘 `Theme.font-scale`；阅读主题纯函数 `reader-bg/fg/muted/panel/border/chip/accent/danger/danger-soft` 继续按 `ReaderSettings.theme_index` 映射，不受应用深浅色影响。

## 5. 测试与构建证据

| 命令 | 结果 |
|---|---|
| `cargo fmt --all --check`（根）与 `apps/reader-slice` `cargo fmt --all --check` | 通过 |
| `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host --offline` | **106 passed / 0 failed**（VS-18 为 89，新增 17 项：Core 外观 6 + Feature 4 + Host `r_appearance` 5 + Data/Platform 各新增 1/2；Core 17、Data 5、Platform 10、Feature 4、Host 70） |
| `cargo test --workspace --offline` | **244 passed / 0 failed**（较 VS-18 的 227 新增 17） |
| `cd apps/reader-slice && cargo test --offline` | **12 passed / 0 failed** |
| `cargo build --workspace --offline` | 通过（根仅既有 `s3-render` 未使用导入警告，与本切片无关） |
| `cd apps/reader-slice && cargo build --offline` | 通过、**零告警** |
| `python3 tools/ui_gate.py` | 通过：`app.slint=648 行；errors=0 warnings=0`（上限 760） |

新增/更新的自动化覆盖：
- Core 6 项：默认值、JSON 往返、缺字段回落、未知版本拒绝、非法枚举/类型拒绝、`resolve_dark_mode(System, Unknown)` 不猜深色；
- Platform 2 项：注册表 DWORD 映射（`Some(0)=>Dark / Some(1)=>Light / None=>Unknown`）与非 Windows 返回 `Unknown`；
- Feature 4 项：更新持久化且仅 System 模式跟随系统、`Unknown` 按浅色并可刷新、保存失败保留旧值并报错、加载损坏不覆盖存储；
- Host `r_appearance` 5 项：启动默认与 Ready、跨重启持久化且 `reader.settings` 不变、损坏 `appearance.settings` 保留原存储并显示错误、备份恢复重载外观且保留阅读设置、`BookSummary.cover_url` 透传；
- Data 测试覆盖 `DefaultSettingsRepository` 缺省/损坏/隔离场景（随 Data 5 项测试通过）；
- 既有 227 项全量回归通过，`ReaderSettingsFeature`/`reader.settings` 行为未变。

## 6. 界面实测（Xvfb `:100` + Openbox，`docs/test/evidence/vs-19/`）

> 环境：`Xvfb :100 -screen 0 1920x1080x24 -nolisten tcp` + `openbox`；数据目录 `/tmp/vs19-data`；`import -window 0x400003` 截图；4 本测试书（含本地 `file:///tmp/vs19-data/cover.png` 封面与 1 本示例书），`reader.settings` 始终未创建（隔离验证）。

| 场景 | 实测结果 | 截图 |
|---|---|---|
| 1280×800 浅色舒适/标准/显示封面 | 书架卡片 152px 高，本地封面正常显示、无封面书显示纸墨占位，长书名省略不挤压按钮 | `01_shelf_light_1280.png` |
| 1280×800 浅色维护页 | 「应用外观」区块完整，主题三档/字体三档/封面/密度选项与当前值一致，缓存概览照常显示 | `02_maintenance_light_1280.png` |
| 1280×800 浅色首页/发现 | 全局背景、卡片、次文字与选中态跟随浅色 token，无残留深色块 | `03_home_light_1280.png`、`04_discover_light_1280.png` |
| 1280×800 深色维护/书架/首页/发现 | 四页均切换为暖墨暗色；DB `appearance.settings` 写入 `theme_mode=dark`；书架卡片对比清晰 | `05_maintenance_dark_1280.png`、`06_shelf_dark_1280.png`、`07_home_dark_1280.png`、`08_discover_dark_1280.png` |
| 960×700 跟随系统 | 选择「跟随系统」后选中态正确；Linux `DesktopSystemThemeSource` 返回 `Unknown`，实际明暗提示为「浅色」，不伪装深色 | `16_maintenance_follow_system_960.png` |
| 960×700 深色 + 大字号 + 紧凑 | 维护页与书架无溢出/文字截断，书架改为紧凑卡片 | `17_maintenance_dark_960_large_compact.png`、`18_shelf_dark_960_large_compact.png` |
| 720×520 深色 + 标准/大字号 | 维护页「应用外观」区块完整、可滚动至缓存概览；115% 时按钮文字未溢出、标签未截断 | `13_maintenance_dark_720.png`、`14_maintenance_dark_720_large.png` |
| 720×520 深色 + 紧凑 + 大字号 | 书架紧凑卡片无封面对齐，三行高度与按钮可读 | `15_shelf_dark_720_compact_large.png` |
| 720×520 浅色 + 小字号 90% + 舒适 | 维护页与书架使用 90% 字号，卡片 152px、两行完整可见，无截断 | `19_maintenance_light_720_small.png`、`20_shelf_light_720_small.png` |
| 封面开关 / 密度即时生效 | 关闭封面并切紧凑后卡片高度降为 92px（紧凑）且封面占位消失；DB 值更新为 `show_covers=false,shelf_density=compact`；重新打开封面/舒适恢复 | `11_shelf_dark_compact_nocover_1280.png` |
| 重启持久化 | 写入 `dark/large/compact/show_covers=false` 后结束进程重启，首屏直接恢复深色、大字号、紧凑、无封面；DB 值一致 | `12_restart_persist_1280.png` |
| 阅读正文与壳层独立（720×520） | 应用为深色+大字号时，阅读页正文仍为纸墨主题、字号保持 `ReaderSettings` 默认 17px；壳层按钮/面板使用阅读主题色，不被应用深浅色覆盖 | `09_reader_paper_body_app_dark_720.png`、`10_reader_chrome_paper_app_dark_720.png` |
| 交互细节修正 | 实测发现卡片 `min-height` 被 Flexbox 纵向拉长到约 577px，改为 `card-height` + 显式 `height` 后恢复；维护页按钮百分比宽度触发 binding loop，改 `horizontal-stretch: 1` 后消除 | 由 `01`/`13` 正常截图佐证（坏状态未归档） |

> 证据目录 `docs/test/evidence/vs-19/` 共 20 张；未单独截图“保存失败 UI 错误态”，该分支由 Feature `save_failure_keeps_previous_settings_and_reports_error` 覆盖，`run_appearance_action` 在 Err 时重新投影旧值与 `maintenance-appearance-error`。

## 7. 自查与复核

- **分层**：`core/settings/` 一文件一模型/端口/用例；`feature/settings/appearance.rs` 只依赖 Core 端口/用例，未直连 Data/Platform；UI 只经 `ReaderSliceHost`/Binder 消费 Feature 状态；`SystemThemeSource` 的平台实现只在 `xy-reader-platform`，Feature/Core 无 `cfg(target_os)`/注册表/平台类型。
- **端口**：复用 `SettingsRepository`，未另造外观专用 Repository；`ReaderSettingsStore` 保持窄存取接口；`appearance.settings` 与 `reader.settings` 隔离，`DefaultReaderSettingsRepository` 未改。
- **数据**：无新表/迁移，schema v11；备份整表 `app_settings` 已包含新 key，恢复后 `refresh_after_restore` 重载外观与阅读设置（Host 测试覆盖）。
- **UI 门禁**：`ui_gate.py` 「硬编码色值 + 字号字面量」规则通过，`app.slint=648` 低于 760；全局只有 `theme.slint` 可定义颜色/字号；页面无 `font-size: Npx` 字面量（除 `page-font-size` 变量引用）。
- **阅读隔离**：`ReaderPage` 正文/阅读主题仅由 `ReaderSettings.theme_index/page-font-size` 驱动，不绑定 `Theme.theme-dark` / `Theme.font-scale`；实测应用深色+大字号下正文仍纸墨原字号。
- **Slint 1.19 实测约束**：根到全局用 `changed` 回调赋值；`Image.source` 需 `image` 类型，因此 `ShelfBookItem` 增加 `cover-image`，Rust 侧仅对本地路径/`file://` 调 `slint::Image::load_from_path`；远程 http 封面不抓取、显示纸墨占位（不伪造）。
- **测试/构建**：两 workspace fmt 通过；五 crate 106、根 244、切片 12 全通过；切片构建零告警，根仅既有 `s3-render` 警告。

## 8. 已知边界与不做项

1. **Windows 系统主题检测**：`windows-sys` + `RegGetValueW` 代码路径仅在 Linux 环境通过映射单测与非 Windows 分支测试，未在 Windows 目标实际编译或读取真实注册表；无法检测/非 Windows 一律 `Unknown => 浅色`，不伪造深色。系统主题变化不监听系统事件，仅在启动、打开维护页、恢复备份后刷新。
2. **封面加载范围**：仅本地路径/`file://` 封面通过 Slint `Image` 显示；远程 URL 不抓取、不缓存，显示纸墨占位（后续封面加载/缓存切片再接入）。
3. **外观项范围**：仅实现 S14/S21 基础子集（主题模式、字体缩放三档、封面开关、书架密度）；预览、恢复默认、动态取色、6 强色、对比度设置、布局列数/封面比例/排序/未读角标（M2）等不在 VS-19，不宣称 S14/S21 全量。
4. **应用外观区块位置**：临时挂在 E2 `MaintenancePage`(11) 顶部，未新增独立设置页/Route；P5 设置页落地后再迁移。
5. **字体缩放**：只作用于应用 UI 壳层 token，不影响阅读正文/阅读页 footer（由 `ReaderSettings` 控制）；115% 下书架卡片高度额外 +14px，避免文字/按钮挤压。
6. **`serde_json` 依赖**：Core 新增纯可移植 `serde_json = "1"`，用于 `AppearanceSettings` JSON 往返与非法字段/版本校验；不依赖 SQLite/Slint/平台。
7. **对比度**：token 对比度为按 WCAG 相对亮度人工核对（主/次文字、主色、错误色均 ≥4.5:1），未接入自动化对比度门禁。
8. **深色 token 视觉验收**：已实测维护、书架、首页、发现、阅读壳层；书源/规则/订阅等完整二级页的深色逐页截图未单列，但其页面与组件已统一使用 `Theme.*` token 且通过 `ui_gate` 硬编码检查。

## 9. 复核结论

- **VS-19 单切片闭环完成，可进入 VS-20「首页补缺（P1）」**；已知边界与不做项见 §8。

## 10. 后续口径同步（2026-12-28，`XY-PLAN-021 §9`，GAP-074）

- 纸墨封面卡改版后，§1「舒适/紧凑卡片 108/92 与 132px 固定高」为 VS-19 当时口径；当前书架卡高度随卡片宽度与 3:4 封面动态计算。
- 当前紧凑密度（`density == 1`）：卡片内边距 8px（舒适 10px）；封面保持 3:4 且随卡片宽计算；信息区高度 66px（舒适 78px），无封面行高 70px（舒适 84px）；大字号（`font-scale > 1.0`）额外 +14px（无封面 +12px，舒适 +20/+12）。纸墨占位内边距与间距收紧，无封面缩略图 36×50、间距 8px、标题使用 `Theme.font-small`。
- 紧凑网格按 140px 最小卡片宽度分档（10/9/8/7/6/5/4/3/2 列），间距 10px（窄屏 8px）；舒适模式列数阈值与间距保持原基线。§6 历史截图与固定高度结论保留为 VS-19 证据，不代表当前纸墨封面尺寸；真实 UI 紧凑视觉待大内存复核。

## 后续口径同步（2026-12-28，`XY-PLAN-021 §10`，GAP-075）

- 书架封面新增 `bindings/shelf_covers.rs`：`CoverEntry` 缓存/去重，`show_covers=false` 直接空图且不读盘；路径只解析，后台仅 `metadata` 探测，UI 线程一次性 `slint::Image::load_from_path` 解码并缓存后重投影。**解码仍在 UI 线程每路径一次，未宣称完全后台化**；真实 UI/多封面性能待复核。

## 第十批补充（2026-12-28，OBS-043）

- 维护页外观区四行控件统一 40px 行高、标签列宽 112px，保留纸墨 token 与既有回调；外观错误文本改为 56px 可换行并被卡片高度完整容纳，避免长错误被单行截断或溢出卡片。
