# XY-PLAN-040：视频播放与多格式媒体能力实施方案 v1.1

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-040 |
| 版本 | v1.1 |
| 日期 | 2027-01-02（按 `XY-ADR-0026` 修订进度语义与媒体边界） |
| 状态 | 方案已制定（待 Phase 0 Spike 与实施） |
| 层级 | L3 执行方案（仅约束本次任务，不替代现行规范；实施完成后按 `XY-DOC-000` 归档） |
| 关联规范/决策 | `XY-ADR-0025`、`XY-ADR-0026`、`XY-ADR-0022`、`XY-DOC-000 v1.0`、`XY-ARCH-007 v2.2`、`XY-ARCH-008 v1.2`、`XY-ARCH-009 v1.5`、`XY-ARCH-010 v1.3`、`XY-SPEC-003 v2.3`、`XY-SPEC-007 v2.2`、`XY-ENG-001 v2.1`、`XY-ENG-002 v2.3` |
| 基线 | 分支 `task/adr0020-search-session-20261231`，HEAD `6f37947` |
| 作用范围 | 视频媒体领域模型/端口、订阅视频解析、桌面 libmpv/FFmpeg 适配、`SubscriptionStage` 视频舞台、格式验收与文档同步 |
| 不包含 | 视频书源多集/多线路首期实现、Android 生产壳同步、WebView 主播放器、DRM、商业平台解密、BT/磁力、下载/离线缓存、画中画/后台播放 |

---

## 1. 背景与现状

### 1.1 现有实现事实

| 项 | 当前事实 | 影响 |
|---|---|---|
| 平台能力 | `XY-ARCH-009` 中「媒体播放/TTS/朗读」为 ⬜；规定能力缺失时不显示播放按钮、保留内容模型与阅读进度 | 需要播放器端口、平台能力和降级路径，不能只加一个 UI 按钮 |
| 模块边界 | `XY-ARCH-010` 规定媒体播放/下载/转码属于平台岛；无能力时降级为占位/外部打开 | 播放器实现不得进入 Core/Feature/Slint |
| 订阅数据 | `XY-SPEC-007` 的 `subscription_articles` 已有 `content_type`、`media_url`、`cover_url`、`read_progress`（0–100 百分比）；`feed_read_records` 保留阅读历史；`XY-ADR-0026` 规划新增 `media_progress` 表保存毫秒级位置 | RSS 视频复用现有条目字段；媒体播放实施阶段需按计划追加 `0012_create_media_progress` 迁移与备份/仓储测试（当前 schema 仍 v11） |
| 订阅抓取 | `XY-ARCH-009` 记录 RSS/Atom/RDF 抓取已接，但 `enclosure`/`media:*` 尚未映射（`cover_url`/`media_url=None`），媒体条目仅展示文字说明 | 需要补齐标准媒体字段映射，才能让普通视频 RSS 直接产出 `media_url` |
| UI 舞台 | `XY-ARCH-008` 已有 `SubscriptionStage`（Route 17 / S7b），按 `SubscriptionKind` 分发视频/漫画/音频/文章/图片舞台 | 视频直接复用 `SubscriptionStage`，不新增一级导航或改动阅读页 |
| 目录与依赖 | `XY-ARCH-007 v2.2` 规定 `xy-reader-model` 零内部依赖、`xy-reader-app` 默认只依赖 model、`xy-reader-platform` 是唯一允许平台 `cfg` 的共享层 | 播放器适配放平台层，App 只消费端口，壳层只做装配/投影 |
| 规则/网络引擎 | `xy-reader-rule/js/net/source` 已承担规则、JS、网络、书源/订阅解析 | 视频解析复用其 HTTP、CookieJar、规则执行与错误语义，不另起网络栈 |

### 1.2 参考实现边界

Legado with MD3 的订阅视频是轻量路径：`RssSource.type = 2`，复用 RSS 列表规则和 `ruleContent`，`ruleContent` 返回播放地址后交给 `VideoPlay.openRssArticle` → ExoPlayer。其默认 RSS 解析器只把 `enclosure` 中的图片作为封面，视频 `enclosure` 不会自动成为播放地址；RSS 视频也没有剧集、多线路和清晰度模型。星阅只借鉴其「订阅源类型 + 规则解析 + 独立播放会话」思路，不照搬 Android/ExoPlayer 实现。

### 1.3 用户目标与约束

- 支持多种常见视频格式与协议，优先 Windows/Linux 桌面；
- 复用现有订阅/规则/内容舞台，遵守 `XY-ARCH-007/008/009/010`、`XY-DOC-000` 与门禁；
- 不用 WebView2 作为主播放器；
- 本阶段只建立文档，不修改业务代码；后续实施按「先文档、后实现、再验证、最后回写」执行。

### 1.4 文档建立建议（按新文档体系）

按 `XY-DOC-000` 的 L0–L5 分层，本阶段建议：

1. **新增 L2 ADR**：记录「为什么采用媒体域 + 平台播放器端口 + libmpv/FFmpeg 候选引擎」及备选方案、边界与风险（本文关联 `XY-ADR-0025`）；
2. **新增 L3 执行方案**：记录网络资料验证、目标契约、阶段、夹具、验收和文档同步清单（本文件）；
3. **更新 L0/L2 索引**：`00-项目文档总索引.md` 与 `XY-ADR-0000` 登记新 ADR/计划；
4. **暂不改写 L1 现行规范**：`XY-ARCH-009` 的能力矩阵在实施前保持 ⬜；`XY-SPEC-003/007` 在接口/schema 真正落地时再同步；避免把目标契约提前写成现行接口；
5. **实施完成后**：补 `XY-IMPL-*`、证据目录，并回写对应 `XY-ARCH/SPEC/ENG` 现行规范；门禁以 `doc_gate` 为主，涉及依赖/UI 时同步 `engine_gate`/`ui_gate`。

