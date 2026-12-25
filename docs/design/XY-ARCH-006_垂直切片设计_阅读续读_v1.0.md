# XY-ARCH-006：垂直切片设计——阅读续读 v1.0

> 性质：一条 P0 主路径的端到端垂直切片设计（从数据基础到界面，只定边界与契约，不写实现代码）
> 依据：`XY-ARCH-005 v1.1`（主路径边界）、`XY-SPEC-007 v2.0`（主路径数据基础）、`XY-ARCH-003 v1.1`、`XY-ARCH-004 v1.0`、`XY-ENG-001 v1.0`
> 切片：主路径 C「阅读续读」
> 日期：2026-12-24

---

## 0. 切片定义

### 0.1 用户目标

用户在书架看到一本书，点击打开：

- 首次打开从第一章开头开始；
- 已有进度时回到上次的章节与阅读位置；
- 翻页、切章后退出或切后台，再进入仍恢复到上次位置。

### 0.2 前置条件

- 书籍与章节目录已存在于数据基础（由前置切片 A/B 或测试夹具提供）；
- 章节正文可通过 `ChapterContentPort` 获取（本地夹具或内容来源适配器）；
- 不要求本轮实现书源导入、搜索、详情、目录管理、书签、设置页或统计页。

### 0.3 本轮范围

纳入：

- 书架列表的最小只读展示与点击打开；
- 打开书、加载目录/章节、恢复进度、翻页/切章；
- 阅读进度保存与重启恢复；
- 章节正文缓存读取与缓存未命中时的内容获取边界；
- 空态/失败态（无章节、正文加载失败、保存失败不破坏旧进度）。

不纳入：

- 书源导入/换源、搜索加书架、详情页；
- 目录编辑、书签高亮、替换净化、TTS/朗读、统计会话；
- 阅读设置页、主题设置、多书源并发；
- 横向翻页动画、具体排版算法、像素级 UI 设计。

---

## 1. 端到端链路总览

```text
feature/bookshelf（点击书）
  → App Host 导航至 reader/{bookId}
  → feature/reader
      → Core: ResumeReading / LoadChapter / SaveReadingProgress
          → Data: BookRepository / ChapterRepository / ReadingProgressRepository
                  / ChapterContentPort / ContentCacheRepository
              → Platform: SQLite 适配器 / 文件缓存 / 内容获取适配器 / 排版渲染岛
          → Core: 锚点恢复与进度规则
      → Feature UiState → uikit 展示
  → 退出/切后台 → 保存进度事务
  → 再次进入 → 恢复章节与字符偏移
```

---

## 2. 自下而上：各层边界

### 2.1 数据基础（Schema 与存储）

本切片只使用 `XY-SPEC-007 v2.0` 中以下逻辑表，不新建其它域的表：

| 表 | 用途 | 归属 |
|---|---|---|
| `books` | 书架/书籍基础信息 | Library |
| `chapters` | 目录与章节身份 | Library |
| `read_progress` | 当前阅读位置（权威） | Reader |
| `content_cache_entries` + 文件缓存 | 章节正文缓存元数据/内容 | Cache |
| `app_settings`（只读默认项） | 阅读默认配置（可选，本切片不提供设置 UI） | Settings |

关键约束：

- `books.id`、`chapters.id` 为稳定 `TEXT` ID；
- `chapters` 唯一键 `(book_id, chapter_index)` 与 `(book_id, url) WHERE url <> ''`；
- `read_progress.book_id` 为主键，FK `books(id) ON DELETE CASCADE`；
- `read_progress` 保存 `chapter_id`、`chapter_url`、`chapter_index`、`chapter_offset`、`chapter_title`，**不保存页码**；
- `content_cache_entries` 只存缓存 key、类型、相对路径、hash/大小/过期信息；正文内容由 Platform 文件缓存保存；
- 清缓存只动 `content_cache_entries` 与缓存文件，不得删除 `books`、`chapters`、`read_progress`。

事务边界：

- 保存进度 = 单条 upsert 事务；
- 写正文缓存 = 独立事务/文件写，不包在进度保存内；
- 读取链路无写事务；读取失败不得写空进度覆盖旧进度。

### 2.2 Platform 层

