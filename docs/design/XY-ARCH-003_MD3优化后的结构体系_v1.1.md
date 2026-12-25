# XY-ARCH-003：MD3 优化后的结构体系 v1.1

> 性质：参考架构 / 结构建议稿（未实施，已完成外部架构资料复核）
> 参考对象：`HapeLee/legado-with-MD3` 的目标分层与迁移约束
> 适用对象：MD3 这类存量大、多平台、Feature 多、需要长期演进的大型客户端
> 日期：2026-12-24
> 替代：`docs/archive/design/XY-ARCH-003_MD3优化后的结构体系_v1.0.md`

---

## 0. 摘要

v1.1 保留 v1.0 的核心方向——**App Host 组装、Feature-first、Core 独立、Platform 隔离、渐进模块化**，并根据 Android 官方架构指南、Clean Architecture / Hexagonal、Martin Fowler 分层、Feature-Sliced Design、Modular Monolith / Vertical Slice 等公开资料完成复核。

复核后做出一项关键结构调整：**恢复独立的 Data 层**，形成 **“5 个代码层 + 2 类基础资产”**：

| 区域 | 定位 | 对应常见术语 |
|---|---|---|
| **App Host** | 入口与组装层（Composition Root） | App module / bootstrap |
| **Feature** | 表现与交互层（垂直切片） | UI layer / presentation |
| **Core** | 业务核心与契约层：领域模型、纯规则、UseCase、端口 | Domain + Application（UseCase / Ports） |
| **Data** | 数据层：Repository、缓存/离线/同步/回退、数据源契约 | Data layer / repositories + data sources |
| **Platform** | 技术适配层：DB/HTTP/文件/规则引擎/渲染/系统服务实现 | Frameworks & Drivers / Infrastructure adapters |
| **uikit/** | 基础资产①：设计 token、主题、跨 Feature 无业务组件 | UI module / design system |
| **libs/** | 基础资产②：无业务语义的纯技术能力库 | Utility / library modules |

关键变化：

1. **新增 Data 层**：Repository 不再塞进 Platform；数据层负责单一事实来源（SSOT）、缓存、离线优先、同步、回退与数据源编排；Platform 只做技术实现；
2. **`core/ui` 移出 Core，改为顶层 `uikit/`**：Core 只保留纯业务，不依赖任何 UI；
3. **Domain 层按能力可选**：复杂/复用逻辑用 UseCase；简单读路径可由 Feature 直接调用 Core 中的只读查询端口，不强制每页造 UseCase；
4. **Feature 之间默认零依赖**：同层 Feature 不直接互相引用；跨 Feature 走导航契约、App Host Coordinator 或 Core UseCase；
5. **Data 内部再分 Repository 与 Data Source 契约**：Platform 实现 Data 定义的数据源端口和 Core 定义的能力契约，保持依赖倒置；
6. **明确分层是逻辑结构而非物理模块数量**：不为每个层/能力强制独立模块，只有满足收益条件才物理拆分；
7. **补充数据层原则**：SSOT、缓存不是权威数据、离线队列与冲突、事务与迁移；
8. **强化治理**：同层禁止依赖、API 最小化、契约测试、依赖门禁与迁移棘轮。

一句话约束：

> **App Host 只组装，Feature 只交互，Core 只表达业务与契约，Data 编排数据并定义数据源契约，Platform 实现技术细节，uikit/libs 保持通用；依赖单向、同层隔离、接口最小、由 CI 检查。**

---

## 1. 外部资料校准结论

### 1.1 采用的外部原则

| 资料 | 关键原则 | 在本方案中的落点 |
|---|---|---|
| Android 官方《应用架构指南 / 架构建议》 | UI、Data 为必备层；Domain 可选；Repository 即使单数据源也建议存在；UI/ViewModel 不直接访问数据源；UDF；SSOT | 独立 Data 层；Domain 按能力可选；Feature 只能访问 Core 端口 |
| Android 官方《数据层 / 离线优先》 | Repository 定义单一事实来源；本地数据源常作为权威源；缓存、重试、同步、冲突解决属于数据层 | Data 层职责与数据设计规则 |
| Android 官方《常见模块化模式 / 多模块导航》 | App 模块负责入口和根导航；Feature 模块对应独立功能；通用模块不是架构层；模块间协作需中介；API/实现按需分离 | App Host 导航聚合；uikit/libs 不称层；Feature 零直接依赖；api 按需 |
| Clean Architecture / Hexagonal | 依赖规则指向内层；Entities、UseCase、接口适配器、框架与驱动；端口与适配器；跨环数据只用内层简单结构 | Core ← Data ← Platform 的依赖倒置；模型边界；不要求输入端口仪式 |
| Martin Fowler：Presentation / Domain / Data 分层 | 三层是逻辑划分而非物理部署单位；分层用于缩小注意力范围 | 逻辑层不强制独立模块；避免过度物理拆分 |
| Feature-Sliced Design | 层间单向依赖；同层 Slice 不能互相 import；每个 Slice 有公开 API | Feature 之间默认零依赖；显式契约；禁止反向/同层引用 |
| Modular Monolith / Vertical Slice | 模块定义业务边界，切片定义用例边界；模块不直接访问其他模块的表；公开契约最小 | Feature 垂直切片；Core 能力边界；表访问所有权；跨能力流程显式化 |

### 1.2 v1.0 复核发现

| 编号 | 严重度 | v1.0 问题 | 外部依据 | v1.1 修正 |
|---|---|---|---|---|
| F1 | 高 | 把 Repository 实现放进 Platform，未给数据编排独立位置 | Android 官方将 Data 作为必备层，Repository 负责缓存、SSOT、离线与同步，包含大量业务逻辑 | 新增独立 Data 层；Platform 只保留技术适配 |
| F2 | 高 | Feature 间接被要求“一律 UseCase → Port” | Android 官方明确 Domain 可选，仅在复杂逻辑或跨 ViewModel 复用时引入 | Domain 按能力可选；简单读可直连 Core 只读查询端口 |
| F3 | 中高 | `core/ui` 放在 Core 内部，破坏 Core 纯度边界 | 通用 UI 模块不属于架构层，且不应进入业务核心 | 提为顶层 `uikit/`；Core 禁止任何 UI 类型 |
| F4 | 中高 | 允许 `feature → 其他 feature api`，同层耦合口子过大 | FSD 同层 Slice 不互引；Android 模块化要求中介模块协调 | Feature 间默认零依赖；跨 Feature 通过导航契约 / App Host / Core UseCase |
| F5 | 中 | Data Source 归属未定义，Platform 可能直接暴露 DAO/HTTP | Clean Architecture 跨边界使用内层简单结构；数据源与框架分离 | Data 定义数据源端口；Platform 实现，并做 Entity/DTO 映射 |
| F6 | 中 | 缺少 SSOT、离线优先、缓存与同步规则 | Android 数据层要求 Repository 定义单一事实来源，本地数据源为离线权威源 | Data 层新增 SSOT/缓存/同步/事务规范 |
| F7 | 中 | Core 依赖被写成“只能 core”，没给纯可移植库留合法入口 | Clean Architecture 允许语言/纯库，但禁止框架与平台类型 | 允许经评审的纯可移植库；仍禁止 I/O、平台、框架类型 |
| F8 | 中 | 矩阵里 Feature 可依赖 libs，容易把底层工具当捷径 | 模块化要求公开契约，避免越层依赖 | 收窄：Feature 只依赖 Core 与 uikit；libs 由 Platform/Data 使用 |
| F9 | 中 | 未明确“逻辑分层 vs 物理模块”的区别 | Fowler 指出层是逻辑构造，非必要不做物理拆分 | 增加物理拆分晋级门与模块开销说明 |
| F10 | 低 | 补强：应用层/领域层区分、Controller/Presenter 输入端口仪式是否需要 | Clean Architecture 四环 | Core 内按能力同时容纳 domain 与 usecase，不强制输入端口；Feature StateHolder 即驱动适配器 |
| F11 | 低 | 缺少针对数据源、缓存、离线同步的契约测试 | Android 测试建议 | 增加 Repository/DataSource 契约测试与离线场景测试 |

---

## 2. 设计目标与非目标

### 2.1 目标

1. **业务核心可独立测试**：Core 不依赖 UI、Data、Platform；
2. **Feature 有明确 owner**：路由、状态、界面、私有组件归同一处；
3. **数据访问有独立 owner**：Repository 管理 SSOT、缓存、离线、同步与数据源编排；
4. **技术细节可替换**：DB、HTTP、规则引擎、文件、渲染与系统服务在 Platform 适配器之后；
5. **跨 Feature 流程显式化**：同层不互引，导航与业务协作各有明确归属；
6. **平台难点隔离**：阅读渲染、手势、翻页动画等保持平台岛；
7. **按收益模块化**：优先包级边界，物理模块只在编译、测试、团队边界有收益时拆；
8. **依赖规则自动化**：架构测试和 CI 门禁阻止退化。

### 2.2 非目标

- 不要求严格 DDD 的全部仪式、聚合根或领域事件基础设施；
- 不要求为每个 UseCase 建输入/输出端口、Controller、Presenter；
- 不要求每个 Feature 都拆 `api/impl` 或独立模块；
- 不要求所有 UI 跨平台共享；
- 不要求每层都物理独立；
- 不提前抽象尚未出现的第二个实现；
- 不要求一次迁移旧代码。

---

## 3. 总体结构

```text
project/
├── app/                         # L1 App Host：各平台入口与组装
│   ├── android/
│   ├── desktop/
│   └── ios/                     # 仅在真实交付时创建
│
├── feature/                     # L2 Feature：表现与交互垂直切片
│   ├── shelf/
│   ├── explore/
│   ├── search/
│   ├── detail/
│   ├── source/
│   ├── rss/
│   ├── reader/
│   └── settings/
│
├── core/                        # L3 Core：领域模型、规则、UseCase、端口
│   ├── model/                   # 仅跨能力共享值对象（严格准入）
│   ├── contracts/               # 跨能力能力契约：Clock、FileAccess、RuleEngine...
│   ├── book/
│   │   ├── model/
│   │   ├── rules/
│   │   ├── usecase/             # 可选：复杂或复用逻辑才建立
│   │   └── ports/               # Repository / Query / 能力端口
│   ├── source/
│   ├── shelf/
│   ├── search/
│   ├── subscription/
│   └── reader/
│
├── data/                        # L4 Data：Repository、SSOT、缓存/离线/同步
│   ├── book/
│   │   ├── model/               # Data Record / 查询结果边界模型（可选）
│   │   ├── repository/          # 实现 Core 的 Repository / Query 端口
│   │   └── source/              # 数据源端口：Local/Remote/导出等
│   ├── source/
│   ├── shelf/
│   ├── search/
│   ├── subscription/
│   └── reader/
│
├── platform/                    # L5 Platform：技术适配实现
│   ├── android/
│   │   ├── database/            # 实现 Data 数据源端口：Room/SQLite
│   │   ├── network/             # 实现 Data 数据源端口：HTTP/下载
│   │   ├── ruleengine/          # 实现 Core RuleEngine 契约
│   │   ├── files/
│   │   ├── reader/              # 阅读渲染、手势、翻页平台岛
│   │   └── services/            # 通知、后台任务、权限、URI
│   ├── jvm/
│   │   ├── ruleengine/
│   │   └── files/
│   └── ios/
│
├── uikit/                       # 基础资产：设计 token、主题、无业务共享组件
│   ├── theme/
│   ├── components/
│   └── icons/
│
└── libs/                        # 基础资产：纯技术能力库
    ├── book-format/
    ├── js-engine/
    ├── web/
    ├── archive/
    └── markdown/
```

### 3.1 区域关系图

```text
                    ┌─────────────────────────────────┐
                    │            App Host             │
                    │ 入口 / DI / 根导航 / 系统服务      │
                    └──────┬───────────────┬──────────┘
                           │ 组装           │ 组装
             ┌─────────────▼────┐   ┌──────▼───────────┐
             │     Feature      │   │   uikit           │
             │ Route / State    │──▶│ token / shared UI │
             │ Screen / 私有组件 │   └──────────────────┘
             └──────┬───────────┘
                    │ 调用 UseCase / 只读查询端口
                    ▼
             ┌──────────────────────┐
             │        Core          │
             │ Model / Rules        │
             │ UseCase / Ports      │
             └──────▲───────────────┘
                    │ 实现 Repository / Query 端口
             ┌──────┴───────────────┐
             │        Data          │
             │ Repository / SSOT    │
             │ Cache / Offline /    │
             │ Sync / Source Ports  │
             └──────▲───────────────┘
                    │ 实现 Data Source 端口
             ┌──────┴───────────────┐
             │      Platform        │
             │ DB / HTTP / File /   │
             │ RuleEngine / Render  │
             │ Services             │
             └──────▲───────────────┘
                    │ 使用
             ┌──────┴───────────────┐
             │        libs          │
             └──────────────────────┘
```

说明：

- Core 不直接知道 Data、Platform；
- Data 实现 Core 定义的 Repository/Query 端口，但只依赖 Core，不依赖 Platform；
- Platform 实现 Data 定义的 Local/Remote DataSource 端口，以及 Core 定义的 RuleEngine/FileAccess 等能力契约；
- App Host 负责把 Data、Platform 实现注入 Core/Feature 所需端口。

---

## 4. 分层职责

### 4.1 L1 App Host：入口与组装层

**职责**

- 各平台入口、启动、生命周期；
- Composition Root / 依赖注入；
- 全局根导航图，聚合各 Feature 的路由；
- 平台系统服务（通知、后台任务、文件选择器、Deep Link、返回栈等）；
- 旧路由、旧 Intent、旧深链的兼容入口；
- 创建并注入 Platform Adapter、Data Repository、Core Service、Feature 入口；
- 持有跨 Feature 的 UI 导航协调器（只做页面编排，不写业务规则）。

**包含**

- `Application`、`Activity` / 桌面窗口入口；
- DI 模块与绑定表；
- 根导航图 / 路由注册表；
- Android Service、Receiver、权限与兼容入口；
- `FeatureCatalog`（Feature 清单、owner、路由入口）。

**禁止**

- 业务规则、数据清洗、缓存策略；
- SQL、HTTP 请求、源码解析；
- Feature 内部状态；
- 跨 Feature 的数据拼接。

**依赖方向**

```text
app → feature、core、data、platform、uikit、libs
```

---

### 4.2 L2 Feature：表现与交互层

**职责**

- 一个用户能力或一组紧密相关的页面；
- 管理页面状态与用户意图；
- 调用 Core UseCase 或 Core 只读查询端口；
- 把领域结果映射为不可变 UiState；
- 处理一次性 UI Effect（跳转、提示、关闭、滚动等）；
- 暴露路由入口给 App Host。

**标准结构**

```text
feature/<name>/
├── api/                         # 可选：仅在需要独立模块且存在真实消费者时创建
│   └── FeatureRoute.kt          # 路由 key + 参数 + 入口描述
├── impl/
│   ├── FeatureState.kt          # 不可变 UiState
│   ├── FeatureIntent.kt         # 用户意图
│   ├── FeatureEffect.kt         # 一次性效果
│   ├── FeatureStateHolder.kt    # 状态唯一所有者（ViewModel 角色）
│   ├── FeatureRouteHost.kt      # 导航 / 生命周期 / 平台回调接线
│   ├── FeatureScreen.kt         # 无状态业务页面
│   ├── components/              # 此 Feature 私有组件
│   ├── dialog/
│   ├── sheet/
│   ├── model/                   # presentation UI model
│   └── legacy/                  # 临时兼容桥，标注删除条件
└── README.md                    # owner、职责、入口、依赖
```

**规模分级**

| 规模 | 示例 | 最小结构 |
|---|---|---|
| 小 | about、onboarding | `RouteHost + Screen + 简单状态` |
| 中 | shelf、search | `State/Intent/Effect + StateHolder + RouteHost + Screen + components` |
| 大 | reader | 单入口，内部再拆 `content/tts/selection/settings` 子包；对外只暴露一个入口 |

大型 Feature 可在内部按子路由/子能力拥有多个子 StateHolder，但每个状态有唯一 writer，且 Feature 入口保持清晰。

**界面规则（UDF）**

```text
Screen → onIntent → StateHolder → UseCase / QueryPort → 端口实现
Screen ← UiState / Effect ← StateHolder
RouteHost 处理 Effect 中的导航与平台 launcher
```

- Screen 只读 `state`、只发 `onIntent`；
- Screen 不直接调用 UseCase、QueryPort、Repository、DAO、HTTP、系统服务；
- UiState 不可变，单向数据流；
- 一次性导航/提示走 Effect，不塞进可重放状态；
- 简单页面不强制建空 UseCase 层。

**Feature 间依赖**

- **默认零直接依赖**：Feature A 不 import Feature B；
- 跳转：由目标 Feature 提供路由描述，App Host 聚合导航图；
- 业务协作：放到 Core UseCase 或 App Host Coordinator；
- 只有物理模块边界需要且经过评审时，才创建最小 `api`；其他 Feature 也只能依赖该 `api`，不能依赖其 `impl`；更推荐通过导航/协调器避免依赖。

**依赖方向**

```text
feature → core、uikit
```

---

### 4.3 L3 Core：领域与契约层

**职责**

- 领域模型、值对象、纯规则、解析、校验、策略；
- UseCase / 应用服务：表达业务意图、编排端口、跨能力流程；
- 端口：Repository / Query / 能力接口；
- 不依赖 UI、Data 实现、Platform、数据库、网络与系统 API。

**内部结构**

```text
core/
├── model/                       # 跨能力共享值对象（严格准入）
├── contracts/                   # 跨能力能力端口
├── <capability>/
│   ├── model/                   # 能力内领域模型
│   ├── rules/                   # 纯规则/算法/策略
│   ├── usecase/                 # 可选：复杂或复用的业务编排
│   └── ports/                   # Repository / Query / 能力端口
```

#### Domain 与 Application 的关系

- `model/`、`rules/` 相当于 Clean Architecture 的 Entities / 领域规则；
- `usecase/` 相当于 Use Cases / Application 层；
- 二者在目录上放在同一能力内，便于变更局部化；规模特别大时可再拆 `core/domain/<cap>` 与 `core/application/<cap>`，但不提前建空层。

#### Domain 可选规则

不要求每个页面/能力都建立 UseCase：

| 场景 | 建议 |
|---|---|
| 简单只读展示 | Feature StateHolder 直接调用 Core 的只读 Query 端口 |
| 单一写操作且无复用 | 可用轻量命令端口或简单 UseCase |
| 多个 ViewModel 复用、规则复杂、跨能力编排 | 必须建 UseCase |
| 跨 Feature 业务流程 | Core UseCase 或 App Host Coordinator |
| 纯计算、校验、解析 | 放 `rules/`，不建 UseCase |

#### 端口规则

- 只建立**被驱动侧端口**：Repository、Query、RuleEngine、FileAccess 等；
- 不强制 Controller/Presenter/Input-Output Port 仪式；Feature StateHolder 就是驱动适配器，直接调用 UseCase；
- 端口按业务能力命名（`BookRepositoryPort`），不按技术命名（`RoomBookDao`）；
- 入参/出参使用领域模型/领域值，不出现 DB Entity、DTO、Row、Cursor、Context、File URI；
- 只对“需要实现替换、跨平台、测试隔离、多数据源/多实现”的边界建端口；
- 端口保持小、内聚、按消费方拆分，不做泛型万能仓储。

#### `core/contracts` 与 `core/<capability>/ports` 的分工

| 位置 | 内容 |
|---|---|
| `core/contracts` | 跨能力通用能力：`Clock`、`Dispatcher`、`FileAccess`、`NetworkEngine`、`RuleEngine`、`TransactionRunner`、`ReaderHost` 等 |
| `core/<cap>/ports` | 能力专属端口：Repository、Query、规则执行、内容抓取等 |

#### 依赖方向

```text
core → core
```

- 可选依赖：经过评审的**纯可移植库**（无 I/O、无平台/框架类型、无 UI/DB/网络依赖）；
- 禁止：任何 `data`、`platform`、`feature`、`uikit`、`app` 依赖；
- 禁止：Android/JVM 平台 API、UI 类型、数据库类型、序列化框架实体注解。

---

### 4.4 L4 Data：数据层

**职责**

- 实现 Core 定义的 Repository / Query 端口；
- 定义并维护每个数据类型的单一事实来源（SSOT）；
- 编排 Local / Remote / Cache / Export 等数据源；
- 负责缓存策略、离线优先、刷新、回退、重试、同步与冲突解决；
- 数据源端口定义；
- Repository 内的事务边界（通过 Core 的 TransactionRunnerPort 或自身端口）；
- 把 DataRecord 映射为 Core 领域模型。

**内部结构**

```text
data/<capability>/
├── model/                       # DataRecord / 查询边界模型（简单场景可省略）
├── repository/                  # 实现 Core Repository / Query 端口
└── source/                      # 数据源端口：LocalDataSource / RemoteDataSource 等
```

**数据层原则**

1. **Repository 即使只有一个数据源也应存在**，UI/ViewModel 不得直接访问数据源；
2. **每个 Repository 定义唯一 SSOT**：对外结果总是来自权威源；缓存/网络冲突由 Repository 解决；
3. **离线优先时本地数据源通常是权威源**：网络结果先写本地，再从本地读；对关键用户数据采用本地先写 + 队列同步；
4. **缓存不是权威数据**：用户数据（书架、进度、书签、书源、设置、订阅）与内容/HTTP/图片缓存分开表/命名空间，清理缓存不得删除用户数据；
5. **Repository 不做 UI 决策**：返回领域结果/错误，由 StateHolder 映射为 UiState；
6. **不把长任务绑在页面生命周期**：下载、刷新、同步等应可在页面离开后继续，必要时交给后台任务并由数据层协调；
7. **事务不跨网络**：事务只包住本地原子写，网络 I/O 在事务外。

**Data Source 端口**

- Data 定义 `LocalDataSource` / `RemoteDataSource` 等接口，返回**DataRecord/边界模型**；
- Platform 实现这些接口，负责 SQL/HTTP/文件与 DTO/Entity 映射；
- Repository 通过数据源端口组合数据，不直接依赖 Room/OkHttp；
- 简单场景 Repository 可直接把领域模型当 DataRecord，避免多余映射。

**依赖方向**

```text
data → core
```

- Data 不依赖 Platform；Platform 反向实现 Data 端口；
- Data 不依赖 Feature、uikit、App Host；
- Data 可选依赖纯可移植库，禁止直接依赖具体数据库/HTTP 客户端 UI 框架。

---

### 4.5 L5 Platform：技术适配层

**职责**

- 实现 Data 定义的数据源端口（Room/SQLite、HTTP、文件、缓存存储、导入导出）；
- 实现 Core 定义的平台能力契约（Clock、RuleEngine、FileAccess、ReaderHost 等）；
- 把技术异常翻译为端口错误；
- 管理连接、线程、进程、平台权限、系统服务；
- 阅读渲染、手势、翻页动画等平台岛。

**目录组织**

```text
platform/<platform>/
├── database/                    # 实现 Data 的 LocalDataSource：DAO/SQLite/Room
├── network/                     # 实现 Data 的 RemoteDataSource：HTTP/下载
├── ruleengine/                  # 实现 Core RuleEngine：Rhino/其他引擎
├── files/                       # 实现 Core FileAccess：SAF/URI/路径
├── reader/                      # 平台阅读渲染、手势、翻页
└── services/                    # 通知、后台任务、权限、媒体、系统集成
```

**规则**

- Adapter 只做技术转换与资源管理，不写业务规则、缓存决策、跨能力流程；
- 平台类型不得出现在 Core/Data 端口签名中；
- Platform 可按技术分目录，但只通过端口向 Data/Core 暴露能力；
- 阅读平台岛只暴露 `ReaderHost` / `RenderSessionPort` 等窄契约，不泄漏位图、渲染器对象、平台视图类型；
- 平台异常统一映射为端口错误，禁止把 SQL 异常/HTTP 状态码直接抛到 UI。

**依赖方向**

```text
platform → core、data（实现其端口）、libs
```

**禁止**

- `platform → feature`、`platform → app`；
- Platform 依赖 Data 的 Repository 实现（只实现 Data 的 Source 端口）；
- 在 Adapter 内写业务编排或缓存策略。

---

### 4.6 基础资产①：`uikit/`

**职责**

- 设计 token、主题、字体、颜色、间距、圆角、动效；
- 跨 Feature 的无业务 UI 组件；
- 图标与基础资源。

**规则**

- 不依赖 Core、Data、Platform、Feature 业务模型；
- 不持有业务状态，不调用 UseCase/端口；
- 只被一个 Feature 使用的组件必须留在 Feature 内；
- 共享组件需登记 owner 与使用 Feature；
- 无实际跨 Feature 复用时保持精简，避免变成 UI 垃圾桶。

---

### 4.7 基础资产②：`libs/`

**职责**

- 书籍格式解析、JS 引擎绑定、Web/HTML 工具、压缩、Markdown 等纯技术能力；
- 可被不同平台或 Adapter 复用。

**规则**

- 不依赖 app、feature、core、data 的业务代码；
- 不包含业务规则、领域模型、用户状态；
- 第三方库保持封装边界，不把其类型扩散到系统各层；
- 由 Platform 适配器接入系统，不直接暴露给 Feature。

---

## 5. 依赖矩阵与硬约束

### 5.1 允许的依赖

| 从 \ 到 | app | feature impl | feature api | core | data | platform | uikit | libs |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| app | — | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| feature impl | ❌ | 同 Feature 内部 | ✅（仅必要时其他 Feature 的 api） | ✅ | ❌ | ❌ | ✅ | ❌ |
| feature api | ❌ | ❌ | 同 Feature 内部 | ✅（最小模型/入口） | ❌ | ❌ | ❌ | ❌ |
| core | ❌ | ❌ | ❌ | ✅ + 批准纯库 | ❌ | ❌ | ❌ | ❌* |
| data | ❌ | ❌ | ❌ | ✅ | ✅ | ❌ | ❌ | 仅纯可移植 |
| platform | ❌ | ❌ | ❌ | ✅（实现契约） | ✅（实现 Source 端口） | 同层按需 | ❌ | ✅ |
| uikit | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ✅ | UI 框架库 |
| libs | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | 第三方技术库 |

\* Core/Data 对纯库的使用需经 ADR/评审；禁止 I/O、平台、框架类型进入 Core/Data 公共签名。

### 5.2 绝对禁止

1. `core → feature / data / platform / uikit / app`
2. `data → feature / platform / uikit / app`
3. `platform → feature / app`
4. `feature impl → 其他 feature impl`；Feature 之间直连默认禁止
5. `feature → data / platform`（只能依赖 Core 端口/UseCase）
6. `uikit → core / data / platform / feature`
7. `libs → 任何业务模块`
8. 两个 Feature 或两个 Core 能力之间形成依赖环
9. Platform 依赖 Repository 实现或包含业务编排
10. 用全局可变单例绕过端口与依赖注入
11. 数据库 Entity、网络 DTO、DataRecord 穿透到 UI
12. 直接跨 Feature 写表或查表

### 5.3 架构门禁

- 模块/包级禁止依赖检查（按上表）；
- 循环依赖检测；
- Core 纯度检查：禁止平台、UI、DB、网络、序列化实体类型；
- Data 纯度检查：禁止平台 SDK、DAO、HTTP 客户端；
- Feature 同层依赖检查：默认禁止 Feature 互引；
- 公共 API 暴露面检查：默认 internal，`api` 仅显式契约；
- 迁移棘轮：旧路径违规引用只降不升；
- 大状态类 / 大 UseCase / 大 Feature 告警阈值。

---

## 6. 调用关系与数据流

### 6.1 标准调用链

```text
用户事件
  → FeatureScreen.onIntent
  → FeatureStateHolder
  → Core UseCase（可选）
  → Core Port（Repository / Query / 能力）
  ← Data Repository 实现（Data 编排）
  → Data Source Port
  ← Platform Adapter 实现
  → DB / HTTP / 文件 / 引擎 / 系统服务
```

返回：

```text
Platform Adapter
  → DataRecord / 边界数据
  → Repository 映射为 Domain Model
  → UseCase 返回领域结果 / 领域错误
  → StateHolder 生成 UiState / Effect
  → Screen 渲染 / RouteHost 处理跳转与提示
```

快速规则：

- 同步结果进 UiState；
- 一次性动作进 Effect；
- 领域错误由 Port/UseCase 表达，StateHolder 映射为用户可理解提示；
- UI 不注入 Data Repository 实现，也不注入 DataSource。

### 6.2 典型业务流

#### 打开阅读

```text
ReaderRouteHost
  → ReaderStateHolder.open(bookId)
  → OpenBookUseCase（或简单 QueryPort）
      → ShelfRepositoryPort / ProgressRepositoryPort（Core 端口）
      → ReaderHostPort（Core 能力契约）
  ← Data Repository 读取本地权威数据
  ← Platform Reader 适配器打开阅读会话
  → ReaderUiState(content, toolbar, progress)
```

渲染器细节、手势和翻页动画留在 Platform reader 平台岛。

#### 搜索 → 详情 → 加入书架

```text
SearchStateHolder → SearchBooksUseCase
  → SearchRepositoryPort / SourceSearchPort（Core）
  ← Data Repository 组合多源远程结果并写入缓存/历史
DetailRoute(bookId) → DetailStateHolder → GetBookDetailUseCase
AddToShelfUseCase → ShelfRepositoryPort
  ← Data Repository 写入本地书架（SSOT）
  → 发布 BookShelfChanged 事件 / 由 Coordinator 通知
```

从详情到书架不调用 `ShelfStateHolder`；书架或 App Host Coordinator 通过事件刷新，或下次进入重新查询。

#### 书源导入后刷新发现/搜索

```text
SourceImportUseCase → SourceRepositoryPort → Data Repository
  → Platform LocalDataSource 持久化
  → SourceChanged 事件 / Coordinator
  → Explore/Search 缓存失效或下次进入重查
```

事件只做副作用通知，不用于请求-响应；强一致流程必须显式 UseCase 编排。

#### 多态订阅刷新

```text
RefreshSubscriptionUseCase
  → SubscriptionRepositoryPort 读取订阅
  → ContentFetcherPort（文章 / 音频 / 视频 / 漫画）
  → Data 层按类型调用不同 RemoteDataSourcePort
  → Platform 适配器抓取并归一化为 DataRecord
  → Repository 写入本地，更新 FeedItem 领域模型
```

类型差异留在 Data/Platform 内部，Feature 只依赖统一的订阅模型。

---

## 7. 跨 Feature 协作规范

Feature 处于同一层，**默认不互相依赖、不互相 import、不共享可变状态**。跨 Feature 场景按类型选择机制：

| 场景 | 机制 | 归属 |
|---|---|---|
| 页面跳转、传参 | 路由契约（typed route + args） | 目标 Feature 对外路由描述；App Host 聚合 |
| 业务编排（无页面决策） | UseCase / Application Service | Core `<capability>/usecase` |
| 多页面流程与导航决策 | Coordinator | App Host |
| 一对多副作用（缓存失效、刷新通知） | 领域事件 | Core 定义；App Host 或 Core 订阅 |
| 共享只读会话数据 | 只读会话契约 / Store | Core 或 App Host 注入 |

规则：

1. 能用 UseCase/Coordinator 显式编排的，不用事件；
2. 事件只携带最小不可变数据，不携带 Feature/UI/Entity 类型；
3. 禁止 Feature 互持 StateHolder / ViewModel；
4. 禁止用全局事件总线做请求-响应；
5. 跨 Feature 流程需能在 Coordinator/Core 测试中独立验证；
6. 若两个 Feature 出现大量共享业务逻辑，应把业务下沉到 Core 能力，而不是互相 import；
7. 若需要多个页面复用的大块 UI，评估抽到 `uikit/`（无业务）或提升为独立 Feature/Widget，而不是跨 Feature 引用私有组件。

---

## 8. 模型边界

系统区分五类模型（简单场景可合并部分映射）：

| 模型 | 位置 | 用途 |
|---|---|---|
| 网络 DTO | `platform/*/network` | 接口序列化，随外部 API 变化 |
| 数据库 Entity / Row | `platform/*/database` | 表结构映射 |
| DataRecord / 查询边界模型 | `data/<cap>/model` | 数据源契约返回的简单不可变数据 |
| 领域 Model / 值对象 | `core/<cap>/model`、`core/model` | 业务规则与用例使用 |
| UI State / UI Model | `feature/<cap>/impl/model` | 页面展示与交互 |

映射链：

```text
DTO / Entity
  ──(Platform Adapter 映射)──→ DataRecord
  ──(Data Repository 映射)──→ 领域 Model
  ──(Feature StateHolder 映射)──→ UiState
```

规则：

- 领域模型不依赖序列化框架、数据库注解、UI 类型；
- UI 不接收 Entity/DTO/DataRecord；
- 简单场景允许 DataRecord 直接使用领域模型，不强制多一次映射；
- 映射边界同时负责错误翻译：平台异常 → 端口错误 → UseCase/StateHolder 决策；
- 页面不解析 JSON、不拼 SQL、不做业务规则判断。

---

## 9. 契约设计规范

### 9.1 端口准入

满足任一才建立端口：

- 存在两个以上实现（Android / JVM / Fake / Mock）；
- 需要隔离数据库、网络、文件系统、规则引擎、渲染器或系统 API；
- 跨模块/跨层边界需要稳定契约；
- 测试中必须替换。

不做：每个类一个接口、每个 DAO 一个端口、通用 `Repository<T>`、万能 `DatabasePort`。

### 9.2 契约质量

- 命名表达能力，不表达技术；
- 入参/出参为领域值或 DataRecord，不暴露平台对象；
- 错误是契约组成部分，不依赖异常类型猜测；
- 异步操作明确取消/超时；
- 写操作明确幂等性与事务边界；
- 接口小、内聚，按消费方拆分；
- 契约变更显式版本化或并行迁移，不静默改语义。

### 9.3 对外 API 最小化

- 默认内部可见；
- 只有被其他 Feature/模块、App Host 真实消费才暴露；
- `feature api` 只放路由 key、最小入口契约、必要参数模型；
- 不允许导出内部 StateHolder、Screen、私有组件、Data/Platform 类型；
- 同一层 Slice/模块不能通过“临时 public”绕过边界。

---

## 10. Data 层设计规范

### 10.1 SSOT 与缓存

- 每个 Repository 明确唯一事实来源；
- 对外暴露数据始终来自事实来源；
- 本地优先时：Network → Local DB（SSOT）→ 对外读取；或 Local 先写 + 队列同步；
- 内容缓存与用户数据隔离，设置配额、TTL、LRU；
- 清缓存、清下载不触碰书架、进度、书签、书源、订阅、设置。

### 10.2 离线与同步

- 读队列：无网读本地，联网后后台刷新；
- 写队列：关键用户写本地先落盘，再排队同步；
- 同步冲突在 Repository 内明确解决策略（last-write-wins / 合并 / 用户确认）；
- 长耗时刷新、下载不依赖页面 Scope，必要时交由后台任务；
- 同步状态（pending/syncing/conflict）作为领域/数据状态提供给 Feature，不在 UI 拼。

### 10.3 事务与并发

- 事务只包裹本地原子写，不跨网络、不等 I/O、不调用 UI；
- 跨表原子操作用 Repository 方法或 `TransactionRunnerPort` 明确边界；
- SQLite：WAL、外键、busy_timeout、合理写串行/读并发；
- 写操作幂等或有冲突策略；
- 列表/搜索走分页、索引、FTS，不加载全表再内存过滤。

### 10.4 迁移

- 版本化、顺序、不可修改已发布迁移；
- 支持全新安装与旧版本升级，不只支持最新版建表；
- 迁移失败可回滚/恢复，不静默删库重建；
- 测试覆盖：新库、N-2 升级、中断回滚、旧数据读取。

---

## 11. 模块化与物理拆分

### 11.1 逻辑层不等于物理模块

Martin Fowler 强调分层是逻辑构造，不是必须的物理部署单元。Android 模块化指南也指出模块有构建开销，优先 Kotlin/Java 库、按收益拆分。

因此：

- 默认先在单工程内按顶层目录和包建立边界；
- 只有独立编译、测试隔离、团队 ownership、构建缓存、条件交付带来真实收益时才拆物理模块；
- 不为每个 Feature 建模块，不为每一层建空模块；
- 物理模块数量不是成熟度指标。

### 11.2 三个阶段

| 阶段 | 形态 | 目标 |
|---|---|---|
| Stage A | 单工程内按 Feature/Core 能力/Data 能力分包 | 建立依赖方向与 owner |
| Stage B | 独立 Feature / Core 能力 / Data 模块 | 独立编译、测试、边界可见性 |
| Stage C | 多平台共享 Core + Data 契约 | 共享模型、规则、UseCase |

### 11.3 晋级条件

从 Stage A 进入 Stage B 必须同时满足：

1. 清晰 owner 与入口；
2. 至少一个完整可运行流程；
3. 对外契约稳定；
4. 依赖已列清且无环；
5. 晋级后能删除/减少至少一条旧依赖；
6. 有独立构建/测试任务与回滚点。

### 11.4 不强行跨平台的部分

- 阅读渲染器、翻页动画、手势；
- 通知、后台服务、媒体会话；
- 平台文件选择器、权限、系统 URI；
- 平台特定 UI 组件。

这些只共享契约与状态模型，Platform 实现保留平台岛。

---

## 12. 结构治理

### 12.1 自动化检查

- 禁止依赖规则（§5 矩阵）；
- 循环依赖；
- Core 纯度；
- Data 不依赖平台 SDK/DAO/HTTP 客户端；
- Feature 同层互引检查；
- 公共 API 暴露面；
- 旧结构新增引用数（棘轮）；
- 大 StateHolder / Screen / UseCase 告警。

### 12.2 结构指标

- 跨 Feature 依赖数（目标 0，例外需标注）；
- Core/Data 纯度违规数（目标 0）；
- Platform 中业务逻辑违规数；
- `api` 数量与消费者数量匹配度；
- 最大 StateHolder / UseCase 复杂度；
- 依赖图扇入/扇出与循环数；
- 模块构建时长与增量收益。

### 12.3 ADR 触发条件

- 新增层或顶层区域；
- 新增跨 Feature/跨模块公共契约；
- 修改依赖矩阵；
- 将某能力提升为独立模块；
- 引入全局事件机制或全局会话状态；
- 让 Core/Data 依赖新的第三方库；
- 合并或删除某层（如小项目合并 Data/Platform）。

---

## 13. 测试分层

| 层 | 测什么 | 依赖 |
|---|---|---|
| Core 单元测试 | 模型、规则、UseCase、错误路径 | 纯内存，Fake Port |
| Feature 状态测试 | Intent → UiState / Effect | Fake UseCase/Port，无 UI |
| Data Repository 测试 | SSOT、缓存策略、回退、离线同步、事务 | Fake Local/Remote Source |
| DataSource 契约测试 | 同一端口契约在各适配器行为一致 | 真实/临时 DB、Mock Server |
| Platform Adapter 测试 | 映射、错误翻译、协议边界 | Fakes / 临时资源 |
| 集成测试 | 搜索→详情→书架、订阅刷新、离线恢复 | 真实 Data + Platform + 测试数据 |
| 架构测试 | 依赖矩阵、纯度、循环、同层互引 | 静态分析 |

要求：

- Core 不启动数据库、不联网、不依赖平台；
- 每个端口有契约测试；Fake 与真实实现遵循同一套断言；
- 跨 Feature 流程在 Coordinator/Core 层测试；
- 离线、缓存失效、迁移升级、冲突解决有专门测试用例；
- 关键查询有数据量基准与 query plan 检查。

---

## 14. 反模式清单

- ❌ 把 Repository、缓存、同步塞进 Platform 适配器，Adapter 变成业务层；
- ❌ Feature/StateHolder 直接访问 DAO、HTTP、DB Entity、DTO；
- ❌ Core 中定义 `DatabasePort`、SQL 或暴露技术类型；
- ❌ 泛型 `Repository<T>` 包打天下；
- ❌ 每个类/DAO 建接口，或 Gateway、Repository、UseCase 多层重复包装；
- ❌ 每个页面强制 UseCase，为了分层而分层；
- ❌ Feature 同层互引、共享可变状态、互相调用 ViewModel；
- ❌ `core/common`、`utils`、`core/ui` 变垃圾桶；
- ❌ 共享 UI 依赖业务模型或业务状态；
- ❌ 数据库 Entity / 网络 DTO 穿透到 UI；
- ❌ 缓存与用户数据混存，清缓存误删用户数据；
- ❌ 在事务中做网络、文件或长耗时操作；
- ❌ 迁移只支持最新版建表，失败后直接删库；
- ❌ 为了跨平台提前抽象阅读渲染和系统服务；
- ❌ 每个 Feature/每层都拆物理模块，制造构建与协作开销。

---

## 15. 推荐迁移顺序（通用）

1. **基线盘点**：列 Feature、Core 能力、Data Repository、Platform Adapter、依赖边与违规点；
2. **立门禁**：先把 §5 依赖矩阵、Core/Data 纯度、Feature 同层互引做成 CI 检查（先报告后阻断）；
3. **缩宿主**：App Host 只保留入口、DI、根导航、服务；业务规则迁入 Core/UseCase，数据编排迁入 Data；
4. **整理 Core**：统一端口概念，删除重复 Gateway/Repository 包装，按能力重组目录；
5. **建立 Data 层**：把 Repository 与缓存/离线/同步逻辑从 Platform/UI 中抽回 Data；Platform 退回数据源/技术适配；
6. **选样板**：先迁一个小 Feature（about/settings）和一个中型 Feature（书架/搜索），验证 State/Intent/Effect、端口、SSOT 与离线；
7. **解跨 Feature 流**：为搜索→详情→书架、书源变更刷新建立 Coordinator/UseCase 与测试；
8. **物理拆模块**：满足晋级条件再进入 Stage B；先拆高收益 Feature/Core/Data，不按层全面拆；
9. **持续门禁**：违规数只降不升；新增公共抽象/模块走 ADR。

---

## 16. 一页决策表

| 问题 | 本体系答案 |
|---|---|
| 层数 | 5 个代码层：App Host / Feature / Core / Data / Platform；加 `uikit` 与 `libs` 两类基础资产 |
| 业务规则放哪 | Core：`rules` + `usecase`；数据访问业务规则（SSOT/缓存/离线/同步）放 Data |
| UseCase 是否必须 | 否；Core Domain 按能力可选；复杂、复用、跨能力流程才建 UseCase |
| 接口放哪 | 能力专属端口在 `core/<cap>/ports`；跨能力平台能力在 `core/contracts`；数据源端口在 `data/<cap>/source` |
| Repository 实现放哪 | Data 层 |
| 数据库/网络实现放哪 | Platform 层，实现 Data 的 Source 端口 |
| 数据库 Entity/DTO 放哪 | Platform 层；跨边界转 DataRecord，不穿透 |
| 页面状态放哪 | Feature StateHolder，单一写入口、不可变 UiState |
| Feature 之间如何合作 | 默认零依赖；路由契约 + App Host 导航；业务编排放 Core UseCase/Coordinator |
| 共享 UI 放哪 | 顶层 `uikit/`，无业务、严格 owner |
| 纯技术库放哪 | `libs/`，不懂业务 |
| 阅读渲染放哪 | `platform/*/reader` 平台岛，只暴露窄契约 |
| Data 和 Platform 能否合并 | 小项目可以；大型/离线复杂项目应分开，合并时数据编排仍属 Data 职责 |
| 如何防退化 | CI 依赖检查 + Core/Data 纯度 + Feature 同层隔离 + API 限制 + 迁移棘轮 |

---

## 17. 参考来源

1. Android Developers — Guide to app architecture：<https://developer.android.google.cn/topic/architecture?hl=en>
2. Android Developers — Recommendations for Android architecture：<https://developer.android.google.cn/topic/architecture/recommendations?hl=zh-cn>
3. Android Developers — Data layer：<https://developer.android.google.cn/topic/architecture/data-layer?hl=zh_cn>
4. Android Developers — Build an offline-first app：<https://developer.android.google.cn/topic/architecture/data-layer/offline-first>
5. Android Developers — Common modularization patterns：<https://developer.android.google.cn/topic/modularization/patterns?hl=zh-cn>
6. Android Developers — Navigation for multi-module projects：<https://developer.android.google.cn/guide/navigation/integrations/multi-module?hl=zh-cn>
7. Martin Fowler — Presentation Domain Data Layering：<https://www.martinfowler.com/bliki/PresentationDomainDataLayering.html>
8. Martin Fowler — Separated Presentation：<https://martinfowler.com/eaaDev/SeparatedPresentation.html>
9. Hexagonal vs onion vs clean architecture：<https://www.bewiseapps.com/software-architecture-wise/monolithic-styles/hexagonal-and-clean>
10. Feature-Sliced Design — Layers：<https://feature-sliced.design/docs/reference/layers>
11. Vertical Slices inside Modular Monolith：<https://www.milanjovanovic.tech/blog/where-vertical-slices-fit-inside-the-modular-monolith-architecture>
12. Modular Monoliths: Architecture, Boundaries, and Scaling：<https://pcnmobile.com/modular-monoliths-structure-strategy-and-scalability/>

---

## 18. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 初版：4 层 + 2 基础资产，去除 core/data，Repository 归 Platform |
| v1.1 | 2026-12-24 | 外部资料复核后修订：恢复独立 Data 层；uikit 移出 Core；Domain 按能力可选；Feature 同层零依赖；补 SSOT/缓存/离线/同步与契约测试；明确逻辑与物理分层 |