# XY-PLAN-014 M5-5 旧引擎与 Legacy 退场远程执行报告（remote-m5-5）

## 0. 基本信息

| 项目 | 值 |
|------|-----|
| 基线提交（`origin/main`） | `417d314da7612e32cdae44a3c8049056f3ebb77a`（`417d314`，`git fetch origin --prune --tags` 后确认未前进） |
| 任务分支 | `task/m5-5-417d314`（从 `origin/main` 新建；仅推送本分支） |
| 执行日期 | 2026-12-27（+08） |
| 回退 tag | `pre-e6-m5` → `cf63f7ea279d52ad83a38e66eeca97cbe37e393e`（M5-0 冻结提交；原记录 `7b52ecd` 已不在当前历史） |
| 主机参数 | Ubuntu 24.04.5 LTS，x86_64，内核 `6.6.69-cube.guest.3.3.1.2`；AMD EPYC 9K65（系统 5 核，cgroup 硬限 **4 核** `400000/100000`）；内存 8.2 GiB（cgroup 硬限 **8 GiB** `8589934592`，无 Swap）；125 GB overlay（可用 >100 GB）；rustc/cargo `1.99.1`、Python 3.11；root（uid=0） |
| 实现提交 | `f98d456`（`refactor(engine): M5-5 删除 Legacy 与旧引擎 crate 并收紧门禁 v1.5`） |
| 文档/证据提交 | `5208b32`（`docs(collab): 记录 M5-5 旧引擎与 Legacy 退场实施、证据与当前状态同步`） |
| 归档 tag 候选 | **`archive-e6-m5-5-old-engine`**，应指向删除前提交 **`417d314da7612e32cdae44a3c8049056f3ebb77a`**（本任务**未创建/未推送任何 tag**，交主线审查后统一打 tag） |

证据附件（同目录，均入库）：`remote-m5-5-pre-e6-m5-root-check.txt`、`remote-m5-5-pre-e6-m5-slice-check.txt`、`remote-m5-5-pre-e6-m5-legacy-test.txt`、`remote-m5-5-fmt-root.txt`、`remote-m5-5-fmt-slice.txt`、`remote-m5-5-ui-gate.txt`、`remote-m5-5-engine-gate.txt`、`remote-m5-5-slice-test.txt`、`remote-m5-5-slice-build.txt`、`remote-m5-5-root-test-full.txt`、`remote-m5-5-fixture.txt`、`remote-m5-5-checks.txt`。

---

## 1. 强制 Git 约束执行记录

1. `git fetch origin --prune --tags`：`main` 由 `ef94ea2` 前进到 `417d314`，`pre-e6-m5` tag 指向 `cf63f7e`；确认 `origin/main = 417d314da7612e32cdae44a3c8049056f3ebb77a`，未基于旧基线硬做。
2. `git switch -c task/m5-5-417d314 origin/main`：从最新 `origin/main` 建分支；仅推送 `task/m5-5-417d314`，**未推送 main、未使用 `git push --force`、未改写已有提交**。
3. 未创建、未修改、未推送任何 tag；归档 tag 候选见 §0。
4. 工作区按实现提交 / 文档证据提交分两次干净提交；未混入上一轮依赖治理分支改动（已在主线合入 `a6569cb`/`c2bb79e`）。
5. 旧引擎退场发现的所有问题均按约束如实记录，未通过改测试或删新基线断言凑通过。

---

## 2. `pre-e6-m5` 回退基线核查（已完成，通过）

在独立 worktree 检出回退 tag，不改动任务工作区：

```bash
git worktree add /tmp/xingyue-pre-e6-m5 pre-e6-m5
cd /tmp/xingyue-pre-e6-m5
CARGO_TARGET_DIR="$HOME/.cache/xy-pre-e6-m5-target" cargo check --offline -j 1
(cd apps/reader-slice && CARGO_TARGET_DIR="$HOME/.cache/xy-pre-e6-m5-target" cargo check --offline -j 1)
# Legacy source_bridge 针对性测试
CARGO_TARGET_DIR="$HOME/.cache/xy-pre-e6-m5-target" cargo test -p xy-reader-platform --offline -j 1 source_bridge
cd /workspace/xingyue-review && git worktree remove /tmp/xingyue-pre-e6-m5
```

