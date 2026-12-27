# XY-IMPL-058：GAP-001 阅读设置失败回滚修复实施记录 v1.0

| 字段 | 内容 |
|---|---|
| 文档编号 | XY-IMPL-058 |
| 版本 | v1.0 |
| 日期 | 2026-12-27 |
| 状态 | **已完成、host-b 复核通过并合入 main**（主机 A 定向测试、8 GiB 主机 B 全量/桌面/真实 UI 复核均通过） |
| 适用基线 | `main 57cc6e3`（代码事实等价 `61f9e3a`；`apps/reader-desktop`、`apps/xy-doctor`、11 个 `xy-reader-*` crate；schema v11） |
| 任务分支 | `task/gap001-settings-rollback` |
| 触发来源 | `XY-PLAN-017` 排查阶段 1 `GAP-001`；证据 `docs/test/evidence/ui-backend-audit-20261227/03_gap_register.md` |
| 直接依据 | `XY-IMPL-002 v1.0`、`XY-ARCH-005 v1.2`、`XY-ARCH-007 v2.0`、`XY-ARCH-008 v1.0`、`XY-ARCH-011 v1.1`、`XY-PLAN-015`/`XY-IMPL-053`、`XY-PLAN-017` |

---

## 1. 问题（GAP-001）

`XY-IMPL-002 §3.1` 声明：

> 若重排失败，回滚此前设置并记录错误，原章节/偏移/排版保持不变。

当前实现（`main 57cc6e3`）：

1. `ReaderSettingsFeature::update`（`crates/xy-reader-app/src/features/settings/mod.rs`）先 `self.save.execute(candidate)` 写库，成功即更新 `self.current`；
2. `ReaderSliceHost::sync_reader_settings`（`crates/xy-reader-app/src/host.rs`）调用 `ReaderFeature::apply_settings`；
3. `ReaderFeature::apply_settings`（`crates/xy-reader-app/src/features/reader/feature.rs`）失败时只回滚 `ReaderFeature.settings`，**不回滚** `ReaderSettingsFeature.current` 与持久化 `app_settings["reader.settings"]`；
4. `apps/reader-desktop/src/bindings/settings.rs::commit_settings` 在同步失败时仍用新 `settings.current()` 投影 UI，并提示「排版失败，已回滚阅读设置」；
5. `run_settings_action` 只要设置保存成功就返回 `true`，导致 `bindings/fonts.rs::apply_font_by_id` 在重排失败时不会回滚字体 provider 的 active 字体；
6. 重启应用后仓储重新加载新设置，可能再次进入失败态。

**影响**：设置持久化成功、随后排版失败时，内存设置、数据库、阅读器排版三者不一致，且提示与实际状态不符。正常路径不触发；严重级 P2。

## 2. 相关文档约束

| 来源 | 约束条文 | 对本修复的约束 |
|---|---|---|
| `XY-IMPL-002 §3.1` | 「保存成功后 `ReaderSliceHost::sync_reader_settings()` 将配置送入 `ReaderFeature`；若重排失败，回滚此前设置并记录错误，原章节/偏移/排版保持不变」 | 失败路径必须回滚到修改前设置并保留旧章节/偏移/排版；成功路径保持即时生效与偏移不变 |
| `XY-ARCH-005 §2.6/§3/§4` | Settings feature 负责 E1 基础阅读设置，依赖 `ReaderSettingsRepository`，不直连数据库；「事务边界在 Data/UseCase：只包本地原子写」；Reader 与 Settings 各自职责不互相持有内部状态 | 回滚在 `xy-reader-app` 的 Feature/Host 内通过保存用例完成，不引入 UI/SQL；不把设置状态复制到 Reader 或 Binder |
| `XY-ARCH-007 §2.8` | `xy-reader-app` 只依赖 `xy-reader-model` 端口与自身用例，不依赖实现 crate；组合根归壳层；新文件 ≤400 行；schema 仍 v11、无 `0012+` 迁移 | 不新增 crate/依赖/表/迁移；`xy-reader-app` 仍只依赖 `model`；新增测试文件与代码遵守长度门禁 |
| `XY-ARCH-008 §2/§3` | 业务快照/命令与结构化错误归 `xy-reader-app`；Binder 只做 Feature 快照 → UI 模型、callback → Host 命令，不持有第二套业务状态；错误码在平台层映射为文案 | 修复状态机在 `xy-reader-app`；Binder 只读取回滚后的快照/当前值投影并映射错误文案，不新增业务状态机 |
| `XY-ARCH-011 §3.2` | 「不吞错」：保存/恢复等失败必须显式处理或记录；错误文案与技术细节分离 | 回滚保存失败必须记录并给出准确错误文案，不能继续显示「已回滚」；重排技术错误写日志/保留在 Feature，不泄露到 UI 主文案 |
| `XY-ARCH-011 §4` | 每个业务域单一权威状态所有者（SSOT），Feature 持业务状态、Data 持持久化权威数据；失败后用户权威数据保持一致 | 失败后 `ReaderSettingsFeature.current`、`app_settings["reader.settings"]`、`ReaderFeature.settings` 必须回到同一旧值 |
| `XY-PLAN-015` / `XY-IMPL-053` | 字体/主题/字距/行距/段距/缩进/繁简/翻页设置经 `ReaderFeature.apply_settings` 重排；滚动模式切换/布局失败有回退分页提示；字符偏移为权威定位 | 修复不得破坏成功路径的即时重排、字符偏移保持与滚动模式切换语义；失败后旧设置（含翻页模式）恢复 |
| `XY-PLAN-017` | 排查只登记、整改需用户确认优先级；修复须补测试与证据，问题先入档 | 已由用户确认「现在修复」；本记录与 `GAP-001` 状态同步，修复分支已由主机 A 复验并在独立干净集成工作树合入 `main`（`6c6eac7`） |

