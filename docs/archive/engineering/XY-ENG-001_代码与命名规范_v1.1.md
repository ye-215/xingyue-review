# XY-ENG-001：代码与命名规范 v1.1

> 性质：现行工程规范（新代码生效；旧代码采用棘轮迁移）
> 适用范围：项目内所有语言与模块（Kotlin/Java、Rust、Slint/QML、SQL、JSON 等）
> 关联依据：`XY-ARCH-003：MD3 优化后的结构体系 v1.1`、`XY-ARCH-004：多平台 Legado 类项目架构分档与实施依据 v1.0`、`XY-ARCH-007 v2.0`、`XY-ADR-0012`
> 日期：2026-12-25

---

## 0. 总则

代码规范的统一原则：

> **代码按语言习惯命名，业务按统一术语命名，边界按外部协议命名；名字表达“是什么 / 做什么 / 为什么”，不表达技术类型或临时状态。**

规范用语：

- **必须**：硬约束，CI 或评审阻断；
- **应当**：默认遵守，例外需说明理由；
- **可以**：按收益选择；
- **禁止**：不允许出现；
- 旧代码例外：允许存在，但违规引用数只降不升（棘轮），新代码不得新增。

所有规范以“可读性、可搜索性、可测试性、兼容边界清晰”为目标，不为了命名形式牺牲业务语义。

---

## 1. 四条核心原则

### 1.1 领域术语优先

同一业务概念全项目只使用一个英文词，禁止同义词混用：

- `book` / `novel` 不混用；
- `bookSource` / `source` / `site` / `origin` 不混用；
- `rss` / `feed` 按定义区分，不随手替换；
- 搜索结果书籍统一用 `SearchBook`，不叫 `ResultBook` / `BookResult` 两种。

领域术语发生新增或变更时，必须同步更新本文件 §2 术语表。

### 1.2 清晰优先于简短

允许的行业通用缩写：

`Id`、`Url`、`Uri`、`Http`、`Json`、`Html`、`Css`、`XPath`、`Toc`、`Rss`、`Tts`、`Db`、`Ui`、`Api`

但复合词中使用常规大小写形式：

- 类名：`BookSourceUrl` 而非 `BookSourceURL`；
- 变量/属性：`bookId`、`sourceUrl`；
- 常量：`MAX_PAGE_SIZE`、`HTTP_TIMEOUT_MS`。

禁止：

- 拼音和拼音缩写：`shuyuan`、`bssrc`；
- 自造缩写：`bs`、`chp`、`rdPrg`；
- 无信息量命名：`data`、`info`、`obj`、`temp`、`item`、`val`、`value`、`result`（除非确实就是通用结果类型）。

### 1.3 按语言惯例写大小写

不要求所有语言大小写一致，但同一术语必须保持语义一致：

| 语言/场景 | 变量/函数 | 类型/组件 | 常量/枚举值 | 文件 |
|---|---|---|---|---|
| Kotlin / Java | `camelCase` | `PascalCase` | `UPPER_SNAKE_CASE` | 与主类型同名 `PascalCase` |
| Rust | `snake_case` | `UpperCamelCase`（含 trait） | `SCREAMING_SNAKE_CASE` | `snake_case` |
| Slint / QML | 属性 `camelCase` | 组件 `PascalCase` | — | 组件同名 `PascalCase.slint` |
| SQL | `snake_case` | — | — | 版本号前缀 + `snake_case` |
| JSON 外部协议 | 保持协议原字段 | — | — | — |
| 资源文件 | `snake_case` | — | — | 带 owner 前缀 |

### 1.4 命名长度跟作用域匹配

- 局部短变量：`book`、`chapterId`、`source`；
- 公共 API / 跨模块类型：写完整语义，如 `BookSourceSearchResult`；
- 循环索引允许 `i`、`j`、`k`；数学公式允许约定字母；
- 除上述情况外，禁止单字母变量；
- 名字长度不设硬上限，但禁止为了短而牺牲语义。

---

## 2. 领域术语表

