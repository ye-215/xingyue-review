# XY-PLAN-023 Wave 1–4 实施与验证记录（2026-12-29）

> 环境：Linux x86_64 云主机；桌面单测二进制因内存受限未链接运行，仅完成 `cargo check --offline --tests` 编译校验；未做 Windows 真机复验、release 构建与全量 `cargo test`。状态统一为“已实现·待真机复核”，不宣称关闭。

## 实现清单

### Wave 1（WIN-007 异步导入收尾）
- `ImportBookSources` 支持 Clone；`BookSourceFeature` 增 `import_task()` / `apply_import_result()`；`RequestGenerations` 增独立 `source_import` 代次；`AppState` 增 `source_import_busy/status/selected_file`。
- 新增纯展示组件 `ui/components/SourceImportDialog.slint`：忙态禁用输入/选文件/开始，显示已选文件名与“拖拽文件暂未支持”注记。
- `bindings/source_import.rs`：后台 `run_import_job`（文件/路径/http(s) 读取→解析→写入），输入解析支持粘贴 JSON、本地路径/`file://`、`http(s)` URL（15s/10MiB，注入共享 `ProxyHandle`），独立选文件回调复用平台选择器；旧结果按代次丢弃。
- 本地 TXT 导入页“选择文件”复用平台选择器；`source.rs` 导入回调由 `start_source_import` 承接。

### Wave 2（CHAIN-02 详情/发现/订阅封面）
- 新增 `ui/components/CoverArt.slint`（纸墨文字占位 + `cover-image.width>0` 叠加图片）并接入列表行/网格卡、`DiscoverPanels.slint`、`ExploreBooksPage.slint`。
- 发现：`ExploreBookItem` 增 `cover-url/cover-image`；新增 `bindings/explore_cover.rs` 做书单项封面投影与路由可见时 Pending 调度。
- 详情：`BookDetailPage.slint` 主卡改左 104×139 `CoverArt`；`SearchUi` 增 `detail-cover-url/cover-image`，`book_detail.rs` 在加载详情/打开详情时投影并调度 Pending。
- 订阅：`SubscriptionPanels.slint` 资源项与 `SubscriptionRoutes.slint`/`SubscriptionUi` 增订阅详情封面字段；`bindings/subscription.rs` 列表/详情投影并刷新封面展示面。
- 共享失效：拆出 `bindings/cover_surface.rs`（Pending 调度/完成回填/刷新展示面/内存失效），`cover_image` 内存缓存上限 128 条且淘汰时保留磁盘缓存；`clear_cache_async` 清理 `CacheKind::Image` 时同步失效内存封面。

### Wave 3（CHAIN-03 完整文件工具）
- `crates/xy-reader-platform/src/files.rs` 新 API：`FileDialogFilter/Options`、`FileToolError`、`pick_files/pick_single_file/pick_save_path/pick_directory/read_binary_limited/write_atomic`，保留 `pick_text_file/read_text_limited/decode_text/MAX_TEXT_FILE_BYTES` 兼容入口。
- `files_dialogs.rs`：Windows PowerShell STA（多选/保存/目录）、macOS osascript、Linux zenity；Android 返回 `Unsupported("Android 文件选择器（SAF）尚未接入...")`。拖拽本轮仅保留“暂未支持”注记，Spike 结论见 `docs/plan/spike-reports/S-DnD-07.md`；SAF 契约见 `docs/design/XY-ARCH-012_平台文件端口与Android_SAF契约_v1.0.md`。
- `files/files_tests.rs`：受限二进制读取/缺失与目录错误、受限文本读取与 BOM/编码错误、原子写替换与临时文件清理。