## 3. 修复方案

### 3.1 采用方案：成功快照 + 失败回滚（最小改动）

**状态归属与不变量**：
- `ReaderSettingsFeature` 增加 `applied: ReaderSettings` 快照，表示最近一次已确认被 Reader/持久化共同接受的设置；`new`/`load` 时与 `current` 同步初始化。
- `update` 保持现有「规整 → 保存 → 更新 current」成功路径不变，失败保持旧行为；不改变既有 setter 与调用方 API。
- 新增 `mark_applied()`：`sync_reader_settings` 中 `ReaderFeature::apply_settings` 成功后调用，把 `applied` 更新为当前 `current`。
- 新增 `rollback_after_failed_apply()`：`apply_settings` 失败时把 `applied` 快照重新保存到仓储，成功后把 `current`/`applied` 置回旧值并清错误；若回滚保存失败，保留新 `current`（与已写入的库一致）并记录「回滚保存失败」错误，交由 UI 给出准确文案，不假装成功。
- `ReaderSliceHost::sync_reader_settings`：
  - 成功：`mark_applied()`，返回 `true`；
  - 失败：调用 `rollback_after_failed_apply()`；无论回滚保存是否成功均返回 `false`，保留 `ReaderFeature.last_error`，且回滚失败时 `ReaderSettingsFeature.last_error` 暴露原因。
- 桌面 Binder：
  - `commit_settings` 返回 `bool`（真实重排结果）；失败时使用回滚后的 `current` 投影 UI；
  - 错误文案：重排失败且回滚成功 → 「排版失败，已回滚阅读设置」；回滚保存失败 → 「排版失败，回滚阅读设置失败：…」，技术性重排错误写入 stderr/日志，不冒充已回滚；
  - `run_settings_action` 返回 `commit_settings` 的真实结果，不再用保存成功替代排版成功；字体 active 回滚沿用既有 `fonts.rs` 分支并因返回值修正而生效。
- 成功路径的滚动模式切换与 `rebuild_scroll_reader_page` 失败回退分页逻辑保持现有行为；失败路径下因 `current` 已回滚，UI 投影与重排都使用旧设置。

### 3.2 为什么不采用布局优先的大重构

- 备选方案是把「排版成功」放到「持久化」之前；它需要重构全部设置 setter/调用方和十余个测试，并把「DB 保存失败后重排回滚」的复杂度引到另一条路径，超出 P2 修复范围。
- 本方案不改变成功路径顺序，只在失败时补齐 `current` 与 DB 回滚，并用测试锁定一致性；短暂「先写新值再回滚」窗口存在，但为本机同步路径且回滚失败有明确错误态，符合当前架构的本地原子写边界。

## 4. 修改文件（计划）