| 核查项 | 实际命令 / 证据 | 退出码 | 关键输出 |
|---|---|---|---|
| 旧引擎与 Legacy 存在性 | `ls crates`、`grep -rn "EngineBackend::Legacy\|LegacySourceDiscovery\|LegacyChapterSource\|source_bridge"` | 0 | 11 个旧 crate 齐全；`crates/xy-reader-platform/src/lib.rs:14` 含 `pub mod source_bridge;`；`EngineBackend::Legacy`、旧 `LegacySourceDiscovery`/`LegacyChapterSource` 均在 |
| 根 workspace 可构建 | `cargo check --offline -j 1` | **0** | `Finished dev profile [unoptimized + debuginfo] in 2m 22s`（`s3-render` 既有 1 条 unused_imports 告警，基线原有） |
| 切片壳可构建 | `apps/reader-slice && cargo check --offline -j 1` | **0** | `Finished dev profile [unoptimized + debuginfo] in 6m 04s` |
| 原 Legacy 路径可走 | `cargo test -p xy-reader-platform --offline -j 1 source_bridge` | **0** | `test result: ok. 19 passed; 0 failed; 0 ignored; 11 filtered out; finished in 0.21s`（覆盖 `js_rules_execute_for_search_url_and_all_rule_stages`、`detail_toc_preserves_chapter_options_and_chapter_source_fetches_text`、超时/取消/部分失败等） |
| 工作区清理 | `git worktree remove /tmp/xingyue-pre-e6-m5` | 0 | 主工作区干净，仍为 `task/m5-5-417d314` |

**回退演练结论**：`pre-e6-m5` 可构建、可测试、保留完整 `Legacy` 路径；M5-5 退场后如需回退，检出该 tag / 上一发布版本即可（schema 未变、无数据库回滚）。日志见 `remote-m5-5-pre-e6-m5-*.txt`。

---

## 3. M5-3 词典与订阅新旧行为差异复核（未解释差异 = 0）

| 维度 | 新实现位置 | 行为口径与旧版对照 | 对照测试 / 证据 |
|---|---|---|---|
| 词典查询结果 | `crates/xy-reader-rule/src/dictionary.rs`（`RealDictionaryExecutor`，345 行） | 仅 `http(s)://` 模板，`{{key}}`/`{{q}}` 等占位符 + UTF-8 表单编码；显示规则与旧 `platform::source_bridge::dict` / `xy-rule` + `xy-js` 一致 | `dictionary.rs` 内单测；`XY-IMPL-039 §2.4`、`m5_3_root_test_clean_20261226.log` |
| 词典错误 / 超时 / 资源上限 | 同上 | `DEFAULT_TIMEOUT_MS = 15_000`；空 URL、非 http(s)、空响应、空释义（`Ok(None)`）、超时/取消映射为 `HttpFailureKind::Timeout` 与结构错误文案「请求超时」 | 同上，失败/超时/空结果分支均有用例 |
| 订阅 RSS/Atom/RDF/OPML | `crates/xy-reader-net/src/feed/mod.rs`（273 行）及 `html.rs`/`opml.rs`/`fetch.rs`、`tests/feed_fetch.rs`（146 行） | 自旧 `xy-net::feed` + `platform::source_bridge::feed` 迁移；解析与编码语义一致 | `feed` 2 单测 + `feed_fetch` 4 本地回环集成测试 |
| 订阅编码 / 重定向 / 超时错误 / 空结果 | `crates/xy-reader-net/src/feed/fetch.rs` | 仅 `http(s)://`，`GET` + `Accept: application/rss+xml, application/atom+xml, application/xml, text/xml, */*`；`timeout_ms=20000`、`max_bytes=8MB`、`enabled_cookie_jar=false`、重试 `max_attempts=2`（base 350 / max 5000）；相对 link 解析与编码对齐旧实现 | `m5_3_root_test_clean_20261226.log`、`XY-IMPL-039 §2.5` |
| 残留薄适配 | 全仓 grep | 无 `platform::source_bridge`、无 `test-support/legacy_bridge`、无词典/订阅薄适配；生产壳层仅 Native 装配 | `remote-m5-5-checks.txt` §C |

**结论**：未解释差异 **0**；M5-3 迁移后的词典/订阅行为与旧版口径一致，本轮关闭差异项并删除全部 Legacy 对照适配。

