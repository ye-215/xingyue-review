# XY-PLAN-025 Phase 5 验证记录

- 日期：2026-12-29
- 环境：Linux x86_64 云主机，3.9 GiB RAM，离线模式，无 GUI 显示
- 对应记录：`XY-IMPL-071`（基于 Phase 4 提交 `1f31023` 之后的工作区改动）
- 阶段状态：**部分落地，Phase 5 未关闭**（详见 `XY-IMPL-071 §未完成/边界`）

## 实际执行

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过 |
| `cargo test -p xy-reader-text --offline --lib geometry_cache` | 3 passed |
| `cargo test -p xy-reader-text --offline --lib geometry_tests` | 1 passed（相邻章预排与命中复用） |
| `cargo test -p xy-reader-render --offline --lib` | 9 passed |
| `cargo test -p xy-reader-local --offline txt_index_cache` | 3 passed |
| `(cd apps/reader-desktop && CARGO_BUILD_JOBS=1 cargo check --offline)` | 通过（既有未使用/dead_code 警告 + 新缓存统计方法 dead_code 警告） |
| `(cd apps/reader-desktop && CARGO_BUILD_JOBS=1 cargo check --tests --offline)` | 通过（测试代码可编译，未链接/运行桌面测试二进制） |
| `python3 tools/engine_gate.py` | errors=0 warnings=0 |
| `python3 tools/ui_gate.py` | errors=0 warnings=0（`app.slint=759`，未改 Slint） |
| `cargo test --workspace --offline` | 全部通过；`-- --list` 共 **524 项**可执行测试（Phase 4 为 509 项，Phase 5 新增共享层 15 项） |
| `cargo check -p xy-doctor --offline` | 通过 |
| 桌面测试 `(cd apps/reader-desktop && cargo test --offline cover_memory)` | 3.9 GiB 云主机编译测试二进制时被系统 OOM SIGKILL，**未执行到测试**；已通过 `cargo check --offline` 检查生产代码，桌面单测未验证 |

## 新增测试覆盖

- `xy-reader-render::bitmap_window::tests`（4 项）：
  - 窗口仅保留当前页原图与相邻 0.5× 缩略图、翻页释放旧原图、窗口外缩略图淘汰、过期 generation 丢弃；
  - 返回旧页时缩略图可作占位、原图补齐后移除同页缩略图；
  - 32 MiB/自定义预算下先淘汰缩略图而不淘汰当前原图，单页超容量不缓存，key/generation 不符拒绝；
  - `clear` 清空并递增 generation 使在途结果失效。
- `xy-reader-text::geometry_cache::tests`（3 项）：
  - 分页/滚动模式裁剪互斥，字体缓冲不重复计入估算；
  - current±1 三章窗口、相邻预排不改变当前章、切到新章淘汰窗口外、切书/切模式清空；
  - 16 MiB 软预算淘汰非当前章、当前章不因预算被淘汰。
- `xy-reader-local::txt_index_cache::tests`（3 项）：
  - 最多缓存 4 本并 LRU 淘汰最久未用；
  - 命中复用同一 `Arc<TxtBook>`，自定义规则不同或文件修改时间/长度变化会重开；
  - 重复打开返回共享 Arc，`clear` 清空。
- `xy-reader-text::text_layout::tests`（新增 2 项）：`geometry_window_trims_snapshot_by_mode_and_follows_scope`、`geometry_sync_rejects_mismatched_title_and_clear_keeps_current_frame`。
- `xy-reader-text::text_layout::geometry_tests`（新增 1 项）：`geometry_prelayout_reuses_neighbor_layout_and_rejects_outside_window`（相邻章预排写入 current±1 窗口、按签名复用布局与切换快照、窗口外预排拒绝）。
- `xy-reader-local::txt_range::tests`（2 项）：非流式解码文本区间边界与 BOM；UTF-8 流式大文件有/无 BOM 分段读取并与全文切片一致。
- `apps/reader-desktop::reader_memory::tests::thumbnail_placeholder_then_upgrade_full_page`（1 项，源码已通过 `cargo check --tests` 编译检查，桌面测试二进制受 3.9 GiB 环境 OOM 未运行）：翻回已访问相邻页先返回 0.5× 缩略占位，`upgrade_page` 后恢复原图尺寸/缓冲且其后直接命中原图。
- `apps/reader-desktop::bindings::shelf_covers::tests::version_key_includes_path_size_and_mtime`（1 项，源码已通过 `cargo check --tests` 编译检查，桌面测试二进制受 3.9 GiB 环境 OOM 未运行）：封面版本键包含基键/文件长度/mtime 且随元数据变化。
- `apps/reader-desktop::bindings::cover_memory::tests`（2 项，源码已通过 check/tests 编译检查但运行环境 OOM 未执行）：预算按解码图尺寸计数、Pending 保留并可转 Loading、清空归零；Pending/Missing 不计字节。

## 与 Phase 5 核查项的对照（未通过项不宣称达标）

