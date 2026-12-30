# XY-IMPL-080：Linux 阅读设置与缓存成套复测及三缺陷修复记录 v1.0

- 日期：2026-12-30
- 范围：在 `build-linux-012` 上成套复测阅读设置（阅读主题、字体、排版、简繁、翻页模式、视图模式/双页装饰、重置、缓存设置、离线缓存），发现并修复 `LINUX-007`、`LINUX-008`、`LINUX-009` 三项缺陷
- 依据：`XY-ARCH-005 v1.2`（主路径边界与模块职责）、`XY-ARCH-008 v1.0 §5.2`（Slint 只做属性/回调/纯展示）、`XY-PLAN-020 §3`（文档规范）、`XY-PLAN-025 v1.1`（缓存体系）、`XY-IMPL-069`（缓存 Phase 3 调度口径）、`XY-TEST-004 §18`、`XY-TEST-005 §11`
- 代码提交：
  - `862ec2f fix(desktop): 修复阅读设置字体状态与章节缓存清理反馈`
  - `0b25589 fix(desktop): 收敛字体目录残留 Active 状态展示`
- 构建产物：
  - `build-linux-013`（中间修复验证构建）：tag `build-linux-013`，commit `862ec2f`，`built_at_utc: 2026-12-30T07:08:33Z`；tar 包 SHA-256 `17988959d506ae8f80385ff8a2a34fd36cf2d47bfb0acf65e0e3a6f74fc8c7d7`，可执行文件 SHA-256 `5173015da18d2cce7ecf5a94739e47c1448ed8c29eef3a28f2b12267ef61e4a9`
  - `build-linux-014`（最终构建）：tag `build-linux-014`，commit `0b25589`，`built_at_utc: 2026-12-30T07:20:20Z`；tar 包 SHA-256 `56b76c9f2f4aee36bd6d7ed57dd572fc8b723e7d7ccaa10e7ea149f8bcd13294`，可执行文件 SHA-256 `7dedf2f0eaf83921afb955299126c6349ddab64bb7769fb57e3af8a650e5598b`（BuildID `1a5ad6f74c18821312d7756f9770dd00e44d5be8`）
- 状态：`LINUX-007/008/009` 已修复并经 Linux GUI 复验通过；`XY-TEST-004` 本轮阅读设置/缓存项全部通过（界面预览项按既有口径不判缺陷）

## 1. 复测范围与结果总览

环境：`build-linux-012`（`0fedbf3`）+ 全新隔离数据目录 `/tmp/xy19test/data` + Xvfb `:103` 1280×1000 逻辑桌面；修复复验使用 `/tmp/xy19v13/data` + Xvfb `:104`。全部截图归档于 `docs/test/evidence/linux-gui-20261230/xy-test-004/`（`105_build012_*`～`138_build014_*`）。

