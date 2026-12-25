# XY-ARCH-001：Rust 内核分层与 MD3 参考建议 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-ARCH-001 |
| 日期 | 2026-12-23 |
| 状态 | 建议稿（待确认；不改变现有 API 与发布节奏） |
| 适用范围 | `crates/*` 核心 workspace、`apps/android` 应用壳、后续桌面端 |
| 主要参考 | `HapeLee/legado-with-MD3`（下称 MD3）：`docs/dev/feature-first-structure.md`、`docs/dev/kmp-cmp-modernization.md`、`docs/dev/mad-modernization-plan.md` |
| 关联文档 | `XY-DESIGN-001`、`XY-SPEC-003`、`XY-ADR-0008`、`XY-RUNBOOK-001`、`XY-ARCH-002` |

> 本文记录 2026-12-23 对现有 Rust workspace 的架构审阅结论与抽取建议，供后续重构排期评审；当前代码尚未按本文迁移。

## 1. 背景与现状

当前核心代码已按能力拆为 12 个 crate（含 `xy-cli`），应用层在 `apps/android` 独立 workspace，Android 与桌面共用 Slint 界面与核心库。整体已具备分层基础，但仍存在“能力分 crate、依赖未倒置”的问题：

| 位置 | 现状问题 | 影响 |
|---|---|---|
| `crates/xy-storage` | 除 SQLite 持久化外，还导出 `parse_legado_source` | 存储层混入书源规则解析，领域知识位置错误 |
| `crates/xy-rule` | 仅因 `html_dom.rs` 使用 `resolve_url` 而依赖 `xy-net` | 纯规则计算被迫依赖 `reqwest` / TLS |
| `crates/xy-source` | 已通过 `JsEvaluator` / `HttpFetcher` 抽象，但 `Cargo.toml` 仍直接依赖 `xy-js`、`xy-net` 类型与 URL 函数 | 适配器绑定源码编译与单测环境 |
| `crates/xy-reader` | 混合阅读会话、本地书、排版、光栅缓存、进度持久化、`ReaderViewModel` 与示例数据 | 阅读用例无法脱离 SQLite / 渲染器独立测试 |
| `apps/android/src/app_core.rs` | 约 3000 行，包含书源导入导出、订阅刷新、发现过滤等业务逻辑 | 核心用例与 Slint 页面状态混杂 |
| `apps/android/src/lib.rs` / `ui/app.slint` | 分别约 5000 / 4000 行，页面、状态、弹层与共享组件集中 | 修改任意页面都会触碰同一大文件，边界持续恶化 |

结论：**先学 MD3 的“边界与演进方法”，而不是照搬其 Kotlin/Gradle 形态。**

## 2. 参考项目结论

### 2.1 MD3（主参考）

MD3 的 `feature-first-structure.md` 与 `kmp-cmp-modernization.md` 给出三条最值得借鉴的纪律：

1. **渐进式模块化**：先在宿主工程内形成 Feature-first 包（Stage A），边界稳定后再提升为独立模块（Stage B），确有跨平台价值再共享（Stage C）；不一次创建几十个空模块。
2. **Core / Platform / Feature / App Host 分层**：
   - `app host` 只做组装与导航聚合；
   - `core` 放模型、领域规则、用例与窄契约；
   - `platform` 放数据库、网络、规则引擎、阅读渲染等平台实现；
   - `feature/<name>` 放用户能力，持有自己的 Contract / 状态 / UI / 私有组件。
3. **依赖不变量**：
   - Core 不反向依赖 Feature；
   - Feature 实现不直接依赖其他 Feature 实现，只依赖公开契约；
   - Platform 实现依赖 Core 契约，反向依赖禁止；
   - 共享层不依赖平台类型；
   - 不设无限膨胀的 `core:common` / `utils`。

另外两点：

- **阅读器是平台专业岛**：共享渲染模型、分页与导航策略，不强制共享平台渲染器、手势与动画。
- **架构门禁采用棘轮**：`verifyConfigArchitecture` 先报告，再冻结基线，最后阻断新增违规；能力矩阵显式标注各平台支持/不支持。

### 2.2 其他项目