职责：

- SQLite 连接、迁移执行、SQL 实现（实现 Data 层定义的数据源端口）；
- 文件缓存目录与正文文件读写（实现 `ContentCacheStore` 之类的 Platform 适配）；
- 文本规范化/排版/分页渲染平台岛（实现 Core/Data 定义的阅读渲染端口）；
- 时钟、设备标识、应用生命周期事件来源。

禁止：

- 决定阅读进度合并规则、章节回退顺序；
- 直接向 Feature 暴露 SQL/Rows/文件路径；
- 在排版/渲染层修改书籍或进度数据。

### 2.3 Data 层

实现/职责：

| 组件 | 职责 |
|---|---|
| `BookRepository` | 读取书架列表、按 ID 读取书籍摘要 |
| `ChapterRepository` | 按书读取目录、按章节 ID/索引读取章节 |
| `ReadingProgressRepository` | 读取当前进度、保存进度（含时间戳防旧覆盖） |
| `ChapterContentPort` | 读取章节正文：缓存命中返回；未命中委托内容来源适配器并写缓存元数据 |
| `ContentCacheRepository` | 缓存命中/失效、按 key 清理、元数据维护 |
| 内容来源适配 | 本地夹具或在线源适配器（接口在 Core/Data，平台实现细节不外泄） |

规则：

- Repository 返回 Core 领域模型/只读模型，不返回 DB Row；
- 进度保存采用 `updated_at` 防旧写覆盖：旧时间戳不得覆盖新进度；
- 缓存元数据写入失败不影响正文本次展示，也不影响进度；
- 缓存清理不触发任何用户表删除。

### 2.4 Core 层

#### 领域模型

- `Book`：书籍身份与展示摘要（不携带进度字段）；
- `Chapter`：章节身份（ID、book_id、索引、URL、标题、卷标记等）；
- `ReadingAnchor`：章节身份（chapter_id / chapter_url / chapter_index）+ 字符偏移 `chapter_offset`；
- `ReadingProgress`：`book_id` + `anchor` + 标题快照 + `updated_at` + `device_id`；
- `ChapterContent`：规范化正文与章节元数据（不包含排版页对象）。

#### UseCase / 端口职责

| UseCase | 职责 | 输出/效果 |
|---|---|---|
| `LoadBookshelf` | 读取书架列表 | 书架只读列表 |
| `ResumeReading(bookId)` | 读取书籍+目录+已存进度；按规则解析目标章节与偏移；无进度则第一章 0 偏移 | 阅读初始状态（目标章节+偏移） |
| `LoadChapter(bookId, chapterId, anchor)` | 通过 `ChapterContentPort` 获取正文，交给排版端口生成页面视图 | 当前章节页面与锚点 |
| `SaveReadingProgress(bookId, anchor)` | 校验并写入当前进度，忽略过期写入 | 成功/失败结果（失败不破坏旧值） |

#### 锚点恢复规则

1. 若进度含 `chapter_id` 且该章节仍在当前目录 → 使用该章节；
2. 否则若进度含 `chapter_url` 且目录存在匹配 URL → 使用匹配章节（支持目录重排/插入）；
3. 否则回退 `chapter_index`，夹取到 `[0, chapter_count - 1]`；
4. 偏移夹取到 `[0, chapter_chars]`；若章节正文长度变化导致越界，落到章末；
5. 目录为空 → 返回可识别空态，不写进度。

Core 约束：

- 不依赖 SQLite、文件路径、UI 组件、平台生命周期 API；
- 不依赖 Feature；
- 锚点/进度规则只存在 Core 一处，UI 不重复实现。

### 2.5 Feature 层

#### `feature/bookshelf`（最小切片）

- 负责：显示书籍列表（只读）；点击书籍发出 `OpenBook(bookId)`；加载/空/错误状态；
- 不负责：搜索、分组管理、目录更新、进度保存；
- 只依赖 `LoadBookshelf` 端口/UseCase 与导航路由；
- 不读取 `read_progress` 表或计算恢复章节。

#### `feature/reader`

状态（UiState）至少表达：

- 加载中 / 正常阅读 / 空书 / 失败；
- 当前书籍、当前章节、当前页/页数、当前锚点、章节正文视图；
- 是否正在保存与保存失败提示（不阻塞阅读）。