以下为核心术语基准；新增术语必须先登记后使用。

| 业务概念 | 统一代码名 | 说明 |
|---|---|---|
| 书籍 | `Book` | 不叫 `Novel`、`BookInfo` |
| 书源 | `BookSource` | 不叫 `SourceInfo`、`Site` |
| 书源分组 | `BookSourceGroup` | 不用 `SourceCategory` 混用 |
| 书籍分组 | `BookGroup` | 书架分组 |
| 章节 | `Chapter` | 章节正文用 `ChapterContent` |
| 卷 | `Volume` | 可选 |
| 目录 | `Toc` / `TocItem` | 目录项不用 `CatalogItem` 混用 |
| 发现 | `Explore` | 发现页/发现源 |
| 发现分类 | `ExploreCategory` | 不用 `FindType` |
| 搜索 | `Search` | — |
| 搜索结果书籍 | `SearchBook` | — |
| 书源详情 | `BookDetail` | — |
| 阅读进度 | `ReadProgress` | 不叫 `ReadingPosition` 混用 |
| 书签 | `Bookmark` | — |
| 高亮/标注 | `Highlight` | — |
| 替换净化规则 | `ReplaceRule` | — |
| 目录规则 | `TxtTocRule` | TXT 目录规则 |
| 校验规则 | `CheckRule` | 书源校验相关 |
| 订阅 | `Subscription` | 不叫 `Rss`；RSS 只是订阅源类型之一 |
| 订阅源 | `SubscriptionSource` | — |
| 订阅文章/条目 | `FeedArticle` | 文章/音频/视频/漫画统一订阅条目模型可叫 `FeedItem` |
| 书源检索结果 | `SourceSearchResult` | — |
| 缓存 | `Cache` | 不叫 `TempData` |
| 用户设置 | `Settings` | 用户可见设置 |
| 本地偏好 | `Preferences` | 主题、布局等偏好 |
| 技术配置 | `Config` | 非用户配置 |
| 规则引擎 | `RuleEngine` | — |
| 阅读渲染宿主 | `ReaderHost` | 平台岛契约 |

---

## 3. 变量、常量与函数命名

### 3.1 变量

- 使用名词或名词短语：`book`、`chapterList`、`sourceUrl`、`readingProgress`；
- 集合命名表达集合语义：统一使用复数 `books`、`sources`、`chapters`；避免 `bookList` 与 `books` 混用；
- Map 命名体现 key/value 语义：`chapterById`、`sourceByUrl`；
- 临时中间变量限制在短作用域内，且仍要有意义；
- 禁止类型前缀与匈牙利命名：`strName`、`mBook`、`bValid`、`intCount`；
- 禁止否定式布尔命名：`notEmpty`、`noError`、`disable`；改用肯定语义 + `is/has/can/should`。

### 3.2 布尔值

使用 `is` / `has` / `can` / `should` 前缀：

```text
isLoading
isEnabled
isCompleted
hasNextChapter
hasCachedContent
canRetry
shouldRefresh
```

避免：

```text
flag
enable
valid
empty
errorFlag
```

### 3.3 常量

- `UPPER_SNAKE_CASE`；
- 表达含义和单位：`MAX_PAGE_SIZE`、`HTTP_TIMEOUT_MS`、`CACHE_TTL_SECONDS`、`DEFAULT_FONT_SIZE_SP`；
- 禁止裸数字魔法值：使用具名常量或配置项；
- 常量分组按 owner，不建全局 `Constants` 大杂烩；归属对应 Feature/Core/Platform。

### 3.4 函数

函数名以**动词开头**，并按语义区分动作：

