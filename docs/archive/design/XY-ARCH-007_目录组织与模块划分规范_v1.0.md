# XY-ARCH-007：目录组织与模块划分规范 v1.0

> 性质：架构执行规范（目录、模块、文件粒度）
> 定位：解决“同一层内部怎么分、切片和目录是什么关系、层与层能不能混写、具体文件放哪里”
> 依据：`XY-ARCH-003 v1.1`、`XY-ARCH-004 v1.0`、`XY-ARCH-005 v1.1`、`XY-ENG-001 v1.0`、`XY-SPEC-007 v2.0`
> 适用范围：新基线 `crates/xy-reader-*`、`apps/reader-slice`；不适用于旧 `apps/android`、旧 `xy-storage`
> 日期：2026-12-24
> 状态：现行规范；新代码立即执行，存量代码按 §8 渐进迁移

---

## 0. 一页速览

本项目的架构路线确定为：

> **Clean / Hexagonal 分层 + Feature 模块化的混合架构。**

不是纯水平分层，也不是 Vertical Slice Architecture（VSA，垂直切片架构）：

- Core、Data、Platform 按**层 + 业务域/技术能力**组织；
- Feature 和 UI 按**页面/功能**组织；
- 同一业务域在各层使用相同域名，但**物理上分层存放**；
- 只有 Host 负责跨层装配；
- **不按 VS-xx 交付切片建目录**，但按业务域/用例划分模块和文件是允许且推荐的。

五条硬规则：

1. **层间物理分离**：Core、Data、Platform、Feature、UI 不合并到同一个文件或目录；依赖只能按 `XY-ARCH-004` 的矩阵单向指向。
2. **同级按域切**：Core、Data、Feature 按业务域分目录；Platform 先按技术能力分目录，再按业务域拆文件；UI 按页面/功能分目录。
3. **切片只排期**：VS-01、VS-05 等交付切片只用于计划、测试和验收，不用于生产目录命名。
4. **域内聚、域间离**：同一业务域跨切片应放在同一模块；不同业务域不塞进同一个大文件。
5. **文件有主类型**：一个文件只承担一个主要职责；`model.rs`、`usecases.rs`、`repositories.rs`、`sqlite.rs` 这类“万能文件”不再扩大，逐步拆开。

---

## 1. 术语与边界

| 术语 | 本文含义 | 是否作为目录名 |
|---|---|---|
| 层（Layer） | Core、Data、Platform、Feature、Host、UI，纵向依赖边界 | 是，以 crate 或应用内目录体现 |
| 业务域（Domain） | 稳定的业务能力，如 `library`、`reader`、`source`、`subscription`、`settings` | 是，作为层内一级目录 |
| 功能切片（Feature slice） | 面向用户的一组页面/能力，如 `bookshelf`、`book_detail`、`subscription` | 是，用于 Feature 层和 UI 页面；不等同于 VS 编号 |
| 交付切片（VS-xx） | 按既定切片表推进的实施与验收批次，如 VS-01、VS-05 | 否，只用于计划、测试文件和提交说明 |
| 用例（UseCase） | 一条业务流程，如 `AddBookToShelf`、`RefreshSubscription` | 是，可作为 Core `usecases/` 下的文件/目录名 |

### 1.1 为什么不采用纯垂直切片架构

VSA 的特点是“一个用例一个切片，把该用例用到的界面、应用逻辑、数据访问都放在同一切片内”。它适合功能彼此独立、以请求-响应或 CRUD 为主、团队较小的服务。

星阅不采用纯 VSA，原因是：

- 多平台共享同一套 Core、Data 语义，必须保持内核与平台无关；
- 书源、规则、订阅、阅读状态等领域规则复杂且跨功能复用，需要共享领域模型和端口；
- 已经选定 `XY-ARCH-004` 的标准档 + 严格档架构，层间依赖由 crate 边界强制保证；
- 需要可替换的 SQLite、排版、网络、媒体等平台实现。

