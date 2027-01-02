# XY-ADR-0025：视频播放与多格式媒体能力架构

| 项目 | 内容 |
|---|---|
| 编号 | XY-ADR-0025 |
| 日期 | 2027-01-02 |
| 状态 | 已接受（2027-01-02 按新文档体系建立方案文档；播放器引擎最终落地以 `XY-PLAN-040` Phase 0 Spike 为前置条件） |
| 决策者 | 项目负责人 |
| 关联文档 | `XY-PLAN-040`、`XY-ARCH-009`、`XY-ARCH-010`、`XY-ARCH-008`、`XY-ARCH-007`、`XY-SPEC-003`、`XY-SPEC-007`、`XY-DOC-000`、`XY-ADR-0022` |

## 背景

1. **现状缺口**：`XY-ARCH-009` 中「媒体播放/TTS/朗读」在 Linux/Windows/Android 均为 ⬜，并规定能力缺失时不显示播放按钮、保留内容模型与阅读进度；`XY-ARCH-010` 规定播放/下载/转码归平台岛；`XY-SPEC-007` 的 `subscription_articles` 已有 `content_type`、`media_url`、`cover_url`、`read_progress`，`XY-ARCH-008` 已有 `SubscriptionStage`（Route 17 / S7b）视频/漫画/音频/文章/图片内容舞台。现阶段缺少的是：播放器端口、媒体解析契约、桌面播放器实现和格式验收，而不是另起一套订阅系统。
2. **参考实现边界**：Legado with MD3 的「订阅视频」是 RSS 订阅源上的 `RssSource.type = 2` 轻量路径：列表规则与正文 `ruleContent` 复用 RSS 规则，`ruleContent` 返回单个播放地址后交给 `VideoPlay.openRssArticle` → ExoPlayer；它没有剧集、多线路、清晰度、字幕模型，不能直接当作星阅完整视频协议。
3. **用户目标**：星阅需要视频播放能力，支持多种常见格式，优先桌面端（Windows/Linux），并遵守架构、UI 架构、接口与文档规范；首期不把视频塞进阅读页排版链路，也不以 WebView2 作为主播放器。
4. **网络资料验证（摘要，详见 `XY-PLAN-040 §2`）**：
   - mpv 官方手册与 `include/mpv/client.h` 提供 `--http-header-fields`、`--cookies-file`、`--hwdec` 等选项；libmpv 推荐用 render API 嵌入自有 GUI，`wid` 原生窗口嵌入仅适用于 X11/Win32/macOS，且原生嵌入存在焦点和平台差异问题；
   - Slint 1.19.1 的 winit 后端支持 Windows、X11、Wayland，默认使用 FemtoVG/OpenGL；Slint 暴露出 raw window handle 与 borrowed OpenGL texture 相关 API，但 libmpv 渲染面与 Slint 场景的零拷贝/离屏合成仍需 Phase 0 Spike 实测；
   - FFmpeg 官方格式文档列出 HLS、DASH 等 demuxer；实际可播协议/编码仍取决于打包的 FFmpeg 配置，不能在文档中直接把 FFmpeg 理论格式表当成星阅已支持矩阵；
   - mpv 手册明确 `--http-proxy` 当前不用于 HTTPS URL，这与星阅现有全局 HTTP(S) 代理能力存在已知差异，必须列为 Spike 风险而不是假装已支持；
   - libmpv/FFmpeg 不是商业 DRM（Widevine/PlayReady/FairPlay）方案，首期不纳入。
5. 该决策会新增跨模型、规则解析、应用用例、平台播放器和 UI 舞台的长期边界，按 `XY-DOC-000` 更新职责属于需要 ADR 的跨模块决策。

## 备选方案

