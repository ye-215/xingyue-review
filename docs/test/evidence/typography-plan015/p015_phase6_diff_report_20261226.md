# XY-PLAN-015 Phase 6 实现差异与验收说明（2026-12-26）

- 范围：设置 UI 接线、字体按需下载/校验/导入/删除、繁简与字距/行距/段距接线、性能收口与工程门禁。
- 基线：Phase 5 提交 `1abf382`；主工作区含并行 UI/壳层 WIP，本阶段不改动并保留 WIP 文件，提交按阶段隔离处理。

## 一、字体与网络/平台后端

| 模块 | 变更 | 说明 |
|---|---|---|
| `xy-reader-net` | `NetResponse.raw_bytes: Vec<u8>` 保存原始响应字节；`client.rs` 填充；`Cargo.toml` reqwest 特性由 `rustls-tls` 改为 `rustls-tls-native-roots`；`tests/behavior.rs` 增加二进制/截断原始字节断言 | 字体文件按字节校验 SHA-256，不经过文本解码；使用系统 CA 解决真实下载 `UnknownIssuer`（运行环境经 volcengine 代理根证书），不影响书源网络行为 |
| `xy-reader-platform` | `FontManager::record_failure`、`install_builtin_bytes`、`validate_builtin_bytes`/`write_builtin_files`；`tests/fonts.rs` 新增 2 项测试 | 校验大小/SHA-256/空许可证、`.part` 原子写入、写 OFL、更新 `fonts.json`、失败可重试且内存失败状态不落盘，成功清除失败状态 |
| `xy-reader-model` | 行距/段距/缩进范围与默认值：`MIN_LINE_HEIGHT=1.0`、`MAX_LINE_HEIGHT=3.0`、`MAX_PARAGRAPH_SPACING_EM=3.0`、`DEFAULT_PARAGRAPH_SPACING_EM=0.5`（默认行距 1.6）；`LayoutSpec::default()` 保持 0.8 兼容旧布局 | 设置值收敛到 UI 可控范围，不静默改变旧 `LayoutSpec` 默认 |
| `xy-reader-app` | `toggle_first_line_indent()` 三档循环（不缩进→1字→2字→不缩进），移除未用常量；新增 `examples/script_bench.rs` 性能基准 | 首行缩进三档落地，旧测试同步 |
| `apps/reader-slice` 字体组合 | 重写 `composition/font_provider.rs` 为字体管理端口（打开/系统默认就绪/目录/官方规格/下载/失败记录/导入/删除/激活/字体栈），`bootstrap.rs` 返回 `(ReaderSliceHost, Arc<TextChapterLayout>, Arc<RegistryFontProvider>)`；新增 `composition/font_picker.rs`（Windows PowerShell / macOS osascript / Linux zenity→kdialog；Android SAF 返回明确未接入错误） | 平台类型在组合根重导出，binder 不直引 `xy_reader_platform`，满足 UI 门禁；导入仅本地不上传、不做授权弹窗 |
| `apps/reader-slice` 字体 UI 绑定 | `bindings/font_catalog.rs` 改动态投影（provider 目录 + 进度 + `can_delete`，无 provider 回退官方规格）；新增冻结文件 `bindings/fonts.rs`：后台线程下载（主 URL+镜像+OFL，≤64 MiB）、后台导入（`.ttf/.otf` ≤50 MiB）、同步删除（当前字体回退系统默认）、主线程 80ms 事件轮询刷新与恢复；`app_state.rs`/`main.rs`/`bindings/mod.rs` 接线；`ui/font_catalog.slint` 扩展字段，字体底部弹层组件接入 `ReaderFontSettings/ReaderFontDetail/ReaderScriptSettings` | 下载/导入/校验不阻塞 UI；失败提示与重试；删除当前字体先回退；字体状态/进度落到真实 provider；进度目前只有 0%/100%（阻塞 fetch 未做流式，登记边界） |

## 二、设置 UI 与 Slint 接线

| 模块 | 变更 | 说明 |
|---|---|---|
| `bindings/settings.rs` | 投影行距/段距/缩进文本与滑块步进（字距 0–0.5em 步 0.1em、行距 1.0–3.0 步 0.05、段距 0–3.0em 步 0.1em）、繁简模式/转换开关；新增 `on_set_letter_spacing`/`on_set_line_height`/`on_set_paragraph_spacing`/`on_set_script_mode`/`on_toggle_script_convert` 回调；`commit_settings` 同步字体目录；保留旧循环回调兼容 | 全部在 `ReaderUi` 全局注册；值变更写设置模型并触发排版/页图缓存失效 |
| `ui/page_ui.slint`、`ui/app.slint`、`ui/pages/ReaderPage.slint` | `ReaderUi` 增加字体选择/字距/行距/段距/繁简属性与 `set-*`/`select-font`/`download-font`/`import-font`/`delete-font` 回调并逐层转发；`ReaderLetterSpacingRow` 泛化为 `ReaderSliderRow`；重置按钮不再本地改字体/繁简/字距；底部说明更新为真实能力口径 | 遵守最新纸墨原型与 UI 规范；整页设置子页重构仍属后续 UI 切片（`XY-IMPL-043 §4` 已登记） |
| `ui/components/ReaderFontSettings.slint`、`ReaderFontDetail.slint`、`ReaderScriptSettings.slint`、`ui/font_catalog.slint` | 字体行展示状态/进度/操作文案；详情支持删除与已下载预览说明；繁简组件输入回调接通；字体目录模型扩逻辑 ID/下载/状态/操作/进度/可删除 | 复用 `theme.slint` token；UI 文件同时含并行 WIP，隔离提交时仅纳入本阶段接线 hunk |
| `ui/pages/ReaderPage.slint` 等 WIP 修复 | 并行会话修复了 Slint 不支持位运算的解析错误（`ReaderSourceOptionSheet.slint`/`switch-menu-options`），本阶段未修改 WIP 逻辑 | slice 重新可编译/测试 |

