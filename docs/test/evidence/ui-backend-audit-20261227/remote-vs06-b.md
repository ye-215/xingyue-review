# VS-06「基础维护」阶段 2 主机 B 只读复核报告（remote-vs06-b）

- 分支：`task/vs06-audit-b`（基于 `origin/task/vs06-audit-a` @ `daed518`，独立工作树 `/workspace/xy-vs06-b`）
- 性质：**只读复核，只回传证据，不修代码**；未改业务代码/UI/schema/依赖/迁移，未碰 OBS-003/OBS-004②/GAP-004 暂停项与 GAP-012，未 force push、未推 `main`
- 环境：5 vCPU / 8.2 GiB 无 swap，当前 **uid=0（root）**；`CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target`（符号链接复用 `/workspace/xy-vs04-b/target`，见 `remote-vs06-b-environment.txt`）；`cargo` 全部 `--offline -j 1`
- 真实 UI：Xvfb `:99` + openbox，1280×800 / 720×520 / 960×700，隔离数据目录 `/tmp/vs06-ui-data`，不访问外网
- 证据：**36 张截图**（`remote-vs06-b-screenshots/`）、DB 快照 `remote-vs06-b-db-after-cache-failure.txt` 与 `remote-vs06-b-db-final.txt`、应用日志 `remote-vs06-b-app-log.txt`

## 1. 自动化真实结果（全部 `--offline -j 1`）

| 命令 | 结果 | 日志 |
| --- | --- | --- |
| `cargo build --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1` | **EXIT=0** | `remote-vs06-b-desktop-build.txt` |
| `cd apps/reader-desktop && cargo test --offline -j 1` | **34 passed / 0 failed / 2 ignored**，EXIT=0 | `remote-vs06-b-desktop-test.txt` |
| `cargo test -p xy-reader-app --test e_basic_maintenance --offline -j 1` | **6 passed / 1 failed**，EXIT=101（root 下既有权限项 `restore_succeeds_with_warning_when_cache_clear_fails` 失败） | `remote-vs06-b-e_basic_maintenance.txt` |
| 同一二进制 `nobody` 复验 | **7 passed / 0 failed**，EXIT=0 → 有效 **7/0**（如实登记，不宣称 root 全绿） | `remote-vs06-b-e_basic_maintenance-nonroot.txt` |
| `cargo test -p xy-reader-app --test q_cache_maintenance --offline -j 1` | **3 passed / 0 failed**，EXIT=0 | `remote-vs06-b-q_cache_maintenance.txt` |
| `cargo test -p xy-reader-app --test r_appearance --offline -j 1` | **5 passed / 0 failed**，EXIT=0 | `remote-vs06-b-r_appearance.txt` |
| `cargo test -p xy-reader-app --test n_export_diagnostics --offline -j 1` | **3 passed / 0 failed**，EXIT=0 | `remote-vs06-b-n_export_diagnostics.txt` |
| `cargo test -p xy-reader-app --lib --offline -j 1` | **30 passed / 0 failed**，EXIT=0 | `remote-vs06-b-app-lib.txt` |
| `cargo test -p xy-doctor --offline -j 1` | **7 passed / 0 failed**（其余目标 0），EXIT=0 | `remote-vs06-b-xy-doctor.txt` |
| `cargo test --workspace --no-fail-fast --offline -j 1` | **418 passed / 1 failed**，EXIT=101；唯一失败同上既有 root 权限项，nobody 复验 7/0 后有效 **419/0** | `remote-vs06-b-workspace-test.txt` |
| `cargo fmt --all -- --check` / 桌面壳 `--check` | 均 **EXIT=0** | `remote-vs06-b-fmt-gates.txt` |
| `python3 tools/ui_gate.py` | `app.slint=742 行；errors=0 warnings=0`，EXIT=0 | 同上 |
| `python3 tools/engine_gate.py` | `members=15 target_crates=11/11`；`errors=0 warnings=0`，EXIT=0 | 同上 |
| schema 核对 | 迁移止于 `0011_normalize_book_groups.sql`，`LATEST_SCHEMA_VERSION=11`，**无 0012+** | 同上 |