| 文件 | 改动 |
|---|---|
| `crates/xy-reader-app/src/features/settings/mod.rs` | `applied` 快照、`mark_applied`、`rollback_after_failed_apply` 及注释 |
| `crates/xy-reader-app/src/host.rs` | `sync_reader_settings` 成功标记/失败回滚；test-support 失败注入入口 |
| `crates/xy-reader-app/src/features/settings/rollback_tests.rs`（新增） | 成功快照、回滚持久化、回滚保存失败单测（不修改 `ReaderFeature`，避免触碰 `feature.rs` 708 行门禁棘轮） |
| `crates/xy-reader-app/tests/c_reading_settings_rollback.rs`（新增） | 「保存成功 + 真实重排失败」Host 集成测试（用 `update_reader_viewport(0,0)` 触发 `LayoutOptions::validate` 真实失败，不引入生产测试分支） |
| `apps/reader-desktop/src/bindings/settings.rs` | `commit_settings` 返回真实结果、错误文案 helper、`run_settings_action` 返回实际结果；helper 单测 |
| `docs/engineering/XY-IMPL-058_...`、总索引/README、`03_gap_register.md` | 实施记录、状态与证据回填 |

## 5. 验收与测试清单

- [x] 保存成功 + 重排失败：`settings.current()` 为旧值、`reader.settings()` 为旧值、页码/偏移/排版不变；
- [x] 同一失败路径：DB `app_settings["reader.settings"]` 回写旧值，重启后加载旧值；
- [x] 失败后恢复可重排条件再修改设置：`sync_reader_settings()` 成功并写新值，成功路径不回归；
- [x] 回滚保存失败：`ReaderSettingsFeature` 记录明确错误，Binder 文案不声称已回滚；
- [x] 字体切换失败时 `run_settings_action` 返回 `false`，`apply_font_by_id` 回滚 provider active（代码审阅 + 桌面壳测试 27 passed / 2 ignored）；
- [x] 现有 `c_reading_resume`（12 项）、桌面壳测试、根 workspace 全量、fmt、`ui_gate`/`engine_gate` 通过（root 权限项按 `nobody` 复验口径登记）；
- [x] 无 schema 迁移（v11）、无新增依赖、`xy-reader-app` 依赖方向不变。

## 6. 实施结果与证据

### 6.1 代码改动

- `crates/xy-reader-app/src/features/settings/mod.rs`：新增 `applied` 已应用快照、`mark_applied()`、`rollback_after_failed_apply()`；`load()` 同步初始化回滚基线；`update()` 成功路径不变。
- `crates/xy-reader-app/src/host.rs`：`sync_reader_settings()` 成功推进 `applied`，失败把 SettingsFeature `current` 与仓储回滚到最后一次成功配置；回滚持久化失败写 `last_error` 并输出诊断日志。
- `apps/reader-desktop/src/bindings/settings.rs`：`commit_settings()` 返回真实重排结果；`settings_sync_error()` 区分「排版失败，已回滚阅读设置」与「排版失败，回滚阅读设置失败：…」；`run_settings_action()` 返回实际重排结果（字体 active 回滚分支据此生效）；新增 3 项纯函数单测。
- `crates/xy-reader-app/src/features/settings/rollback_tests.rs`（新增）：3 项状态机单测（回滚恢复 current/仓储、`mark_applied` 仅成功后推进、回滚保存失败保留 current 并记录明确错误）。
- `crates/xy-reader-app/tests/c_reading_settings_rollback.rs`（新增）：真实失败集成测试；用 `update_reader_viewport(0,0)` 触发 `LayoutOptions::validate` 真实重排失败，验证保存成功后回滚的 `current`、`reader.settings`、DB、页码、偏移、重启读取与视口恢复后成功路径。
- **未修改** `crates/xy-reader-app/src/features/reader/feature.rs`（保持门禁基线 708 行不增长），未新增生产 `test-support` 失败分支、表、迁移、依赖或 UI 文件。
- 文档与证据：本记录、`docs/test/evidence/ui-backend-audit-20261227/03_gap_register.md`（GAP-001 状态更新）、`docs/test/evidence/gap001-rollback-20261227/host-a-validation.md` + 3 个原始测试日志（.txt）；`README.md`、`00-项目文档总索引.md` 增补记录入口。

### 6.2 主机 A 实测结果（4 GiB，2026-12-27）