## 三、性能收口

| 项 | 修复/结果 | 证据 |
|---|---|---|
| 章节排版 95× 退化 | 根因：`parley_line.rs::identify_run_font` 每个字形 run 对整份字体字节做切片内容比较（11MB 字体每次约 1ms），并按内容重复 SHA-256；修复：`build_engine_fonts` 记录注册 `Blob::id()`（`EngineFontIds`），按 O(1) Blob ID 映射字体槽位，异常字体按 Blob ID 去重缓存哈希 | `typography_bench` 新旧对照 `RATIO=0.785 ≤ 1.15`，`NEW p50=1.169ms`；见 `p015_phase6_perf_20261226.txt` |
| 当前页渲染 | `xy-render` 固定基准 `P50=4.87ms / P90=6.05ms`（阈值 30ms） | `p015_phase6_perf_20261226.txt` |
| 繁简转换 | 3080 字 `s2t p50=0.291ms / t2s p50=0.275ms`；缓存命中均值 `0.140µs` | 同上 |
| 翻页 | slice 真实桥：缓存命中 `p50=1.06ms / p90=1.24ms`（4 页 1080×2400, 3050 cells/页）；冷页首次渲染 p50 35.30ms（高密度基准页，单页字形约为固定渲染基准 7 倍） | 同上 |
| 选区拖动 | 真实几何命中 + 选区文本/包围盒 `p50=18.7µs / p90=33.4µs` | 同上 |
| 缓存/内存 | 页图缓存 40 MiB；繁简缓存 32 条/40 万字符；无全局布局缓存表；峰值 RSS：typography 57.0 MiB、script 4.6 MiB、slice 基准 142.7 MiB | `p015_phase6_checks_20261226.txt` |
| Android check | 10 个核心 crate `aarch64-linux-android` check rc=0（复用本机 NDK r30 + sysroot/libclang 环境） | `p015_phase6_android_check_20261226.txt` |

## 四、退出检查对照

- 字体选择顺序/状态/预览/下载/重试/详情/删除：生产 provider 数据投影与后台任务已接线；真实下载三款字体与 license 成功并校验安装/重开；删除当前字体回退系统默认；导入本地校验/写入/删除单测通过。Android SAF 文件选择器未接入（明确错误提示，留 Android 壳阶段）；下载进度 0/100% 非流式（边界）。
- 繁简设置默认简体+关闭；`t2s`/`s2t` 正确并接入设置持久化/排版前转换/进度映射（Phase 3 与 Phase 6 测试）；恢复默认重置字体/繁简。
- 字距 0–0.5em 默认 0，滑块与行距/段距/首行缩进均接真实排版。
- 失败不落盘并显示重试、删除当前字体回退、后台线程不阻塞 UI 主线程。
- 性能：可对照项均达标/无劣化；新增项记录真实基线缺失与绝对实测。缓存容量/内存峰值已记录；Android check 通过；schema v11 不变；三款字体不入资产/发行二进制。
- 门禁：`ui_gate` 0 errors/0 warnings；`engine_gate` v1.3 22 members 0/0；根 workspace 105 目标 477 passed；store compat 30 passed；slice 22 passed（+2 ignored：live network 与 perf bench，另行运行均 passed）；`xy-local` 15 passed；触碰 Rust 文件 rustfmt 通过。

## 五、尚未完成 / 边界（留 Phase 7/8 或后续）

- 无显示环境，未做桌面/真机人工 UI 验收（字体弹层视觉、下载进度体感、拖动、繁简/字距交互、复制/查词/目录/退出恢复）及 UI 截图；留 Phase 8 验收。
- Android SAF 导入字体未实现；桌面 Linux 文件选择依赖 zenity/kdialog（环境未验证安装）；字体下载进度未流式，只有 0%/100%。
- 设置整页子页重构未实施（已登记 `XY-IMPL-043 §4` 后续 UI 切片）；并行 UI WIP 产生 `AppTopBar`/`ReaderPage` 等 Slint release 构建告警，本阶段未修改其逻辑。
- 安装器/Android APK 未构建，仅以 release 二进制 63,980,840 B 与资产清单核对三款字体未入包。
- `XY-SPEC-002 v0.3`、总索引/README、文档最终收口与旧路径删除留 Phase 8；Phase 7 滚动模式未开始。