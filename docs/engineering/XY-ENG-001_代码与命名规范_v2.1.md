# XY-ENG-001：代码与命名规范 v2.1

| 项目 | 内容 |
|---|---|
| 编号 | XY-ENG-001 |
| 版本 | v2.1 |
| 日期 | 2027-01-01 |
| 状态 | 生效 |
| 适用范围 | Rust（根 workspace 11 crate、桌面壳、`xy-doctor`、`browser-assist`）、Slint、SQL、JSON 与 Python 工具脚本；不覆盖已不存在的 Kotlin/Java/Gradle |
| 上位依据 | `XY-DOC-000`、`XY-ADR-0022`、`XY-ADR-0023`、`XY-ARCH-007 v2.2`、`XY-ARCH-008 v1.2` |
| 替代 | `XY-ENG-001 v2.0`（已归档） |

---

## 0. 总则

代码按语言习惯命名，业务按统一术语命名，外部协议字段保持原样；名字表达“是什么 / 做什么 / 为什么”，不用临时编号或技术类型代替业务语义。

规范用语：

- **必须**：硬约束，匹配 `XY-ENG-002` 的 H 级检查或明确的人工评审；
- **应当**：默认遵守，偏离需在实现记录说明；
- **可以**：按收益选择；
- **禁止**：不允许新增；旧代码按触及时整理，不做无意义全局重命名。

---

## 1. 领域术语

同一业务概念全项目只使用一个英文词：

| 业务概念 | 统一代码名 | 禁止混用 |
|---|---|---|
| 书籍 | `Book` | `Novel`、`BookInfo` |
| 书源 | `BookSource` | `SourceInfo`、`Site` |
| 书籍分组 / 书源分组 | `BookGroup` / `BookSourceGroup` | 混用 `Category` |
| 章节 / 卷 | `Chapter` / `Volume` | — |
| 目录 | `Toc` / `TocItem` | `CatalogItem` |
| 发现 / 发现分类 | `Explore` / `ExploreCategory` | `FindType` |
| 搜索 / 搜索结果 | `Search` / `SearchBook` | `BookResult` |
| 阅读进度 / 书签 | `ReadProgress` / `Bookmark` | `ReadingPosition` |
| 替换净化规则 | `ReplaceRule` | — |
| 订阅 / 订阅源 / 条目 | `Subscription` / `SubscriptionSource` / `FeedItem` | 订阅不叫 `Rss` |
| 缓存 / 设置 / 偏好 | `Cache` / `Settings` / `Preferences` | `TempData` |
| 规则引擎 / 阅读宿主 | `RuleEngine` / `ReaderHost` | — |

新增或变更术语时同步本表；中文界面文案与内部代码术语可以不同，但同一概念在代码内不得混用多个词。

---

## 2. 命名规则

| 规则编号 | 等级 | 规则 | 检查方式 |
|---|---|---|---|
| `CODE-NAME-001` | M | 使用领域术语与本规范大小写约定，禁止拼音、自造缩写和无信息量命名 | 评审 / 静态词表可选 |
| `CODE-ERR-001` | H | `src/bindings` 禁止 `let _ =` 吞错；生产源码禁止 `#![allow(dead_code)]`；`tests/support` 等仅测试夹具模块可保留测试支撑用 allow | `tools/ui_gate.py` + 评审 |
| `CODE-FMT-001` | H | 根 workspace 与桌面独立 workspace 必须通过 `cargo fmt --check`；测试必须通过 | `ci.yml` |
| `CODE-TEST-001` | M | 测试名表达行为、条件和结果；新增行为有对应测试或明确未验说明 | 评审 / CI 测试 |

### 2.1 语言大小写

| 场景 | 变量/函数 | 类型/组件 | 常量 | 文件 |
|---|---|---|---|---|
| Rust | `snake_case` | `UpperCamelCase` | `SCREAMING_SNAKE_CASE` | `snake_case.rs` |
| Slint | 属性 `kebab-case`（如 `book-rows`） | 组件 `PascalCase` | — | `PascalCase.slint` |
| SQL | `snake_case` | — | — | 数字前缀 + `snake_case.sql` |
| JSON 外部协议 | 保持 Legado 原字段 | — | — | — |