因此只借鉴 VSA 的**功能内聚**思想：Feature 层和 UI 层按功能聚合；借鉴 Clean Architecture 的**依赖倒置**：Core、Data、Platform 按层分开。

---

## 2. 总体结构与依赖方向

```text
crates/
├── xy-reader-core/        # 领域模型、端口、UseCase、纯规则
├── xy-reader-data/        # 仓储实现、数据源端口、数据适配器、数据服务
├── xy-reader-platform/    # SQLite、排版、Blob、时钟等平台实现
├── xy-reader-feature/     # 按功能拆分的 UI 状态机
└── xy-reader-host/        # 组合根：装配、导航协调、对外门面
apps/
└── reader-slice/          # Slice 验证壳：UI 页面、绑定、示例夹具
```

依赖方向：

```text
apps/reader-slice ──> xy-reader-host
                           ├──> xy-reader-feature ──> xy-reader-core
                           ├──> xy-reader-data ─────> xy-reader-core
                           └──> xy-reader-platform ─> xy-reader-data + xy-reader-core
```

说明：

- **Platform → Data 是允许方向**：`xy-reader-platform` 只依赖 Data 定义的数据源端口（如 `ReaderStore` 各域子 trait、`BlobStore`）并实现它们；禁止依赖 Data 的 Repository 实现或 Feature。
- **Data 不依赖 Platform**：Data 只持有 `Arc<dyn 数据源端口>`。
- **Feature 只依赖 Core**：不依赖 Data、Platform，也不互相依赖。
- **只有 Host 与 UI 宿主知道所有具体实现**：Host 负责装配，UI 只消费 Host 暴露的状态和命令。

---

## 3. 各层内部目录规范

### 3.1 Core：`crates/xy-reader-core`

按**业务域**组织，域内再分模型、端口、用例。

```text
crates/xy-reader-core/src/
├── lib.rs
├── error.rs
├── domain/
│   ├── mod.rs
│   ├── library/
│   │   ├── mod.rs
│   │   ├── book.rs
│   │   ├── chapter.rs
│   │   ├── book_group.rs
│   │   └── reading_progress.rs
│   ├── reader/
│   │   ├── mod.rs
│   │   ├── reader_settings.rs
│   │   └── layout.rs
│   ├── search/
│   │   ├── mod.rs
│   │   ├── book_search_result.rs
│   │   └── book_detail.rs
│   ├── source/
│   │   ├── mod.rs
│   │   └── book_source.rs
│   └── subscription/
│       ├── mod.rs
│       ├── subscription_source.rs
│       └── subscription_article.rs
├── ports/
│   ├── mod.rs
│   ├── book_repository.rs
│   ├── chapter_repository.rs
│   ├── reading_progress_repository.rs
│   ├── reader_settings_repository.rs
│   ├── book_source_repository.rs
│   ├── book_group_repository.rs
│   ├── subscription_repository.rs
│   ├── feed_fetch_port.rs
│   ├── article_content_port.rs
│   ├── chapter_content_port.rs
│   ├── chapter_layout_port.rs
│   └── ...
├── usecases/
│   ├── mod.rs
│   ├── bookshelf/
│   │   └── load_bookshelf.rs
│   ├── book_detail/
│   │   ├── search_books.rs
│   │   ├── load_book_detail.rs
│   │   ├── add_book_to_shelf.rs
│   │   └── update_catalog.rs
│   ├── reader/
│   │   ├── resume_reading.rs
│   │   ├── load_chapter.rs
│   │   └── save_reading_progress.rs
│   ├── settings/
│   │   ├── load_reader_settings.rs
│   │   └── save_reader_settings.rs
│   ├── source/
│   │   ├── list_book_sources.rs
│   │   ├── import_book_sources.rs
│   │   └── update_book_source.rs
│   └── subscription/
│       ├── list_subscription_sources.rs
│       ├── add_subscription_source.rs
│       ├── refresh_subscription.rs
│       ├── list_subscription_articles.rs
│       ├── load_subscription_article.rs
│       └── save_article_progress.rs
└── rules/
    ├── mod.rs
    └── reading_anchor.rs
```

