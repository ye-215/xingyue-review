# XY-ARCH-003：MD3 优化后的结构体系 v1.0

> 性质：参考架构 / 结构建议稿（未实施）
> 参考对象：`HapeLee/legado-with-MD3` 的目标分层与迁移约束
> 适用对象：MD3 这类存量大、多平台、Feature 多、需要长期演进的大型客户端
> 日期：2026-12-24

---

## 0. 摘要

本方案保留 MD3 的有效内核——**App Host 组装、Feature-first、Core 依赖倒置、Platform 隔离、渐进模块化**，同时修正其目标结构中存在的概念重叠与边界模糊。

最终归纳为 **“4 个代码层 + 2 类基础资产”**：

| 区域 | 定位 |
|---|---|
| **App Host** | 组装层（Composition Root）：入口、DI、导航图、系统服务 |
| **Feature** | 表现与交互层：按用户能力组织的垂直切片 |
| **Core** | 业务核心与契约层：领域模型、规则、用例、端口 |
| **Platform** | 平台适配实现层：数据库、网络、规则引擎、文件、渲染、服务 |
| **core/ui** | 横向基础资产①：设计系统与跨 Feature 无业务 UI |
| **libs/** | 横向基础资产②：无业务语义的纯技术能力库 |

与 MD3 原目标结构相比，核心优化是：

1. **删除独立 `core/data` 层**：Repository 契约归入能力端口，避免 `Gateway + Repository + UseCase` 重复抽象；
2. **`core/platform` 改为 `core/contracts`**：统一叫“契约”，与 `platform/*` 实现层区分；
3. **Core 按业务能力纵向组织**：不再先按 `model/gateway/usecase` 横向堆放；
4. **`designsystem` 与 `ui` 合并为 `core/ui`**：内部再分主题与组件；
5. **`modules` 改为 `libs`**：明确它们是技术库，不是业务层；
6. **新增跨 Feature 协作规范**：明确 Coordinator、领域用例、导航契约、领域事件的职责；
7. **把依赖和纯度规则交给 CI**：结构不仅存在于目录，还可被检查与阻止退化。

核心约束一句话：

> **App Host 只负责组装，Feature 只负责交互，Core 只表达业务与契约，Platform 只实现能力，libs 只提供技术能力；每个概念只保留一套接口，依赖方向单向且可检查。**

---

## 1. 设计目标与非目标

### 1.1 目标

1. **业务核心可独立测试**：Core 不依赖 UI、数据库、网络库、系统服务；
2. **Feature 有明确 owner**：一个能力的路由、状态、界面、组件归同一处；
3. **依赖可替换**：数据库、网络、规则引擎、渲染器都位于端口之后；
4. **模块可渐进拆分**：先包级边界，稳定后再独立模块，不一次性重构；
5. **跨 Feature 流程显式化**：不靠互相调用 ViewModel 或共享可变状态；
6. **平台难点隔离**：阅读渲染、手势、翻页动画等保留为平台岛，不强行共享；
7. **公共 API 最小化**：默认为内部实现，只有真实跨模块消费者才暴露契约。

### 1.2 非目标

- 不追求严格 DDD 的全部仪式和术语；
- 不要求每个 Feature 都拆 `api/impl`；
- 不要求每个页面都建独立模块或独立仓库；
- 不承诺所有 UI 跨平台共享；
- 不为了“跨端”提前抽象尚未出现的第二个实现；
- 不要求一次迁移旧代码。

---

## 2. 总体结构

```text
project/
├── app/                         # L1 App Host：各平台宿主与组装
│   ├── android/
│   ├── desktop/
│   └── ios/                     # 仅在真实交付时创建
│
├── feature/                     # L2 Feature：垂直业务切片
│   ├── shelf/
│   ├── explore/
│   ├── search/
│   ├── detail/
│   ├── source/
│   ├── rss/
│   ├── reader/
│   └── settings/
│
├── core/                        # L3 Core：业务模型、规则、用例、端口
│   ├── model/                   # 仅跨能力共享值对象（严格准入）
│   ├── contracts/               # 跨能力平台契约：Clock、FileAccess、RuleEngine...
│   ├── book/
│   │   ├── model/
│   │   ├── rules/
│   │   ├── usecase/
│   │   └── ports/
│   ├── source/
│   ├── shelf/
│   ├── search/
│   ├── subscription/
│   ├── reader/
│   └── ui/                      # F1：设计 token、主题、跨 Feature 无业务组件
│
├── platform/                    # L4 Platform：具体技术实现
│   ├── android/
│   │   ├── database/
│   │   ├── network/
│   │   ├── ruleengine/
│   │   ├── files/
│   │   ├── reader/
│   │   └── services/
│   ├── jvm/
│   │   ├── ruleengine/
│   │   └── files/
│   └── ios/
│
└── libs/                        # F2：纯技术能力库
    ├── book-format/
    ├── js-engine/
    ├── web/
    ├── archive/
    └── markdown/
```

### 2.1 区域关系图

```text
                ┌─────────────────────────────────────┐
                │            App Host                 │
                │ 入口 / DI / 导航图 / 系统服务 / 宿主   │
                └──────────────┬──────────────────────┘
                               │ 组装、路由聚合、依赖注入
             ┌─────────────────┼──────────────────┐
             ▼                 ▼                  ▼
     ┌──────────────┐   ┌──────────────┐   ┌──────────────┐
     │  Feature A   │   │  Feature B   │   │  Feature C   │
     │ Route/State  │   │ Route/State  │   │ Route/State  │
     │ Screen       │   │ Screen       │   │ Screen       │
     └──────┬───────┘   └──────┬───────┘   └──────┬───────┘
            │                  │                  │
            └──────────────────┼──────────────────┘
                               ▼
                ┌─────────────────────────────────────┐
                │              Core                   │
                │ Model / Rules / UseCase / Ports     │
                │ UI Token & Shared Stateless UI      │
                └──────────────▲──────────────────────┘
                               │ 实现端口
                ┌──────────────┴──────────────────────┐
                │            Platform                 │
                │ DB / Network / Rule / Render / OS   │
                └──────────────▲──────────────────────┘
                               │ 使用
                ┌──────────────┴──────────────────────┐
                │              libs                   │
                │ 纯技术能力，不懂业务与 Feature        │
                └─────────────────────────────────────┘
```

---

## 3. 分层职责

### 3.1 L1 App Host：组装层

**职责**

- 各平台入口、启动与生命周期；
- 依赖注入 / Composition Root；
- 全局导航图与跨 Feature 页面接线；
- 平台系统服务（通知、后台任务、文件选择器、Deep Link、返回栈）；
- 旧路由 / 旧 Intent 的兼容入口；
- 创建并注入 Platform Adapter、Core Service、Feature 实例；
- 持有全局 UI 会话协调器（只负责导航和展示协调，不写业务规则）。

**允许包含**

- `Application`、`Activity` / 窗口入口；
- DI 模块与绑定表；
- 导航图、Route 注册表；
- Android Service、Receiver、权限与兼容入口；
- `FeatureCatalog`：当前 Feature 清单与 owner。

**禁止包含**

- 业务规则、数据解析、缓存策略；
- 直接拼 SQL 或写 HTTP 请求；
- 一个几百行的“超级启动流程”；
- Feature 内部状态。

**依赖方向**

```text
app → feature(impl / api)、platform、core、libs
```

App Host 是唯一允许同时看到 Feature 实现和 Platform 实现的层。

---

### 3.2 L2 Feature：表现与交互层

**职责**

- 承载一个用户能力或业务入口；
- 管理页面状态与用户意图；
- 调用 Core UseCase，不直接访问 DAO / HTTP / 系统服务；
- 处理一次性 UI 效果（跳转、提示、关闭、滚动等）；
- 暴露稳定导航契约给 App Host 与其他 Feature。

**标准结构**

```text
feature/<name>/
├── api/                         # 可选：仅存在真实跨 Feature 消费者时创建
│   ├── FeatureRoute.kt          # 路由 key + 参数
│   └── FeatureContract.kt       # 最小对外契约
├── impl/
│   ├── FeatureState.kt          # 页面状态（不可变）
│   ├── FeatureIntent.kt         # 用户意图
│   ├── FeatureEffect.kt         # 一次性效果
│   ├── FeatureStateHolder.kt    # 状态唯一所有者（ViewModel 角色）
│   ├── FeatureRouteHost.kt      # 导航 / 生命周期 / 平台回调接线
│   ├── FeatureScreen.kt         # 无状态业务页面
│   ├── components/              # 此 Feature 私有组件
│   ├── dialog/
│   ├── sheet/
│   ├── model/                   # 仅 presentation 的 UI model
│   └── legacy/                  # 临时兼容桥，标注删除条件
└── README.md                    # owner、职责、对外入口、依赖说明
```

**按规模分级，不强制空模板**

| 规模 | 示例 | 最小结构 |
|---|---|---|
| 小 | about、onboarding | `RouteHost + Screen + 简单状态` |
| 中 | shelf、search | `State/Intent/Effect + StateHolder + RouteHost + Screen + components` |
| 大 | reader | 外层单入口，内部再拆子能力包：`content/`、`tts/`、`selection/`、`settings/` |

**界面与状态规则**

```text
Screen → onIntent → StateHolder → UseCase → Port ← Adapter
Screen ← UiState / Effect ← StateHolder
RouteHost 处理 Effect 中的导航、生命周期和平台 launcher
```

- Screen 只读 `state`、只发 `onIntent`，不直接调 UseCase、DAO、HTTP；
- StateHolder 是状态的唯一所有者，持有不可变 UiState；
- 一个页面只有一个写状态入口；子组件不得偷偷修改全局状态；
- 大 Feature 可有多个子 StateHolder，但只有一个明确 owner；
- 一次性导航/提示用 Effect，不塞进可重放的状态。

**依赖方向**

```text
feature → core、libs、其他 feature 的 api（必要时）
```

**禁止**

- `feature impl → 其他 feature impl`；
- Feature 直接访问 DAO、网络客户端、平台服务；
- Feature 之间共享可变的全局状态；
- 为了“以后可能复用”而把所有 Feature 拆成 `api/impl`。

---

### 3.3 L3 Core：业务核心与契约层

**职责**

- 领域模型与值对象；
- 纯规则、解析、校验、策略；
- UseCase / 应用服务：表达一个完整业务意图；
- 端口：业务所需外部能力的窄接口；
- 不依赖任何具体 UI、数据库、网络客户端、平台 API。

**内部结构**

```text
core/
├── model/                       # 跨能力共享的纯值对象
├── contracts/                   # 跨能力平台契约
├── <capability>/
│   ├── model/                   # 该能力自己的领域模型
│   ├── rules/                   # 纯规则、算法、策略
│   ├── usecase/                 # 用例与应用服务
│   └── ports/                   # 该能力需要的端口
└── ui/                          # 设计系统与无业务共享组件
```

**分包原则**

- 外层按业务能力分包（`book/source/shelf/search/subscription/reader`）；
- 能力内的模型、规则、用例、端口放在一起；
- `core/model` 只接收**真正跨两个以上能力复用**且稳定的值对象；
- 禁止建立一个没有 owner 的 `core/common`、`core/utils`。

**UseCase 规则**

- 一个 UseCase 对应一个清晰业务意图，如 `AddBookToShelfUseCase`、`ImportBookSourceUseCase`；
- UseCase 负责编排端口与规则，不负责 UI 状态；
- 简单透传 CRUD 不必强行造 UseCase，可在 Feature 直接调用端口；
- 不把事务、缓存、网络细节写进 UseCase；需要时通过 `TransactionRunnerPort` 等窄端口表达；
- 输入输出使用领域类型与领域错误，不使用 DTO、Entity、UiState。

**端口规则**

- 端口按**业务能力**命名，不按技术命名：用 `BookRepositoryPort`，不用 `RoomBookDaoPort`；
- 参数和返回值为领域值 / 领域模型，不出现平台类型（如 `Context`、`File`、`InputStream`、数据库游标）；
- 只对需要替换、跨平台、测试隔离或多实现的边界建立端口；
- 端口尽量小，按消费方需要拆分，不建“万能仓储”。

**`core/contracts` 的职责**

只放跨能力复用的基础能力契约：

- `Clock` / `Dispatcher`
- `FileAccess`
- `NetworkEngine`
- `RuleEngine`
- `Archive` / `Crypto`
- `TransactionRunner`
- `ReaderHost` / `RenderSessionPort`

能力专属接口放在 `core/<capability>/ports`。

**`core/ui` 的职责**

```text
core/ui/
├── theme/                       # 颜色、字体、间距、圆角、动效 token
└── components/                  # 跨 Feature 的无业务组件
```

严格限制：

- 只被一个 Feature 使用的组件，留在 Feature 内；
- 不得包含业务状态、业务文案、UseCase 调用；
- 共享组件必须记录 owner 与使用 Feature 列表。

**依赖方向**

```text
core → core（仅核心模型与契约）
```

Core 不得依赖 `app`、`feature`、`platform`、`libs` 的任何实现。

---

### 3.4 L4 Platform：平台适配实现层

**职责**

- 实现 `core/contracts` 与 `core/<capability>/ports`；
- 封装具体技术栈：Room/SQLite、HTTP、JS 引擎、文件系统、渲染器、系统服务；
- 做 DTO/Entity ↔ 领域模型映射；
- 把平台异常翻译为端口声明的领域错误；
- 不包含业务决策与流程编排。

**目录组织**

```text
platform/<platform>/
├── database/                    # DAO、Entity、RepositoryPort 实现
├── network/                     # HTTP、Cookie、下载、DTO
├── ruleengine/                  # Rhino / 其他规则引擎适配
├── files/                       # 文件访问实现
├── reader/                      # 阅读渲染、手势、翻页平台岛
├── services/                    # 通知、后台服务、权限、URI
└── di/                          # 仅平台实现绑定，不定义业务
```

**Adapter 规则**

- 一个 Adapter 实现一个或一组内聚端口，不实现整个业务域；
- 不做“跨能力编排”；需要编排时回到 Core UseCase；
- 业务缓存策略属于 Core 或由 Core 明确编排，不藏在 DAO 里；
- 平台类型不得出现在端口签名中；
- Adapter 可按技术分目录，但必须按端口暴露，不直接暴露给 Feature。

**阅读器等平台岛**

- 阅读渲染、手势、翻页动画、字体排版组合可以作为平台岛保留；
- 对外只暴露 `ReaderHost` / `RenderSessionPort` 等窄契约和渲染状态；
- 渲染器、页面位图、平台视图类型不得泄漏到 Feature 和 Core 模型。

**依赖方向**

```text
platform → core（契约与领域模型）、libs
```

**禁止**

- `platform → feature`、`platform → app`；
- Adapter 依赖 Feature 的 State/Screen；
- 在 Adapter 中写跨页面业务规则。

---

### 3.5 F2 libs：纯技术能力库

**职责**

- 与业务无关、可独立测试的技术能力：书籍格式解析、JS 引擎绑定、Web/HTML 工具、压缩、Markdown 等；
- 可以被多个平台或多个 Adapter 复用。

**规则**

- 不依赖 `app`、`feature`、`core` 的业务模块；
- 不包含业务规则、领域模型、用户状态；
- 依赖第三方库可以封装在后面，不把第三方类型扩散到系统各处；
- 通过 Platform Adapter 接入系统，不让 Feature 直接依赖 libs 的底层 API（除非是纯无状态工具）。

**依赖方向**

```text
libs → 语言标准库 / 第三方技术库
```

---

## 4. 依赖矩阵与硬约束

### 4.1 允许的依赖

| 从 \ 到 | app | feature impl | feature api | core | platform | libs |
|---|---:|---:|---:|---:|---:|---:|
| app | — | ✅ | ✅ | ✅ | ✅ | ✅ |
| feature impl | ❌ | ❌ | ✅ | ✅ | ❌ | ✅(纯工具) |
| feature api | ❌ | ❌ | ❌ | ✅(仅 model/port) | ❌ | ❌ |
| core | ❌ | ❌ | ❌ | ✅ | ❌ | ❌ |
| platform | ❌ | ❌ | ❌ | ✅ | 同层按需 | ✅ |
| libs | ❌ | ❌ | ❌ | ❌ | ❌ | 第三方库 |

### 4.2 绝对禁止

1. `core → feature / platform / app`
2. `feature impl → 其他 feature impl`
3. `feature → DAO / HTTP Client / 平台 Service`
4. `platform → feature / app`
5. `libs → 任何业务模块`
6. Core 中出现平台/持久化/UI 类型；
7. 两个 Feature 互相依赖形成环；
8. 用全局可变单例绕过依赖注入。

### 4.3 依赖检查

必须由 CI 或架构测试执行，不只写在文档里：

- 模块/包级禁止依赖检查；
- 循环依赖检测；
- Core 纯度检查（禁止平台、UI、数据库、网络依赖）；
- `api` 模块只暴露显式契约；
- 迁移棘轮：旧路径的违规引用数只允许下降，不允许新增。

---

## 5. 调用关系与数据流

### 5.1 标准调用链

```text
用户事件
  → FeatureScreen.onIntent
  → FeatureStateHolder
  → Core UseCase
  → Port
  ← Platform Adapter 实现
  → UseCase 返回领域结果 / 领域错误
  → StateHolder 生成新 UiState / Effect
  → Screen 渲染 / RouteHost 处理跳转与提示
```

关键点：

- **同步结果**进入 UiState；
- **一次性动作**（跳转、弹 toast、关闭页面）进入 Effect；
- **领域错误**由 Adapter 翻译，ViewModel 决定如何展示；
- UI 不持有 Port 或 Adapter，只持有 StateHolder 或提交 Intent 的回调。

### 5.2 典型业务流

#### 打开书籍阅读

```text
ReaderRouteHost
  → ReaderStateHolder.open(bookId)
  → OpenBookUseCase
      → ShelfPort.getBook(bookId)
      → ProgressPort.get(bookId)
      → ReaderHostPort.open(book, progress)
  → ReaderUiState(content, toolbar, progress)
```

阅读渲染细节留在 `platform/*/reader`，Feature 只感知阅读会话状态与命令。

#### 搜索 → 详情 → 加入书架

```text
SearchFeature → SearchBooksUseCase → SourceSearchPort → 多源结果
DetailRoute(bookId) → DetailStateHolder → GetBookDetailUseCase
AddToShelfUseCase → ShelfPort → 持久化
```

从详情到书架不调用 `ShelfStateHolder`；持久化完成后由 Coordinator/事件刷新书架，或书架在重新进入时重新查询。

#### 书源导入后刷新发现/搜索

```text
SourceImportUseCase 保存书源
  → 发布 SourceChanged 领域事件（或由 Coordinator 显式调用）
  → Explore/ Search 缓存失效
  → 相关 Feature 下次进入时读取最新数据
