# CHAIN-05 阅读页内嵌图片证据（2026-12-29）

## 环境

- Linux 云主机，3.9GiB 内存；仓库分支 `main`，基线 `9b41d92`（未提交工作区实现 `XY-PLAN-024`/`XY-IMPL-066`）。

## 已执行命令与结果

| 命令 | 结果 |
|---|---|
| `cargo fmt --all --check` | 通过 |
| `cd apps/reader-desktop && cargo fmt --check` | 通过 |
| `git diff --check` | 通过 |
| `python3 tools/engine_gate.py` | errors=0 warnings=0（members=15，target_crates=11/11，shells=2） |
| `python3 tools/ui_gate.py` | errors=0 warnings=0（`app.slint=759`） |
| `cargo check -p xy-reader-app --offline` | 通过 |
| `cd apps/reader-desktop && cargo check --offline` | 通过（既有 dead_code/unused 警告） |
| `cargo test -p xy-reader-source -p xy-reader-store -p xy-reader-render -p xy-reader-text --offline` | 全部通过（含新增 image_extract 2/2、chapter_resource_cache 2/2、image_decode 1/1、image_layer 1/1、parley_images 2/2） |
| `cd apps/reader-desktop && cargo test --offline image_assets` | 编译/链接阶段被系统 SIGKILL（内存 3.9GiB 不足），未运行，未宣称通过 |

## 未验证（真实缺口）

- 桌面 `image_assets` 单测需在大内存主机补跑。
- 未做 Windows 真机图片加载/滚动合成/切章取消/失败提示验证。
- 未做真实站点图片下载（含 Referer/防盗链/代理/挑战）与 JPEG/WebP 占位验收。
- 未做缓存清理后图片失效端到端界面验证。