## 2. 主链路与宽/窄屏、重启恢复

- **入口与布局**（`01`～`04`、`26`～`29`）：顶栏头像「读」打开账户菜单，设置/备份/外观/缓存/诊断/应用信息 6 项均进入维护页；1280×800 顶部依次应用外观/缓存概览/6 类缓存行/诊断/备份与恢复/功能入口，滚动可达无横向裁切；720×520 与 960×700 同样完整。空缓存态「共 0 条 · 占用 0 B」「当前没有可清理的缓存」「清理全部缓存」禁用、无大段空白。
- **缓存**（`05`～`10`）：DB 注入 7 条（章节 2 + 图片/音频/视频/文章/其他各 1）并刷新概览，6 行固定顺序 **章节/图片/音频/视频/文章/其他**，条数/字节/最近访问正确，Other「仅展示」；图片分类清理二次确认→取消不改数据→确认清理成功（释放 64 B，其余保留）；全量清理确认触发目录型 `relative_path` 失败，失败行保留、用户表不变（`remote-vs06-b-db-after-cache-failure.txt`）。
- **备份与诊断**（`11`～`20`、`34`）：导出备份 → 最近备份摘要 `backup-1798415449221 · schema v11 · 18 个数据集`，JSON manifest `format_version=1`、`schema_version=11`、18 数据集，无 `content_cache_entries`/`cache_entries`/`content_key`/`chapter:`；诊断报告含版本/schema/12 项计数/最近备份摘要，无正文/规则/书签；连续两次导出累积至 3 份备份、摘要同步指向最新（`34`）。
- **恢复与外观**（`21`～`24`、`32`）：确认恢复段先取消；改数据（加入 `appearance.settings` dark/large/false/compact 与脏 key `vs06.restore.probe`）后用原始备份确认恢复 → `appearance.settings` 与脏 key 清除、外观回浅色、章节缓存清理（保留非章节 4 条）、书架/章节恢复、提示「已恢复备份 …（18 个数据集）」；外观四组即时生效写 `appearance.settings`，`reader.settings` 未生成（隔离）；损坏 `appearance.settings` 重启进维护页显示错误、旧值保留、卡片高度扩展 30px 无裁切（`32`）。
- **功能入口与恢复**（`30`、`31`、`33`、`35`、`36`）：「书签」进入真实书签页（空态），返回后再 `Alt+Right` 前进正确回到书签页；在维护页优雅关闭应用后重启自动恢复到维护页且状态干净；阅读页翻页后 DB `read_progress` 写入 offset=651（阅读页无直达维护页入口，须返回书架经账户菜单进入，`35`/`36`/`db-final.txt`）。

## 3. GAP-016 / 017 与 OBS-012 / 013 / 014 复核结论（均确认复现）

- **GAP-016 确认（D/E-P2）** —— 真实 UI 全部路径直出英文前缀 / OS 错误 / 缓存 key / 绝对路径：
  - 缓存清理失败（`10_gap016_clear_cache_failed_raw_error.png`）：`清理全部缓存失败：storage error: 清理缓存失败（删除缓存文件阶段，key=audio:track1）：remove /tmp/vs06-ui-data/cache/cache-bl…`
  - 备份版本不兼容（`18`）：`invalid input: 备份格式版本不兼容: 99（当前支持 1）`
  - 备份 JSON 损坏（`19`）：`invalid input: 本地备份文件损坏，无法读取：backup-1798415449221: invalid data: 备份文件不是有效 JSON: key must be a string at line …`
  - 未知/禁止列（`20`）：`invalid input: 数据集 books 包含未知或禁止恢复的列: evil_unknown_column`
  - 诊断目录冲突（`17`）：`storage error: 创建诊断目录失败：File exists (os error 17)`
  - 外观设置损坏（`32`）：`外观设置 JSON 无效：key must be a string at line 1 column 2`
  - 各拒绝/失败场景原数据均保留（DB 计数不变）。
