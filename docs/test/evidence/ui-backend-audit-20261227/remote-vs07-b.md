# VS-07「统计与首页续读」阶段 2 主机 B 复核（主机 A 接替执行，受限版）

- 日期：2026-12-28
- 分支：`task/vs07-audit-b`（基于 `origin/task/vs07-audit-a @ 6d344e9`，独立工作树 `/home/user/Doubao/chats/38461405970773506-vs07-audit-b-20261228`）
- 执行方式：**主机 A 接替主机 B**（2 vCPU / 3.9 GiB RAM / 无 swap）。按用户要求合并双主机任务、简化流程，并对大内存任务做降内存/降并发控制；本轮只读复核，仅新增 `remote-vs07-b*` 证据，不改业务代码/UI/schema/依赖/迁移，不碰 OBS-003/OBS-004②/GAP-004 暂停项与 GAP-012，不推 `main`、不 force push。
- 编号约定：新问题自 **GAP-085 / OBS-052** 起（本报告未新增 GAP/OBS）。

## 1. 环境与内存策略实测

- 环境：Linux 容器，uid=1234(user)，2 vCPU / 4.0 GiB RAM / 0 swap；`CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target`；所有 cargo 均 `--offline -j 1`。
- 大内存尝试：`cargo build --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1`，设置 `CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_CODEGEN_UNITS=1 CARGO_PROFILE_DEV_DEBUG=0`。
  - 第一次 `RUSTFLAGS=-C link-arg=-Wl,--no-keep-memory` 被 rust-lld 拒绝（`unknown argument`，EXIT=101），已移除。
  - 第二次默认 lld：`rustc xingyue_reader_desktop` RSS 峰值约 **3.35 GiB**，cgroup 内存近 3.94 GiB，可用内存跌至 16 MiB，无 swap 可加（容器不允许 `swapon`）；编译 19 分钟仍未产出二进制，CPU 被内存抖动拖慢；为确保主机可继续执行轻量验证，手动停止。
  - 结论：**桌面壳构建/桌面壳测试/真实 UI 在本机不可行**，归入大内存任务延后；证据见 `remote-vs07-b-build-memory.txt`、`remote-vs07-b-desktop-build.txt`。
- 轻量任务：定向测试（`xy-reader-app` 独立 test target / 单测 / `xy-doctor`）峰值内存远低于红线，全部完成；测试使用 `CARGO_PROFILE_TEST_CODEGEN_UNITS=1`、`CARGO_PROFILE_TEST_DEBUG=0` 复用共享 target，串行执行。

## 2. 自动化真实结果

| 命令 | 结果 | 日志 |
|---|---|---|
| `cargo test -p xy-reader-app --test f_home_statistics --offline -j 1` | **4 passed / 0 failed / 0 ignored**，EXIT=0 | `remote-vs07-b-f_home_statistics.txt` |
| `cargo test -p xy-reader-app --test m_home_completion --offline -j 1` | **3 passed / 0 failed / 0 ignored**，EXIT=0 | `remote-vs07-b-m_home_completion.txt` |
| `cargo test -p xy-reader-app --test s_vs20_home_goal --offline -j 1` | **7 passed / 0 failed / 0 ignored**，EXIT=0 | `remote-vs07-b-s_vs20_home_goal.txt` |
| `cargo test -p xy-reader-app --lib --offline -j 1` | **30 passed / 0 failed / 0 ignored**，EXIT=0 | `remote-vs07-b-app_lib.txt` |
| `cargo test -p xy-doctor --offline -j 1` | **7 passed / 0 failed / 0 ignored**，EXIT=0 | `remote-vs07-b-xy-doctor.txt` |
| 根 `cargo fmt --all -- --check` | EXIT=0 | `remote-vs07-b-fmt-gates.txt` |
| 桌面壳 `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml -- --check` | EXIT=0 | 同上 |
| `python3 tools/ui_gate.py` | `app.slint=742 行；errors=0 warnings=0`，EXIT=0 | 同上 |
| `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11`；`errors=0 warnings=0`，EXIT=0 | 同上 |
| schema 核对 | 迁移 `0001`～`0011`，`LATEST_SCHEMA_VERSION=11`，无 `0012+` | 同上 |
| 桌面壳 `cargo build` / 桌面壳测试 / 根 workspace 全量 | **未执行（内存受限）**，已登记 `remote-vs07-b-build-memory.txt` | 不宣称通过 |

覆盖主链路：阅读会话汇总/后台结束会话/删除书保留历史但剔除最近阅读/备份恢复重建汇总（`f_home_statistics`）；推荐加载与源循环/推荐进详情加书架/刷新与详情权威数据（`m_home_completion`）；阅读目标持久化与进度/清除、跨日与本地日期偏移重算、最近 3 本过滤顺序、同名源过滤、刷新失败保旧（`s_vs20_home_goal`）。

## 3. 主机 A 初检缺口复核（静态/现有探针核对 + 真实 UI 受限）