| 检查项 | 复测结果（build-linux-012） | 证据 |
|---|---|---|
| 阅读主题（T-BG-01/02/03/04） | ✅ 米白/护眼/墨夜/豆沙逐一切换即时生效，页内取色分别为 `#F5EFE3 (245,239,227)`、`#F2E8D5 (242,232,213)`、`#121417 (18,20,23)`、`#F0E2DC (240,226,220)`，与 canonical 色值一致 | `106_build012_theme_page.png`、`107_build012_theme_sepia.png`、`108_build012_theme_dark.png`、`109_build012_theme_bean.png` |
| 排版：字号/字距/行距/段距/缩进 | ✅ 字号 `A+` 17→19 px；字间距 0→`0.31 em`；行间距 1.60→2.50；段落间距 0.50→2.80em；缩进在「首行缩进 2 字 / 1 字 / 不缩进」间切换；页数由第 1/3 屏重排为第 1/7 屏，DB `reader.settings` 同步保存 `font_size_px:19.0, letter_spacing_em:0.31, line_height:2.05/2.5, paragraph_spacing_em:2.8` 与缩进值 | `110_build012_layout_page.png`、`111_build012_layout_font19_letter.png`、`112_build012_layout_para.png` |
| 对齐方式 / 页边距 / 自动翻页 | ✅ 按既有口径为界面预览：点「居中」设置首页摘要显示「居中」；页边距正文/页眉/页脚可切页与调整「上」边距；开启自动翻页仅弹提示「自动翻页为界面预览，尚未接入真实翻页」；源码与界面文案一致声明不改变实际排版，不写回 `reader.settings`，不判缺陷 | `110_build012_layout_page.png`、`113_build012_layout_align_center.png`、`119_build012_autoturn_preview.png` |
| 字体下载与激活 | ✅ 字体页点击「思源宋体」下载，约 12 秒完成并自动成为当前正文字体：`fonts/builtin/source-han-serif-cn/2.003R/SourceHanSerifCN-Regular.otf`（11,626,108 B）+ `OFL.txt`（4,463 B）落盘；DB `reader.settings.font_family="builtin:source-han-serif-cn"`，`fonts.json.active_font` 同步；界面卡片显示「使用中 / 已下载 · 当前正文字体」 | `114_build012_font_page.png`、`115_build012_font_downloaded.png` |
| 简繁设置 | ✅ 切「繁体」并开启「繁简转换」，正文即时转为繁体（如「閱讀」「驗證」「恢復」）；DB `script_mode:"traditional", script_convert:true` | `116_build012_script_traditional.png` |
| 翻页模式 | ✅ 覆盖翻页→左右滑动→上下滚动均即时生效；上下滚动显示本章百分比/字符进度与滚动条，并禁用视图模式/页缝/纸张边界；切回覆盖翻页后恢复正常 | `117_build012_turn_page.png`、`118_build012_turn_scroll.png` |
| 视图模式与双页装饰（T-SET-03/04） | ✅ 切「双页」后页脚显示成对跨页（第 1/10 屏结构），隐藏页缝与隐藏纸张边界分别生效并保存 `view_mode:"double", hide_page_seam:true, hide_page_border:true` | `120_build012_double_page.png`、`121_build012_hide_seam_border.png` |
| 重置默认与持久化 | ✅ 点击「恢复默认设置」toast「已恢复默认阅读设置」，阅读页回到单页/米白/系统字体/17px/行距 1.60/段距 0.50em/缩进 2 字/字距 0/简体/覆盖翻页；DB `reader.settings` 全部回默认 | `122_build012_font_after_reset_defect.png` |
| 缓存设置 | ✅ 默认自动缓存开、后续预取 3 章、前文预取 1 章、阈值 70%、仅 Wi-Fi 关、配额 512 MiB；操作后界面与 DB `cache.settings` 同步为 `{"version":1,"quota_mib":576,"prefetch_next":4,"prefetch_prev":2,"threshold_percent":65,"auto_enabled":true,"wifi_only":false}` | `123_build012_cache_settings.png`、`125_build012_cache_changed.png` |
| 离线缓存：仅 Wi-Fi 保守拒绝 | ✅ 开启仅 Wi-Fi 后点「开始缓存」提示「仅 Wi-Fi 缓存已开启，当前网络不可用于批量缓存」；按 `XY-IMPL-069` 既有口径手动批次同样保守拒绝，不判缺陷 | `126_build012_cache_wifi_error.png` |
| 离线缓存：全书缓存与清理 | ✅ 关闭仅 Wi-Fi 后选「全书」开始缓存：3 章全部写入（其中 2 章无正文按空正文缓存），显示「已缓存 3/3 章 · 100%」，DB `content_cache_entries` 3 条；清理确认后条目立即归零（清理反馈刷新缺陷见 `LINUX-009`，已在修复构建通过） | `127_build012_cache_done.png`、`128_build012_cache_clear_confirm.png`、`129_build012_cache_cleared_stale_defect.png` |

## 2. 缺陷与修复明细

### 2.1 LINUX-007：恢复默认后字体页双「使用中」且注册表 active 未回落

- 级别/关联：P1，`XY-TEST-004 T-SET-08`（重置默认）/ T-SPREAD-12（字体）。
- 现象：选择已下载的「思源宋体」后点击「恢复默认设置」，DB `reader.settings.font_family` 已为 `system-default`，但字体页「系统默认」与「思源宋体」同时显示「使用中」，且 `fonts.json.active_font` 仍为 `builtin:source-han-serif-cn`。
- 证据（build-linux-012）：`122_build012_font_after_reset_defect.png`。
- 根因：
  1. 设置里的 `font_family` 是当前正文唯一事实源，但恢复默认只改设置快照，未将字体注册表 `active_font` 收敛到 `system-default`，导致 `fonts.json` 与目录投影的 `FontStatus::Active` 残留。
  2. `apps/reader-desktop/src/bindings/font_catalog.rs::status_fields` 把注册表 `FontStatus::Active` 也当作当前字体，且残留 `Active` 分支直接投影为「使用中 / 使用中」，没有按设置 `active_id` 二次判定。