---

## 4. M5-5 主体改动（旧引擎与 Legacy 退场）

### 4.1 删除清单

| 类别 | 对象 | 说明 |
|---|---|---|
| 运行时 Legacy 变体 | `EngineBackend::Legacy`（`crates/xy-reader-app/src/engine_backend.rs`） | 仅保留 `Native`；删除 `EngineBackend::Legacy` 分支及 `label()` 的 `legacy` 返回 |
| Legacy 适配与测试 | `crates/xy-reader-app/src/test_support/legacy_bridge/`（6 文件，19 单测）及 `test_support/mod.rs`、`test_support/bootstrap.rs`、`test_support/native_source/mod.rs` 导出 | 删除 `LegacySourceDiscovery`/`LegacyChapterSource` 全部适配与相关导出 |
| 壳层 / 测试 Legacy 分支 | `apps/reader-slice/src/composition/bootstrap.rs`、`apps/reader-slice/src/composition/native_source/mod.rs`、`crates/xy-reader-app/tests/e5_native_source_host.rs` | 壳层只装配 Native；删除 `e5_native_source_host.rs` 中 1 个 Legacy 回退演练测试与 2 处 `*_with_engine_backend` 调用点的 Legacy 用法，更新注释 |
| 旧 crate（11 个，移出 members 并删目录） | `xy-rule`、`xy-js`、`xy-net`、`xy-source`、`xy-text`、`xy-local`、`xy-render`、`xy-storage`、`xy-domain`、`xy-cli`、`xy-reader` | 删除前逐个核验无新基线 crate / 壳 / 工具 path 依赖引用；`apps/android` 不在 workspace，按约束保持原位不动 |
| 旧引擎基准 | `tools/engine-bench`（`Cargo.toml`/`Cargo.lock`/`benches/engine_baseline.rs`） | CI 实际调用且依赖已删的 `xy-rule`；移除旧引擎基准组，保留新引擎基准与现有依赖版本，不升级任何 crate |
| 依赖与 lock | 根 `Cargo.toml`、`Cargo.lock`、`crates/xy-reader-app/Cargo.toml`、`tools/engine-bench/Cargo.lock` | 23 → **14 members**（11 新 `xy-reader-*` + 3 spike）；`xy-reader-app` 去掉 `test-support` 中 4 个旧 crate 可选依赖；两个 Cargo.lock 均为**纯裁剪、无版本升级** |
| 误导注释 / 门禁 | `tools/engine_gate.py` 及新基线代码注释 | `engine_gate` 升 **v1.5**：G1 白名单收紧为 9 引擎 crate + `app` + `platform` + spikes；`LEGACY_ENGINE_CARRIERS = set()`；`LEGACY_TOOLCHAIN` 由放行白名单改为残留黑名单；G7 要求任何成员对旧引擎/旧工具链依赖边为 0（含 `app test-support` 可选依赖） |

**不重新引入** `platform::source_bridge`（M5-3 已删除）；**未修改** `apps/reader-slice/ui/**`、`apps/reader-slice/src/layout.rs`、schema v11、1.0 功能范围与依赖版本。

### 4.2 旧名与架构约束核查（`remote-m5-5-checks.txt`）

- `cargo tree -p xy-reader-app --offline` 与 `cargo tree --workspace --offline`：对旧 `xy-*`（11 个已删 crate）命中行数均为 **0**。
- `cargo metadata --offline --format-version 1`：成功（无环）。
- `xy-reader-app` 默认（非 optional）内部依赖仅 `xy-reader-model`；`cfg(target_os)` 仅出现在 `xy-reader-platform`。
- 当前代码旧名命中：全部为历史迁移对齐注释/文档字符串、门禁黑名单常量（`engine_gate.py`/`ui_gate.py`）、与不在 workspace 的归档 `apps/android/Cargo.toml`（按约束保持原位）；**新基线活动代码无任何旧 crate 依赖或 Legacy 类型引用**。

---

## 5. 强制验证结果汇总