- **GAP-018（D/UI-P2，确认存在；真实 UI 待补）**：`bindings/home.rs` `apply_home_snapshot` 仅从 `snapshot.recent` 构建 `home_book_ids`，`HomePage.slint` 阅读记录行仍发 `open-home-book-detail(item.index)`、`open_home_book_detail` 按 `home_book_ids[index]` 取书；记录排序（按 `start_at DESC`）与最近阅读排序（按 `last_read_at DESC`）可不同，导致记录行错书；越界无响应；`全部记录 ›` 绑定 `open-home-book-detail(0)` 打开 `recent[0]` 而非 `records[0]`；`open_home_view` 从 `Route::Maintenance` 进入时保留栈，`close_home` 对 Home 调 `routes.back()` 返回维护页而非书架。沿用主机 A 探针证据 `host-a/vs07_probe.txt`，本轮源码再次核对一致；未执行真实 UI 点击复验。
- **GAP-019（D/E-P2，确认存在；真实 UI 待补）**：`HomeFeature` 仍保存 `error.user_message()`、推荐任务仍拼 `SourceFailure::Display` / `error.user_message()`、`bindings/home.rs` 打开失败仍写 `打开书籍失败：{error}`；`ReadingError::user_message()` 仍仅映射 `SourceFailed`，其余直出 `storage error:` / `invalid input:` / `chapter content unavailable:` 等；沿用 `host-a/vs07_probe.txt` 输出，本轮未改代码。
- **GAP-020（D/E-P2，确认存在；真实 UI 待补）**：`HomePage.slint:557-558` 仍写死「“书页翻过去的声音，像小雨落在旧瓦上。”—《山河入卷》第二章」，空数据仍会展示；与 `XY-PLAN-016` 不写死演示数据、`XY-IMPL-052 §5` 宣称冲突。
- **GAP-021（D/UI-P2，确认存在；真实 UI 待补）**：`LoadReadingHome::execute` 仍对 `settings.load_reading_goal()?` 直接 `?`，单条损坏 `reading.goal` 阻断后续 recent/records 加载；`HomeFeature::apply_refresh_result` 推荐成功分支仍无条件清 `stale`/置 `any_ok`，本地聚合失败+推荐成功时 stale 语义错误；沿用 `host-a/vs07_probe.txt`。
- **OBS-015（D/UI-P3，沿用探针）**：`cancel_goal_editor()` 仍不清目标校验错误，取消后错误条残留。
- **OBS-016（E/D-P3，沿用静态/探针）**：本地日期汇总重建失败仅 `eprintln`、`Host::ensure_local_date_summaries` 标记读取吞错仍在。
- **OBS-017（C 边界+观察）**：首页推荐仍走 `SearchBooks::execute("")`，真实源空词失败与部分源失败静默仍在；属已登记边界。
- **OBS-018（P3，沿用静态）**：记录时长仍按秒拼接未走 `format_duration`，`chapter_index=None` 仍拼「第 0 章」；`HomeUi.home-today` 默认值与页面标题重复风险仍在。

## 4. 受限未执行项（如实登记，不宣称通过）

- 桌面壳 `cargo build --offline -j 1`：本机 Slint 大 crate 编译内存峰值约 3.35 GiB，19 分钟未完成且主机无 swap，手动停止；无桌面二进制可启动，因此**未执行真实 UI 截图/点击/DB 快照 0 张**。
- 桌面壳 `cargo test`、根 `cargo test --workspace --no-fail-fast`：未执行（同为大内存/长时任务，按合并后策略延后至大内存主机批量补证）。
- 真实 UI 待补清单：
  1. 宽 1280×800 / 960×700 / 窄 720×520 首页六区块、空态、滚动/裁切、今日一句空库截图（GAP-020）；
  2. 多书多会话（至少 3 本、同书 2 次会话）阅读记录行逐条点击错绑/越界、全部记录入口、维护页「阅读记录」进入后「查看书架」去向（GAP-018）；
  3. 目标编辑保存/清除/取消校验残留（OBS-015）、损坏 `reading.goal` 重启后聚合消失/错误文案/stale（GAP-019/021）、清除目标恢复；
  4. 推荐源切换/刷新失败保旧/文案、缺章打开失败文案、真实源/混合源表现（GAP-019/OBS-017）；
  5. 宽窄屏/115%/深色主题、重启恢复 Route::Home、快速连续刷新；DB `reading_sessions`/`reading_book_totals`/`reading_daily_stats` 与页面数值快照。
- 既有环境受限不变：Android NDK、fixture 200 源私有语料、托管 CI、真实外网。

## 5. 结论

VS-07 主链路后端/自动化（会话汇总、目标持久化与日期偏移、删除书过滤、推荐源切换/失败保旧、备份恢复重建统计）**全部通过**；主机 A 初检登记的 **GAP-018/019/020/021 与 OBS-015～018 经源码/探针再次核对仍存在**，未发现新的自动化失败项；但**真实 UI 复核与桌面壳/全量测试因本机 4 GiB 内存限制未执行，VS-07 暂不判 A**，待合并后的大内存补证批次（或主机 B 恢复后）集中补齐证据；本轮只新增受限版 `remote-vs07-b*` 证据，不修代码。