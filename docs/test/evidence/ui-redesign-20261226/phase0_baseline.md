# UI 改造 Phase 0 基线冻结记录（2026-12-26）

依据：`XY-PLAN-016 v1.0（补充 3）` Phase 0。

## 1. 工作区基线

- 当前 HEAD：`1abf382`（`feat(render): 完成 P015 Phase 5 页图渲染桥与真实选区几何`）。
- `git status --short`：91 项未提交（含前序 UI WIP、P015 排版 WIP 与文档变更）；本轮不重置、不覆盖任何既有改动，仅在现有基线之上增量修改。
- 本轮新增/修改文件另行记录于对应实现记录；未提交快照不清理。

## 2. 门禁、测试与构建基线

| 项 | 基线结果 |
|---|---|
| `python3 tools/ui_gate.py` | 通过：`app.slint=715 行；errors=0 warnings=0`（冻结上限 760） |
| `cargo test --manifest-path apps/reader-slice/Cargo.toml` | `22 passed; 0 failed; 2 ignored` |
| `cargo build --manifest-path apps/reader-slice/Cargo.toml` | 构建成功；已有 Slint 警告：`ReaderPage.slint` 中 `ReaderAction` 未被使用/导出（非本轮新增） |

说明：容器内 `cargo` 位于 `/home/user/.cargo/bin`，执行前需加入 `PATH`。

## 3. 三尺寸基准截图（12 张）

采集环境：独立 `Xvfb :101 -screen 0 1920x1080x24 -nolisten tcp` + `openbox`；数据目录 `/tmp/ui-p0-data`（隔离临时数据），`window-state.conf` 指定窗口尺寸与路由；`import -window <id>` 抓取客户区。生产默认空态 + 本地示例书；未写死原型演示数据。

| 页面 | 1280×800 | 880×640 | 720×520 |
|---|---|---|---|
| 书架（route 0） | `baseline/shelf-1280x800.png` | `baseline/shelf-880x640.png` | `baseline/shelf-720x520.png` |
| 发现（route 13） | `baseline/discover-1280x800.png` | `baseline/discover-880x640.png` | `baseline/discover-720x520.png` |
| 订阅（route 5） | `baseline/subscription-1280x800.png` | `baseline/subscription-880x640.png` | `baseline/subscription-720x520.png` |
| 首页（route 8） | `baseline/home-1280x800.png` | `baseline/home-880x640.png` | `baseline/home-720x520.png` |

基线观察（仅记录，留待各 Phase 整改）：

- 应用根壳：1280×800 为左侧栏 + 顶栏头像，720×520 仍为左侧栏（宽度未触发底部导航，需按断点核对）。
- 书架：3:4 封面 + 纸托层次已存在；当前每卡宽度较大，需按 Phase 2 核对网格。
- 发现：现有为“发现源列表 + 分类书单”旧双栏，右栏空态文案较长；需按 Phase 3 最终形态重排。
- 订阅：当前仍为“订阅源列表 → 文章”旧结构；需按 Phase 4 完整双栏/分类/资源/详情/舞台重做。
- 首页：继续阅读/三统计卡/最近阅读/本地读者/今日一句/编辑推荐六区块均存在；本轮 Phase 1 仅做 token 与间距回归。

## 4. 验收夹具方案

- 生产默认：不注入演示数据，保持真实空态/真实模型数据。
- 示例发现源：启动时设置 `XINGYUE_SLICE_SEED_SAMPLE=1`（仅开发/验收显式开关，写入临时数据目录的 `reader-slice.db`）。
- 填充态验收：使用 `/tmp/ui-pXX-data` 等**隔离临时数据目录**，必要时用 SQLite 向临时库注入书源/订阅分类/资源夹具；不写入仓库、不伪装为真实网络结果；截图与实现记录明确标注 `fixture` 模式。
- 截图统一使用 `XINGYUE_SLICE_DATA_DIR` 指向临时数据目录；窗口尺寸与路由通过临时 `window-state.conf` 控制，避免污染用户真实数据目录。