---

## 2. 网络资料验证与可行性结论

> 验证日期：2027-01-02。结论是「有条件可行」：播放能力本身有成熟方案，但必须先用 Phase 0 Spike 解锁渲染面集成、HTTPS 代理和请求头/分片传递三个风险。

| 待验证问题 | 网络资料事实 | 对星阅方案的结论 |
|---|---|---|
| libmpv 能否嵌入自有 GUI | mpv 官方 `include/mpv/client.h` 明确：官方推荐使用 `render.h` 的 render API，需要应用维护 OpenGL 上下文；旧的 `wid` 原生窗口嵌入仅适用于 X11、Win32、macOS，且存在各种问题。`mpv-examples/libmpv/README.md` 也说明原生窗口嵌入高度依赖 OS，X11 焦点策略有问题；render API 更灵活，可在视频上叠加自有控件 | 可行，但**首选 render API**；Linux Wayland 不能依赖 `wid`；`wid` 仅作为 X11/Win32 备选；必须验证 Slint 窗口的 OpenGL 上下文/纹理共享 |
| Slint 1.19.1 + winit + femtovg 能否承载播放画面 | Slint 官方文档：winit 后端支持 Windows、X11、Wayland；FemtoVG 使用 OpenGL；Slint Rust API 提供 `Window::window_handle()`（基于 raw-window-handle）和 `BorrowedOpenGLTextureBuilder`，可导入 OpenGL 纹理；Slint 源码导出 `FemtoVGRenderer` | 方向可行，但「libmpv render API 直接渲染到 Slint 上下文」与「libmpv 渲染到离屏 FBO 再作为 Slint 纹理显示」两条路径都需要实测；若不能稳定/低开销集成，按 ADR 回退外部播放器 |
| 请求头、Cookie、登录态能否带入播放器 | mpv 官方选项：`--http-header-fields=<field1,field2>` 设置 HTTP 自定义头；`--cookies` 默认关闭，`--cookies-file` 使用 Netscape 格式；`--user-agent` 单独设置；手册说明 libcurl 网络后端也遵循这些网络选项 | 可行；需要在平台层把 `MediaDescriptor` 的运行时会话头转换为 mpv 参数；Cookie 需转 Netscape 临时文件或受控内存格式，权限收紧、退出清理；必须实测 HLS/DASH 主清单、分片、密钥请求是否都带上 |
| HLS/DASH/常见容器支持 | FFmpeg 官方格式文档列出 HLS demuxer（支持分片/HTTP 选项）和 DASH demuxer；FLV demuxer/RTMP 输入也有文档；FFmpeg 编解码支持取决于构建配置 | HLS/DASH 有基础；但星阅只承诺「打包的 FFmpeg 配置 + 夹具验收通过」的格式；HLS AES-128 单独作为验证项，不能在验证前写成已支持 |
| 硬件解码 | mpv 手册：`--hwdec` 可选 `auto/auto-safe/auto-copy` 等；活跃支持 `d3d11va`（Windows 8+，需 gpu/gpu-next 与对应 context）、`vaapi`（Linux，需 gpu/gpu-next 等）；硬件解码可能失败并回退软件解码 | 可行，但不默认强制开启；首期策略为 `auto/auto-safe` 可配置、失败回退软解，能力矩阵按平台记录 |
| 全局 HTTP(S) 代理 | mpv 手册 `--http-proxy` 条目明确「Proxies are not used for https URLs」；社区 issue #7519 也记录 FFmpeg 网络后端 HTTPS 代理限制 | **已知风险**：星阅现有全局代理设置不能默认认为对 HTTPS 视频生效；Phase 0 必须实测；若无法满足，需要在方案中明确限制/降级或重新选型，不能宣称已支持全局代理 |
| 许可证与打包 | mpv 为 GPLv2+；星阅项目为 GPL-3.0-or-later（`XY-ADR-0001`）；FFmpeg 构建可为 LGPL/GPL，取决于启用的组件 | 方向兼容但不自动等于合规；实施前确认 FFmpeg 构建参数、Windows DLL 打包、签名和发行义务，写入实施记录 |
| DRM/商业平台 | libmpv/FFmpeg 不提供 Widevine/PlayReady/FairPlay 等商业 DRM 解密；本方案也不做解密或绕过 | 明确排除；遇到 DRM 返回 `UnsupportedFormat`/外部打开提示，不伪装可播 |

### 2.1 可行性结论

1. **产品可行性**：以 libmpv/FFmpeg 覆盖 MP4、HLS、DASH 清流、WebM/MKV/FLV 等常见格式具备成熟基础；首期先做订阅视频和桌面播放，范围合理。
2. **架构可行性**：与 `XY-ARCH-007/008/009/010` 及 `XY-ADR-0026` 一致：Model 定义端口、App 做会话、网络/规则/源按依赖矩阵分担解析、Platform 做播放器（其内核传输仅限媒体会话）、Shell 做 Slint 舞台；不引入 WebView 主路径。
3. **条件门**：以下三项不通过则不得进入 Phase 1 业务实现：
   - Slint/winit/femtovg 与 libmpv 渲染面在 Linux（X11 至少 + Wayland 目标评估）和 Windows 的可运行性、缩放/全屏/退出稳定性与性能；
   - HTTPS 代理与现有全局代理设置的兼容性结论；
   - `http-header-fields`/Cookie 对 HLS/DASH 主清单、分片、密钥和重定向的传递验证。
