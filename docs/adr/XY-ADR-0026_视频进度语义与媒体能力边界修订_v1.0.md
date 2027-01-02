# XY-ADR-0026：视频进度语义与媒体能力边界修订

| 项目 | 内容 |
|---|---|
| 编号 | XY-ADR-0026 |
| 日期 | 2027-01-02 |
| 状态 | 已接受（2027-01-02 用户确认完成文档修订；代码与 schema 变更仍按 `XY-PLAN-040` 阶段实施） |
| 决策者 | 项目负责人 |
| 关联文档 | `XY-ADR-0025`、`XY-PLAN-040`、`XY-ARCH-007`、`XY-ARCH-008`、`XY-ARCH-009`、`XY-ARCH-010`、`XY-SPEC-007`、`XY-DOC-000` |
| 修订关系 | 补充修订 `XY-ADR-0025` 决策 5 的进度口径，并明确其解析器归属、平台媒体联网边界与 UI 组件落位；不改变 `XY-ADR-0025` 的媒体域、libmpv/FFmpeg 候选引擎、格式分层与 Phase 0 Spike 前置条件 |

## 背景

`XY-ADR-0025` 与 `XY-PLAN-040 v1.0` 建立后，复核现有代码与现行规范发现四处需要收口的口径：

1. **进度语义冲突**：`XY-ADR-0025` 决策 5 与 `XY-PLAN-040 v1.0` 写“视频复用 `subscription_articles.read_progress`，以毫秒计”；但现有 `SubscriptionArticle`、`MediaReady` 投影与 `normalize_media_progress` 均按 0–100 百分比处理，`feed_read_records.read_progress` 也沿用条目进度语义。直接按毫秒复用既与现有实现冲突，也会破坏旧 UI/列表进度展示。
2. **解析器归属不清**：`XY-ARCH-007 v2.2` 规定 `xy-reader-source` 仅依赖 `model`/`rule`、`xy-reader-net` 仅依赖 `model`、`xy-reader-rule` 仅依赖 `model`；`XY-PLAN-040 v1.0` 笼统写“解析实现放 `xy-reader-rule`/`xy-reader-source`/`xy-reader-net`”，容易被实现为 `source → net` 直接依赖，违反依赖矩阵。
3. **平台媒体联网边界未显式登记**：`XY-ARCH-010` 把播放/下载/转码划归平台岛，`XY-ARCH-009` 又规定平台层不承载通用网络/HTTP；libmpv/FFmpeg 作为播放内核自身会发起 HTTP(S) 请求。`XY-ADR-0025` 已接受 `xy-reader-platform::media` 封装播放器，但现行架构规范尚未写清“播放内核传输 ≠ 通用网络能力”的例外边界。
4. **UI 组件落位过宽**：`XY-ARCH-007 v2.2` 规定 `ui/components/` 只放跨页面复用组件；`XY-PLAN-040 v1.0` 直接规划 `ui/components/media/VideoStage.slint`，但 `VideoStage` 首期只服务 `SubscriptionStage`，不应先放入跨页面组件目录。

## 备选方案

| 方案 | 说明 | 优点 | 缺点 |
|---|---|---|---|
| A 双语义进度（采用） | `read_progress` 保持 0–100 百分比；新增 `media_progress` 保存精确 `position_ms`/`duration_ms`，一次事务同时更新 | 兼容现有 UI/数据与 `feed_read_records`；精确定位与恢复不受百分比精度限制；不把旧百分比误当毫秒 | 需要新增 schema 迁移、备份数据集与仓储/用例测试 |
| B 严格按 ADR-0025 v1.0 把 `read_progress` 改为毫秒 | 按 `content_type` 解释 `read_progress`，视频写毫秒 | 不改表结构 | 与现有 UI/测试/历史进度冲突；同一字段多语义，列表进度和备份恢复易出错；旧数据显示可能越界 |
| C 不保存精确进度，只保留百分比 | 仅用 `read_progress` 百分比 | 无 schema 变更 | 长视频跳转恢复误差大，不满足播放器体验与验收要求 |