| 语义 | 命名 | 说明 |
|---|---|---|
| 同步便宜读取 | `getXxx()` | 不发起 I/O，通常不失败 |
| 查找 | `findXxx()` | 可能返回空 |
| 本地查询 | `loadXxx()`、`queryXxx()`、`listXxx()` | 读本地/数据库 |
| 远程获取 | `fetchXxx()`、`requestXxx()` | 可能走网络 |
| 搜索 | `searchXxx()` | — |
| 创建/添加 | `createXxx()`、`addXxx()` | — |
| 更新/保存 | `updateXxx()`、`saveXxx()` | `save` 持久化；`update` 修改已有 |
| 删除/清理 | `removeXxx()`、`deleteXxx()`、`clearXxx()` | `remove` 移除单项；`clear` 清空集合 |
| 解析/转换 | `parseXxx()`、`formatXxx()`、`mapXxx()`、`toXxx()` | 纯转换优先 `toXxx` |
| 校验 | `validateXxx()`、`checkXxx()` | 返回结果/错误，不只打日志 |
| 刷新/同步 | `refreshXxx()`、`syncXxx()` | `refresh` 重拉并更新；`sync` 双向/队列 |
| 注册/监听 | `registerXxx()`、`observeXxx()`、`subscribeXxx()` | — |
| 回调 | `onXxx()` | 如 `onBookSourceChanged` |
| 判断谓词 | `isXxx()`、`hasXxx()`、`canXxx()` | 返回布尔 |

禁止万能动词：

```text
handleXxx()
processXxx()
doXxx()
dealXxx()
getData()
```

除非该函数确实是通用调度入口，并能在名字中说明“处理什么”。

### 3.5 异步函数

- 函数名表达业务动作，不额外加 `Async` 后缀（语言已有 `suspend`/`async` 语义时）；
- 返回流/状态监听的函数用 `observeXxx()` 或 `flowXxx` 风格，并全项目统一一种；
- 避免 `getXxxAsync()` 与 `loadXxx()` 混用。

### 3.6 泛型参数

- 单个泛型：`T`；
- 多个泛型：含义明确的短词，如 `TItem`、`TResult`、`TError`；
- 领域泛型禁止无意义 `T1`、`T2`。

---

## 4. 类型与架构组件命名

### 4.1 边界模型后缀

| 类型 | 命名 | 位置 |
|---|---|---|
| 网络对象 | `XxxDto` | `platform/*/network` |
| 数据库行对象 | `XxxEntity` / `XxxRow` | `platform/*/database` |
| 数据层边界对象 | `XxxRecord` | `data/*/model` |
| 领域模型 | 业务名词本身：`Book`、`BookSource`、`Chapter` | `core/*/model` |
| UI 状态 | `XxxUiState` | `feature/*/impl` |
| 用户意图 | `XxxIntent` | `feature/*/impl` |
| 一次性效果 | `XxxEffect` | `feature/*/impl` |
| 领域错误 | `XxxError` | `core` |
| 技术异常 | `XxxException` | `platform`/底层 |
| 领域事件 | 过去式 `XxxChangedEvent`、`XxxUpdatedEvent` | `core` |
| 查询 | `XxxQuery` | `core` / `data` |
| 查询结果 | `XxxResult` | `core` / `data` |
| 领域服务 | `XxxService` | `core` |

规则：

- 领域模型不叫 `XxxModel`，直接用业务名；
- `Dto` / `Entity` / `Record` 必须在边界层完成映射，不穿透到 UI；
- 领域错误与技术异常分开：`BookSourceParseError` 是业务/端口错误，`SqliteException` 是技术异常；
- 事件名用过去式，表示“已经发生”。

### 4.2 后端/端口/适配器

统一后缀，不混用 `Manager`、`Handler`、`Gateway`、`Repository`：

```text
UseCase:
  ImportBookSourceUseCase
  SearchBooksUseCase
  RefreshSubscriptionUseCase

Core 端口:
  BookRepository
  BookSourceRepository
  ReadProgressRepository
  RuleEngine
  FileAccess
  ReaderHost

Data 数据源端口:
  BookLocalDataSource
  BookRemoteDataSource
  BookSourceRemoteDataSource

Platform 实现:
  RoomBookLocalDataSource
  SqliteBookLocalDataSource
  HttpBookRemoteDataSource
  RhinoRuleEngine
  QuickJsRuleEngine
  AndroidReaderHost
  JvmFileAccess

Repository 实现:
  OfflineBookRepository
  DefaultBookRepository
  FakeBookRepository
```