### Wave 4（CHAIN-04 代理设置 UI 与共享全局代理）
- 模型 `xy-reader-model::settings::network_settings`：`ProxyMode {System, Direct, Manual}`、`NetworkSettings {version, proxy_mode, manual_proxy_url}`、`validated()`、JSON 读写、`summary_text()`；手写 `normalize_http_proxy_url`（仅 http/https、显式合法端口、禁 userinfo/路径/查询/片段、IPv6 方括号、≤2048），System/Direct 清空遗留 URL。
- 存储：`SettingsRepository` 增 `load_network_settings/save_network_settings` 默认实现；`DefaultSettingsRepository` 使用 `network.settings` 键与 `app_settings` 表，损坏返回错误不覆盖。
- 应用层：新增 `LoadNetworkSettings`/`SaveNetworkSettings` usecase 与 `NetworkSettingsFeature`（加载/保存、安全中文错误、成功消息“网络代理设置已保存”），`ReaderSliceHost` 增 `network_settings()/network_settings_mut()`。
- 网络 `xy-reader-net::proxy`：`ProxyPolicy {System, Direct, Manual(String)}`、`ProxyHandle`（RwLock + AtomicU64 generation，Manual 非法时清洗回退 System 防凭据泄漏）、`ProxyPolicy::from_settings`；`NetClient` 新增 `new_with_proxy/new_with_cookies_and_proxy/proxy_handle`，默认 client + 按 generation 复用的 ProxiedCache（上限 8）；请求级合法 http(s) 代理优先，socks/非法选项回退全局策略；Direct `.no_proxy()`，Manual 使用显式代理。
- 装配：新增 `composition/network_bootstrap.rs::initial_proxy_handle`，启动读取持久化设置并注入桌面壳全部生产 fetcher（封面、源发现、词典、订阅、字体下载、书源导入）；`OpenSliceResult` 为含 `ProxyHandle` 的四元组。
- UI：新增 `ui/components/NetworkSettingsCard.slint`（模式三选/手动 URL/说明/摘要/消息/错误/保存/重新读取），维护页嵌入并通过 `bindings/network_settings.rs` 绑定；保存成功后立即更新共享 `ProxyHandle`。拆分 `CacheKindRow.slint` 解递归依赖；`app.slint` 保持 759 行。

### Wave 5 与 CHAIN-05（未实施）
- Wave 5A（multipart）、5B（zstd）、5C（socks）、5D（WebView/JS 挑战）均未改 `Cargo.lock`、未新增依赖；保持显式 Unsupported/降级口径，待用户另行批准依赖与 ADR/Spike。`docs/plan/spike-reports/S-WV-01.md` 记录首轮评估建议。
- CHAIN-05 后置独立阶段，未修改排版核心、分页/页帧/缓存键与渲染层。

## 命令与结果

| 检查 | 命令 | 结果 |
|---|---|---|
| 网络/商店/应用编译 | `cargo check -p xy-reader-net -p xy-reader-store -p xy-reader-app --offline --tests` | 通过（仅有既有测试 `a_source_ready.rs` unused import 警告） |
| 网络+平台测试 | `cargo test -p xy-reader-net -p xy-reader-platform --offline` | 全部通过（含 `proxy_settings` 4/4、`files_tests` 3/3 及各既有网络/平台测试） |
| 模型网络设置 | `cargo test -p xy-reader-model --offline network_settings` | 3/3 通过 |
| 商店网络设置 | `cargo test -p xy-reader-store --offline network_settings_roundtrip` | 1/1 通过 |
| 桌面壳编译 | `cd apps/reader-desktop && cargo check --offline --tests` | 通过（仅既有 `fonts_live_tests.rs` unused `super::*` 警告） |
| 格式 | 根 `cargo fmt --all --check`；桌面 `cargo fmt --check` | 通过 |
| UI 门禁 | `python3 tools/ui_gate.py` | `app.slint=759 行；errors=0 warnings=0` |
| 引擎门禁 | `python3 tools/engine_gate.py` | v1.6 members=15 target_crates=11/11；`errors=0 warnings=0` |
| 空白/依赖/迁移 | `git diff --check`；`git diff --name-only Cargo.lock`；迁移目录 | 有缓存改动时复验通过；`Cargo.lock` 无 diff；迁移止于 `0011` |
| 行数门禁 | `wc -l` | `bootstrap.rs=748`（基线）、`source_import.rs=394`、`shelf_covers.rs`/`cover_surface.rs`/`network_settings.rs`/`proxy.rs` 均 ≤400；`app.slint=759≤760` |

## 未执行/待复核
- Windows release 构建与真机逐项截图/日志（Wave 1 文件/URL 导入与忙态、Wave 2 三处封面、Wave 3 原生对话框、Wave 4 代理切换与维护页卡片）。
- 桌面单测可执行二进制（链接受本机内存限制）；全量 `cargo test`。
- Android SAF 真机/壳实现（本轮仅端口错误边界与契约文档）。


## Wave 5 Step 0 追加（2026-12-29）
- 5A：语料/API 扫描无 FormData/multipart 命中，按方案分支不实施、不列为缺口（详见 `wave5_step0.md`）。
- 5B：新增 `content_encoding.rs` 守卫；`cargo test -p xy-reader-net --offline --lib content_encoding` 1/1；`cargo test -p xy-reader-net --offline --test content_encoding` 2/2。
- 5C：维持 socks 显式 Unsupported + 回退全局代理，不改依赖。
- 5D：Challenge 中文文案更新；`cargo test -p xy-reader-model --offline challenge_and_rate_limited` 通过。
- `Cargo.lock` 仍无 diff；未新增依赖。