事件（Intent）：

- 进入阅读（触发 `ResumeReading`）；
- 下一页/上一页；
- 下一章/上一章；
- 应用切后台/退出（flush 进度）；
- 重试加载正文。

职责边界：

- Feature 只把当前章节/偏移作为语义锚点上报给 `SaveReadingProgress`；
- 页码由排版端口返回，Feature 不把页码写入进度；
- 失败时保留上次有效阅读状态与进度，不覆盖旧值；
- 不直接调用数据库、文件、网络或平台渲染内部；
- 退出/切后台必须先 flush（触发保存），返回前完成调用；保存失败不阻塞退出但记录状态。

### 2.6 App Host 与 uikit / libs

- **App Host**：装配 Repository/UseCase/Feature 依赖；提供 `reader/{bookId}` 路由；把应用前后台事件转给 reader 的 flush 边界；不写业务规则。
- **uikit**：阅读页容器、分页文本视图、按钮/加载/错误控件；只消费 UiState 与事件。
- **libs**：文本规范化/分页布局算法等纯能力；不访问数据库、不依赖 Feature。

---

## 3. 依赖边界

| 层/模块 | 允许依赖 | 禁止依赖 |
|---|---|---|
| `feature/bookshelf` | Core UseCase/只读模型、导航、uikit | `feature/reader` 内部、Platform、SQLite |
| `feature/reader` | Core UseCase/端口、导航、uikit | 其他 Feature 内部、Platform 具体实现 |
| Core | 无平台/UI 依赖，仅领域模型与端口 | Data/Platform/Feature/DB/文件/网络 |
| Data | Core 模型/端口、Platform 数据源端口 | Feature/UI、直接操作 Platform 细节 |
| Platform | Core/Data 端口、libs | Feature/Core 业务规则 |
| App Host | 全部装配入口 | 业务逻辑 |

> 关键检查：`feature/bookshelf` 与 `feature/reader` 不直接互相 import；跳转只通过 App Host 路由与 `bookId`。

---

## 4. 端到端流程

### 4.1 首次进入

```text
书架点击书 B
→ App Host 打开 reader/{B}
→ feature/reader 触发 ResumeReading(B)
→ BookRepository 读取 B（不存在则错误态）
→ ChapterRepository 读取目录（空则空态）
→ ReadingProgressRepository 读取进度（无）
→ 选择第 1 章、offset=0
→ LoadChapter(B, ch1, 0)
→ ChapterContentPort：缓存命中/未命中获取正文
→ 排版端口生成页面 → UiState 正常阅读
```

### 4.2 恢复已有进度

```text
ResumeReading(B)
→ 读取 progress（含 chapter_id/chapter_url/chapter_index/offset）
→ 按 §2.4 规则在当前目录定位章节
→ clampi offset → LoadChapter → 展示到对应页/位置
```

### 4.3 翻页/切章/退出保存

```text
用户翻页或切章
→ Feature 更新当前章节与字符锚点（非页码）
→ 触发保存（节流/检查点均可，设计只要求最终一致）
→ SaveReadingProgress → ReadingProgressRepository upsert
→ 应用切后台/退出 → 立即 flush
→ 保存失败：保留内存状态并记录错误，下次检查点重试；数据库旧值不被破坏
```

### 4.4 目录重排后的恢复

```text
进度保存 chapter_url = "ch5"
→ 目录更新后章节索引改变，但 ch5 URL 仍在
→ ResumeReading 先按 chapter_id，再按 chapter_url 找到新索引
→ 使用原字符偏移恢复
```

### 4.5 缓存清理

```text
清理缓存 → 仅删除 content_cache_entries 与正文文件
→ read_progress 保留
→ 再次打开同一章节：缓存未命中 → 重新取得正文 → 仍恢复到原偏移
```

---

## 5. 切片验收标准