| 方案 | 说明 | 优点 | 缺点 |
|---|---|---|---|
| A 用 WebView2/HTML5 `<video>` 播放 | 在 Windows WebView2 中加载网页或 HTML5 播放器 | 实现看似最快，复用浏览器解码 | 仅 Windows 可用，Linux 不支持；HLS/DASH、请求头、Cookie、播放事件和错误控制弱；`XY-ADR-0017/0021` 已限定 WebView 为可选浏览器辅助边界，不能作为主播放器 |
| B 只调用系统外部播放器 | 解析地址后交给系统默认播放器或 mpv 可执行文件 | 改动最小，格式由外部播放器决定 | 无法保证页内播放、播放进度、错误回传、统一 UI 与跨平台体验；只能作为降级路径 |
| C 独立 mpv 进程/独立窗口 | 通过 IPC 启动 mpv，使用 `--wid` 或独立窗口承载 | 进程隔离、崩溃影响较小 | 窗口层级/焦点/全屏/缩放体验差；IPC 与生命周期复杂；仍需要在不同平台处理窗口嵌入；不利于统一 Slint 控件覆盖 |
| D 平台层嵌入 libmpv + FFmpeg（采用） | `xy-reader-model` 定义播放端口，`xy-reader-platform::media` 封装 libmpv/FFmpeg；桌面 Slint 负责舞台与控件 | 格式覆盖广；请求头/Cookie/代理可传给播放内核；可做页内播放、事件、进度和统一降级；符合平台岛边界 | 需要验证 Slint/winit/femtovg 与 libmpv 渲染面集成；打包体积、FFmpeg 构建、许可证与 Windows/Linux 真机验证成本较高；HTTPS 代理存在已知限制 |
| E 平台原生 Media Foundation / 其他播放器 | Windows 用 Media Foundation，Linux 另选 GStreamer 等 | 贴近系统 | 两端两套代码和格式矩阵，HLS/DASH/字幕/网络头支持不一致；首期维护成本更高 |

## 决策

采用方案 D，并保留方案 B 作为无播放能力或格式不支持时的明确降级路径。

1. **媒体域与现有订阅/UI 复用**：
   - 视频属于独立媒体域，不进入阅读页 `Parley` 排版链路；
   - 首期复用 `XY-ARCH-008` 的 `SubscriptionStage`（Route 17 / S7b）内容舞台，在其中实现真实 `VideoStage`，不新增一级导航，不改 `ReaderPage`；
   - 共享 Model 只定义媒体语义、值对象、错误与 `MediaPlaybackPort`；App 负责播放会话/进度/重试；规则与网络引擎负责 `MediaResolver`；平台层负责播放器实现；壳层只做投影和装配。

2. **桌面播放器引擎**：
   - 首期以 **libmpv + FFmpeg** 作为 Windows/Linux 桌面候选主引擎，先做 `XY-PLAN-040` Phase 0 Spike；
   - 优先评估 **render API**（OpenGL 上下文/离屏纹理合成）；`wid` 原生窗口嵌入只在 X11/Win32 作为备选，Wayland 不能依赖 `wid`；
   - 若 Slint 1.19.1 + winit + femtovg 的渲染面集成在 Linux/Windows 任一端无法稳定通过，回退为外部播放器或重新评估引擎，不得用 WebView 冒充完成；
   - `xy-reader-platform` 是唯一允许平台 `cfg` 的共享层，播放器适配不得把 libmpv/FFmpeg 类型泄漏到 `xy-reader-app`/Model/Slint 组件。

3. **格式与能力范围**：
   - P0：HTTP(S) 顺序 MP4/M4V（H.264 + AAC）、本地 MP4、HLS 明文（TS/fMP4）；
   - P1：DASH 清流（MPD，无 DRM）、WebM（VP8/VP9 + Opus）、MKV、HTTP FLV、外挂/内置字幕（SRT/VTT/ASS）、多音轨、倍速；HLS AES-128 在 Spike/夹具验证通过后再标为支持；
   - P2：HLS/DASH 直播、RTSP/RTMP、画中画、后台播放、离线下载、视频书源多集/多线路；
   - 不做：Widevine/PlayReady/FairPlay 等商业 DRM、商业平台解密、BT/磁力、仅 WebView 可播的受保护页面；
   - 格式支持以「打包的 FFmpeg 能力 + 星阅夹具/真机验收矩阵」为准，未验收格式只能标规划/未验，不得声称已支持。