规则：

- 一个领域模型一个文件；同一聚合的紧密小类型（如 `SubscriptionSource` 与 `SubscriptionSourceDraft`）可同文件。
- 一个端口 trait 一个文件；不再把所有端口堆在 `ports.rs`。
- 一个 UseCase 一个文件；文件名使用 snake_case，与主要公开类型对应。
- `mod.rs` 只声明模块和重导出，不写实现逻辑。
- Core 禁止出现 SQL、文件路径、HTTP 类型、Slint/UI 类型和平台 API。
- 不再新增 `model.rs`、`usecases.rs`、`ports.rs` 这类跨域聚合文件；存量逐步拆分。

### 3.2 Data：`crates/xy-reader-data`

按**业务域**组织：数据源端口按域拆、Repository 按域拆、适配器与服务独立成目录。

```text
crates/xy-reader-data/src/
├── lib.rs
├── error.rs
├── store/
│   ├── mod.rs
│   ├── book_store.rs
│   ├── chapter_store.rs
│   ├── reading_progress_store.rs
│   ├── reader_settings_store.rs
│   ├── source_store.rs
│   ├── book_group_store.rs
│   ├── subscription_store.rs
│   ├── cache_store.rs
│   └── blob_store.rs
├── repositories/
│   ├── mod.rs
│   ├── book_repository.rs
│   ├── chapter_repository.rs
│   ├── reading_progress_repository.rs
│   ├── reader_settings_repository.rs
│   ├── source_repository.rs
│   ├── book_group_repository.rs
│   ├── subscription_repository.rs
│   └── content_cache_repository.rs
├── adapters/
│   ├── mod.rs
│   ├── source_import.rs
│   ├── discovery_fixture.rs
│   ├── feed_fixture.rs
│   └── article_fixture.rs
└── services/
    ├── mod.rs
    └── chapter_content.rs
```

规则：

- 每个 Repository 一个文件，一个文件一个主要实现类型；对外只暴露端口的实现能力。
- 原 34 个方法的 `ReaderStore` 按域拆成多个窄 trait；Platform 的 `SqliteReaderStore` 可以做一个统一结构体，在多个文件中分别实现各域 trait。
- 实现类不新增 `XxxImpl` 命名，按 `XY-ENG-001` 使用 `DefaultBookRepository`、`DefaultSubscriptionRepository` 等名称；存量 `*Impl` 在拆分时一并更名。
- 数据适配器（如 Legado 导入、订阅抓取、搜索/详情夹具）放 `adapters/`；测试专用夹具不默认从生产 `lib.rs` 导出，优先迁到独立 fixture 模块或后续独立 crate。
- Data 不出现 SQL、SQLite 驱动、文件路径和 UI 类型。
- `DataError` 转换为 `ReadingError` 时保留可区分的错误语义，不把所有错误压成一个 `Storage`。

### 3.3 Platform：`crates/xy-reader-platform`

先按**技术能力**分目录，再在能力内按业务域/存储对象拆文件。

```text
crates/xy-reader-platform/src/
├── lib.rs
├── clock/
│   ├── mod.rs
│   └── system_clock.rs
├── blob/
│   ├── mod.rs
│   └── file_blob_store.rs
├── layout/
│   ├── mod.rs
│   └── text_layout.rs
└── database/
    ├── mod.rs
    ├── connection.rs
    ├── migrations/
    │   ├── mod.rs
    │   ├── 0001_reader_slice_baseline.sql
    │   ├── 0002_create_app_settings.sql
    │   ├── 0003_create_source_management.sql
    │   ├── 0004_create_book_groups.sql
    │   └── 0005_create_subscriptions.sql
    ├── mappers/
    │   ├── mod.rs
    │   ├── book_mapper.rs
    │   ├── source_mapper.rs
    │   ├── subscription_mapper.rs
    │   └── ...
    └── stores/
        ├── mod.rs
        ├── book_store.rs
        ├── chapter_store.rs
        ├── reading_progress_store.rs
        ├── reader_settings_store.rs
        ├── source_store.rs
        ├── book_group_store.rs
        ├── subscription_store.rs
        └── cache_store.rs
```