| 项目 | 借鉴点 | 对星阅的启示 |
|---|---|---|
| Legado | 内容模型、规则引擎、数据层、UI 分层；`analyzeRule` 独立 | 规则与内容模型应脱离 UI；但不要复制其对 Android 全局上下文的依赖 |
| foliate-js | 格式解析器 → 统一 Book 模型 → 分页器 → 视图 | TXT / EPUB / 未来在线书统一输出文档模型；分页与渲染分离 |
| KOReader | Document 后端、Reader 模块、UI 控件分层 | 阅读器拆为会话、排版、渲染、进度等模块，而不是一个大 `ReadingService` |

## 3. 推荐目标结构

```text
crates/
├── core/
│   ├── xy-domain/          # 实体、值对象、领域错误
│   ├── xy-contracts/       # 窄端口 trait（可选：先放 xy-domain::ports）
│   ├── xy-rule/            # 模板 / HTML DOM / JSONPath / URL / 内容清洗
│   ├── xy-text/            # 排版与分页模型/算法
│   ├── xy-reading/         # 阅读用例与会话状态机（建议由 xy-reader 拆出）
│   └── xy-source/          # 书源发现/搜索/详情/目录/正文编排
├── platform/
│   ├── xy-local/           # TXT / EPUB 解析适配器
│   ├── xy-net/             # HTTP、RSS/Atom/OPML
│   ├── xy-js/              # QuickJS 规则执行适配器
│   ├── xy-storage/         # SQLite Repository 实现
│   └── xy-render/          # vello_cpu 页面光栅与缓存
├── runtime/
│   └── xy-runtime/         # composition root，显式创建并注入适配器（建议新增）
└── xy-cli/                 # 命令行宿主

apps/android/
├── src/
│   ├── main.rs             # 桌面入口
│   ├── desktop.rs          # 桌面平台桥
│   ├── host.rs             # Slint 应用宿主与全局接线（由 lib.rs 收敛）
│   └── features/
│       ├── shelf/          # state / controller / view_model / view.slint
│       ├── discover/
│       ├── search/
│       ├── reader/
│       ├── sources/
│       ├── subscriptions/
│       └── settings/
├── ui/
│   ├── tokens.slint
│   └── components/         # 跨 Feature 共享 Slint 组件
└── app.slint               # 只做根布局与 Feature 组合
```

### 3.1 依赖方向

```text
apps/android / xy-cli / xy-runtime
        ↓
xy-source          xy-reading
        ↓              ↓
xy-rule / xy-text    xy-contracts(ports) / xy-domain
        ↓              ↓
      xy-domain   ← 以上均不得依赖平台 crate
        ↑
xy-net  xy-js  xy-storage  xy-render  xy-local   # 适配器实现端口
```

### 3.2 修订说明

相较“按抽象程度立即拆多 crate”的初始想法，本建议做三点收敛：

1. 不急着把 `xy-local`、`xy-render` 等纳入纯核心；它们是平台/专业岛适配器。
2. 新增 Feature-first 应用层整理，否则只拆内核仍会让 `UiContext`、`app_core.rs`、`app.slint` 继续膨胀。
3. `xy-reading` 先以“阅读用例层”拆出；渲染器、SQLite、本地书解析留在适配器，通过窄端口注入。

## 4. 抽取方案

### 4.1 第一阶段：应用层 Feature-first（低风险）

先在 `apps/android` 内按 Feature 组织，不移动核心 crate：

```text
features/search/
├── mod.rs          # 对外绑定入口
├── state.rs        # SearchState、弹层/选择状态
├── controller.rs   # Slint 回调 → 用例调用
├── view_model.rs   # Slint 展示模型转换
└── view.slint      # 该 Feature 的 Slint 视图
```

试点顺序建议：

1. `settings` / `about`（简单、依赖少）；
2. `search`（输入、历史、范围、结果边界清晰）；
3. `subscriptions`（已有独立表与操作链）；
4. 最后处理 `reader` 与 `sources`（高复杂度/专业岛，不首批搬迁）。

约束：

- 新功能不再向旧 `ui/app.slint`、`lib.rs` 堆积页面级状态；
- Feature 只能通过公开入口与其他 Feature 或核心服务交互；
- `app_core.rs` 最终只保留跨 Feature 的宿主状态与导航，业务用例下沉核心。

### 4.2 第二阶段：清理核心依赖边