### 2.2 变量、函数与类型

- 集合用复数，Map 体现 `xById` / `xByKey`；禁止 `strName`、`mBook` 等匈牙利命名；
- 布尔值使用 `is_` / `has_` / `can_` / `should_` 等肯定语义，避免 `notEmpty`、`noError`；
- 循环索引可用 `i`/`j`/`k`，其余禁止无上下文单字母变量；
- 函数名用动词短语：`load_chapter`、`search_books`、`apply_settings`；禁止 `handle()`、`process()`、`do_something()`；
- 类型直接使用业务名（`Book`、`BookSource`），不叫 `BookModel`；边界对象使用 `Dto` / `Entity` / `Row` / `Record` 并留在边界层；
- 端口/仓储不加 `I` 前缀；禁止 `XxxImpl`、`XxxImpl2`、`XxxManager2`；`Manager` 仅用于有生命周期或协调职责的对象；
- `Helper` / `Utils` 只允许无状态、主题明确的纯函数模块，且文件名不得是 `utils.rs`、`helpers.rs`、`common.rs`、`misc.rs`（由 `CODE-FILE-001` 阻断）；
- 特性（Feature）/页面组件前缀使用业务名：`ShelfUiState`、`ReaderPage`、`BookSwitchSheet`；禁止 `Page1`、`Screen2`、`NewShelfPage`、`ShelfPageV2`。

### 2.3 文件与目录

- 一个文件一个主要变化原因；文件名与主类型/职责一致；
- `mod.rs` 只做模块声明与 `pub use`；`lib.rs` 只做声明、重导出与 crate 文档，不放业务实现；
- 页面与组件分别放 `ui/pages/`、`ui/components/`；跨页面无业务组件确有复用后再抽到 `components/`；
- 测试文件与被测模块结构对应；夹具放 `tests/` 支持模块或 `fixtures/`，不默认从生产 `lib.rs` 导出；
- 单个文件的规模不是架构边界：生产 Rust `>600` 告警、`>800` 评审，测试/示例 `>800` 告警；Slint 页面/组件 `>800` 告警、`>1200` 评审。阈值与检查见 `XY-ARCH-007` 与 `XY-ENG-002`。

`CODE-ERR-001` 边界说明：

1. 生产源码（各 crate 的 `src/**`、`apps/reader-desktop/src/**` 等会进入发布构建的代码）禁止 `#![allow(dead_code)]`，也不得用 `let _ =` 静默吞掉 Binder 错误；
2. `tests/support/**`、`tests/harness/**` 等仅测试夹具模块允许以 `#![allow(dead_code)]` 保留共享夹具辅助函数，因为这些代码不进入发布构建；新增此类 allow 需在测试夹具文件内，不得提升到 crate 根或生产模块；
3. 错误处理必须在边界翻译为端口/用户安全错误；调试日志不能替代错误返回。

---

## 3. Rust / Slint / SQL 细则

### 3.1 Rust

- 默认不可变绑定与借用；最小可见性，只有真实跨模块消费者才 `public`；
- 禁止可变全局单例保存业务状态；共享状态必须有明确 owner 和生命周期；
- 技术异常在 Adapter 翻译为端口错误；禁止空 `catch` 式吞错、只打日志继续执行或把内部错误原文透传到 UI；
- 错误信息包含可定位字段（`bookId`、`sourceId`、`errorCode`），不得泄漏正文、Cookie、认证头或用户隐私；
- 公共契约、端口和兼容逻辑写 doc comment；注释解释“为什么”和约束，不复述代码；TODO 必须带单号或删除条件；
- 长耗时任务不在 UI 线程执行；`.slint` 不访问 Host/Repository/SQLite/HTTP/文件；
- 平台条件分支只在 `xy-reader-platform`（`ARCH-PLAT-001`）；桌面 Binder 的网络/文件 I/O 必须经 `composition` 封装（`ARCH-BINDER-001`）。