后续新增网络、规则引擎、阅读渲染等平台能力时，按同样方式增加 `network/`、`ruleengine/`、`reader/`，不往 `database/` 里塞。

规则：

- `sqlite.rs` 不再扩大；按迁移、映射、域 Store 拆成多个文件。
- 迁移文件按 `XY-ENG-001` §6.3 命名，一个迁移文件只做一组相关变更；已发布迁移禁止回改。
- 每个域 Store 文件只实现 Data 对应域的数据源 trait，不写业务规则、不调用 Repository。
- `SqliteReaderStore` 如保留为统一结构体，只负责持有连接；各域 trait 实现在 `database/stores/<domain>_store.rs`。
- Platform 不依赖 Feature，也不依赖 Data 的 Repository 实现。

### 3.4 Feature：`crates/xy-reader-feature`

按**产品功能**组织；小功能可单文件，超过约 250–300 行再拆 `state` / `feature` / 辅助模块。

```text
crates/xy-reader-feature/src/
├── lib.rs
├── bookshelf/
│   ├── mod.rs
│   ├── state.rs
│   └── feature.rs
├── search/
│   └── mod.rs
├── book_detail/
│   └── mod.rs
├── source/
│   └── mod.rs
├── settings/
│   └── mod.rs
├── reader/
│   ├── mod.rs
│   ├── state.rs
│   ├── feature.rs
│   └── paging.rs
└── subscription/
    ├── mod.rs
    ├── state.rs
    ├── feature.rs
    └── media.rs
```

规则：

- 一个功能一个目录/模块；禁止跨 Feature 直接 import 状态、Feature 结构体或页面。
- 每个 Feature 只依赖 Core 的模型、端口与 UseCase，不直接操作 `ReaderStore`、SQLite、文件或平台 API。
- State 与 Feature 状态机可以同文件（小功能）；文件变大时拆 `state.rs`、`feature.rs`，纯计算辅助放独立文件。
- 状态类型统一使用 `XxxState` 或 `XxxUiState` 之一，不混用；具体命名按 `XY-ENG-001`，迁移时统一。
- 重复的翻页/保存/错误处理逻辑抽到同 Feature 内辅助模块，不复制到多个 Feature。

### 3.5 Host：`crates/xy-reader-host`

只做组合根，保持薄。

```text
crates/xy-reader-host/src/
├── lib.rs          # 对外门面：Feature 访问入口与命令
├── bootstrap.rs    # 装配 Platform/Data/Core/Feature，初始化示例数据
└── error.rs
```

规则：

- Host 可以知道所有层和具体实现；只做依赖装配、生命周期、根导航/流程协调，不写业务规则。
- Host 不公开裸 `SqliteReaderStore` 或 `store()`；UI 只能拿到 Feature 状态和命令入口。
- 示例书初始化、测试数据准备放 `bootstrap` 或 Data/独立 fixture，不放 UI，也不由 UI 直接写 `books`/`chapters`。
- Host 注入统一的 `Clock`；UI 和 Feature 不各自调用系统时间。

### 3.6 UI：`apps/reader-slice`

按**页面/功能**组织，`main.rs` 只做启动。

```text
apps/reader-slice/
├── src/
│   ├── main.rs                 # 启动、窗口、加载 app.slint、绑定入口
│   ├── app_state.rs
│   ├── bindings/
│   │   ├── mod.rs
│   │   ├── bookshelf.rs
│   │   ├── search.rs
│   │   ├── book_detail.rs
│   │   ├── source.rs
│   │   ├── subscription.rs
│   │   ├── reader.rs
│   │   └── settings.rs
│   └── fixtures/
│       └── sample_source.rs    # 示例适配器，不塞入 main.rs
└── ui/
    ├── app.slint               # 只做根布局和页面切换
    ├── pages/
    │   ├── BookshelfPage.slint
    │   ├── SearchPage.slint
    │   ├── BookDetailPage.slint
    │   ├── SourcePage.slint
    │   ├── SubscriptionSourcesPage.slint
    │   ├── SubscriptionArticlesPage.slint
    │   ├── SubscriptionReaderPage.slint
    │   └── ReaderPage.slint
    └── components/
        ├── BookCard.slint
        ├── SourceCard.slint
        └── ...
```

