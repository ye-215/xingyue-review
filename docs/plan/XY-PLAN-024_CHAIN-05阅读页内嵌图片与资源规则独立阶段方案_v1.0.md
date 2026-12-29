# XY-PLAN-024：CHAIN-05 阅读页内嵌图片与资源规则独立阶段方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-024 |
| 日期 | 2026-12-29 |
| 状态 | 主体已实现并接入阅读页（`XY-IMPL-066`、`XY-ADR-0018`）；首期仅 PNG、限额/资源规则差异与真机未验证见 `XY-IMPL-066` 文末 |
| 关联 | `XY-PLAN-022 §6.15`、`XY-PLAN-023`、`XY-SPEC-002`、`XY-SPEC-003`、`XY-DESIGN-006`、`XY-ARCH-009/012/013`、`XY-ADR-0005/0016` |
| 范围 | 阅读页正文内嵌图片（含占位、缓存、失败降级、资源规则、图片样式/解密/替换）与排版/分页/页图缓存键适配 |

## 1. 目标与不做

**目标**

- 书源正文中的图片可在阅读页按正文流顺序显示：解析资源引用 → 按需下载 → 缓存 → 排版占位 → 渲染图片或纸墨占位。
- 图片失败/加载中不阻塞正文与翻页；不伪造空文本或假图片。
- 复用现有网络（共享 ProxyHandle、CookieJar、挑战求解注入）、`CacheKind::Image`/Blob 缓存与 `xy-reader-text` 既有 `Block::Image`/`ImageBox`/`PageItem::Image` 能力。
- 计算型内容（正文文本、字符偏移、书签/进度锚点）与图片覆盖层解耦，保证现有阅读进度、书签、繁简映射与缓存行为不回退。

**明确不做（本轮）**

- 不实现 `java.webView*`、`sourceRegex` 媒体嗅探、WebView 渲染、登录/验证码。
- 不做图片点击查看大图/保存到相册/长按菜单/缩放手势/动画 GIF/视频/音频内嵌。
- 不支持 CSS 浮动环绕、表格、脚注、竖排、多栏排版。
- 不新增数据库表，不升级 schema v11；资源引用与缓存复用现有章节内容缓存/Blob/Cache 表与 `CacheKind::Image`。
- 不为此新增第三方 crate 依赖（图片解码优先复用已有依赖；若确需新增必须在实施前单独获批并写 ADR）。

## 2. 现状与事实基线

- `xy-reader-model::ChapterContent` 当前仅 `title/text` 等纯文本字段；阅读进度/锚点按字符偏移。
- `xy-reader-text` 已支持 `Block::Image{id,width_ratio,height_over_width}`、`ImageBox`、分页整块挪页与滚动模式 `parley_continuous` 的图片项；`xy-reader-render` 已能把 `PageItem::Image` 绘制/计入页帧指纹占位。
- 但生产链路未接线：`LoadChapter` 只把 `content.text` 与标题交给 `LayoutEngine`，不产生图片块；书源内容规则只保存纯文本，未保留图片资源引用；正文图片无下载/缓存/渲染入口。
- 书源 `rule_content_json` 中可能含 Legado 字段（`imageStyle`、`imageDecode`、替换规则等），编译层目前只对部分字段诊断，未用于正文渲染。
- 现有 `CacheKind::Image`、封面加载（`cover_surface`/`cover_loader`）、内存 CookieJar、代理句柄与挑战求解器已具备复用条件。

## 3. 架构与边界

```
书源内容规则（xy-reader-rule / xy-reader-source）
  └─ 提取正文文本 + 资源引用（URL 相对化、图片样式、imageDecode、替换规则）
        └─ ChapterContent（文本保持不变 + resources: Vec<ChapterImageRef>）
              ├─ 缓存层：章节内容缓存保留资源引用（不落登录态）
              ├─ 图片获取端口 ImageAssetPort（xy-reader-model 定义 trait）
              │     └─ 桌面/平台实现：NetHttpFetcher（共享 ProxyHandle + challenge solver）
              │           + 共享 CookieJar（仅内存）+ Referer/Header；写入 Blob/Cache
              ├─ 排版层（xy-reader-text）：文本→Block 序列时按 anchor 插入 Block::Image
              └─ 渲染层（xy-reader-render / reader_render）：图片或纸墨占位；缓存键含资源摘要
```

- 依赖规则：`xy-reader-text`/`xy-reader-render` 不依赖网络/UI/存储；图片下载只在 App/Desktop composition 的后台任务或既有缓存加载器完成，结果以内存图片/失败状态投影给 UI。
- 正文文本仍是唯一字符偏移真源：图片不占字符偏移，仅记录 `anchor_char`（正文文本中的 Unicode 标量偏移）与顺序；`Block::Image` 在排版输入阶段按 `anchor_char` 插入，偏移映射回到原文时按文本偏移，不因图片改变书签/进度语义。