4. **暂不承诺**：所有 FFmpeg 理论格式、加密 HLS 全变体、DRM、直播、Android 实机、后台播放、下载。

---

## 3. 目标与非目标

### 3.1 目标

1. 在订阅视频场景中，支持 `content_type=video` 条目从解析到播放的完整链路；
2. 桌面端 `SubscriptionStage` 提供真实视频舞台：播放/暂停、跳转、时间显示、音量、倍速、全屏、错误重试、外部打开降级；
3. 统一解析 `enclosure`/Media RSS 和 `ruleContent` 纯 URL / `xingyue.media` v1 JSON；
4. 通过 `MediaPlaybackPort` 隔离平台播放器，Windows/Linux 桌面优先，后续 Android 复用端口；
5. 形成可执行的格式矩阵、夹具、测试和证据；未验格式不谎称支持。

### 3.2 非目标

- 首期不做视频书源（多集、多线路、清晰度切换、剧集列表）；
- 不改 `ReaderPage`、不把视频放进阅读排版/分页链路；
- 不新增一级导航、Route/Overlay；复用 `SubscriptionStage`；
- 不使用 WebView2 作为主播放器；
- 不实现 DRM、商业平台解密、BT/磁力、直播（P2）、画中画、后台播放、离线下载；
- 不同步 Android 生产壳实现；不修改现有 `XY-ARCH-009` 的 ⬜ 状态直到有实现与验证；
- 本阶段（文档方案）不修改业务代码、数据库或现有 schema；媒体播放实施阶段按 `XY-SPEC-007 v2.2` 追加 `0012_create_media_progress` 迁移。

---

## 4. 总体设计

### 4.1 分层职责

```text
订阅条目 / 视频条目
  → xy-reader-net（RSS enclosure/media:* 映射、HTTP 实现）
  → xy-reader-rule/js（ruleContent 执行）＋ xy-reader-source（通过 model 端口编排 MediaResolver）
  → xy-reader-model::MediaResolvePort / MediaDescriptor
  → xy-reader-app（MediaFeature / 会话 / 进度 / 重试）
  → xy-reader-model::MediaPlaybackPort
  → xy-reader-platform::media（libmpv + FFmpeg；播放内核传输仅限媒体会话）
  → apps/reader-desktop（Slint VideoStage / 控件 / 路由投影）
```

| 层 | 职责 | 禁止事项 |
|---|---|---|
| `xy-reader-model` | `MediaDescriptor`、`MediaVariant`、`MediaSubtitle`、`MediaProtocol`、`MediaPlaybackState`、`MediaPlaybackEvent`、`MediaError`、`MediaPlaybackPort` 等纯模型/端口 | 不依赖 libmpv/FFmpeg/Slint/网络/平台 API；不携带 HWND/Surface 等原生对象 |
| `xy-reader-app` | `MediaFeature`/播放会话状态、进度节流保存、失败重试、规则刷新调度、能力查询消费 | 不写 `cfg(target_os)`、不依赖平台实现、不直接调用播放器 SDK |
| `xy-reader-net` | RSS/Atom/RDF 解析、`enclosure`/Media RSS 映射、HTTP 与 `HttpFetcher` 实现 | 不依赖 `xy-reader-rule`/`xy-reader-source`；不承载业务播放状态 |
| `xy-reader-rule`/`xy-reader-js` | `ruleContent` 执行与媒体 JSON 规则拼接 | 不直接依赖 `xy-reader-net`；不落库敏感头 |
| `xy-reader-source` | 如需编排 `MediaResolver`，仅通过 `xy-reader-model` 端口（如 `HttpFetcher`）与 `xy-reader-rule` 工作，解析 `xingyue.media` / URL / MIME / 协议 | 禁止直接依赖 `xy-reader-net`；不依赖播放器；不把 Cookie/Authorization 写库 |
| `xy-reader-store` | 复用现有订阅表保存媒体地址与百分比进度；按 `XY-SPEC-007 v2.2` 新增 `media_progress` 精确位置/时长，事务同步 `read_progress`；多变体/字幕元数据后置 | 不保存 Cookie/Authorization；不做平台播放；SQL/迁移只在本层 |
| `xy-reader-platform::media` | libmpv/FFmpeg 适配、渲染面、生命周期、按会话传递请求头/Cookie/代理、硬件解码、错误映射；播放内核自身 HTTP(S) 传输仅限媒体会话 | 不提供通用 HTTP 客户端、不替代 `xy-reader-net`；不承载业务状态/路由；不把平台类型泄漏到 App |
| `apps/reader-desktop` | Slint `VideoStage`、控件、快捷键、全屏、Binder 投影、composition 装配与端口注入 | 不写平台分支；Binder 不做网络/文件 I/O；不在壳层写媒体解析业务规则 |

### 4.2 目标媒体模型（实施时落入 SPEC/Model）

```text
MediaDescriptor {
  key / title / poster / duration_ms
  source_ref              // 重新解析所需上下文标识，不放敏感值
  variants: [MediaVariant]
  subtitles: [MediaSubtitle]
  refresh_context        // 仅运行时内存
}

MediaVariant {
  id / label / protocol / mime / url
  headers                 // 仅运行时非持久化，如 Referer/User-Agent
  bandwidth / width / height
}

MediaSubtitle {
  url / lang / label / format
}
```

