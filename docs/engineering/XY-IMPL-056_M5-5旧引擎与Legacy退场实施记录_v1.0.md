# XY-IMPL-056：E6-M5-5 旧引擎与 Legacy 退场实施记录 v1.0

> 日期：2026-12-27｜阶段：`XY-PLAN-014 §5 E6-M5-5`｜状态：✅ M5-5 代码/门禁/证据完成，验证通过（1 项 root 权限环境失败已由非 root 复验确证；fixture 私有语料与 Android NDK 属环境受限，见 §6）
> 依据：`XY-PLAN-014 v1.0（补充 2）` §5 M5-5、§6、§7；`XY-PLAN-013 v1.0（补充 4）` §10；`XY-ARCH-007 v2.0 §2.8`；`XY-ENG-002 v1.1`；`XY-IMPL-039`（M5-3）、`XY-IMPL-055`（M5-4）。
> 基线提交：`417d314da7612e32cdae44a3c8049056f3ebb77a`（`origin/main`）；任务分支：`task/m5-5-417d314`；回退 tag：`pre-e6-m5` @ `cf63f7ea279d52ad83a38e66eeca97cbe37e393e`；归档 tag 候选：`archive-e6-m5-5-old-engine` → `417d314`（本轮未创建/未推送 tag，交主线审查后统一打 tag）。
> 约束：UI 零改动（`apps/reader-slice/ui/**` 与 `src/layout.rs` 零 diff、`app.slint=741`）；schema 仍 v11（无 `0012+`）；1.0 功能范围不变；不升级依赖版本（仅 Cargo.lock 裁剪）；不推送 main、不 force push、不改已有提交。
> 证据：`docs/test/evidence/collab/20261227/remote-m5-5.md` 与 `remote-m5-5-*`。

## 1. 实施范围与目标

1. 关闭 M5-3 已迁移的词典（`xy-reader-rule::RealDictionaryExecutor`）与订阅（`xy-reader-net::feed::RealFeedFetch`）新旧行为差异，未解释差异为 0，确认无残留薄适配。
2. 删除运行时 `EngineBackend::Legacy` 与 `crates/xy-reader-app/test_support/legacy_bridge/` 全部 `LegacySourceDiscovery`/`LegacyChapterSource` 适配、测试与导出；不重新引入 `platform::source_bridge`（M5-3 已删）。
3. 盘点并删除 11 个已无新基线引用的旧 crate：`xy-rule`、`xy-js`、`xy-net`、`xy-source`、`xy-text`、`xy-local`、`xy-render`、`xy-storage`、`xy-domain`、`xy-cli`、`xy-reader`；移出根 `Cargo.toml` members 并删除目录。`apps/android` 不在 workspace，按约束保持原位不动。
4. 清理旧名引用与门禁：更新 `tools/engine_gate.py` 至 v1.5，收紧 G1/G7 与 allowlist/旧边退场口径；更新 `XY-ENG-002` 的 allowlist/旧边退场记录；确保 `cargo tree` 旧 `xy-*` 边为 0、`xy-reader-app` 只默认依赖 `xy-reader-model`、依赖无环、`cfg(target_os)` 仅在 `xy-reader-platform`。
5. 文档与证据同步：新增本实施记录与 `remote-m5-5.md`，同步 README、总索引、总览、PLAN-009/013/014、ENG-001/002、ARCH-005/007/009/010/011 的当前状态，并写明 `pre-e6-m5` 回退演练结果。

## 2. `pre-e6-m5` 回退基线核查

在独立 worktree `/tmp/xingyue-pre-e6-m5` 检出 `pre-e6-m5`（`cf63f7e`，M5-0 冻结提交；原记录 `7b52ecd` 已不在当前历史）：

| 核查项 | 结果 | 证据 |
|---|---|---|
| 旧引擎与 Legacy 存在性 | 11 个旧 crate 齐全；`xy-reader-platform/src/lib.rs:14` 含 `pub mod source_bridge;`，`EngineBackend::Legacy`、`LegacySourceDiscovery`/`LegacyChapterSource` 均在 | `remote-m5-5-pre-e6-m5-root-check.txt` |
| 根 workspace `cargo check --offline -j 1` | **rc=0**（2m22s；`s3-render` 1 条既有 unused_imports 告警） | 同上 |
| `apps/reader-slice && cargo check --offline -j 1` | **rc=0**（6m04s） | `remote-m5-5-pre-e6-m5-slice-check.txt` |
| Legacy `source_bridge` 针对性测试 | **19 passed / 0 failed**（超时/取消/部分失败/JS 规则/目录正文等） | `remote-m5-5-pre-e6-m5-legacy-test.txt` |
| 验收后移除 worktree | `git worktree remove /tmp/xingyue-pre-e6-m5`，主工作区干净 | — |