| # | 验证项 | 命令 | 结果 | 退出码 / 关键输出 | 证据 |
|---|---|---|---|---|---|
| 1 | 格式检查（根 + 切片） | `cargo fmt --check`（根 workspace 与 `apps/reader-slice` 两处） | **通过** | 0（无输出） | `remote-m5-5-fmt-root.txt`、`remote-m5-5-fmt-slice.txt` |
| 2 | 根 workspace 全量测试 | `cargo test --workspace --offline -j 1`（失败后以 `--no-fail-fast` 跑完整量） | **通过（以非 root 复验）** | root 下 84 目标 **395 passed / 1 failed**（`e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails` 因 root 忽略 `chmod 0o555` 失败）；同一测试二进制在 `nobody` 下 **7 passed / 0 failed**，与 root 下其余 6 项合并即 **396 passed / 0 failed / 0 ignored**；详见 §6.1 | `remote-m5-5-root-test-full.txt`、`remote-m5-5-checks.txt` §G |
| 3 | 切片全量测试 | `cd apps/reader-slice && cargo test --offline -j 1` | **通过** | `test result: ok. 24 passed; 0 failed; 2 ignored`，与基线一致；2 ignored 为预期 live network 思源宋体下载与 P015 Phase 6 性能基准 | `remote-m5-5-slice-test.txt` |
| 4 | 切片构建 | `cd apps/reader-slice && cargo build --offline -j 1` | **通过** | `Finished dev profile in 1m 29s`；仅 Slint 既有 11 行 `Component is neither used nor exported` 告警（`ReaderPage.slint:49`，基线 `417d314` 既有，UI 零改动），**Rust 编译 0 告警** | `remote-m5-5-slice-build.txt` |
| 5 | UI 门禁 | `python3 tools/ui_gate.py` | **通过** | `ui_gate: app.slint=741 行；errors=0 warnings=0` | `remote-m5-5-ui-gate.txt` |
| 6 | 引擎门禁 | `python3 tools/engine_gate.py` | **通过** | `members=14`（11 新 crate + 3 spike），9 引擎 crate，`errors=0 warnings=0`，旧 `xy-*` 边为 0 | `remote-m5-5-engine-gate.txt` |
| 7 | 依赖树 / 旧名 / schema / UI diff | `cargo tree -p xy-reader-app`、`cargo tree --workspace`、grep、migrations 列表、`git diff` | **通过** | 旧 `xy-*` 命中 0；无 `0012+` 迁移（仅 `0001`–`0011`）；UI 与 `layout.rs` diff 为空、`app.slint=741` | `remote-m5-5-checks.txt` |
| 8 | fixture 200 源验收 | `python3 tools/engine_fixture.py --check` | **环境受限（未执行重算）** | 缺少本地私有语料 `corpus/private/unique.json`（已 gitignore，只本地持有），退出码 2；仓库内 200 条清单 `items` 完整、`totals.selected=200`/`b1=127`，历史验收日志 `[engine_fixture] OK：200 条夹具与重算一致，b1=127` | `remote-m5-5-fixture.txt` |
| 9 | Android NDK check | 10 个核心 crate `aarch64-linux-android` check | **未执行（环境无 NDK）** | `ANDROID_NDK_HOME` 未设置且无 NDK 工具链，未伪造结果 | `remote-m5-5-checks.txt` §F |

### 5.1 测试数量变化说明（删除旧 crate 前后）

| 口径 | M5-4 后（基线 `417d314`） | M5-5 后（本分支） | 差异来源 |
|---|---|---|---|
| 根 workspace 测试目标 | 106（不含 `xy-reader-local`）+ 独立 5 = 111 | **84**（含 `xy-reader-local`） | 移出 11 个旧 crate 后减少 27 个测试目标 |
| 根 workspace 通过用例 | 484 passed（不含 `xy-reader-local`）+ 独立 15 passed = **499 passed** | **396 passed**（root 395 + 非 root 复验通过 1，合计 0 failed；含 `xy-reader-local` 15） | 删除旧 crate 与 Legacy 适配的测试：`xy-domain 8`、`xy-storage 6`、`xy-net 10`、`xy-rule 2`、`xy-js 6`、`xy-source 36`、`xy-cli 3`、`xy-reader 12` = **83 个 `#[test]`**；`legacy_bridge` 19 个测试 + `e5_native_source_host` 1 个 Legacy 测试 = **20 个**；合计 **103 个** |
| `apps/reader-slice` | 24 passed / 2 ignored | **24 passed / 2 ignored** | 不变；未删任何新基线断言 |