规则：

- `main.rs` 只保留入口和绑定调用；每个页面/功能的回调、状态映射放 `bindings/<feature>.rs`。
- `app.slint` 只保留根布局与页面切换；页面和可复用组件拆到 `pages/`、`components/`。
- UI 不直接访问 `ReaderStore`/SQLite，不直接写任何表；只读 Feature 状态、发命令。
- `SampleSource` 等验证夹具放 `fixtures/`；正式产品 UI 后续按平台放 `apps/<platform>`，共享 `xy-reader-host` 与各 Feature。
- UI 壳的 Slint 文件仅承担渲染与交互，不写数据规则。

---

## 4. 切片、业务域与目录的关系

### 4.1 VS 交付切片不建目录

| 切片 | 落地业务域 | 生产目录归属 |
|---|---|---|
| VS-01 C 阅读续读 | Reader | `core/domain/reader`、`core/usecases/reader`、`feature/reader` |
| VS-02 E1 基础阅读设置 | Reader / Settings | `core/domain/reader`、`feature/settings` |
| VS-03 A 书源就绪 | Source | `core/domain/source`、`core/usecases/source`、`feature/source` |
| VS-04 B 找书加书架 | Library / BookDetail | `core/domain/library`、`usecases/book_detail`、`feature/search`、`feature/book_detail`、`feature/bookshelf` |
| VS-05 D 订阅阅读 | Subscription | `core/domain/subscription`、`core/usecases/subscription`、`feature/subscription` |

规则：

- 不新建 `vs01/`、`vs05/`、`subscription_vs05.rs`、`bookshelf_v2.rs` 这类以交付批次或迭代号命名的生产目录/文件。
- 同一业务域被多个切片扩展时，都落在该域已有的目录中；例如订阅 P1 的收藏/阅读记录继续放 `subscription` 域。
- 新切片横跨多个域时，按域分别落位，不要求所有文件同属一个“切片目录”。
- 禁止保留旧路径空壳转发或“新版/旧版”并存副本；迁移完成即删除旧文件。

### 4.2 功能/用例切片的允许形式

“功能切片”可以作为**层内**目录/文件单位：

```text
core/usecases/subscription/refresh_subscription.rs
feature/subscription/feature.rs
data/repositories/subscription_repository.rs
platform/database/stores/subscription_store.rs
```

不允许的是把不同层合并到同一物理目录（如把 Slint 页面、SQL、UseCase 混在 `subscription/` 一个目录里）。

### 4.3 测试与切片

测试可以按交付切片/主路径分文件，因为一次切片就是一组验收场景：

```text
crates/xy-reader-host/tests/
├── a_source_ready.rs
├── b_find_and_add_book.rs
├── c_reading_resume.rs
├── d_subscription.rs
└── ...
```

规则：

- 生产代码按业务域，测试文件按切片/主路径命名是允许的。
- 测试名遵循 `XY-ENG-001` 的行为 + 条件 + 结果风格。
- 一个集成测试文件对应一条主路径；过长的 `reader_slice.rs` 在后续切片落地时按主路径拆分。
- 层内单元测试放模块内 `#[cfg(test)]` 或镜像的测试目录；Data/Feature 的核心规则逐步补单测，不只依赖 Host 集成测试。

---

## 5. 文件拆分与合并标准

### 5.1 应当拆分

满足任一条件即应拆文件：