| 核查项 | 现状 | 结论 |
|---|---|---|
| `PageCache ≤32 MiB` | 默认值已改 32 MiB，断言同步 | 已落地 |
| `StreamCache ≤16 MiB` | 默认值已改 16 MiB；滚动仍瓦片+预取 1 块 | 已落地（性能未重测） |
| 几何 ≤16 MiB 软上限 / 3 章窗口 / 模式互斥 | `GeometryCache` 组件/窗口/软上限/模式互斥单测；当前章几何已接入 `TextChapterLayout` 与桌面分页/滚动渲染桥；相邻章后台预排（仅已缓存网络章/本地 TXT，优先级下一章>上一章，current±1）与切章签名命中复用已接入 `LoadChapter`/`ReaderFeature`/桌面后台任务，切书/切模式/清缓存/离开阅读页清窗 | **已接入（真机命中耗时待复核）** |
| 分页位图窗口/缩略页/Arc 共享/generation | 共享组件与桌面分页原图窗口已接线；缩略图命中时先返回占位帧并由单次 Slint 定时器异步升级原图；`RenderedPage.rgba` 为 `Arc<Vec<u8>>` | **已落地（首次冷页同步渲染，无 GUI 时序未实测）** |
| 切章/切书/清缓存/切模式清理 | 桌面 `prepare_frame_memory` 按章节标题与模式清页/位图/滚动缓存；清缓存任务成功后清空；退出由对象释放 | 已落地 |
| 页图驻留副本 ≤2 / Shell 双缓冲 / 滚动视口缓冲复用 | 已改为 `Arc<Vec<u8>>`：桌面分页不再经 `PageCache` 二次缓存，位图窗口原图直接共享给显示帧（无图页零复制，含图页叠加时临时一份）；滚动视口复用 `scroll_buffer`（旧帧未释放时 `Arc::make_mut` 换新）；Slint 显示帧 + 缓存稳态 2 份，双缓冲为壳层可写视口缓冲 + Slint 显示帧；无 GUI 未实测像素/RSS | **部分验证（编译/逻辑通过，真机待复核）** |
| 封面 ≤8 MiB / 缩略图键含尺寸/mtime | 8 MiB LRU 组件已接入；后台探测返回文件长度/mtime，内存条目使用版本化键 `基键#cover:<len>:<mtime_ns>`，UI 线程仍不做读盘/stat | **已落地（桌面单测/真机待复核）** |
| 本地 TXT 区间索引 LRU ≤4 本 | `TxtIndexCache` 已接入 `LocalTxtFileSource`：小文件/非 UTF-8 复用缓存解码文本；UTF-8 流式大文件按章节区间 seek 读取（含 BOM 偏移），不再整文件解码 | **已落地（真机/性能待复核）** |
| 无几何/位图落盘 | 几何、位图、TXT 索引、封面内存缓存均不写盘 | 已满足 |
| p95 ≤ 基线 1.15× / 主线程 ≤16 ms | Linux headless 代理实测见下（`bench` P90 4.63ms≤30ms、`scroll_bench` scroll p90 0.020ms、>16.7ms=0、RSS 71.6MiB，StreamCache 上限 16MiB）；Windows/Android 真机与 GUI 帧时未测 | **部分验证（双端未验收）** |

## Linux headless 基准重跑（本轮补充，2026-12-29）

环境：Linux x86_64 云主机 3.9 GiB RAM、无显示、release、`StreamCache` 默认上限 16 MiB。

| 命令 | 结果 |
|---|---|
| `cargo run --release --offline -p xy-reader-render --example bench` | 1080×2400 单页 n=30：P50 **4.31ms**、P90 **4.63ms**、max 5.04ms，≤30ms 阈值 PASS（Linux 主机代理，不代表 K40/Windows 真机） |
| `cargo run --release --offline -p xy-reader-render --example scroll_bench -- --runs 15` | 5000/10000 字连续布局 p90 2.213ms / 4.223ms；视口切片 p90 0.0057ms / 0.0065ms；锚点 p90 0.00364ms / 0.00380ms；瓦片冷渲染 p90 8.506ms；scroll_sim 4521 步 tile_misses=144、单步 p90 **0.020ms**、max 1.382ms、>16.7ms=0；`cache_bytes=16128000`（16MiB 上限内，entries=7）；RSS/VmHWM **71.6MiB** |

## 未覆盖/边界

- 3.9 GiB 云主机尝试编译桌面测试二进制时 `rustc` 被 SIGKILL（OOM），因此桌面 `cover_memory`/`reader_memory` 等单测未运行；生产路径与测试代码仅验证 `cargo check --offline`/`cargo check --tests --offline`。
- 未做 Windows/Android 真机内存/RSS/帧时/主线程耗时实测；Linux headless `bench`/`scroll_bench` 已重跑（见上），仅作主机代理。
- 相邻章预排仅针对已缓存网络章或本地 TXT，不触发网络；切章命中签名复用未在 GUI 真机实测耗时。
- Phase 5 尚未满足退出条件，不关闭阶段；Phase 6/7 仍未开始。