**数量闭环**：`499（基线 484+15）− 83（旧 crate 单测）− 20（Legacy 适配/演练测试）= 396 passed`，与本轮实测完全吻合；`111 − 27 = 84` 目标。**所有新基线 crate 与壳层断言均完整保留，未删任何新基线断言来凑通过。**

### 5.2 环境受限 / 失败项与复现命令

1. **root 权限导致 1 项测试失败（非代码缺陷）**
   - 失败用例：`-p xy-reader-app --test e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`。
   - 原因：root（uid=0）忽略 `chmod 0o555`，使「缓存目录清失败应保留旧值并带警告」的前提不成立；非 root 用户下同一测试二进制通过。
   - 复现：
     ```bash
     cargo test --workspace --offline -j 1
     bin=$(find target/debug/deps -maxdepth 1 -type f -name "e_basic_maintenance-*" -executable | head -1)
     su -s /bin/bash nobody -c "cd /workspace/xingyue-review && $bin"
     # test result: ok. 7 passed; 0 failed
     ```
2. **fixture 200 源重算未执行**：本地私有语料未随仓库提供（`corpus/private/unique.json` 被 gitignore），200 条清单完整且历史验收日志通过；如需重算，需在持有该私有语料的主机运行 `python3 tools/engine_fixture.py --check`。
3. **Android NDK check 未执行**：主机无 `ANDROID_NDK_HOME` 与 NDK 工具链；需在具备 NDK 的主机执行 10 个核心 crate 的 `aarch64-linux-android` check。

---

## 6. 文档与证据同步

- 新增实现记录：`docs/engineering/XY-IMPL-056_M5-5旧引擎与Legacy退场实施记录_v1.0.md`。
- 新增证据：`docs/test/evidence/collab/20261227/remote-m5-5.md` 及 `remote-m5-5-*` 附件。
- 同步当前状态（只改当前状态/追加记录，不改写历史数字与旧哈希）：`README.md`、`00-项目文档总索引.md`、`docs/guide/XY-OVERVIEW-001`、`docs/plan/XY-PLAN-014`（§12/§13 与 M5-5 核查项）、`XY-PLAN-009`、`XY-PLAN-013`、`docs/engineering/XY-ENG-002`（allowlist/旧边退场记录）、`XY-ENG-001`、相关 `XY-ARCH-005/007/009/010/011` 文档。

---

## 7. 未完成项与风险

| 项 | 状态 | 处置 |
|---|---|---|
| M5-5 全部代码/门禁/UI/schema/测试核查 | **完成** | 见 §5；无业务代码缺陷 |
| 1 项 root 权限相关测试 | 环境受限，非代码缺陷 | 非 root（nobody）复验通过，建议 CI 以非 root 运行 |
| fixture 私有语料重算 | 环境受限 | 需持有私有语料主机复验，200 条清单完整、历史 OK |
| Android NDK check | 环境受限 | 需具备 NDK 主机执行，不在本轮宣称通过 |
| 归档 tag `archive-e6-m5-5-old-engine` | 仅候选，未创建/未推送 | 目标 `417d314`，交主线审查后统一打 tag |
| M5-6/M5-7 与 G0-B | 未开始 | 属后续任务，不在 M5-5 范围 |

---

## 8. 提交列表与回传

1. `f98d456` — `refactor(engine): M5-5 删除 Legacy 与旧引擎 crate 并收紧门禁 v1.5`（69 文件实现改动）
2. `5208b32` — `docs(collab): 记录 M5-5 旧引擎与 Legacy 退场实施、证据与当前状态同步`（实现记录 + 证据 + 文档同步）
3. 文档回填提交（即本列表所在提交）— 回填本报告提交列表与实现提交号（不改写已有提交）

- 分支名：`task/m5-5-417d314`
- 最新提交号：最终回传中给出的完整 HEAD 哈希
- 回退 tag 演练：`pre-e6-m5`@`cf63f7e` 通过（根 check 0、切片 check 0、Legacy `source_bridge` 19 passed）
- 归档 tag 候选：`archive-e6-m5-5-old-engine` → `417d314da7612e32cdae44a3c8049056f3ebb77a`（未推送 tag）