约束：

- 接口不加 `I` 前缀：`IBookRepository` 禁止，`BookRepository` 正确；
- 实现类优先“技术 + 能力 + 角色”：`RoomBookLocalDataSource`；
- 确实没有技术差异的复合实现可用 `DefaultXxx`；
- 禁止 `XxxImpl`、`XxxImpl2`、`XxxManager2`；
- `Manager` 只用于有生命周期/资源释放/协调职责的对象；
- `Helper` / `Utils` 只允许无状态纯函数工具，且必须有明确主题；`CommonUtils`、`Utils` 禁止；
- `Service` 只用于长期运行的领域服务、系统服务或平台服务，不用来装普通函数；
- 端口不要再混用 `Port` 后缀：若项目采用 `BookRepositoryPort` 命名，则全项目统一；不允许接口有的叫 `XxxRepository`、有的叫 `XxxRepositoryPort`。

### 4.3 Feature 组件

```text
ShelfUiState
ShelfIntent
ShelfEffect
ShelfStateHolder
ShelfRouteHost
ShelfScreen
ShelfRoute
```

规则：

- 前缀使用 Feature 业务名，如 `Shelf`、`Reader`、`BookSource`；
- 子组件放 `components/`，命名体现用途：`BookCover`、`ChapterList`；
- 弹窗/弹层：`XxxDialog`、`XxxSheet`；
- 禁止 `Page1`、`Screen2`、`NewShelfScreen`、`ShelfScreenV2` 这类迭代名。

### 4.4 模型命名与配置

| 概念 | 命名 |
|---|---|
| 技术配置 | `XxxConfig` |
| 用户可见设置 | `XxxSettings` |
| 本地偏好 | `XxxPreferences` |
| 状态快照 | `XxxSnapshot`（确实需要时） |
| 表格行 | `XxxRow` / `XxxEntity` |
| 平台能力 | 业务名 + 能力后缀：`FileAccess`、`RuleEngine` |

---

## 5. 文件、目录、包与资源命名

### 5.1 源文件

- 一个文件一个主要公开类型，文件名与主类型同名；
- 同一契约的紧密小类型可放一个文件，如 `ShelfContract.kt` 包含 `ShelfUiState`、`ShelfIntent`、`ShelfEffect`；
- 测试文件 `<TypeName>Test.kt`；
- 集成/流程测试 `<FlowName>IntegrationTest.kt`；
- 禁止 `Utils.kt`、`Helper.kt`、`Misc.kt`、`Temp.kt`、`Common.kt`；
- Slint 组件文件 `ReaderPage.slint`、`BookCard.slint`，与组件名一致。

### 5.2 目录、模块与包

- 目录小写；Gradle 模块/kebab：`feature:book-source`、`core:book-source`、`data:book`；
- 包名全小写、无连字符：`feature.shelf`、`core.source`、`data.book`、`platform.android.database`；
- 目录按 Feature/能力组织，不按 `controllers/`、`services/`、`utils/` 横向堆放；
- 禁止无 owner 的通用模块：`core:common`、`core:utils`、`shared:base`；
- 模块或包迁移后旧路径不得保留空壳转发，除非有明确兼容期限与删除条件。

### 5.5 引擎 crate 命名（1.0 目标白名单，`XY-ADR-0015` / `XY-ARCH-007 v2.0 §2.8`）