### 3.2 Slint

- 页面只读 Binder 投影的属性和模型，只发出 callback；不写业务状态机，不直接计算路由数字或列数；
- 所有颜色、字号使用 `Theme.*` token；除 `ui/theme.slint` 外禁止新增 `#hex` 与 `font-size: Npx` 字面量（由 `UI-TOKEN-001` 阻断），既有 `page-font-size: 17px` 默认回退与系统字体预览 `font-family: ""` 按 `XY-ARCH-008 §1` 例外处理；
- 组件文件与组件同名；列表虚拟化的行模型、列数与刷新边界归 Binder，Slint 只渲染可见项。

### 3.3 SQL 与迁移

- 迁移文件按既有数字前缀递增，只增不改；已发布迁移不再编辑；
- 表名/列名 `snake_case`；外部兼容字段保持协议原名；
- 迁移变更必须附测试或可复现的迁移验证，不能只改 SQL 不留验证。

---

## 4. 格式化、静态检查与 Git

- 格式化：Rust 使用 `cargo fmt`（根与桌面 workspace 分开执行）；
- 测试：提交前运行与改动相关的 workspace 测试；CI 运行完整测试，CI 构建/测试命令使用 `--locked`；
- `clippy`：当前不在 CI 强制项，作为本地/后续报告项；是否纳入 CI 与阈值由单独任务决定，本文不把未接入的检查写成已通过；
- 提交信息使用 `type(scope): 摘要`，一个提交聚焦一个目的；重构与行为变更尽量分开；
- 依赖方向、公共契约、门禁等级变化必须按 `XY-DOC-000` 更新 ADR/现行规范/实现记录，不只写提交信息。

---

## 5. 反模式

- 同一概念混用 `source` / `origin` / `provider` / `site`；
- `CommonUtils`、`Utils.kt`、`Misc.kt` 式无主文件；`BookManager`、`BookHelper` 承担多种职责；
- 外部协议字段直接进入领域模型和 UI；数据库兼容列随意改名；
- 页面布尔值堆叠整棵页面树；`app.slint` 追加业务页面；
- Binder 直接触网/读盘或直接引用网络客户端类型；壳层直接写平台 `cfg`；
- 为旧代码保留空壳转发却没有退出条件；
- 用文件行数、测试数量等容易变化的数字代替规则检查。

---

## 6. 评审清单

- [ ] 名字是否使用统一领域术语和正确大小写？
- [ ] 外部协议字段是否留在 DTO/Adapter？
- [ ] 端口/实现/Feature 命名是否符合约定？
- [ ] `.slint` 是否只读投影、通过 callback 发出意图、使用 `Theme.*`？
- [ ] 平台条件和网络/文件 I/O 是否落在允许层？
- [ ] 错误是否在边界翻译，是否泄漏内部细节？
- [ ] 新文件/新目录是否有明确 owner，是否落入禁用万能命名？
- [ ] 相关测试、实现记录与文档是否更新？未验项是否明确写出？

---

## 7. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 / v1.1 | 2026-12-24 / 2026-12-25 | 初版与引擎 crate 命名补充（已归档）。 |
| v2.0 | 2027-01-01 | 按 `XY-ADR-0022` / `XY-DOC-000` 收敛：移除 Kotlin/Java/Gradle 内容与旧 `≤400` 硬门禁；统一领域术语与 Rust/Slint/SQL 规则；行数改由 `SIZE-*` 规则告警；`clippy` 明确为报告项；补规则编号与检查方式。 |
| v2.1 | 2027-01-01 | 按 `XY-ADR-0023` 澄清 `CODE-ERR-001` 的生产源码/测试支撑边界；补充平台条件与 Binder I/O 分层要求、`UI-TOKEN-001` 既有例外与 CI `--locked`。 |
