# XY-PLAN-025 Phase 2 验证记录

- 日期：2026-12-29
- 环境：Linux x86_64 云主机，3.9 GiB RAM，`rustc/cargo 1.100.1`
- 对应记录：`XY-IMPL-068`（基于 Phase 0/1 提交 `a86fd3b` 之后的工作区改动）

## 实际执行

| 命令 | 结果 |
|---|---|
| `python3 tools/engine_gate.py` | errors=0 warnings=0（members=15、target_crates=11/11、shells=2） |
| `python3 tools/ui_gate.py` | errors=0 warnings=0（`app.slint=759`，未改 Slint） |
| `cargo fmt --all -- --check` | 通过 |
| `cargo test --workspace --offline` | 全部通过；`--list` 可执行测试 493 项（Phase 1 时 485 项） |
| `cargo check -p xy-doctor --offline` | 通过 |
| `(cd apps/reader-desktop && cargo check --offline)` | 通过（仅既有未使用/dead_code 警告） |

## 新增测试覆盖

- `xy-reader-model`：`MemorySourceCache` 条目数/字节上限、命中/淘汰及空白原文不写入（`source_cache` 测试 4 项）。
- `xy-reader-store::reader::chapter_content_tests`（6 项）：v3 键往返与旧键清理兼容；命中校验/触碰/篡改自愈；强制刷新覆盖且失败保留旧正文；同书同逻辑章节旧源回退、跨书拒绝；80% 水位 LRU 淘汰并保护当前书/当前章；旧键/孤儿/临时文件对账清理。
- `xy-reader-store::explore::repository_tests`：发现缓存过期 KV 机会清理、刷新失败保留旧值、分页/分类缓存行为回归。
- `xy-reader-store::blob::file_blob_store`、`cache_repository` 既有覆盖：原子写入/失败保留行、v3 条目缓存存在查询。

## 未覆盖/边界

本轮为无显示、3.9 GiB 内存 Linux 环境：

- 未执行 Windows 真机启动后台对账、退出回收、原子替换重命名行为实机验证（仅代码路径与 Linux 测试覆盖）。
- 未执行真实外网/大规模 512 MiB 配额压力与帧时/RSS 实测；性能基线与内存验收留待 Phase 5/验收环境。
- Android 前台服务/通知与 SAF 降级仍归 `XY-PLAN-010`/Phase 3–6。
- `ChapterCacheExists` 跨源 `chapter_id` 变化后的状态展示留给 Phase 4 换源/删除用例联动（Phase 2 仅完成正文读取回退与来源标记）。