- 引擎 crate 统一用 `xy-reader-<capability>`（小写连字符），目标 11 个：`model`、`text`、`local`、`render`、`rule`、`js`、`net`、`source`、`store`、`app`、`platform`；当前已全部落位；
- crate 内模块用 `snake_case`，目录按 `XY-ARCH-007 v2.0` §2.7（已落位）与 §2.8（目标 11 crate）；
- 一个文件一个主要变化原因，新文件 ≤400 行；禁止 `utils.rs`/`helpers.rs`/`common.rs`/`misc.rs`；
- E1–E5 先落位 model/rule/js/net/source 5 个引擎 crate；E6-M5 按 `XY-ARCH-007 v2.0 §2.8` 与 `XY-PLAN-014（补充 2）` 已落位 `xy-reader-store/text/local/render/app`（M5-2/M5-3/M5-4 完成）；旧四件与 app `test-support` 的 `Legacy` 回退在 M5-5 删除（`platform::source_bridge` 已于 M5-3 删除）；1.0 发布前 `xy-reader-*` 达到 11 个，并交付 `apps/reader-desktop`/`apps/xy-doctor`，不保留运行时 `Legacy`。

### 5.3 资源命名

- 统一 owner 前缀：`feature_reader_`、`core_source_`、`uikit_`；
- 图标：`ic_<name>`；背景：`bg_<name>`；颜色：`color_<semantic>`；
- 字符串：`feature_<feature>_<context>_<purpose>`；
- 测试夹具：`sample_<content>_<scenario>.json` / `.txt` / `.epub`；
- 临时/实验资源不得留在正式资源目录。

### 5.4 测试命名

测试名表达“行为 + 条件 + 结果”：

```text
importSource_whenJsonMalformed_returnsParseError
search_whenOneSourceTimesOut_keepsOtherSourceResults
migrate_fromV2ToV3_preservesReadProgress
openBook_whenProgressMissing_startsFromFirstChapter
```

禁止：

```text
test1
testImport
testBookSourceOk
helperTest
```

测试文件与生产代码包结构镜像；测试数据使用描述性名称。

---

## 6. 数据库、JSON 与 Legado 兼容命名

### 6.1 外部协议与内部模型分离

Legado JSON 字段必须保持原样，不得为“内部好看”修改协议名：

```json
{
  "bookSourceName": "...",
  "bookSourceUrl": "...",
  "bookUrlPattern": "..."
}
```

解析边界：

```text
Legado JSON → BookSourceDto（保持协议字段）
           → BookSource（统一领域模型）
```

禁止把 `bookSourceUrl`、`bookSourceName` 这类协议命名带进 Core/Feature；映射只在 DTO/Adapter 内完成。

### 6.2 数据库命名

新建表/列建议：

- 表名：`snake_case` 复数，如 `book_sources`、`chapters`、`read_progress`、`replace_rules`；
- 列名：`snake_case`，如 `book_source_id`、`created_at`、`updated_at`；
- 主键：`id`；外键：`<entity>_id`；
- 索引：`idx_<table>_<columns>`；唯一索引：`uq_<table>_<columns>`；
- 迁移文件：`0001_create_books`、`0002_add_source_group`，顺序递增、不可回改。

兼容例外：

- 如果必须兼容 Legado 既有数据库/导出格式，**已有表名、列名不得随意重命名**；
- 保持兼容 schema 原样，由 Entity/Adapter 映射到内部领域模型；
- 历史命名例外登记在迁移文档或本文件附表中；
- 新增列遵循新规范，除非整表以兼容原样保留。

### 6.3 迁移与 schema 版本

- 一个迁移文件只做一组相关变更；
- 已发布迁移文件禁止修改，只能新增后续迁移；
- 文件名能看出内容：`0003_add_read_progress_updated_at`；
- 跨平台共享 schema 语义时，迁移名称与顺序必须一致。

---

## 7. 其他代码规范

### 7.1 不可变与可见性

- 默认不可变：Kotlin 优先 `val`、只读集合；Rust 优先不可变绑定和借用；UI State 必须不可变；
- 默认最小可见性：`private` / `internal`，只有真实跨模块消费者才 `public`；
- 不为了“以后可能用”提前暴露公共 API；
- 禁止可变全局单例保存业务状态；共享状态必须有明确 owner 和生命周期。

### 7.2 函数与结构