**回退结论**：`pre-e6-m5` 可构建、可测试、完整保留原 Legacy 路径；M5-5 之后整体回退方式改为检出该 tag / 上一发布版本（schema 未变、无数据库回滚）。

## 3. 词典与订阅迁移差异复核（MX-3 关闭）

| 维度 | 迁移后实现 | 旧口径对照 | 结论 |
|---|---|---|---|
| 词典查询结果 / URL 编码 / 显示规则 | `xy-reader-rule/src/dictionary.rs`（345 行，`RealDictionaryExecutor`） | `{{key}}`/`{{q}}` 占位符 + UTF-8 表单编码；仅 `http(s)://`；显示语义同旧 `platform::source_bridge::dict` | 一致 |
| 词典错误 / 超时 / 资源上限 / 无结果 | 同上 | `DEFAULT_TIMEOUT_MS=15_000`；空 URL/非 http(s)/空响应/空释义（`Ok(None)`）/超时取消映射结构错误 | 一致 |
| 订阅 RSS/Atom/RDF/OPML | `xy-reader-net/src/feed/`（`mod.rs` 273 行、`fetch.rs`/`html.rs`/`opml.rs`、`tests/feed_fetch.rs` 146 行） | 自旧 `xy-net::feed` + `platform::source_bridge::feed` 迁移；解析一致 | 一致 |
| 订阅编码 / 重定向 / 超时错误 / 空结果 | `feed/fetch.rs` | 仅 `http(s)://`；`timeout_ms=20000`、`max_bytes=8MB`、`max_attempts=2`（base 350/max 5000）、cookie jar 关闭、相对 link 解析与编码同旧实现 | 一致 |
| 残留薄适配 | 全仓 grep | 无 `source_bridge`、无 `legacy_bridge`、无词典/订阅薄适配；生产壳层仅 Native | 0 处 |

**未解释差异 = 0**。依据 `XY-IMPL-039 §2.4/§2.5`、`m5_3_root_test_clean_20261226.log` 与本轮 `remote-m5-5-checks.txt`。

## 4. 结构与依赖变化

### 4.1 运行时 Legacy 删除

- `crates/xy-reader-app/src/engine_backend.rs`：删除 `EngineBackend::Legacy` 变体与 `label()` 的 `legacy` 分支，仅保留 `#[default] Native`；回退说明改为 `pre-e6-m5` tag / 上一发布版本。
- `crates/xy-reader-app/src/test_support/legacy_bridge/`（6 文件，19 单测）整目录删除；`test_support/mod.rs`、`test_support/bootstrap.rs`、`test_support/native_source/mod.rs` 删除相关导出与 Legacy 分支。
- `apps/reader-slice/src/composition/bootstrap.rs`、`apps/reader-slice/src/composition/native_source/mod.rs`：删除 `EngineBackend::Legacy` 报错分支，只装配 Native 引擎；更新注释。
- `crates/xy-reader-app/tests/e5_native_source_host.rs`：删除 1 个 Legacy 回退演练测试，更新 `*_with_engine_backend` 调用点与注释。

### 4.2 旧 crate 与工具清理

| 对象 | 处置 |
|---|---|
| 11 个旧 crate | 删除前逐个核验无新基线 crate/壳/工具 path 依赖引用；移出根 `Cargo.toml` members 并删目录；`apps/android` 不在 workspace，保持原位 |
| `tools/engine-bench` | CI 实际调用且依赖已删 `xy-rule`；移除旧引擎基准组，保留新引擎基准与现有依赖版本，不升级 crate |
| `Cargo.lock`（根 + `tools/engine-bench`） | 纯裁剪，无版本升级 |

根 `Cargo.toml` members 由 **23 → 14**（11 个 `xy-reader-*` + 3 个 spike）。`crates/xy-reader-app/Cargo.toml` 删除 `test-support` 中 4 个旧 crate 可选依赖（`xy-domain`/`xy-js`/`xy-net`/`xy-source`）。

### 4.3 门禁 v1.5 与旧边退场记录

- `tools/engine_gate.py` 升 **v1.5**：
  - G1 白名单收紧为 9 引擎 crate + `xy-reader-app` + `xy-reader-platform` + `spikes/*`；任何已退场旧 crate 出现在 members 即报错。
  - `LEGACY_ENGINE_CARRIERS = set()`；`LEGACY_TOOLCHAIN` 由放行白名单改为残留黑名单（移除误含的 `xy-reader-platform`，新增 `PLATFORM_CRATE` 常量）。
  - G7 要求任何成员（含 `apps/reader-slice` 与 `xy-reader-app` 的 `test-support` 可选依赖）对旧引擎/旧工具链/旧文本渲染 crate 的依赖边必须为 0。