解析与播放端口语义：

```text
MediaResolvePort::resolve_subscription_media(source, article, force_refresh) -> Result<MediaDescriptor, ReadingError>
MediaPlaybackPort::open(MediaDescriptor) -> MediaSession
MediaSession: play / pause / seek(ms) / set_rate / set_volume / stop
事件：Loading / Ready / Playing / Paused / Buffering / Ended / TracksChanged / Progress / Error
```

- 原生窗口/Surface 挂载由平台适配器与 Shell 在内部完成，不出现在 Model 端口；
- 事件/进度到 App，再由 Binder 投影到 Slint；Slint 只做显示与回调。

### 4.3 播放状态与错误

- 播放状态：`Idle / Resolving / Loading / Ready / Playing / Paused / Buffering / Ended / Failed`；
- 进度事件建议节流（如 250–500ms 一次 UI 投影，写入按节流/暂停/退出触发）；
- 错误码：`UnsupportedFormat`、`ResolveFailed`、`NetworkFailed`、`Timeout`、`Forbidden`、`Expired`、`NotFound`、`DecodeFailed`、`Cancelled`、`PlatformUnavailable`；
- 401/403/410 或清单过期：允许按同一解析上下文重新执行规则一次；仍失败则显示错误与重试/外部打开；
- 平台能力缺失：隐藏/禁用播放入口；已打开页面则显示明确不可用提示，不崩溃。

---

## 5. 订阅视频源与解析方案

### 5.1 标准 RSS / Media RSS 映射（P0）

当前 `enclosure`/`media:*` 未映射，首期在订阅解析层补齐：

| 来源 | 映射 |
|---|---|
| `<enclosure type="video/*" url="...">` | 主 `media_url`；`content_type=video` |
| Media RSS `media:content`（video） | 主媒体地址/候选变体；按 bandwidth/width/height 生成 label |
| `media:group` | 组合多个 `media:content` 为变体；封面取 `media:thumbnail` |
| `media:thumbnail` / `og:image`（已有抓取能力时） | `cover_url` |
| `media:duration` / itunes:duration（可解析时） | `duration_ms` |
| 多条候选 | 按优先级选择主变体，其余保留到 `media_metadata_json`（P1） |

约束：标准 RSS 视频 `enclosure` 不应像 MD3 默认解析器一样被忽略；若同时存在 `ruleContent`，以规则结果为主，标准字段作为兜底。

### 5.2 规则解析（P0）

- 订阅源声明视频类型（复用订阅源类型/内容类型，不另建一套源表）；
- 保持 `ruleArticles`、`ruleNextPage`、`ruleTitle`、`rulePubDate`、`ruleDescription`、`ruleImage`、`ruleLink` 现有 RSS 规则语义；
- `ruleContent` 允许返回：
  1. 纯 URL 字符串（兼容 MD3 风格）；
  2. `xingyue.media` v1 JSON（推荐，用于多变体/字幕/时长/非敏感头）；
- 规则执行复用 `xy-reader-rule/js` 与 `xy-reader-net` 的 CookieJar、请求头、登录检查、超时/取消语义；
- 实现边界按 `XY-ADR-0026`：`xy-reader-net` 负责标准 RSS/媒体字段映射与 HTTP；`xy-reader-rule/js` 负责 `ruleContent`；`xy-reader-source` 如需编排只经 `xy-reader-model` 端口取网络/规则结果，禁止直接依赖 `xy-reader-net`；
- 列表点击视频条目直接进入 `SubscriptionStage` 视频舞台，不先进入 RSS 阅读页显示 m3u8 文本。

### 5.3 `xingyue.media` v1 目标 JSON

```json
{
  "version": 1,
  "title": "示例视频",
  "poster": "https://example.com/poster.jpg",
  "durationMs": 120000,
  "variants": [
    {
      "url": "https://example.com/index.m3u8",
      "protocol": "hls",
      "mime": "application/vnd.apple.mpegurl",
      "label": "1080p",
      "headers": {
        "Referer": "https://example.com/"
      }
    }
  ],
  "subtitles": [
    {
      "url": "https://example.com/zh.vtt",
      "lang": "zh",
      "label": "中文"
    }
  ]
}
```

约定：

- `protocol` 允许 `mp4/m4v/hls/dash/webm/mkv/flv/unknown`，首期实现以验收矩阵为准；
- `headers` 只持久化/记录非敏感头；`Cookie`、`Authorization` 由运行时 `CookieJar` 或会话上下文注入，不写入 JSON 落库、不写日志、不进备份；
- `variants` 为空时，纯 URL 自动归一化成单变体；
- 不支持字段忽略并记录诊断，不因未知可选字段导致整条失败。

### 5.4 MediaResolver 流程

1. 执行 `ruleContent` → 得到字符串/JSON；
2. trim、HTML 实体还原；
3. 相对地址基于文章链接转绝对；协议相对 `//` 补 `https:`；保留完整 query，不剥离签名参数；
4. 协议判断：JSON 显式 `protocol` > URL 后缀 > 必要时 HEAD/首段范围 GET 的 `Content-Type` > HLS `#EXTM3U` / DASH `<MPD` 嗅探 > `Unknown`；
5. scheme 白名单：远程源只允许 `http`/`https`；禁止远程规则返回 `file://` 读取本机文件；`file` 仅允许用户主动选择的本地文件；
6. 生成 `MediaDescriptor`；运行时会话保留 `refresh_context`；
7. 首次播放 401/403/410/清单过期 → 重新执行规则一次，刷新 `MediaDescriptor` 后重试；仍失败返回结构化错误；
8. 日志/诊断对 `token`、`sign`、`expires`、`key`、`Cookie`、`Authorization` 脱敏；
9. 解析器依赖遵守 `XY-ARCH-007 v2.2` 与 `XY-ADR-0026`：模型只放端口/值对象，网络/规则/源分工明确，组合根只做注入。