| 编号 | 验收点 |
|---|---|
| 1 | 书架列表可展示书籍；点击进入阅读页 |
| 2 | 无进度书籍从第 1 章 offset=0 打开 |
| 3 | 翻页/切章后，切后台或退出再进入，恢复到上次章节与位置 |
| 4 | 已存进度含章节 URL 时，目录重排/插入后仍能定位到原章节 |
| 5 | 章节正文加载失败/目录为空时有明确状态，不写坏进度 |
| 6 | 清正文缓存后进度/书签仍在，重新加载正文仍恢复到原偏移 |
| 7 | 阅读页/书架不直接访问 SQLite、文件路径或平台渲染内部 |
| 8 | 旧时间戳进度写入不会覆盖新进度 |
| 9 | 删除书籍后进度随书级联清理（按数据基础规则），不产生孤儿记录 |

---

## 6. 测试设计

### 6.1 单元（Core）

- 无进度 → 第一章 0 偏移；
- 进度类型/章节 URL/索引回退顺序；
- 偏移越界夹取；
- 目录为空返回空态且不写进度；
- 过期时间戳写入被忽略。

### 6.2 仓储/数据契约（Data + Platform）

- Book/Chapter 查询与书架读模型；
- 进度 upsert 幂等、同书一条、旧时间戳不覆盖；
- 章节唯一键/FK 级联；
- 缓存元数据清理后用户表完整；
- 迁移：新装、升级、失败回滚。

### 6.3 集成（UseCase + 真实 SQLite + 文件缓存）

- 种子书籍/目录 → 首次打开 → 保存 chapter1 offset 120 → 关闭重开 → 恢复 chapter1 offset 120；
- 更新目录插入新章节/重排 → 按 URL 仍恢复原章节；
- 清缓存 → 进度仍在 → 重新加载正文；
- 正文加载失败 → 不覆盖旧进度。

### 6.4 UI / 设备

- 真实设备：书架点击 → 阅读 → 翻页 → 切后台 → 返回 → 退出重进 → 位置一致；
- 快速连续翻页/退出后无重复记录、无进度回退；
- 无网络/正文失败时界面可重试，返回书架不崩溃。

---

## 7. 设计复核记录

复核时间：2026-12-24  
复核依据：`XY-ARCH-005 v1.1` 的 C 主路径与依赖边界、`XY-SPEC-007 v2.0` 的数据基础、`XY-ARCH-003/004`、`XY-ENG-001`。

### 复核结果

1. **主路径完整**：覆盖“书架打开 → 目录/正文加载 → 阅读 → 保存进度 → 退出重进恢复”整条 C 路径；
2. **自下而上贯通**：数据表/迁移 → Platform 适配 → Data 仓储 → Core UseCase/锚点规则 → Feature 状态 → uikit/App Host 全链路均有边界；
3. **不越层**：Feature 不直连 DB/文件/渲染；Core 无平台类型；Platform 不写进度合并规则；
4. **与数据基础一致**：使用 `books/chapters/read_progress/content_cache_entries`；进度用章节锚点 + 字符偏移，不存页码；缓存与用户数据隔离；
5. **切片收敛**：未混入书源导入、搜索/详情、书签高亮、TTS、统计会话、设置页；默认阅读配置只读，不引入设置 UI；
6. **命名与结构**：表名/列名/领域模型/端口命名符合 `XY-ENG-001` 与 `XY-SPEC-007`；
7. **风险处理**：
   - 目录重排导致进度漂移 → 使用 chapter_id/chapter_url 优先匹配，index 仅回退；
   - 退出时保存失败 → 保留旧值、记录错误、下次重试，不阻塞退出；
   - 缓存清理误删 → 明确缓存写与进度写分事务，清理只作用缓存；
   - 正文加载失败 → 不写空进度，不破坏旧进度。

复核结论：**通过，可作为垂直切片实现与验收依据。**

---

## 8. 后续切片关系

本切片完成后，按主路径文档继续：

1. A 书源就绪：书源导入/启停/分组（可独立垂直切片）；
2. B 找书加书架：发现/搜索/详情 → 加入书架 → 更新目录；
3. D 订阅阅读：订阅源 → 条目 → 已读/进度；
4. E 基础维护：设置/缓存/备份恢复；
5. P1 统计：`reading_sessions` → 最近阅读 → 首页续读。

---

## 9. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 基于主路径 C 建立从数据基础到界面的垂直切片设计；完成分层、流程、验收与复核 |