```

事件用于**副作用通知**，不用于请求/响应；需要返回值或强一致的流程必须显式调用 UseCase。

#### 多态订阅刷新

```text
RefreshSubscriptionUseCase
  → SubscriptionPort 读取订阅及类型
  → ContentFetcherPort（文章 / 音频 / 视频 / 漫画分别有 Adapter）
  → 归一化为 FeedItem 领域模型
  → FeedRepositoryPort 保存
```

订阅类型差异留在 Adapter 与内容模型内部，Feature 只依赖统一的订阅/条目模型。

---

## 6. 跨 Feature 协作规范

跨 Feature 流程必须显式选择以下机制之一，不能临时直连：

| 场景 | 机制 | 归属 |
|---|---|---|
| 页面跳转、传参 | 路由契约（typed route + args） | 目标 Feature 的 `api` 或导航模块 |
| 多 Feature 业务编排（无可视化界面） | UseCase / Application Service | `core/<capability>/usecase` |
| 多页面流程编排（向导、导航决策） | Coordinator | App Host |
| 一对多副作用（缓存失效、刷新通知） | 领域事件 | Core 定义的事件，App Host 或 Core 订阅 |
| 共享只读会话数据 | 只读会话契约 / Store | Core 或 App Host 注入 |

规则：

1. 能用 UseCase 显式编排的，不用事件；
2. 事件只携带最小不可变数据，不携带可变对象或 Feature 类型；
3. 禁止 Feature 互相持有 StateHolder / ViewModel；
4. 禁止用全局事件总线实现“请求-响应”；
5. 跨 Feature 流程必须能在 Core 或 App Host 的测试中独立验证。

---

## 7. 模型边界

系统至少区分四类模型，不允许互相穿透：

| 模型 | 所在位置 | 用途 |
|---|---|---|
| 网络 DTO | `platform/*/network` | 接口序列化，随服务端变化 |
| 数据库 Entity | `platform/*/database` | 表结构映射 |
| 领域 Model | `core/<capability>/model`、`core/model` | 业务规则与用例使用 |
| UI State / UI Model | `feature/*/impl/model` | 页面渲染与交互 |

映射边界：

```text
DTO ──(network adapter)──→ 领域模型
Entity ──(database adapter)──→ 领域模型
领域模型 ──(StateHolder)──→ UiState
UiState ──(StateHolder + Intent)──→ UseCase 参数
```

- 领域模型不依赖序列化框架、数据库注解或 UI 类型；
- UI 不接收 Entity 或 DTO；
- Adapter 负责错误翻译：平台异常 → 端口错误 → UseCase/ViewModel 决策；
- 页面不解析原始 JSON、不拼 SQL、不做业务规则判断。

---

## 8. 契约设计规范

### 8.1 端口准入

只有满足以下任一条才建立端口：

- 存在两个以上实现（如 Android/JVM/测试 Fake）；
- 需要隔离数据库、网络、文件系统或平台 API；
- 跨模块边界且需要稳定契约；
- 测试中必须替换。

不为每个类、每个 DAO、每个页面建接口。

### 8.2 契约质量要求

- 命名表达能力，不表达技术；
- 输入输出为领域值，不暴露平台对象；
- 支持取消/超时，异步结果明确；
- 错误是契约的一部分，不依赖异常类型猜测；
- 写操作明确幂等性与事务边界；
- 接口小而内聚，按消费者拆分；
- 版本变化优先新增方法或迁移适配，不静默改变语义。

### 8.3 对外 API 最小化

- 默认内部可见；
- 只有被其他 Feature 或 App Host 真实消费时才暴露；
- `api` 模块只放路由、最小契约、稳定只读模型；
- 不允许把整个 Feature 的内部实现类型导出。

---

## 9. 模块化与物理拆分

### 9.1 三个阶段

| 阶段 | 形态 | 目标 |
|---|---|---|
| Stage A | 单工程内按 Feature/Core 能力分包 | 先建立依赖方向与 owner |
| Stage B | 独立 Feature 模块 / Core 能力模块 | 独立编译、测试、边界可见性 |
| Stage C | 多平台共享核心 | 共享模型、规则、用例 |

### 9.2 晋级条件

从 Stage A 进入 Stage B 必须同时满足：

1. 有明确 owner 与入口；
2. 至少一个完整可运行流程；
3. 对外契约稳定；
4. 依赖已列清且无环；
5. 晋级后能删除或减少至少一条旧依赖；
6. 有独立构建/测试任务与回滚点。

不满足就不拆，避免“按页面建模块”。

### 9.3 不强行跨平台的部分

以下默认保持平台岛，只共享契约与状态模型：

- 阅读渲染器、翻页动画、手势；
- 通知、后台服务、媒体会话；
- 平台文件选择器、权限、系统 URI；
- 平台特定 UI 组件。

---

## 10. 结构治理

### 10.1 必须自动化的检查

- 禁止依赖规则（第 4 节矩阵）；
- 循环依赖；
- Core 纯度；
- 公共 API 暴露面；
- 旧结构新增引用数（棘轮）；
- 大文件/大状态类告警（如 Screen/StateHolder 超阈值）。

### 10.2 结构指标

每个迭代观察：

- 跨 Feature 依赖数量；
- Core 纯度违规数（目标为 0）；
- Adapter 中业务逻辑违规数；
- 公共 `api` 数量与消费者数量是否匹配；
- 最大 StateHolder 复杂度；
- Feature 模块扇入/扇出与是否出现环。

### 10.3 ADR 触发条件

以下变更必须写 ADR：

- 新增一层或新增顶层区域；
- 新增跨 Feature 公共契约；
- 修改依赖矩阵；
- 将某能力提升为独立模块；
- 引入全局事件机制或全局会话状态；
- 让 Core 依赖新的第三方库。

---

## 11. 测试分层

| 层 | 测什么 | 依赖 |
|---|---|---|
| Core 单元测试 | 模型、规则、UseCase、错误路径 | 纯内存，Fake Port |
| Feature 状态测试 | Intent → UiState / Effect | Fake UseCase/Port，无 UI |
| Adapter 契约测试 | 同一端口契约在各实现上的行为 | 真实或临时 DB/网络 Mock |
| 集成测试 | 典型业务流：搜索→详情→书架、订阅刷新 | 真实 Platform + 测试数据 |
| 架构测试 | 依赖方向、纯度、循环、API 边界 | 静态分析 |

要求：

- Core 测试不启动数据库、不联网、不依赖平台；
- 每个端口至少有一组契约测试，Adapter 换成 Fake 后用例仍通过；
- 跨 Feature 流程在 Coordinator/UseCase 层有测试，不依赖手工点页面。

---

## 12. 反模式清单

- ❌ 任何代码都往 `core/common`、`utils`、`shared` 塞；
- ❌ Feature 直接调用另一个 Feature 的 ViewModel；
- ❌ ViewModel / StateHolder 直接访问 DAO、HTTP、系统服务；
- ❌ Platform Adapter 里写业务规则或跨 Feature 流程；
- ❌ Core 里出现 Android、UI、Room、OkHttp、文件 URI 类型；
- ❌ DTO / Entity 穿透到 UI；
- ❌ 一个页面一个模块，或每个 Feature 默认拆 `api/impl`；
- ❌ 每个类一个接口，`Gateway` 与 `Repository` 重复包装；
- ❌ 用全局事件总线做请求-响应；
- ❌ 为“以后可能跨平台”提前抽象阅读渲染；
- ❌ 新旧页面长期并存，`legacy` 桥没有删除条件；
- ❌ 超大 StateHolder / 超大 UseCase，一个类负责整个业务域。

---

## 13. 推荐迁移顺序（通用）

1. **基线盘点**：列出 Feature、Core 能力、现有模块、依赖边和违规点；
2. **立规则**：把第 4 节依赖矩阵与禁止项做成 CI 检查，先报告后阻断；
3. **缩宿主**：App Host 只保留入口、DI、导航、服务，业务逻辑下沉到 UseCase/StateHolder；
4. **整 Core**：统一端口概念，消除重复 Gateway/Repository 包装，按能力重组目录，建立 `core/model` 准入；
5. **选样板**：先迁移一个小 Feature（设置/about）和一个中型 Feature（书架或搜索），验证 State/Intent/Effect 与契约；
6. **解跨 Feature 流**：为搜索→详情→书架、书源变更刷新等建立 Coordinator/UseCase 与测试；
7. **物理拆模块**：满足晋级条件再进入 Stage B，阅读平台岛保持独立；
8. **持续门禁**：依赖违规数只降不升，新增共享抽象必须走 ADR。

---

## 14. 一页决策表

| 问题 | 本体系答案 |
|---|---|
| 层数 | 4 个代码层：App Host / Feature / Core / Platform，另加 `core/ui` 与 `libs` 两类基础资产 |
| 业务规则放哪 | Core：`rules` + `usecase` |
| 接口放哪 | 能力专属端口放 `core/<cap>/ports`，跨能力平台契约放 `core/contracts` |
| Repository 实现放哪 | Platform Adapter |
| 数据库 Entity / 网络 DTO 放哪 | Platform 内，不穿透 |
| 页面状态放哪 | Feature 内 StateHolder，单一写入口 |
| 跨 Feature 跳转 | 路由契约 + App Host 导航图 |
| 跨 Feature 业务流程 | Core UseCase 或 App Host Coordinator |
| 共享 UI 放哪 | `core/ui`，严格 owner 与无业务 |
| 技术解析库放哪 | `libs`，不懂业务 |
| 阅读渲染放哪 | `platform/*/reader` 平台岛，只暴露窄契约 |
| 如何防结构退化 | CI 依赖检查 + 纯度检查 + API 限制 + 迁移棘轮 |

---

## 15. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 基于 MD3 目标结构与结构评估，整理为可落地的优化结构体系 |