- 一个文件包含多个不相关的主要公开类型（如多个 Repository、多个 UseCase、多个业务域模型）；
- 一个文件承担多个变化原因（如同时包含 SQL、数据映射和多个域 SQL 逻辑）；
- 一个文件混入多个层或跨层调用；
- 超过约 300 行且能按业务域、职责或主要类型自然切分；
- 为了测试必须绕过大量无关状态或依赖。

### 5.2 可以合并

同时满足以下条件的小文件可以暂不拆，避免过度碎片化：

- 同一聚合/同一契约的紧密小类型，例如模型与对应 Draft/Command；
- 小 Feature 的 State 与 Feature 状态机（少于约 250 行）；
- 同一张表的行映射与单域 Store 辅助函数；
- 拆分后每个文件只有几行且没有独立变化原因。

### 5.3 禁止的“万能文件”

以下文件名/形式不得新增，并应在迁移中拆除：

- `model.rs`（混合多个业务域模型）
- `usecases.rs`（混合多个域用例）
- `ports.rs`（所有端口一锅端）
- `repositories.rs`（多个 Repository 实现一锅端）
- `sqlite.rs`（迁移、映射、所有域 SQL 一锅端）
- `utils.rs`、`helpers.rs`、`common.rs`、`misc.rs`（无 owner 通用文件）
- `main.rs` 内按页面/功能不断追加所有回调的写法
- `app.slint` 内不断追加所有页面和组件的写法

---

## 6. 文件与类型命名约定（引用 `XY-ENG-001`）

- 目录小写；Rust 文件名 snake_case；Slint 组件文件 PascalCase 且与组件名一致。
- 文件名与主类型同名或使用明确的能力/域名称，如 `subscription_repository.rs`、`refresh_subscription.rs`、`SubscriptionReaderPage.slint`。
- Repository 实现使用 `DefaultXxxRepository` / `SqliteXxxRepository` 等；禁止新增 `XxxImpl`。
- 数据源 trait 按域命名，如 `BookStore`、`ChapterStore`、`SubscriptionStore`，或统一后缀 `LocalBookDataSource`；同一 codebase 内统一一种。
- `mod.rs` 只做模块声明与 `pub use` 重导出，不写函数体。
- `lib.rs` 只做模块声明、公共重导出与 crate 级文档注释，不放业务实现。
- 端口与 UseCase 命名按 `XY-ENG-001` 执行；存量名称不因本文件强制批量改名，但新增和重构时逐步统一。
- 注释/模块文档与实际切片、schema 版本同步更新（`lib.rs`、`main.rs` 等文件头不得停留在 VS-01 文案）。

---

## 7. 依赖与可见性检查表

| 检查项 | 要求 | 违反示例 |
|---|---|---|
| Core 依赖 | 仅纯库；不出现 Platform/Data/UI/IO | Core import SQLite、Slint |
| Data 依赖 | 仅 Core + 纯库；不出现 Platform/Feature/UI | Data import `SqliteReaderStore` |
| Platform 依赖 | Core + Data（只实现其数据源/端口） + 技术库 | Platform 调用 Repository 实现或 Feature |
| Feature 依赖 | 仅 Core；不互引 Feature | `subscription` import `reader` 状态 |
| UI 依赖 | 只通过 Host 暴露的状态与命令；不直接写数据库/文件/网络 | UI 调 `host.store()` 写表 |
| Host 依赖 | 可以知道所有层；不写业务规则 | Host 内写订阅刷新规则 |
| 依赖例外 | 任何偏离 `XY-ARCH-004` 矩阵的依赖需 ADR + 退出条件 | 无 ADR 直接加 `feature → platform` |

可见性：

- Rust 子模块类型默认私有/`pub(crate)`，只在 `lib.rs` 按需 `pub use`；不为“以后可能用”提前公开。
- Platform 的具体类型不暴露到 Host 以外；Host 不对外暴露 `SqliteReaderStore`、`FileBlobStore` 等具体实现。
- Feature 内部辅助函数私有；跨 Feature 共享业务逻辑下沉 Core，而不是互相调用私有模块。

---

## 8. 存量迁移路线