### 5.5 视频书源（后续阶段）

多集/多线路/字幕/清晰度切换不塞进 RSS 文章结构；后续单独评估 `VideoSource`/视频书源模型，复用本方案的 `MediaResolver`、`MediaDescriptor`、播放端口和 UI 舞台。

---

## 6. 桌面播放器适配方案

### 6.1 模块位置与依赖

- 播放器适配实现建议放在 `xy-reader-platform::media`（唯一允许平台 `cfg` 的共享层），或其他经 ADR/`XY-ARCH-007` 批准的独立平台适配模块；
- `xy-reader-platform` 不承载业务状态；`apps/reader-desktop` 通过 composition 注入播放器实现，Binder 只消费 Model/App 端口；
- 按 `XY-ADR-0026`，libmpv/FFmpeg 为取主清单/分片/密钥而发起的 HTTP(S) 传输属于播放内核自身传输，仅限 `xy-reader-platform::media` 的播放会话，不构成通用 HTTP 能力、不替代 `xy-reader-net`；
- 引入 libmpv/FFmpeg 属于外部依赖和长期维护决策，实施前需确认构建、许可证和 `engine_gate` 白名单；如平台依赖表变化，同步 `XY-ARCH-007`/`XY-ENG-002` 与门禁脚本。

### 6.2 渲染面集成路线（Phase 0 必测）

**路线 A：libmpv render API + OpenGL（首选）**

- 应用提供 OpenGL 上下文，使用 `mpv_render_context` 把视频渲染到 FBO/纹理；
- 通过 Slint `BorrowedOpenGLTextureBuilder`/FemtoVG OpenGL 渲染路径显示纹理，或把视频画面合成为 Slint 可显示的 OpenGL 纹理；
- 需要验证：Slint 1.19.1 是否允许安全复用/共享 GL 上下文；FBO 纹理更新是否每帧触发重绘；是否产生 CPU 拷贝；缩放/全屏/隐藏时的资源释放；
- 优点：跨 X11/Wayland/Windows 潜力最好，控件可叠加在视频之上；
- 风险：libmpv render API 会直接使用/改变 OpenGL 状态，必须保存/恢复状态，不能破坏 Slint/femtovg 场景。

**路线 B：`wid` 原生子窗口（仅 X11/Win32 备选）**

- 用 `Window::window_handle()` 获取原生句柄，传给 mpv `wid`；
- 官方明确仅 X11/Win32/macOS，Wayland 不可用；X11 焦点问题和子窗口层级需要实测；
- 若采用，Slint 控件与视频窗口叠加/全屏/输入焦点要单独设计；不作为跨平台唯一方案。

**降级路线 C：外部播放器**

- Phase 0 不通过、平台能力缺失或格式不支持时，提供「用外部播放器打开」；不显示无法工作的内嵌播放器。

### 6.3 请求头、Cookie、代理与解码

| 项 | 方案 | 验证点 |
|---|---|---|
| 请求头 | 将 `MediaDescriptor` 运行时非敏感 headers 转成 mpv `--http-header-fields` 或等价 API | HLS/DASH 主清单、分片、密钥、重定向均带 Referer/UA；不同源互不串头 |
| Cookie | 运行时 CookieJar 转 Netscape 格式临时文件（权限收紧、退出/切换会话清理）或经验证的受控内存格式；按会话隔离 | 登录态视频可播；临时文件不残留、不进备份/日志；不同源不串 Cookie |
| 代理 | 与现有全局代理设置对齐，按会话传入播放器 | **HTTPS 代理为已知限制**（手册 `--http-proxy` 不用于 https URL）；Spike 给出可用/不可用结论与降级 |
| TLS | 不关闭证书校验；企业代理/自签证书按既有策略处理 | 失败返回 `NetworkFailed`，不静默降级 |
| 硬件解码 | `--hwdec` 采用可配置的 `auto`/`auto-safe`，失败回退软件解码 | Windows `d3d11va`、Linux `vaapi` 可用性与稳定性；不支持的机器可播放 |
| 缓存/缓冲 | 使用 mpv 内部缓冲/缓存或受控缓存策略；首期不做离线下载 | 起播时间、卡顿、内存占用、退出释放 |

### 6.4 平台能力与降级

- `PlatformCapability::MediaPlayback` 查询归 Host/App Shell；Feature 只消费查询结果；
- 首期目标：Windows/Linux 桌面播放器能力在有适配且验证后标 🟡/✅；Android 仍 ⬜；
- 未实现/加载失败：`PlatformUnavailable`，UI 显示明确提示或隐藏入口；保留内容模型与进度；
- 外部打开能力缺失时只提供复制地址/提示，不伪造播放成功。

---

## 7. UI 与交互

### 7.1 路由与页面结构

- 复用 `XY-ARCH-008` 的 `SubscriptionStage`（Route 17 / S7b），在其中按 `SubscriptionKind=video` 渲染 `VideoStage`；
- 不新增 `Route`/`Overlay`/一级导航；全屏作为舞台内部状态或既有浮层能力，不改变导航结构；
- 不修改 `ReaderPage`；不从阅读页直接嵌入视频播放器。