4. **订阅视频源与解析协议**：
   - 首期做「订阅视频」轻量路径：订阅源声明视频类型，复用现有 RSS 列表规则、`ruleContent`、Cookie/请求头和登录检查；
   - 补齐当前缺失的 `enclosure`/Media RSS（`media:content`、`media:group`、`media:thumbnail`、时长）映射；
   - `ruleContent` 支持两种输出：纯播放 URL 字符串（兼容 MD3 风格）和 `xingyue.media` v1 JSON（变体、MIME、字幕、时长、非敏感请求头）；
   - 解析后统一归一化为 `MediaDescriptor`，处理相对地址、协议相对地址、HTML 实体、重定向、协议探测和失败刷新；远程源只允许 `http`/`https`，禁止远程规则读取本地 `file://`；
   - Cookie、Authorization 等敏感信息只在运行时传递，不落库、不进备份/日志；`ruleContent` 的 JSON 不持久化敏感头；
   - 视频书源（多集/多线路/字幕）作为后续独立模型，不复用 RSS 文章表硬塞剧集结构。

5. **播放契约与进度**：
   - `MediaDescriptor` 至少包含：标题、海报、时长、变体列表（URL、协议、MIME、标签、清晰度）、字幕列表、非敏感请求头、刷新上下文标识；
   - `MediaPlaybackPort` 只暴露语义操作与事件：打开、播放/暂停、跳转、倍速、音量、停止、轨道列表、错误、进度；不携带 HWND/Slint 对象；
   - 首期复用 `subscription_articles.media_url`、`content_type`、`cover_url`、`read_progress`（视频以毫秒计），需要多变体/字幕元数据时再评估 `media_metadata_json` 或独立媒体表；
   - 进度与文字阅读进度分语义；暂停、跳转、退出、播放结束和节流 tick 时保存；
   - 错误统一映射为 `UnsupportedFormat`、`ResolveFailed`、`NetworkFailed`、`Timeout`、`Forbidden`、`Expired`、`NotFound`、`DecodeFailed`、`Cancelled` 等。

6. **代理、网络与安全约束**：
   - 现有全局代理设置要与播放器网络请求对齐，但 mpv 手册注明 `--http-proxy` 当前不用于 HTTPS URL；Phase 0 必须实测 HTTP/HTTPS 代理对主清单、分片和密钥请求的实际效果；
   - 若 HTTPS 代理无法满足，方案必须明确降级/限制范围或在 Spike 后重新选型，不得宣称已支持全局代理；
   - 不禁用 TLS 证书校验；日志对 `token`、`sign`、`expires`、`key`、`Cookie`、`Authorization` 脱敏；媒体请求头按播放会话隔离，不使用全局默认可变头；
   - 无播放能力或格式不支持时隐藏/禁用播放入口并明确提示，不能空白或崩溃。

7. **平台范围**：
   - 第一版以 Windows/Linux 桌面为主，Android 后续用 Media3/ExoPlayer 实现同一 `MediaPlaybackPort`；新基线 Android 壳当前不因本 ADR 被宣称已支持；
   - `XY-ARCH-009` 能力矩阵在实施前保持「媒体播放/TTS/朗读 ⬜」，实施并验证后再按平台更新，不得提前标 ✅。

8. **文档与实施**：
   - 新增 `XY-PLAN-040` 作为实施方案，含网络资料验证、协议/数据目标契约、阶段、夹具与验收；
   - 本 ADR 阶段不提前改写 `XY-SPEC-003`/`XY-SPEC-007` 的现行接口；实际新增接口、快照字段或 schema 时按 `XY-DOC-000` 同步规范并补实现记录与证据；
   - 实施完成后按 `XY-DOC-000` 更新 `XY-ARCH-009`、`XY-ARCH-010`、`XY-ARCH-008`、`XY-SPEC-003`、`XY-SPEC-007` 等对应章节，并新增 `XY-IMPL-*`。

## 理由