| 检查 | 结果 |
|---|---|
| `cargo test -p xy-reader-app --lib --offline -j 1` | **25 passed / 0 failed / 0 ignored**，exit 0（含新增 3 项） |
| `cargo test -p xy-reader-app --test c_reading_resume --offline -j 1` | **12 passed / 0 failed / 0 ignored**，exit 0 |
| `cargo test -p xy-reader-app --test c_reading_settings_rollback --offline -j 1` | **1 passed / 0 failed / 0 ignored**，exit 0 |
| `cd apps/reader-desktop && cargo check --tests --offline -j 1` | exit 0，编译检查通过（含新增错误文案单测；未执行链接/运行） |
| `cargo fmt --all -- --check` + `apps/reader-desktop && cargo fmt -- --check` | exit 0 |
| `python3 tools/ui_gate.py` | `app.slint=741 行；errors=0 warnings=0`，exit 0 |
| `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor'] errors=0 warnings=0`，exit 0 |

**环境受限/未执行项**：4 GiB 下 `apps/reader-desktop` 完整测试二进制链接常驻约 3.4 GiB RSS、可用内存约 5–9 MiB，链接停在单个 CGU 约 7 分钟未完成，为避免 OOM 中止；因此桌面壳 24+ 既有测试与新增 3 项单测的实际运行、根 workspace 全量、VS-02 真实 UI 复核交 8 GiB 主机 B 执行。Android NDK 检查、fixture 200 源（缺私有语料）与托管 CI 同属环境受限未执行；不冒充通过。

### 6.3 验收勾选

- [x] 保存成功 + 重排失败：`settings.current()`、`reader.settings()`、DB `reader.settings` 均为旧值，页码/偏移保持；
- [x] 重启后仍加载旧设置，恢复可用视口后同一设置可正常成功并持久化；
- [x] 回滚保存失败：`ReaderSettingsFeature.last_error` 明确记录，桌面文案不声称已回滚（主机 A 单测 + 主机 B 桌面 3 项单测通过）；
- [x] `run_settings_action` 返回真实重排结果，字体 active 回滚分支按预期可触发（代码审阅 + 桌面壳测试 27 passed / 2 ignored）；
- [x] 定向测试、fmt、`ui_gate`/`engine_gate` 通过；无 schema 迁移（v11）、无新增依赖、`xy-reader-app` 依赖方向不变；
- [x] 主机 B：根 workspace 全量、`apps/reader-desktop` 全量测试、VS-02 真实 UI 正常路径回归通过并合入主线；失败态真实 UI 未自然触发/未注入，由自动化测试覆盖（详见 6.4）。

### 6.4 主机 B 复核与主线合入（2026-12-27）

- host-b 在 8 GiB 主机基于 `origin/task/gap001-settings-rollback` @ `abb2c044...` 复核，证据分支 `task/gap001-audit-b` @ `c0b3edb`（仅新增证据文件，未改业务代码/UI/schema/依赖；`git diff` 代码部分与复核基线一致）。
- 自动化结果：`xy-reader-app --lib` **25 passed**、`c_reading_resume` **12 passed**、`c_reading_settings_rollback` **1 passed**、`apps/reader-desktop` **27 passed / 0 failed / 2 ignored**（既有 24 + 新增 3 项文案单测）、`xy-doctor` **7 passed**；根 workspace 89 个测试结果 **406 passed / 1 failed**（唯一失败 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails` 为 root 忽略 `chmod 0o555` 的既定权限问题，同一二进制以 `nobody` 复跑 **7/7 passed**，有效 **407 passed / 0 failed**）；fmt 三处通过，`ui_gate` 741 0/0，`engine_gate` v1.6 0/0，桌面壳 build exit 0。
- 真实 UI 复核（Xvfb + openbox，22 张截图，报告 `remote-gap001-b-ui-interaction.md`）：VS-02 正常路径全部通过——豆沙主题、思源宋体下载并应用、字号 18px、字距 0.46em、行距 2.80、段距 2.20、首行不缩进、简繁转换+繁体、左右滑动、上下滚动、滚动滚轮保存偏移 `(0,315)`，完全重启后设置与滚动位置保持；未发现回归。
- 失败/回滚态真实 UI 未自然触发、未注入（正常 UI 参数经规整且窗口最小 720×520，生产二进制无注入入口，按约束未改代码伪造），由 1 项真实视口失败集成测试 + 3 项状态机单测 + 3 项桌面文案单测覆盖，已如实登记。
- 受限项：host-b 无 Android NDK/目标，11 crate Android check 未执行；缺 `corpus/private/unique.json`，fixture 200 源未执行。
- 主机 A 在独立干净集成工作树 `38461405970773506-gap001-integrate-20261227` 以 `origin/task/gap001-audit-b` 快进合入 `main`；完整证据见 `docs/test/evidence/gap001-rollback-20261227/remote-gap001-b.md` 及 `remote-gap001-b-*`。