原则：**新代码立即按本规范；旧代码只做结构拆分和行为等价重构，不改业务行为；每步测试全绿再继续。**

### P0：堵边界漏洞

1. `apps/reader-slice/src/main.rs` 移除 `host.store()` 直接读写，把示例书初始化迁到 `xy-reader-host/src/bootstrap.rs` 或 Data 启动服务。
2. Host 移除公开的 `store()` 访问器；Host 只暴露各 Feature 状态与命令。
3. `SampleSource` 等夹具迁到 `apps/reader-slice/src/fixtures/`。
4. UI 时间改为从 Host/`Clock` 获取，不在页面入口自建 `now_ms`。

### P1：拆 Platform 与 Data

1. `platform/src/sqlite.rs` 拆为 `database/connection.rs`、`migrations/`、`mappers/`、`stores/<domain>_store.rs`。
2. `data/src/store.rs` 的 34 方法 `ReaderStore` 拆为各域数据源 trait；`SqliteReaderStore` 分文件实现。
3. `data/src/repositories.rs` 拆为一个 Repository 一个文件；存量 `*Impl` 更名为 `DefaultXxxRepository`。
4. 测试夹具从生产导出中隔离；`DataError` 映射保留错误语义。

### P2：拆 Core、Feature 与 UI

1. `core/src/model.rs`、`ports.rs`、`usecases.rs` 按域拆入 `domain/`、`ports/`、`usecases/`；订阅域不再放 crate 根。
2. `feature/src/reader.rs`、`subscription.rs` 等超过约 300 行的文件拆 `state.rs`、`feature.rs` 和辅助模块；统一 State 命名。
3. `apps/reader-slice/src/main.rs` 拆 `bindings/<feature>.rs`；`ui/app.slint` 拆 `pages/` 与 `components/`。
4. `crates/xy-reader-host/tests/reader_slice.rs` 按主路径拆测试文件。
5. 更新所有过期文件头注释；`cargo fmt`、`cargo clippy` 纳入检查。

迁移顺序可按切片推进，但**新增代码不再进入待拆的大文件**；迁移某域时一并遵循本规范。

---

## 9. 例外、评审与变更

1. 任何偏离本规范的依赖或目录合并，必须按 `XY-ARCH-004` §6.3 记录 ADR：范围、原因、替代成本、退出条件；不得以“临时”名义长期保留。
2. 代码评审必须检查：
   - 新增文件是否落在正确层和业务域；
   - 是否把多个主要类型塞入一个文件；
   - 是否产生 Feature 互引、UI 直写数据库、Core/Data 引用平台实现；
   - 是否以 VS 编号或 `v2/new` 命名生产文件；
   - 是否更新了对应索引/实现记录与过期注释。
3. 目录迁移完成后更新 `00-项目文档总索引.md` 与相关实现记录；本文件作为目录与模块划分的唯一依据，与 `XY-ARCH-005`（职责边界）、`XY-ENG-001`（命名与代码细则）配套使用。

---

## 10. 复核记录

- 与 `XY-ARCH-003 v1.1`：一致（Platform 按技术能力分目录，Data 不依赖 Platform，Platform 实现 Data 端口）。
- 与 `XY-ARCH-004 v1.0`：一致（依赖矩阵允许 Platform → Data 实现数据源端口；Core/Data 严格档；不做纯 VSA）。
- 与 `XY-ARCH-005 v1.1`：一致（主路径边界、数据归属、Feature 隔离规则不变；本文件补充目录落位）。
- 与 `XY-ENG-001 v1.0`：一致（一文件一主类型、禁止 `XxxImpl`、迁移与数据库命名、格式化与静态检查）。
- 与 `XY-SPEC-007 v2.0`：一致（按切片最小数据基础落地，不预建未使用域）。

## 11. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 首次发布：明确“Clean/Hexagonal 分层 + Feature 模块化”路线；规定各层目录、切片与目录关系、文件拆分合并标准、依赖检查表与存量迁移路线 |