- 一个函数只做一件事；建议不超过 40–60 行，超长考虑拆分；
- 嵌套建议不超过 4 层，用提前返回降低嵌套；
- 避免布尔开关参数控制多个行为，改用枚举/具名参数/独立函数；
- 公共函数写清返回类型和错误语义；
- 参数超过 3–4 个时考虑具名参数或参数对象，但不要为参数建无意义 DTO。

### 7.3 错误与异常

- 禁止空 `catch`、吞异常、只打日志继续执行；
- 技术异常必须在 Adapter 翻译为端口错误；
- 领域错误使用 `XxxError`，技术异常使用 `XxxException`，不混用；
- 错误信息包含可定位字段（`bookId`、`sourceId`、`errorCode`），但不得泄漏隐私或整章正文。

### 7.4 注释与文档

- 注释解释“为什么”和约束，不复述代码；
- 公共契约、端口、复杂兼容逻辑写 KDoc/doc comment；
- 兼容 Legado 的特殊行为必须写清来源与测试用例；
- TODO 必须带 owner/单号：`TODO(xy-123): 移除旧路径`；
- 禁止大段注释掉的代码；删除不了就说明原因和删除条件。

### 7.5 日志与埋点

- 事件使用结构化命名：`book_source_import_failed`、`reader_open_failed`；
- 字段使用统一 snake_case：`source_id`、`book_id`、`error_code`；
- 不记录正文、用户隐私、Cookie、认证头等敏感信息；
- 错误日志必须包含可关联的请求/操作上下文。

### 7.6 格式化与静态检查

- 统一 formatter、import 顺序、行宽（建议 100 或 120，全项目统一）；
- Kotlin：ktlint/detekt 类工具；Rust：rustfmt/clippy；SQL：统一格式化工具；
- 规则确定后写入 CI，不频繁变动；
- 禁止在代码评审中争论格式化问题，交给工具。

### 7.7 Git 提交与文档

- 提交信息：`type(scope): 摘要`，如：
  - `feat(source): support legado json import`
  - `fix(reader): keep progress when chapter missing`
  - `refactor(data): move book repository to data layer`
- 一个提交聚焦一个目的；重构与行为变更尽量分开；
- 架构、依赖矩阵、公共 API 变更必须走 ADR；
- 术语新增/变更同时更新本文件 §2。

---

## 8. 多语言速查

### 8.1 Kotlin / Java

```kotlin
val bookId: String
val isLoading: Boolean
fun loadBook(bookId: String): Book?
class BookSourceRepository
object BookSourceLimits {
    const val MAX_SOURCE_COUNT = 1000
}
```

### 8.2 Rust

```rust
struct BookSource;
trait BookRepository {}

fn load_book(book_id: &str) -> Option<Book> {}

const MAX_SOURCE_COUNT: usize = 1000;
```

### 8.3 Slint / 组件

```text
ShelfPage.slint
BookCard.slint
property <bool> isLoading
callback openBook(string)
```

### 8.4 SQL

```sql
CREATE TABLE book_sources (
    id TEXT PRIMARY KEY,
    book_source_name TEXT NOT NULL,
    book_source_url TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
```

---

## 9. 反模式清单

- ❌ `data`、`info`、`obj`、`temp`、`item`、`value` 作为核心命名；
- ❌ 同一概念混用 `source` / `origin` / `provider` / `site`；
- ❌ `BookManager`、`BookHelper`、`BookUtils`、`BookHandler` 职责混乱；
- ❌ `IBookSource`、`BookSourceImpl`、`BookSourceImpl2`；
- ❌ `CommonUtils`、`Utils.kt`、`Misc.kt` 收集无主函数；
- ❌ 把外部协议字段 `bookSourceName` 直接带入领域模型和 UI；
- ❌ 用拼音或自造缩写：`shuyuan`、`bsSrc`、`chp`；
- ❌ 布尔变量用 `flag`、`enable`、`notFound`；
- ❌ 函数名 `handle()`、`process()`、`doSomething()`、`getData()`；
- ❌ 迭代式类名 `NewShelfScreen`、`ShelfPageV2`、`BookSource2`；
- ❌ 一个文件放多个不相关类型，或文件名与主类型不一致；
- ❌ 数据库兼容列随意改名，导致既有数据/导出不兼容；
- ❌ 测试名 `test1`、`testOk`，无法看出契约。