解析器归属采用“按依赖矩阵拆分、端口装配”的方案：不新增 crate 间反向依赖；`xy-reader-source` 如需编排解析，只依赖 `xy-reader-model` 端口（如 `HttpFetcher`）与 `xy-reader-rule`，由桌面组合根注入 `xy-reader-net` 实现。

## 决策

### 1. 进度与数据语义（修订 `XY-ADR-0025` 决策 5）

1. `subscription_articles.read_progress` 统一保持 **0–100 百分比语义**，适用于 `article`/`image`/`audio`/`video`/`comic` 条目，不再按 `content_type` 解释为毫秒；`feed_read_records.read_progress` 同样保持条目百分比语义。
2. 新增 `media_progress` 表保存精确视频/媒体播放位置：
   - `article_id TEXT PRIMARY KEY REFERENCES subscription_articles(id) ON DELETE CASCADE`
   - `position_ms INTEGER NOT NULL DEFAULT 0`
   - `duration_ms INTEGER NOT NULL DEFAULT 0`
   - `updated_at INTEGER NOT NULL`
3. 保存进度时在**同一事务**中更新 `media_progress` 与 `subscription_articles.read_progress`/`is_read`；百分比按 `duration_ms > 0 ? clamp(position_ms * 100 / duration_ms, 0, 100) : 0` 计算；写入失败保留上次有效值，不影响播放本身但记录诊断。
4. 进度恢复优先读取 `media_progress.position_ms`；不存在精确进度时按旧百分比换算或从 0 开始；暂停、跳转后、退出播放页、播放结束与周期节流（建议 1 秒）时保存。
5. `media_progress` 属于用户进度数据，必须纳入 `backup_store` 数据集与备份恢复测试；不保存 Cookie、Authorization、临时签名 query 等敏感信息。
6. 该 schema 变更作为 `0012_create_media_progress.sql` 规划迁移，目标 schema 从 v11 升至 v12；**截至本 ADR 仅登记契约与计划，不修改代码/数据库**；实施时同步 `XY-SPEC-007`、迁移测试、备份测试与 `XY-IMPL-*`。

### 2. 解析器归属与依赖边界

1. `MediaResolvePort`、`MediaDescriptor`、`MediaVariant`、`MediaSubtitle`、错误与播放端口语义归 `xy-reader-model`，保持模型层不依赖具体 HTTP/规则/平台实现。
2. `xy-reader-net`：负责 RSS/Atom/RDF 解析、`enclosure`/Media RSS（`media:content`、`media:group`、`media:thumbnail`、时长）映射、底层 HTTP 与 `HttpFetcher` 实现；不依赖 `xy-reader-rule`/`xy-reader-source`。
3. `xy-reader-rule`/`xy-reader-js`：负责 `ruleContent` 与规则/脚本执行；不直接依赖 `xy-reader-net`。
4. `xy-reader-source`：如承载 `MediaResolver` 编排，只能依赖 `xy-reader-model` 与 `xy-reader-rule`，通过模型端口（如 `HttpFetcher`、JS/规则端口）取回网络结果并解析 `xingyue.media` JSON；**禁止直接依赖 `xy-reader-net`**，禁止在 `xy-reader-app`/壳层写解析规则。
5. 桌面 `composition` 只负责将 `xy-reader-net` 的 `HttpFetcher` 等实现注入解析器并装配 `ReaderAppParts`，不承载媒体解析业务规则；依赖矩阵仍以 `XY-ARCH-007 v2.2` 为唯一正文。

### 3. 平台媒体联网边界