- **GAP-017 确认（D/UI-P2）**：取消恢复后关闭维护页重进、以及成功恢复后关闭重进，均在无 pending 恢复时仍显示「已取消恢复」（`15`、`25`），且上次的「已恢复备份 …」成功提示未跨进页保留；进程重启后才干净（`33`）。
- **OBS-012 确认**：诊断成功消息为 `诊断报告已导出：/tmp/vs06-ui-data/cache/diagnostics/xingyue-diagnostic-1798415496178.txt`，暴露本地绝对路径且跨关闭重进残留（`16`、`23`）。
- **OBS-013 确认**：诊断卡固定高度 104px（带消息 130px），「导出诊断」按钮高度约 30px（低于 `PaperButton` preferred 38px）、下缘距卡底约 8–12px，在 1280×800 / 960×700 / 720×520 均见按钮压缩/贴底（`04_maintenance_1280_bottom_diagnostic_button_tight.png`、`11_backup_empty_and_diagnostic_card.png`、`29_medium960_bottom.png`、`23_obs013_diagnostic_card_clipped_dark.png`）；功能入口卡 264px 5 按钮未见明显压缩、底部留白正常。外观错误态卡片高度自动 +30px，无裁切。
- **OBS-014 确认**：无备份清理/删除 UI，两次追加导出后 `backups/` 累积 3 份 `.json`，进页同步解析全部文件并取最新摘要（`34`）。

## 4. 新增问题（现象 / 截图 / 复现 / 根因初判，编号由主机 A 汇总）

- **N1（E/UX，P3）错误条位于滚动区顶部且成功操作不清错误**：
  - 现象：在维护页中部/底部点击「从备份恢复」或「导出诊断」失败时，错误条位于滚动内容第一行，视口看不到错误原因，需手动滚到顶；且错误条在随后修改外观等操作后仍持续残留（如 `23_obs013_diagnostic_card_clipped_dark.png` 深色模式下仍显示上一条「未知列」错误）。
  - 复现：滚到底部注入任一失败 → 观察当前视口无错误提示 → 滚到顶见红色错误条 → 执行一次成功操作 → 错误条仍不消失。
  - 根因初判：`MaintenancePage.slint` 将 `root.error` 的 `Text` 放在 `ScrollView` 内首行（非固定吸顶区），且 `MaintenanceFeature` 成功路径未清 `last_error`。
- **N2（E/UI，P3）0 条缓存分类行的「清理」按钮未禁用**：
  - 现象：图片缓存清理后该行显示「0 条 · 0 B · 从未访问」，但「清理」按钮仍可点击（`09_cache_category_clear_success.png`）。
  - 根因初判：`CacheKindRow` 的 `PaperButton.enabled` 未绑定 `entry_count > 0`。

## 5. 受限未执行项（如实登记，不宣称通过）

- Android NDK / 移动端构建：环境无 NDK，未执行。
- fixture 200 源私有语料：本地无该私有语料，未执行。
- 托管 CI：无托管 CI 环境，未执行。
- 真实外网源/备份/诊断目录：按约束不访问外网；生产环境真实路径未测，仅 127.0.0.1 之外的本地隔离目录。
- 备份导出目录被占用与 `on_export_backup`/`on_export_diagnostics` 的 `error.to_string()` 覆盖分支未在真实 UI 触发（改以诊断目录冲突验证同类 GAP-016 文案）；读屏器可访问性未实测。

## 6. 结论

VS-06 基础维护**主链路、宽/窄屏、缓存/备份/诊断/外观/功能入口与重启恢复均可用**；主机 A 登记的 **GAP-016、GAP-017 与 OBS-012/013/014 全部确认复现**，另新增 N1（错误条不吸顶且不清）、N2（0 条缓存行清理按钮未禁用）。**初检阶段只回传证据，不判 A**，待用户确认修复批次后再做修复与复核。