---

## 10. 落地与检查

### 10.1 必须自动化的检查

- 领域术语黑白名单检查（禁止拼音和同义混用可先做静态词表）；
- 文件/类型命名检查（主类型与文件名一致）；
- 包名/模块名/资源前缀检查；
- 禁止 `CommonUtils`、`Utils`、`Helper` 作为文件名或类型名；
- 对外协议模型不得直接出现在 Core 公共 API；
- SQL 迁移文件命名与只增不改检查；
- 格式化/statically lint 检查。

### 10.2 评审清单

- [ ] 名字是否使用统一领域术语？
- [ ] 变量/函数/类型是否符合语言与语义规则？
- [ ] 外部协议字段是否留在 DTO/Adapter？
- [ ] 领域模型是否保持纯业务名？
- [ ] 端口与实现是否符合统一后缀？
- [ ] 文件/测试/资源名是否描述清楚用途？
- [ ] 是否引入无意义缩写、拼音或万能词？
- [ ] 新术语是否已登记到术语表？
- [ ] 旧代码迁移是否只减少违规、没有新增旧路径引用？

### 10.3 旧代码迁移策略

- 新代码必须遵守本规范；
- 旧代码不做无意义全局重命名；只在触碰模块时顺手按规范整理，并保证行为不变；
- 大范围重命名必须单独提交，不与逻辑修改混在一起；
- 对历史外部协议、数据库列名、兼容入口保留例外清单，禁止为了统一命名破坏兼容。

---

## 11. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 建立代码与命名规范：领域术语、变量/函数/类型、架构组件、文件/资源、数据库/JSON 兼容、代码风格、多语言速查与检查清单 |
| v1.1 | 2026-12-25 | E1 文档闸门（缺4、冲2 的 ENG-001 部分）：新增 §5.5 引擎 crate 命名（`xy-reader-<capability>` 小写连字符、模块 `snake_case`、目录按 `XY-ARCH-007 v1.3 §2.7`、新文件 ≤400 行、禁万能文件、1.0 前只允许 5 个引擎 crate）；v1.0 移入归档区 |
| v1.1（同步） | 2026-12-27 | 文档一致性复核：关联依据改 `XY-ARCH-007 v2.0`；§5.5 crate 白名单同步目标 11 个（现全部落位）、M5-2/3/4 完成事实与 M5-5 剩余旧四件/Legacy 退场；`platform::source_bridge` 已于 M5-3 删除 |
| v1.1（同步） | 2026-12-27 | M5-5 旧引擎与 Legacy 退场当前状态同步（`XY-IMPL-056`，`f98d456`，`remote-m5-5.md`）：§5.5 目标 11 个 `xy-reader-*` crate 全部落位、旧 `xy-*` 与运行时 `Legacy` 已清零（members=14、`engine_gate` v1.5 旧边 0）；回退仅按 `pre-e6-m5` tag / 上一发布版本，历史数字与旧哈希不改写 |
| v1.1（同步） | 2026-12-27 | M5-6 壳改名与 `xy-doctor` 当前状态同步（`XY-IMPL-057`，`task/m5-6-8fe4252`）：§5.5/命名口径确认桌面壳 `apps/reader-desktop`（包名 `xingyue-reader-desktop`，M5-6 由旧切片壳改名）与诊断壳 `apps/xy-doctor`（包名/二进制名 `xy-doctor`，根 workspace 成员）；`xy-reader-app` 默认仅依赖 `xy-reader-model`；平台外 `cfg(target_os)` 由 `xy-reader-platform::fonts::pick_font_file` 承接并归零；`engine_gate` v1.6 对 11 crate + 2 壳执行命名/矩阵/长度/万能文件检查；CI 命令清单同步两壳（无托管 CI 实跑，本机等价日志留证） |