1. `parse_legado_source` 从 `xy-storage` 移到 `xy-source::import`；
2. `resolve_url` 从 `xy-net` 移到纯规则/URL 模块，`xy-rule` 移除 `xy-net` 依赖；
3. `xy-source` 常规依赖只保留 `xy-domain`、`xy-rule` 等；`xy-js` 降为 dev-dependency 或移出，由 `xy-runtime` 注入；
4. `xy-net` 中 RSS/Atom/OPML 纯解析与 HTTP 传输解耦（可独立成 `xy-feed` 或纯子模块）；
5. `xy-storage` 内部按 Repository 分模块：`library_repo / source_repo / feed_repo / settings_repo`，仍共用同一 SQLite 连接与迁移；
6. `ReaderViewModel`、`sample_view_model()` 移出 `xy-reader`；内核只输出 `ReaderSnapshot` 等领域/应用数据，Slint 模型留在应用层 `view_models.rs`。

### 4.3 第三阶段：端口倒置与组合根

1. 抽出窄端口（放 `xy-contracts` 或 `xy-domain::ports`）：
   - `HttpFetcher`（请求/响应 DTO 使用领域类型，不暴露 `reqwest` 类型）；
   - `JsEvaluator`（已有雏形，补全注入路径）；
   - `ProgressStore`、`LibraryRepository`、`SourceRepository`、`FeedRepository`；
   - 文件访问与本地文档来源 `ChapterSource` / `DocumentSource`。
2. `xy-reading` 只依赖端口与纯排版库，不直接构造 `Storage` / `PageRenderer` / `LocalBookSource`。
3. 新增 `xy-runtime` 作为 composition root，统一定义 `AppServices`：
   - 创建 SQLite、HTTP、QuickJS、本地解析、渲染器；
   - 组装 `SourceEngine`、`ReadingService`、订阅/书架用例；
   - Android、桌面、CLI 从它取得服务，不各自拼接依赖。
4. 错误模型结构化：逐步替换 `ReaderError::Online(String)` 这类字符串错误；适配器错误用 `thiserror` 转换到领域/应用错误。

### 4.4 第四阶段：用例下沉与门禁

- 把 `app_core` 中通用业务移入核心应用服务：书源导入导出、订阅刷新与已读/收藏、发现过滤、书架分组等；
- 建立 `tools/arch-check`（或 Cargo xtask）检查常规依赖：
  - `xy-domain` 不得依赖 `reqwest / rquickjs / rusqlite / slint`；
  - `xy-rule` / `xy-text` / `xy-reading` / `xy-source` 不得依赖 `xy-storage / xy-net / xy-js / xy-render` 及 Slint；
  - 先用报告模式，冻结当前违规数量为基线，后续只允许下降；
- 建立平台能力矩阵（Android / Windows / Linux），明确系统托盘、文件选择器、自动更新、IME、系统栏等平台能力，不以空实现伪装支持。

## 5. 不照搬 MD3 的部分

- 不复制 Gradle/Koin/Compose/KMP 的实现结构；星阅使用 Cargo workspace、trait 与显式构造函数注入。
- 不创建几十个空模块，也不为每个 Feature 预设 `api/impl` 双模块；只有出现真实跨模块契约时才拆。
- 不一次性迁移 `reader`、`sources` 或整个 `app.slint`；每批迁移只改变一类边界并保留回滚点。
- 不为了架构提前迁移到 async，维持“同步核心 + 应用层工作线程 + mpsc 回传”的执行模型。

## 6. 落地检查清单（待排期）

- [ ] 确认端口位置：独立 `xy-contracts` 还是 `xy-domain::ports`
- [ ] 确认 `xy-runtime` 是否作为新的 composition root crate
- [ ] 完成第一批 Feature-first 样板（建议 `settings` 或 `search`）
- [ ] 完成 4 项依赖边清理：`parse_legado_source`、`resolve_url`、`xy-source → xy-js`、`xy-net` 解析拆分
- [ ] 从 `xy-reader` 拆出 `xy-reading` 与 `ReaderSnapshot`
- [ ] 新增 `xy-runtime` 并改造 Android / 桌面 / CLI 组装入口
- [ ] 建立 `arch-check` 报告基线并接入 CI
- [ ] 更新 `XY-SPEC-003` 内部接口契约与 `XY-OVERVIEW-001` 项目总览

> 模块级细则与演进路线见 `XY-ARCH-002`。

## 7. 修订记录

| 日期 | 版本 | 说明 |
|---|---|---|
| 2026-12-23 | v1.0 | 初始建议稿：记录现有 Rust 内核分层审阅结论与 MD3 参考方案 |