1. `xy-reader-platform::media` 负责 libmpv/FFmpeg 适配、渲染面挂载、事件与能力查询；libmpv/FFmpeg 为拉取媒体主清单、分片、密钥而发起的 HTTP(S) 传输属于**播放内核自身传输**，仅限 `xy-reader-platform::media` 的播放会话使用。
2. 该传输不构成平台层通用网络/HTTP 能力：不得新增对外 HTTP 客户端接口，不得替代 `xy-reader-net`，不得让 `xy-reader-app`/Feature 直接访问播放器网络栈。
3. 请求头、Cookie、代理等只按播放会话受限传递；Cookie 临时文件权限收紧并在退出/切换会话时清理；不落库、不进备份、不进日志；不同源会话互不串头。
4. 平台媒体适配不承载业务状态、路由或播放 Feature 状态；`MediaPlaybackPort` 仍不携带 HWND/Slint/OpenGL 类型；原生渲染面挂载由平台扩展与桌面 composition 在内部完成。
5. `XY-ARCH-009` 的能力矩阵在代码与 Linux/Windows 实机验证前保持「媒体播放/TTS/朗读」为 ⬜；验证后按实际证据更新，不得提前标 ✅。

### 4. UI 组件落位

1. 首期 `VideoStage` 只服务 `SubscriptionStagePage`，优先在 `SubscriptionStagePage.slint` 内替换现有 `kind == "video"` 占位；页面膨胀需拆分时按职责拆出页面私有组件，不在拆分前放入 `ui/components/`。
2. 只有被两个及以上页面/路由复用的视频控件才允许进入 `ui/components/media/`；公共控件继续使用 `Theme.*` token，不硬编码颜色/字号。
3. 不新增 Route/Overlay/一级导航；继续复用 `SubscriptionStage`（Route 17 / S7b）；Binder 不做网络/文件 I/O，Slint 不做业务状态机。

### 5. 文档同步

- `XY-ADR-0025` 正文不改写，仅追加修订记录指向本 ADR；
- `XY-PLAN-040` 升为 v1.1，按本 ADR 更新进度、解析器归属、平台边界、UI 组件与实施阶段；
- `XY-SPEC-007` 升为 v2.2，登记 `media_progress` 表、百分比语义、迁移与备份边界；
- `XY-ARCH-009`、`XY-ARCH-010` 增补媒体播放联网边界与媒体解析归属说明；
- 实施完成后补 `XY-IMPL-*`、迁移测试、Linux/Windows 证据，再更新 `XY-ARCH-009` 能力状态。

## 理由

1. 保留 `read_progress` 百分比与现有 UI/测试/数据兼容，避免一个字段多语义；`media_progress` 提供毫秒级恢复能力，符合播放器实际需要。
2. 解析器按模型端口、网络、规则、源编排分层，避免为视频引入 `source → net` 等违反 `XY-ARCH-007` 的依赖边，也不把业务逻辑塞进壳层。
3. 显式承认播放器内核自带传输是平台媒体适配的必要组成，同时限定其范围、会话隔离与敏感数据处理，避免与 `XY-ARCH-009/010` 的“平台不承载通用网络”口径冲突。
4. UI 组件按实际复用范围落位，保持 `XY-ARCH-007/008` 的目录与 Binder 边界，不在实施前扩张公共组件。

## 后果

- **正向**：视频进度语义与现有数据一致；schema 迁移、备份和恢复边界明确；解析器归属可按依赖矩阵落地；平台媒体联网例外可审计；UI 组件目录不被未复用组件污染。
- **成本**：实施阶段需新增 `0012_create_media_progress.sql`、仓储/事务/备份测试，并同步 `XY-SPEC-007` 与 `backup_store` 数据集；`XY-ARCH-007` 的依赖门禁仍需保持通过。
- **风险与约束**：
  - `media_progress` 的迁移与备份测试必须在实现阶段完成，不能只建表不验证；
  - 播放器内核传输边界必须在代码评审中检查，禁止借媒体适配在 `xy-reader-platform` 新增通用网络出口；
  - `XY-ARCH-009` 能力状态仍以实机证据为准，文档修订不等于功能已支持；
  - Phase 0 Spike 仍是页面内播放的前置门，不因本 ADR 提前实施。

## 修订记录

| 日期 | 说明 |
|---|---|
| 2027-01-02 | 初版：补充修订 `XY-ADR-0025` 进度语义与媒体边界；明确百分比 + `media_progress` 双语义、解析器依赖矩阵归属、平台媒体传输例外、UI 组件落位与文档同步清单。 |