### 7.2 组件拆分（Slint）

首期组件落位遵守 `XY-ARCH-007 v2.2` 与 `XY-ADR-0026`：

- `VideoStage` 首期只在 `SubscriptionStagePage.slint` 内替换 `kind == "video"` 占位；页面膨胀后按职责拆出页面私有组件，拆分前不放入 `ui/components/`；
- 只有被两个及以上页面/路由复用的播放控件才进入 `ui/components/media/`；
- 可拆分的职责：画面区域/加载/错误/空态、播放控制条（播放暂停、进度、时间、音量、倍速、全屏）、字幕/音轨/清晰度面板（按实际支持显示）、错误面板（重试/外部打开/复制地址）；
- Slint 组件只持有投影和回调，不保存业务状态、不估算进度、不直接访问网络/文件；公共控件使用 `Theme.*` token。

### 7.3 交互

- 顶部：返回、标题、来源名；
- 中央：视频画面、加载指示、错误提示；
- 底部控制条自动隐藏；鼠标移动/点击显示；
- 桌面快捷键：空格播放/暂停、左右方向键快退/快进、上下方向键音量、`F` 全屏、`M` 静音、`Esc` 退出全屏；
- 错误态：显示简短中文原因 +「重试」+「用外部播放器打开」（能力可用时）；
- 无播放能力或格式不支持：显示明确不可用提示，不显示无效播放按钮；
- 首期不显示剧集列表；多集/多线路由后续视频书源阶段增加。

---

## 8. 数据与进度

### 8.1 数据模型（按 `XY-ADR-0026` / `XY-SPEC-007 v2.2`）

| 表/字段 | 用途 | 约束 |
|---|---|---|
| `subscription_articles.content_type` | 标记 `video` | 读取/写入沿用现有订阅流程 |
| `subscription_articles.media_url` | 主播放地址 | 规则解析或标准 RSS 映射写入；变更需更新 `updated_at` |
| `subscription_articles.cover_url` | 海报 | 复用现有图片缓存/展示策略 |
| `subscription_articles.read_progress` | 条目进度（0–100 百分比） | 所有 `content_type` 统一百分比；**不按视频改为毫秒** |
| `feed_read_records.read_progress` | 播放历史进度（0–100 百分比） | 与条目进度同语义，不存毫秒 |
| `media_progress.position_ms/duration_ms/updated_at` | 精确媒体播放位置与时长 | 新增表 `media_progress`；`article_id` PK/FK 级联；媒体播放实施阶段随 `0012_create_media_progress` 迁移新增 |

`media_progress` 结构：

```text
media_progress(
  article_id TEXT PRIMARY KEY REFERENCES subscription_articles(id) ON DELETE CASCADE,
  position_ms INTEGER NOT NULL DEFAULT 0 CHECK(position_ms >= 0),
  duration_ms INTEGER NOT NULL DEFAULT 0 CHECK(duration_ms >= 0),
  updated_at INTEGER NOT NULL
)
```

- 当前 schema 仍为 v11；媒体播放实施阶段新增 `0012_create_media_progress.sql`，目标 schema v12；
- `media_progress` 属于用户进度数据，加入 `backup_store` 数据集与备份/恢复测试；
- 首期不持久化多变体/字幕/敏感头；后续如需要，再评估 `media_metadata_json` 或独立媒体元数据表并同步规范。

### 8.2 进度保存与恢复

- 保存时机：暂停、跳转后、退出播放页、播放结束、周期节流（如 1s）；写入失败不影响播放，但有诊断记录；
- 保存事务：同一事务写 `media_progress.position_ms/duration_ms/updated_at`，并按 `duration_ms > 0 ? clamp(position_ms * 100 / duration_ms, 0, 100) : 0` 同步 `subscription_articles.read_progress` 与 `is_read`；
- 恢复：优先读 `media_progress.position_ms`；无精确记录时按旧百分比回退或从 0 开始；打开时若进度位于 `(0, duration)` 且未接近结束，可从该位置继续（具体阈值由实现/验收确定）；
- 不把 Cookie/Authorization/临时播放 URL 的敏感 query 写入进度键或日志；
- 多设备同步不在首期范围。

## 9. 格式与验收矩阵

> 说明：格式支持由「打包的 FFmpeg 能力 + 平台解码 + 星阅夹具/真机证据」共同决定；下表是目标验收矩阵，不是已实现声明。

| 优先级 | 协议/容器 | 典型编码/说明 | 验收要求 |
|---|---|---|---|
| **P0** | HTTP(S) 顺序 MP4/M4V | H.264 + AAC；Range 跳转 | 本地夹具 + Linux/Windows 实机；播放/暂停/跳转/结束/进度 |
| **P0** | 本地 MP4 | 用户选择或测试夹具文件 | 不访问网络；路径/权限失败明确报错 |
| **P0** | HLS 明文（`.m3u8`） | TS / fMP4 分片；清晰清单 | 主清单、分片、跳转、多码率选择（若清单提供） |
| **P1** | DASH 清流（`.mpd`） | fMP4 分片，无 DRM | 清单解析、分片、跳转；DRM 返回 Unsupported |
| **P1** | WebM / MKV | VP8/VP9 + Opus 等（取决于 FFmpeg 构建） | 至少各一份夹具通过；编码差异记录 |
| **P1** | HTTP FLV | FLV/AVC+AAC | 播放/跳转；直播不在此项 |
| **P1** | HLS AES-128 | 明文密钥 URL 的 HLS 加密 | 先做夹具验证；通过后才标支持；密钥请求头/失败处理必须覆盖 |
| **P1** | 字幕/音轨/倍速 | SRT/VTT/ASS（按内核能力）、多音轨、0.5x–2.0x | 轨道切换、字幕显示/关闭、倍速不改变音调（若内核支持） |
| **P2** | HLS/DASH 直播、RTSP/RTMP | 直播/低延迟/监控流 | 单独方案与验收；首期不承诺 |
| **P2** | 画中画、后台播放、离线下载、视频书源多集/多线路 | 系统/业务扩展 | 独立 ADR/计划与平台能力矩阵 |
| **不做** | DRM（Widevine/PlayReady/FairPlay）、商业平台解密、BT/磁力、仅 WebView 可播页面 | — | 返回 Unsupported 或外部打开，不绕过 |