- 修复（遵守 `XY-ARCH-005`/`XY-ARCH-008`：Slint 不保存业务状态，状态收敛放在 Binder/Platform）：
  1. `apps/reader-desktop/src/composition/font_provider.rs` 新增 `RegistryFontProvider::sync_active(logical_id)`：仅当注册表 active 与设置事实源不一致时调用 `set_active` 并落盘，返回是否发生收敛。
  2. `apps/reader-desktop/src/bindings/fonts.rs::sync_font_catalog` 在构建目录前调用 `provider.sync_active(&active_id)`；恢复默认、启动加载、恢复备份后都会把注册表收敛到设置 `font_family`。
  3. `apps/reader-desktop/src/bindings/font_catalog.rs::status_fields` 的 `active` 只由 `entry.logical_id == active_id && !system_failed` 决定；对走不到当前分支的残留 `FontStatus::Active` 补充分支：system→「无需下载」、imported→「本地」、内置/下载→「已下载」，动作均为「使用」且可删除，不再显示第二个「使用中」。
  4. 新增桌面单测 `active_display_is_owned_by_settings_font_family_not_stale_registry_status` 覆盖残留 Active 与当前 active 两种投影。
- 复验（`build-linux-013`）：
  - 预置 `reader.settings.font_family=system-default` 且 `fonts.json.active_font=builtin:source-han-serif-cn` 的残留状态启动：应用启动后 `fonts.json.active_font` 自动收敛为 `system-default`，字体页仅「系统默认」显示使用中，「思源宋体」显示「使用 / 已下载 · 点击使用」。
  - 界面点击「思源宋体」→使用，再点「恢复默认设置」：DB `font_family="system-default"`、`fonts.json.active_font="system-default"`，字体页仅系统默认显示使用中。
  - 证据：`131_build013_font_reconciled.png`、`132_build013_font_reset_fixed.png`。

### 2.2 LINUX-008：设置→缓存子页「清理章节缓存」按钮无响应

- 级别/关联：P1，`XY-TEST-004` 阅读设置缓存子页 / `XY-PLAN-025` 手动清理入口。
- 现象：阅读设置→缓存页点击「清理章节缓存」，多次点击无确认弹窗、无 toast、无任何状态变化。
- 证据（build-linux-012）：`124_build012_cache_clear_noop_defect.png`。
- 根因：`apps/reader-desktop/ui/components/ReaderSettingsSheet.slint` 声明了 `clear-chapter-cache` 回调并在按钮点击时调用 `root.clear-chapter-cache()`，但 `apps/reader-desktop/ui/pages/ReaderPage.slint` 的 `ReaderSettingsSheet { ... }` 实例化漏接该回调转发；底部 `ReaderCacheSheet` 已有 `clear-requested() => { root.clear-chapter-cache(); }`。
- 修复：在 `ReaderPage.slint` 的 `ReaderSettingsSheet` 实例补一行 `clear-chapter-cache() => { root.clear-chapter-cache(); }`，只做回调转发，不在 UI 中写业务逻辑，符合 `XY-ARCH-008 §5.2`。
- 复验（`build-linux-013`）：点击「清理章节缓存」立即弹出统一确认框「确认清理缓存？」（说明不影响书架、进度、书源、订阅与设置，操作不可恢复）；确认后 toast「已清空章节正文缓存」并按既有逻辑刷新设置摘要。证据：`133_build013_cache_clear_confirm_fixed.png`。

### 2.3 LINUX-009：离线缓存清理成功后浮层章数/进度/缺失计数不刷新

