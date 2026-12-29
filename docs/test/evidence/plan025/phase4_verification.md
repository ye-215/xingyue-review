# XY-PLAN-025 Phase 4 验证记录

- 日期：2026-12-29
- 环境：Linux x86_64 云主机，3.9 GiB RAM，离线模式
- 对应记录：`XY-IMPL-070`（基于 Phase 3 提交 `879b980` 之后的工作区改动）

## 实际执行

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过 |
| `python3 tools/engine_gate.py` | errors=0 warnings=0（members=15、target_crates=11/11、shells=2） |
| `python3 tools/ui_gate.py` | errors=0 warnings=0（`app.slint=759`，未改 Slint） |
| `cargo test --workspace --offline` | 全部通过；`--list` 可执行测试 509 项（Phase 3 为 502 项） |
| `cargo check -p xy-doctor --offline` | 通过 |
| `(cd apps/reader-desktop && cargo check --offline)` | 通过（仅既有未使用/dead_code 警告） |

## 新增测试覆盖

- `xy-reader-store::cache::cache_scope_tests`（2 项）：v3 逻辑序号查询同书跨源；当前源 stale 清理边界（越界/变更/非数字逻辑键）、其他源/其他书/旧键/图片缓存隔离与 Blob 删除。
- `xy-reader-app::tests::x_cache_phase4`（5 项）：
  - 换源默认保留旧源缓存，新章节按逻辑序号只读回退且 `cache_source_key` 标明旧源；手动刷新当前章绕过并覆盖新源缓存，重开命中新源缓存；
  - 显式 `SWITCH_OPTION_DELETE_CACHE` 换源清空 v3 缓存行与 Blob，之后首读回源新章节；
  - 目录刷新只清理当前书源越界 stale 缓存，保留当前源有效缓存、其他书源旧缓存及对应 Blob；
  - 删书清理 v3 章节缓存，保留图片缓存元数据；
  - 同名书不同书源在书架共存（`(source_key, book_url)` 不误合并）。
- 回归对齐：`j_book_switch` 既有“换源后加载新源正文”用例显式勾选删除缓存选项；其余换源/目录/删书既有用例全部通过。

## 未覆盖/边界

- 未执行 Windows/Android 真机 UI 验收与真实站点目录刷新压测；无 GUI 显示环境。
- 未新增 Slint UI；Phase 6 批量缓存/数据与存储子页仍待实施。
- 目录替换后缓存 stale 清理若失败会返回错误但目录已更新；残留由后续对账/重试处理。
- Phase 5 几何/位图/内存预算与 Phase 7 双端验收未开始。