## 4. 数据模型（计划，实施时同步 XY-SPEC-002/003）

### 4.1 `ChapterImageRef`

| 字段 | 说明 |
|---|---|
| `id` | 章内稳定 ID（源 URL 规范化后的短哈希或 `img-{ordinal}`） |
| `anchor_char` | 图片在正文文本中的字符偏移（插入在该偏移所属段落之后/之前规则需固定并测试） |
| `url` | 绝对 http(s) URL（相对地址按章节/详情页 base URL 解析）；拒绝 `javascript:`/`file:`/非 http(s) |
| `alt` | 可选替代文本（仅作无障碍/占位说明，不伪造为正文） |
| `width_ratio` / `height_over_width` | 由 `imageStyle` 或图片元数据推导；默认 0.9 / 0.6，钳制范围同 `Block::Image` |
| `decode_kind` | `imageDecode` 解析结果（如 base64/自定义前缀）；未识别保持原样并记录诊断 |
| `referer` / `headers` | 仅保存内存可重建的请求头提示；不持久化 Cookie/凭据 |

### 4.2 资源规则解析口径

- 图片节点：内容规则输出 HTML 片段时提取 `<img>` 的 `src`/`data-src`/`data-original`/`data-lazy-src`；移除时保留正文文本规则结果不变。
- 相对 URL：按章节 URL / `baseUrl` 解析，经 `url::Url::join` 规范化；拒绝非 http(s) 与超长 URL（>2048）。
- `imageStyle`：解析常见的宽度/高度/样式表达式为 `width_ratio`/`height_over_width`；无法解析时不丢弃图片，回落默认比例并记诊断（不输出正文错误）。
- `imageDecode`：首期支持明确的 base64 data URL 与资源 URL 前缀解码规则；未知规则保留原 URL 并记诊断，不得伪造图片。
- 替换规则：仅对正文文本应用现有过滤；图片 URL 是否受替换规则影响需在实施前用 20 源夹具核对（默认不改 URL，避免误替换资源地址）。
- 资源规则（Legado `resourceRule` 等）若字段不存在或无法解析，首期显式忽略并记录诊断，不做无依据兼容。

## 5. 网络、缓存与安全

- 下载走 `NetHttpFetcher`/共享 `ProxyHandle` 与已注入的挑战求解器；携带章节 Referer 与书源 Header，`enabled_cookie_jar` 控制是否附内存 Cookie；不新增独立网络栈。
- 限制：仅 http(s)；单图响应 ≤ 8 MiB、原图尺寸上限（如 4096×4096）、格式仅 JPEG/PNG/WebP（GIF 取首帧或按占位处理，实施前用现有解码能力确认）；超限/类型错误/解码失败显示纸墨占位 + 中文提示，不阻塞正文。
- 缓存：复用 Blob/Cache 的 `CacheKind::Image`；键包含 URL 哈希、请求头指纹（不含 Cookie 值）、源/章节定位；缓存清理按现有维护页分类清理同步失效。
- 安全：禁止 `file://`/本地路径/凭据写入日志；不将图片响应或 Cookie 写入诊断/备份；防止解压炸弹/超限内存，解码失败不 panic。
- 离线：已缓存图片可离线显示；未缓存显示占位，不把失败当正文加载失败。

## 6. 排版、分页与渲染

- 排版输入：新增 `ChapterDoc` 组装步骤，把 `ChapterImageRef` 按 `anchor_char` 注入为 `Block::Image`；纯文本章节不产生额外块，保证现有 golden 用例行为不变。
- 分页：沿用 `Block::Image` 整块挪页规则；超高图按现有“内容区截断”规则处理（记录已知限制，不改变 MVP 分页算法）。
- 页帧/页图缓存键：在现有字体指纹/排版参数键基础上追加“资源指纹”（图片 ID + URL 哈希 + 尺寸 + 解码版本）；图片加载完成/失败状态变化只使本页/本图缓存失效，不触发全章重排（除首次元数据宽高比未知需重排的情况需单列测试）。
- 渲染：`PageItem::Image` 优先绘制已解码图片（保持比例、居中、留白），加载中/失败/离线绘制纸墨占位（禁止硬编码颜色，使用 Theme token）；滚动模式 `parley_continuous` 同步支持。
- UI：阅读页不新增菜单项；触摸/点击查看大图不纳入本轮；占位文本不写入 `display_text`，不影响划词/查词/进度锚点。

## 7. 实施波次与文件边界（待批准后执行）