1. **格式覆盖与桌面跨平台**：libmpv/FFmpeg 是成熟的开源媒体播放组合，官方文档支持自定义 HTTP 头、Cookie 文件、硬件解码及 HLS/DASH demuxer；相比 WebView/系统原生方案，更适合作为 Windows/Linux 桌面统一内核。
2. **与星阅现有架构兼容**：`XY-ARCH-009` 已规定媒体播放归平台岛、缺失时降级；`XY-ARCH-010` 已将播放/下载/转码划归平台；`XY-ARCH-008` 已有 `SubscriptionStage`；`XY-SPEC-007` 已有媒体字段。方案不需要重做订阅/阅读主链路。
3. **轻量订阅视频先行**：MD3 的 RSS 视频路径证明「源类型 + 列表规则 + `ruleContent` 单 URL + 播放器」可以较低成本支持单条视频文章；星阅在此基础上增加结构化 `MediaDescriptor` 与多格式验收，既兼容简单源，也为后续多线路/剧集留出边界。
4. **风险显式化**：网络资料显示真正的难点不在「能不能播 MP4」，而在 GUI 渲染面嵌入、HTTPS 代理、HLS/DASH 分片/密钥请求头、FFmpeg 打包与许可证、硬件解码兼容性；把这些放入 Phase 0 Spike 和验收矩阵，避免先写大量业务代码后才发现平台不可行。
5. **不选 WebView/外部播放器为主方案**：WebView2 仅 Windows 且不符合 `XY-ADR-0017/0021` 的受控边界；外部播放器无法提供页内控制、进度和统一错误体验，但适合作为降级。

## 后果

- **正向**：视频能力有清晰的 Model/App/Platform/UI 边界；订阅视频可复用现有数据和页面；播放器格式可扩展；能力缺失与格式失败有明确降级；后续 Android 可复用同一端口契约。
- **成本**：需要引入 libmpv/FFmpeg 依赖与打包、渲染面集成、平台适配代码和跨平台测试；需要新增媒体解析、错误处理、进度语义和证据；Windows/Linux 真机验证周期较长。
- **风险与约束**：
  - Slint/winit/femtovg 与 libmpv 渲染面集成是首要技术风险，未通过 Spike 前不得承诺页内播放；
  - mpv `--http-proxy` 对 HTTPS 的已知限制可能影响现有代理设置；
  - `--http-header-fields`/Cookie 对 HLS 密钥、分片、重定向的完整传递需要逐项验证；
  - FFmpeg 构建的编解码器、许可证与 Windows DLL 打包需在实施前确认；
  - 硬件解码默认不开启且驱动差异大，必须可回退软件解码；
  - 当前无代码实现，`XY-ARCH-009` 的媒体播放状态仍为 ⬜。
- **后续行动**：按 `XY-PLAN-040` Phase 0 先做 libmpv/FFmpeg 渲染面与协议 Spike；通过后依次完成模型契约、订阅视频解析、桌面舞台、格式加固与真机验收；每阶段按 `XY-DOC-000` 回写规范、索引和实现记录。

## 网络资料依据

- mpv 手册（选项、`--http-header-fields`、`--cookies-file`、`--hwdec`、`--http-proxy`、`--wid` 等）：https://mpv.io/manual/master/
- mpv 选项源码文档：https://github.com/mpv-player/mpv/blob/master/DOCS/man/options.rst
- libmpv 客户端 API（render API 建议、`wid` 平台范围）：https://github.com/mpv-player/mpv/blob/master/include/mpv/client.h
- libmpv 嵌入示例说明（原生窗口嵌入与 render API 差异）：https://github.com/mpv-player/mpv-examples/blob/master/libmpv/README.md
- mpv 视频输出驱动说明：https://github.com/mpv-player/mpv/blob/master/DOCS/man/vo.rst
- FFmpeg 格式文档：https://ffmpeg.org/ffmpeg-formats.html
- Slint Winit 后端：https://slint.dev/latest/docs/slint/guide/backends-and-renderers/backend_winit/
- Slint 1.19.1 API/特性：https://docs.rs/slint/1.19.1/slint/docs/cargo_features/index.html
- Slint 窗口句柄与 OpenGL 纹理相关 API：https://slint.dev/snapshots/master/docs/rust/slint/
- mpv HTTPS 代理限制讨论（辅助证据，仍以当前 mpv 手册与 Spike 实测为准）：https://github.com/mpv-player/mpv/issues/7519

## 修订记录

| 日期 | 说明 |
|---|---|
| 2027-01-02 | 初版：明确视频媒体域、订阅视频复用、libmpv/FFmpeg 候选引擎、格式分层、平台边界与 Phase 0 Spike 前置条件；关联 `XY-PLAN-040`。 |
| 2027-01-02 | 决策 5 的进度口径（`read_progress` 百分比 + `media_progress` 毫秒）、解析器归属、平台媒体联网边界与 UI 组件落位由 `XY-ADR-0026` 补充修订；本文正文不改写。 |