### 9.1 夹具与测试

本地 HTTP 夹具至少覆盖：

1. 普通 MP4，支持 Range 请求；
2. HLS TS、HLS fMP4 明文流；P1 加 HLS AES-128；
3. DASH 清流 MPD；
4. WebM、MKV、FLV 各一份（按 P1）；
5. 302 重定向；
6. 需要 `Referer`/`User-Agent`/Cookie 才返回 200 的源；
7. 首次 401/403/410、重新解析后 200 的过期地址；
8. 无扩展名但 `Content-Type` 正确的媒体；
9. 缺少 Range/非法清单/坏分片/超时/断网；
10. 代理场景（HTTP 代理必测；HTTPS 代理按 Phase 0 结论标注能力/限制）。

### 9.2 验收要求

- Linux 开发主机做完整 GUI 实测并归档截图/日志；Windows 真机复测并记录构建号；
- 每次验收至少覆盖：起播、暂停/恢复、跳转、全屏、退出释放、错误重试、进度恢复、请求头/Cookie 生效、无内存/线程泄漏；
- 未实际执行的项目写入「未验项」，不得在索引或能力矩阵写成已支持。

---

## 10. 实施阶段

| 阶段 | 内容 | 退出条件/产出 |
|---|---|---|
| **Phase 0 Spike（前置门）** | 在 Linux（X11 至少，Wayland 目标评估）与 Windows 上对比 libmpv render API / `wid`（仅 X11/Win32）与 Slint 1.19.1 + winit + femtovg 的集成；验证 MP4/HLS/DASH 清流、请求头/Cookie、HTTP/HTTPS 代理、硬件解码回退、全屏/缩放/退出 | Spike 记录与证据；明确渲染路线、代理结论、是否需要重新选型；不通过则不得进入 Phase 1 业务实现，回退外部播放器或新 ADR |
| **Phase 1 模型与契约** | 定义 `MediaDescriptor`/`MediaVariant`/`MediaResolvePort`/`MediaPlaybackPort`/事件/错误/进度；补目标契约到 SPEC（实际接口落地时）；更新门禁/依赖白名单（如需要） | Model/端口单测；`doc_gate`（及涉及依赖时的 `engine_gate`）通过 |
| **Phase 2 解析与订阅视频** | RSS `enclosure`/`media:*` 映射、视频源类型、`ruleContent` 纯 URL/JSON、URL 归一化、MIME/协议探测、401/403/410 刷新、脱敏日志；按依赖矩阵落 `xy-reader-net`/`rule`/`source` 分工；实施 `0012_create_media_progress` 与仓储/备份测试 | 解析夹具与单元/集成测试；订阅条目能产出 `MediaDescriptor`；迁移/进度百分比较真测试通过 |
| **Phase 3 桌面播放与舞台** | `xy-reader-platform::media` libmpv 适配（播放内核传输仅限媒体会话）、composition 注入、`SubscriptionStagePage` 内 `VideoStage` 替换与控件/快捷键/全屏/错误降级、精确进度保存/恢复 | Linux GUI 可播 MP4/HLS；Windows 构建与真机复测；外部打开降级可用；进度恢复与备份往返通过 |
| **Phase 4 格式加固** | P1 格式（DASH 清流、WebM/MKV/FLV、字幕/音轨/倍速、HLS AES-128 若通过）、性能/资源清理、错误恢复、真机验收 | 格式矩阵证据；`XY-ARCH-009` 按平台更新；`XY-IMPL-*` 与证据归档 |
| **Phase 5 后续扩展（可选）** | 视频书源多集/多线路、直播、画中画、后台播放、离线下载、Android Media3 适配 | 单独 ADR/计划与平台验收，不混入首期 |

---

## 11. 风险与缓解

| 风险 | 影响 | 缓解/触发条件 |
|---|---|---|
| Slint/winit/femtovg 与 libmpv 渲染面集成不稳定 | 无法页内播放 | Phase 0 先做原型；render API 优先；`wid` 仅 X11/Win32；失败回退外部播放器或重新选型，禁止用 WebView 代替 |
| HTTPS 代理不生效（mpv 手册已知限制） | 现有全局代理用户无法播放 HTTPS 视频 | Phase 0 实测；若无法满足，在能力矩阵/设置页明确限制或寻找平台层方案，不宣称已支持 |
| 请求头/Cookie 未覆盖 HLS 分片/密钥 | 源站 403/无法解密 | 夹具强制校验 Referer/UA/Cookie；验证主清单/分片/密钥/重定向；按会话隔离头 |
| FFmpeg 构建/许可证/打包 | Windows 分发体积、编解码差异、合规风险 | 实施前确认构建参数与许可证；建立打包与签名清单；不把理论格式当支持 |
| 硬件解码驱动差异 | 花屏/崩溃/性能差 | 默认自动回退软解；记录平台与驱动；提供关闭硬件解码设置（后续或 Spike 验证） |
| 媒体地址过期/签名失效 | 播放失败 | 401/403/410 自动刷新一次；刷新失败给出重试/外部打开；记录脱敏错误 |
| 安全泄露/SSRF/本地文件访问 | Cookie/Token 泄漏或读取本机文件 | scheme 白名单；远程源禁 `file://`；日志脱敏；临时 Cookie 文件权限收紧并清理；不落库敏感头 |
| 平台 UI 主线程阻塞/卡顿 | 交互不流畅 | 解析/网络/播放器初始化异步；UI 事件节流；播放器会话独立；退出时释放资源 |