| 波次 | 内容 | 主要改动面 | 退出条件 |
|---|---|---|---|
| Wave 0（本文件） | 方案落库、规格/设计文档加“计划目标态”注记、索引/README | 文档 | 文档自检与索引同步；不改代码/依赖/schema |
| Wave 1 | 模型与解析：`ChapterImageRef`、内容规则提取图片引用、内容缓存兼容（旧缓存无资源字段按空处理） | `xy-reader-model`、`xy-reader-rule`、`xy-reader-source`、`xy-reader-store` | 提取/URL 解析/恶意 scheme/旧缓存回归测试；无 UI 行为变化 |
| Wave 2 | 图片获取/缓存端口：`ImageAssetPort` 与桌面实现（共享 ProxyHandle/CookieJar/solver）+ 限额与解码校验 | `xy-reader-model`、`xy-reader-net`(必要时)、`apps/reader-desktop` composition/bindings、cache | 回环图片下载/超限/类型错误/缓存命中/清理测试 |
| Wave 3 | 排版/渲染：按 anchor 注入 `Block::Image`、页帧/页图缓存键资源指纹、占位/图片绘制 | `xy-reader-text`、`xy-reader-render`、`apps/reader-desktop/src/reader_render.rs` | 既有排版 golden 全过；新图片分页/缓存键/滚动模式测试；render 测试 |
| Wave 4 | 阅读页接线与失败降级：异步加载、占位、错误提示、窗口/空闲取消、门禁与文档/证据/真机清单 | `xy-reader-app`、`apps/reader-desktop` bindings/UI、文档 | `ui_gate`/`engine_gate` 0/0；桌面 check；真机清单（未真机标待复核） |

**硬约束**：新 `.rs` ≤400 行、`app.slint` ≤760、存量迁移文件不增长；UI 禁硬编码颜色/字号；bindings 禁 `let _ =` 与直接引用 `xy_reader_platform`（经 composition）；真实失败不伪造成功；不重写历史/不 force push；文档同步总索引与双 remote。

## 8. 测试与验收清单

- 解析：`img src/data-src/data-original`、相对 URL、`imageStyle` 宽高、`imageDecode` 明确前缀、未知字段诊断、`javascript:`/`file:`/超长 URL 拒绝、旧缓存（无 resources）兼容。
- 下载缓存：带 Referer/Header/Cookie 语义、仅内存 Cookie、代理与挑战 solver 注入路径复用、超过大小/尺寸/类型拒绝、解码失败占位、缓存命中/离线/清理失效。
- 排版：图片块按 anchor 插入、块整页挪页、超高图不溢出、字符偏移/书签/进度不受图片影响、繁简转换后 anchor 映射正确、页图/页帧缓存键在图片变化时失效、滚动模式图片位置。
- 渲染/UI：加载中/失败/离线占位使用 Theme token；图片与正文不重叠；无死入口；划词/查词不穿透。
- 真机：Windows 实机验证（含网络/离线/窗口缩放）；未验证项标“待真机复核”。既有 CHAIN-01/02/04 回归不倒退。

## 9. 风险与取舍

- 图片引入会改变正文排版高度与页数：必须保持文本锚点稳定，仅通过 `anchor_char` 插入图片块；首版不做图片尺寸未知时的流式占位回流（首屏可能先占位后重排一次，需明确）。
- 站点防盗链/Referer/Cloudflare：复用现有挑战求解与代理；仍失败时明确占位，不绕过付费墙/验证码。
- 图片格式能力依赖现有解码链：WebP 动态/GIF/AVIF 支持情况在 Wave 1 查清，不支持的格式明确占位而非崩溃。
- 性能：单章图片并发限制（如 2）、总内存上限、离屏取消；具体阈值在 Wave 2 压测后写入文档。

## 10. 实施状态（2026-12-29，`XY-IMPL-066`）

- Wave 1/2/3 主体与 Wave 4 阅读页异步接线、切章取消、失败中文提示/纸墨占位已落代码；离线库测试（source/store/render/text）通过，`engine_gate`/`ui_gate` 0/0，桌面 check 通过。
- 口径差异：`xy-reader-render` 直接依赖已锁定 `png 0.18`（无新包，见 `XY-ADR-0018`）；首期实际仅支持 PNG，JPEG/WebP 显示 `UnsupportedFormat` 中文提示与占位；限额为 1.5MiB/边长 8192/1600 万像素；`resourceRule`/`imageStyle` 首期仅诊断或基础宽高读取；过滤净化改文本长度时锚点仅 clamp。
- 未验证：桌面 `image_assets` 单测受 3.9GiB 内存限制未运行；无 Windows 真机/真实站点图片验收。

## 11. 自查记录

- 范围：覆盖 CHAIN-05 内嵌图片、资源规则、缓存、分页/缓存键、渲染与降级；不混入 WebView、登录、媒体播放。
- 约束：未修改业务代码/依赖/`Cargo.lock`/schema v11；`XY-SPEC-002/003`、`XY-DESIGN-006` 仅登记计划目标态并明确“尚未实现”。
- 编号/路径：使用 `XY-PLAN-024`，关联 `XY-PLAN-022 §6.15` 与 `XY-PLAN-023`。