- `XY-ENG-002` 口径注记追加 M5-5 旧边退场记录：旧 `xy-*` 边已清零，不再以旧依赖矩阵为保留 `Legacy` 的依据（M5-6 再扩写为 11 目标 crate + 2 壳）。

## 5. 验收结果

| 检查 | 结果 | 证据 |
|---|---|---|
| `cargo fmt --check`（根 + 切片） | 0（无输出） | `remote-m5-5-fmt-root.txt`、`remote-m5-5-fmt-slice.txt` |
| `cargo test --workspace --offline -j 1` | 84 目标 395 passed / 1 failed（root 权限环境失败，见 §6）；同一二进制在 `nobody` 下 7 passed，合并 **396 passed / 0 failed** | `remote-m5-5-root-test-full.txt`、`remote-m5-5-checks.txt` §G |
| `apps/reader-slice && cargo test --offline -j 1` | **24 passed / 0 failed / 2 ignored** | `remote-m5-5-slice-test.txt` |
| `apps/reader-slice && cargo build --offline -j 1` | rc=0，Rust 0 告警；仅 Slint 既有 11 行 `ReaderPage.slint:49` 组件告警（基线原有） | `remote-m5-5-slice-build.txt` |
| `python3 tools/ui_gate.py` | `app.slint=741`，errors=0 warnings=0 | `remote-m5-5-ui-gate.txt` |
| `python3 tools/engine_gate.py` | `members=14`（9 引擎 crate + app + platform + 3 spike），errors=0 warnings=0，旧边 0 | `remote-m5-5-engine-gate.txt` |
| `cargo tree -p xy-reader-app` / `--workspace` | 旧 `xy-*` 命中 **0**；`cargo metadata` 无环；`cfg(target_os)` 仅 `xy-reader-platform` | `remote-m5-5-checks.txt` |
| 旧名 / schema / UI diff | 活动代码无旧名引用（余为历史对齐注释、门禁黑名单与归档 `apps/android`）；migrations 仅 `0001`–`0011`；UI 与 `layout.rs` 零 diff | `remote-m5-5-checks.txt` |
| fixture 200 源 | 环境受限（缺私有语料 `corpus/private/unique.json`）；清单 200 条完整，历史验收 OK | `remote-m5-5-fixture.txt` |
| Android NDK check | 环境受限（无 NDK），未执行 | `remote-m5-5-checks.txt` §F |

### 5.1 测试数量变化闭环

- 基线（M5-4 后）：根 workspace `484 passed / 106 目标`（不含 `xy-reader-local`）+ `xy-reader-local` 独立 `15 passed / 5 目标` = **499 passed / 111 目标**。
- 删除测试来源：旧 8 个含测试 crate `xy-domain 8`、`xy-storage 6`、`xy-net 10`、`xy-rule 2`、`xy-js 6`、`xy-source 36`、`xy-cli 3`、`xy-reader 12` = **83**；`legacy_bridge` **19** + `e5_native_source_host` Legacy 演练 **1** = **20**；合计 **103**。
- `499 − 103 = 396 passed`，`111 − 27 = 84 目标`，与本轮实测完全一致；`apps/reader-slice` 保持 24 passed / 2 ignored。**未删任何新基线断言来凑通过。**

## 6. 失败项、环境受限项与复现命令

1. **root 权限导致 1 项测试失败（非代码缺陷）**：`-p xy-reader-app --test e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails` 在 root 下失败，因为 root 忽略 `chmod 0o555` 使「缓存清理失败」前提不成立；以 `nobody` 运行同一测试二进制 7 passed。复现：
   ```bash
   cargo test --workspace --offline -j 1
   bin=$(find target/debug/deps -maxdepth 1 -type f -name "e_basic_maintenance-*" -executable | head -1)
   su -s /bin/bash nobody -c "cd /workspace/xingyue-review && $bin"
   ```
2. **fixture 200 源重算未执行**：本地私有语料 `corpus/private/unique.json` 已 gitignore、不入库；在持有该语料的主机运行 `python3 tools/engine_fixture.py --check`。
3. **Android NDK check 未执行**：主机无 `ANDROID_NDK_HOME` 与 NDK 工具链；需在具备 NDK 的主机执行 10 个核心 crate 的 `aarch64-linux-android` check。

## 7. 后续与回退

- 归档 tag 候选 `archive-e6-m5-5-old-engine` 应指向删除前提交 `417d314da7612e32cdae44a3c8049056f3ebb77a`，本轮未创建/未推送 tag，交主线审查后统一打 tag。
- M5-5 后运行时不再有 `Legacy` 回退；整体回退检出 `pre-e6-m5` tag / 上一发布版本（schema v11 未变、无数据库回滚）。
- 后续按 `XY-PLAN-014` 进入 M5-6（门禁扩写为 11 目标 crate + 2 壳）与 M5-7 / G0-B 全量复跑。