- 级别/关联：P1，`XY-TEST-004 T-REG-07` 离线缓存浮层 / `XY-PLAN-025` 缓存反馈。
- 现象：离线缓存浮层选「全书」缓存 3 章显示「已缓存 3/3 章 · 100%」「本次 3 章，其中 0 章还没有正文」；点「清理章节缓存」→确认「确认清理」后 toast「已清空章节正文缓存」，DB `content_cache_entries` 立即为 0 条，但浮层仍显示「已缓存 3/3 章 · 100%」「其中 0 章还没有正文」，清理按钮禁用；只有关闭浮层再打开才恢复 0/3 与 3 章还没有正文。
- 证据（build-linux-012）：`129_build012_cache_cleared_stale_defect.png`、`130_build012_cache_reopened.png`。
- 根因：`apps/reader-desktop/src/bindings/maintenance_tasks.rs::finish_clear_cache_feedback` 成功分支更新了缓存设置快照并调用 `project_reader_cache_from_snapshot`（刷新配额/占用/清理按钮可用性），但没有重新调用 `reader_cache_task_projection::refresh_reader_cache_task_surface`，导致 `reader_cache_cached_chapters`、`reader_cache_progress_ratio`、`reader_cache_missing_count` 停留在清理前批次结果。
- 修复：在 `finish_clear_cache_feedback` 成功分支、`project_reader_cache_from_snapshot` 之后，当 `Overlay::ReaderCache` 处于打开状态时调用 `super::reader_cache_task_projection::refresh_reader_cache_task_surface(state, window)`，按最新维护快照刷新已缓存章数、进度、缺失章数与按钮状态；不改 Slint 数据边界，不新增状态。
- 复验（`build-linux-013`）：全书缓存 3/3 100%（`134_build013_cache_done.png`）→清理确认后同一帧内浮层立即变为「已缓存 0/3 章 · 0%」「本次 3 章，其中 3 章还没有正文」，清理按钮禁用，toast「已清空章节正文缓存」，DB `content_cache_entries=0`，无需关闭重开（`135_build013_cache_cleared_refreshed_fixed.png`）。

## 3. 规范符合性与验证

- 分层边界：UI 改动仅在 `ReaderPage.slint` 增加既有回调转发；业务状态收敛、目录投影、缓存面板刷新均位于 Binder/Composition；未在 Slint 保存业务状态、未改 schema、未新增依赖或修改 `Cargo.lock`。
- 本地门禁：`cargo fmt --all`、`cargo fmt --manifest-path apps/reader-desktop/Cargo.toml`、`git diff --check`、`python3 tools/ui_gate.py`（`app.slint=759 行；errors=0 warnings=0`）、`python3 tools/engine_gate.py` 通过；本机 4 GiB 内存下 `cargo check --tests --offline -j1` 编译通过（完整桌面测试链接由 CI 执行）。
- CI 与构建：
  - `862ec2f` 首次 CI `ci #81` 失败：仅新增字体目录单测断言暴露出 `status_fields` 残留 `Active` 分支仍投影「使用中」，不是产品功能回归；随后提交 `0b25589` 修复该分支并推送。
  - `ci #82/#83`（commit `0b25589`）：`ci #82`（分支 push，commit `0b25589`）success（7m 52s），`ci #83`（tag `build-linux-014`）conclusion success；本地 67 passed；此前 `ci #81` 的失败单测已通过
  - `linux-build #14`（tag `build-linux-014`，commit `0b25589`）产物已发布至 `linux-build-latest`；`VERSION.txt` 记录 `built_at_utc: 2026-12-30T07:20:20Z`、BuildID `1a5ad6f74c18821312d7756f9770dd00e44d5be8`，tar/二进制 SHA-256 与包内 `SHA256.txt` 一致。
- 修复复验：`build-linux-014`（`0b25589`）在 Xvfb `:104` + 隔离数据目录 `/tmp/xy19v14/data` 回归：预置残留 `fonts.json.active_font=builtin:source-han-serif-cn` + 设置 `system-default` 启动即收敛为 `system-default`，字体页仅系统默认显示使用中、思源宋体为「使用 / 已下载 · 点击使用」（`136_build014_font_reconciled.png`）；设置→缓存→清理章节缓存弹出确认框（`137_build014_cache_clear_confirm.png`）；离线缓存全书 3/3 100% 后清理确认，浮层立即显示「已缓存 0/3 章 · 0%」「其中 3 章还没有正文」、清理按钮禁用、toast，DB `content_cache_entries=0`（`138_build014_cache_cleared_refreshed.png`）。

## 4. 口径与剩余项

- 对齐方式、页边距、自动翻页为界面预览（源码与界面说明均标注不改变实际排版），不判缺陷；仅 Wi-Fi 开启时手动批量缓存保守拒绝为 `XY-IMPL-069` 既有口径，不判缺陷。
- 仍未覆盖：外部字体导入（Linux 虚拟显示环境无系统文件选择器/portal）、`T-SET-11`（可选故障注入）、全部 Windows 真机项与平台专属项；Linux 补充实测不替代 Windows 真机验收。