---

## 12. 文档同步与门禁

### 12.1 本阶段（仅文档）

- 新增：`XY-ADR-0025`、`XY-ADR-0026`、`XY-PLAN-040 v1.1`、`XY-SPEC-007 v2.2`（归档 v2.1）；
- 更新：`XY-ADR-0000` 决策索引、`00-项目文档总索引.md`、`XY-ARCH-009`/`XY-ARCH-010` 媒体边界补充、`tools/doc_gate.py` 的现行规范路径；
- 不改：业务代码、数据库、`XY-ARCH-009` 能力状态（媒体播放仍 ⬜）；本轮只登记目标契约与计划；
- 运行 `python3 tools/doc_gate.py` 验证链接与规则编号。

### 12.2 实施阶段需同步（按实际改动）

| 文档 | 触发条件 |
|---|---|
| `XY-ARCH-009` | 平台 `MediaPlayback` 能力实现/验证后更新矩阵与降级说明 |
| `XY-ARCH-010` | 补充媒体解析/规则扩展与平台播放边界现状 |
| `XY-ARCH-008` | `SubscriptionStage` 视频舞台组件/交互/投影变化 |
| `XY-ARCH-007` | 新增平台适配模块、依赖或 crate 边界变化 |
| `XY-SPEC-003` | 新增 Host/Binder/UI 快照字段、回调或媒体播放契约 |
| `XY-SPEC-007` | 已按 `XY-ADR-0026` 升为 v2.2：`read_progress` 百分比 + `media_progress` 精确进度、规划 `0012` 迁移；实施时按实际落地回写状态与测试证据 |
| `XY-SPEC-001` | 若 `xingyue.media` v1 作为外部互操作格式正式发布 |
| `XY-ENG-001/002` | 引入 libmpv/FFmpeg 依赖、门禁规则或检查脚本变化 |
| `XY-IMPL-*` + `docs/test/evidence/**` | 每阶段实现与验收完成后 |

约束：

- `XY-ARCH-007`：平台 `cfg` 只允许在 `xy-reader-platform`；`xy-reader-app` 默认只依赖 `xy-reader-model`；
- `XY-ARCH-008`：不新增一级导航/Route；Binder 不做 I/O；Slint 不做业务计算；
- `XY-DOC-000`：L1 现行规范每个主题保留一份现行版；目标契约不提前冒充现行接口；实现后补证据与未验项；
- `XY-ENG-002`：涉及依赖/架构变化时同步门禁脚本并通过 `engine_gate`/`ui_gate`/`doc_gate`。

---

## 13. 待确认与待 Spike 结论

1. **引擎条件**：是否接受 libmpv + FFmpeg 作为桌面主方案，并以 Phase 0 Spike 结果作为最终落地门？
2. **首期范围**：仅订阅视频单条播放，视频书源多集/多线路后置；是否确认？
3. **格式承诺**：P0 先 MP4 + HLS 明文 + 本地 MP4，P1 再扩 DASH 清流/WebM/MKV/FLV/字幕/音轨，是否接受？
4. **代理口径**：若 mpv 对 HTTPS 代理的限制无法解决，是限制宣传范围、只在直连/系统代理可用时承诺，还是重新评估播放器方案？
5. **平台范围**：Windows/Linux 桌面优先，Android 新基线壳后续用 Media3 接同一端口；是否确认？
6. **数据口径（已确认）**：按 `XY-ADR-0026` / `XY-SPEC-007 v2.2`，`read_progress` 保持 0–100 百分比，精确媒体位置存 `media_progress`（毫秒），实施阶段追加 `0012_create_media_progress`；多变体/字幕元数据后置。

---

## 14. 外部资料

- mpv 手册：https://mpv.io/manual/master/
- mpv 选项文档源码：https://github.com/mpv-player/mpv/blob/master/DOCS/man/options.rst
- libmpv 客户端 API：https://github.com/mpv-player/mpv/blob/master/include/mpv/client.h
- libmpv 嵌入说明：https://github.com/mpv-player/mpv-examples/blob/master/libmpv/README.md
- mpv 视频输出驱动：https://github.com/mpv-player/mpv/blob/master/DOCS/man/vo.rst
- FFmpeg 格式文档：https://ffmpeg.org/ffmpeg-formats.html
- Slint Winit 后端：https://slint.dev/latest/docs/slint/guide/backends-and-renderers/backend_winit/
- Slint 1.19.1 特性：https://docs.rs/slint/1.19.1/slint/docs/cargo_features/index.html
- Slint Rust API（窗口句柄/OpenGL 纹理）：https://slint.dev/snapshots/master/docs/rust/slint/
- mpv HTTPS 代理问题讨论：https://github.com/mpv-player/mpv/issues/7519
