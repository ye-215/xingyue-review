# XY-ARCH-004：多平台 Legado 类项目架构分档与实施依据 v1.0

> 性质：架构决策与实施依据（建议稿，尚未要求存量代码一次性迁移）
> 适用对象：多平台、功能面大、兼容 Legado 规则与数据格式、存在较多存量代码的客户端
> 上位参考：`XY-ARCH-003：MD3 优化后的结构体系 v1.1`
> 日期：2026-12-24

---

## 0. 决策摘要

**结论：多平台 Legado 类项目采用混合分档架构：**

> **标准档（Standard）为骨架，核心共享区域按严格档（Strict），外围与简单功能降为轻量档（Light），旧代码按棘轮方式渐进迁移。**

具体为：

1. **Core 共享内核：严格档**——书源规则、搜索、目录、正文解析、净化替换、阅读进度、统计、导入导出格式等必须跨平台一致；
2. **Data 数据层：严格档偏标准**——Repository、SSOT、schema、迁移、缓存/用户数据边界、同步策略统一；简单数据源不做多余包装；
3. **Platform 平台适配：标准档、边界严格**——SQLite/Room、网络、JS 引擎、文件、阅读渲染、TTS、通知、后台服务藏在端口之后；
4. **Feature/UI：标准档，小功能轻量档**——Android、Windows/桌面端按各自 UI 技术栈做 Feature-first，不强行共享 UI；
5. **阅读渲染、手势、翻页、系统服务：平台岛**——只共享渲染模型与窄契约；
6. **libs 与简单工具：轻量档**——保持纯技术库，不套分层仪式；
7. **旧代码：棘轮治理**——新增代码遵守本文；旧代码允许存在但违规引用只降不升。

规范用语：

- **必须**：硬约束，CI 或评审阻断；
- **应当**：默认遵守，例外需记录理由；
- **可以**：按收益选择；
- **例外**：必须通过 ADR 记录范围、原因、退出条件。

与本文冲突的旧约定以本文为准；本文未覆盖的结构细节按 `XY-ARCH-003 v1.1` 执行。

---

## 1. 背景与判断

Legado 类多平台项目同时具有以下特征：

- **功能面广**：书架、发现、搜索、详情、目录、正文、书源管理、替换净化、TXT/EPUB、RSS、订阅、漫画/音频/视频、TTS、统计、备份、WebDAV 等；
- **兼容负担重**：Legado 书源 JSON、JS API、CSS/XPath/JSONPath/模板规则、导入导出格式、既有数据语义；
- **多平台差异大**：Android 与桌面端在 UI 框架、生命周期、文件系统、通知、后台服务、媒体、渲染上差异明显；
- **存量代码多**：旧页面、旧 ViewModel、DAO、Service 与平台 API 调用混杂；
- **一致性要求高**：同一书源、同一本书、同一份备份在不同平台应产生一致结果；
- **演进周期长**：不能停掉业务做一次性重构。

因此：

- 全项目轻量档会导致跨平台行为漂移、平台代码污染核心；
- 全项目严格档会导致样板过重、迁移缓慢、简单功能成本过高；
- 最合适的是**按区域分档**：把严格性花在共享规则、数据语义和契约上，把灵活性留给平台 UI 和平台能力。

---

## 2. 三档定义

### 2.1 轻量档（Light）

**目标**：最低结构成本完成局部、低复用、低风险功能。

特征：

- 允许简单页面直接使用状态持有者 + Core 只读查询端口或平台本地设置端口；
- 不强制 UseCase、DataSource、`api/impl`；
- 允许包内直接组织，不强制独立模块；
- 不强制 DataRecord 映射，领域模型可直接用于简单展示。

适用：

- About、Onboarding、简单设置、单页导入/导出；
- 纯技术 `libs`；
- 平台专属的小工具与轻量 UI 组件；
- 旧模块内部尚未重构的局部逻辑。

禁止：

- 直接写 SQL/HTTP 到 Screen；
- 把平台 SDK 类型泄漏到 Core/Data 公共契约；
- 绕过 Feature 边界共享可变状态；
- 以“轻量”为由把可共享业务规则写进某个平台。

### 2.2 标准档（Standard）

**目标**：大多数 Feature、Platform 适配和常规模块的默认档。

特征：

- Feature-first 垂直切片，State / Intent / Effect / StateHolder / RouteHost / Screen 分离；
- Core UseCase 按需使用，复杂或复用逻辑必须建；
- Repository 存在；数据源端口按需拆分；
- Platform 按技术能力分目录，经端口暴露；
- `api/impl` 仅在真实跨模块消费或独立模块边界时创建；
- 依赖方向由 CI 检查。

适用：

- 各平台主要 Feature（书架、发现、搜索、详情、书源、订阅、设置中心）；
- Platform 数据库/网络/规则引擎/文件/阅读/服务适配；
- Data 层多数 Repository；
- 需要跨平台共享但结构复杂度中等的模块。

### 2.3 严格档（Strict）

**目标**：跨平台共享、出错代价高、需要长期稳定的核心区域。

特征：

- Core 纯业务：不依赖 UI、Data、Platform、数据库、网络、平台 API；
- 能力按业务域组织；领域模型、规则、UseCase、端口边界清楚；
- 端口小且稳定，错误模型明确，允许替换实现；
- Data 定义 Repository/Query 端口与 DataSource 端口；
- Platform 实现端口并做 DTO/Entity 映射与错误翻译；
- 强制契约测试、兼容性测试、架构门禁；
- 对外 API 默认内部可见，只有真实消费者才暴露。

适用：

- 书源规则与解析引擎；
- 搜索、发现、目录、正文、替换净化流程；
- Legado JS API 兼容层与规则引擎端口；
- 数据模型、schema、迁移与备份/导入导出格式；
- 阅读进度、书签、阅读记录、统计口径；
- 跨平台共享的 UseCase 与领域服务；
- 跨模块公共契约与核心端口。

---

## 3. 区域分档总表

| 区域 | 档位 | 关键要求 |
|---|---|---|
| Core：领域模型、纯规则、解析/净化/校验 | **严格** | 纯业务、无平台类型、跨平台测试用例一致 |
| Core：UseCase / 应用服务 | **严格（复杂/复用）/ 标准（一般）** | 跨平台共享流程必须；简单透传可不建 |
| Core：端口契约、错误模型 | **严格** | 入参出参领域值，不泄漏 DTO/Entity/平台类型 |
| Data：Repository、SSOT、缓存、同步、离线 | **严格偏标准** | 统一数据语义；复杂同步按能力启用 |
| Data：DataSource 端口 | **严格（共享核心）/ 标准（简单本地）** | 多实现/多平台必须；单一本地源可简化 |
| Data：schema、迁移、备份/导入导出 | **严格** | 版本化、不可改已发布迁移、跨平台测试 |
| Platform：DB、网络、JS 引擎、文件 | **标准，边界严格** | 只实现端口，不写业务规则 |
| Platform：阅读渲染、手势、翻页、媒体/TTS、服务 | **平台岛（标准/轻量内部）** | 只暴露窄契约，不泄漏渲染器/平台对象 |
| Feature/UI：各平台主要页面与流程 | **标准** | 按平台独立 Feature-first，单向数据流 |
| Feature/UI：简单设置、关于、小工具 | **轻量** | 不强制 UseCase/api/impl |
| `uikit/` | **轻量偏标准** | 无业务、无状态、owner 清晰 |
| `libs/` | **轻量** | 纯技术能力，不依赖业务模块 |
| 旧代码 | **棘轮** | 允许存在，新增违规为 0 |

---

## 4. 目标结构

```text
project/
├── app/                         # App Host：各平台入口、DI、根导航、系统服务
│   ├── android/
│   ├── desktop/                 # Windows / Linux / macOS 宿主按实际创建
│   └── ios/                     # 有真实交付时创建
│
├── feature/                     # 表现层；平台可各自维护 Feature 实现
│   ├── shelf/
│   ├── explore/
│   ├── search/
│   ├── detail/
│   ├── source/
│   ├── rss/
│   ├── reader/
│   ├── settings/
│   └── ...
│
├── core/                        # 共享业务核心（严格档）
│   ├── model/                   # 跨能力共享值对象（严格准入）
│   ├── contracts/               # 跨能力平台契约
│   ├── source/                  # 书源、规则、搜索、目录、正文、净化
│   ├── book/
│   ├── shelf/
│   ├── search/
│   ├── rss/
│   ├── reader/
│   └── backup/
│
├── data/                        # 数据层：Repository、SSOT、缓存/同步、Source 端口
│   ├── source/
│   ├── book/
│   ├── shelf/
│   ├── search/
│   ├── rss/
│   ├── reader/
│   └── backup/
│
├── platform/                    # 技术适配实现
│   ├── android/
│   │   ├── database/
│   │   ├── network/
│   │   ├── ruleengine/
│   │   ├── files/
│   │   ├── reader/
│   │   └── services/
│   ├── jvm/                     # 桌面 JVM 实现
│   │   ├── database/
│   │   ├── network/
│   │   ├── ruleengine/
│   │   └── files/
│   └── ios/
│
├── uikit/                       # 设计 token、主题、无业务组件
│   ├── theme/
│   ├── components/
│   └── icons/
│
└── libs/                        # 纯技术库
    ├── js-engine/               # Rhino / QuickJS / 其他引擎封装
    ├── html-engine/             # HTML/CSS/XPath/JSONPath 解析
    ├── book-format/             # TXT/EPUB 等格式解析
    ├── archive/
    └── ...
```

说明：

- Core、Data 是跨平台共享的核心区域，目录和契约尽量平台无关；
- Feature 可以按平台维护不同 UI 实现，但共享 Core 的状态/端口；
- Platform 只放技术实现和系统集成；
- `uikit`、`libs` 不属于架构层；
- 同一项目允许 Android/Desktop 使用不同 UI 框架，只要不把 UI 类型带进 Core。

---

## 5. 共享与不共享边界

### 5.1 必须共享

- 领域模型与值对象（Book、Chapter、BookSource、RuleSet、Subscription、FeedItem、ReadProgress 等）；
- 书源解析、规则求值、目录/正文/发现/搜索的 UseCase 与兼容行为；
- Legado JS API 的契约与测试样例；
- 数据 schema 语义、迁移版本、备份/导入导出格式；
- 替换净化、目录规则、TXT 分章规则、阅读统计口径；
- 缓存与用户数据归属规则、SSOT 语义；
- 跨平台错误模型与关键端口。

### 5.2 应当共享但保持窄契约

- 规则引擎能力（Core 定义 `RuleEngine`，各平台实现）；
- 文件访问能力（`FileAccess`）；
- 网络请求语义（请求/重试/取消/编码），具体 HTTP 客户端在 Platform；
- 阅读渲染模型（章节内容、分页结果、位置/锚点），具体渲染器在平台岛；
- 媒体内容抓取与解析流程，播放器/解码器在平台实现。

### 5.3 不强行共享

- Compose / Slint / 其他 UI 框架页面与组件；
- 手势、翻页动画、字体渲染细节；
- 通知、后台服务、权限、媒体会话；
- 平台文件选择器与系统 URI；
- 平台特定 TTS/播放器实现；
- 某些平台独占的 UI 体验与快捷操作。

---

## 6. 依赖规则

### 6.1 允许的依赖

| 从 \ 到 | app | feature | core | data | platform | uikit | libs |
|---|---:|---:|---:|---:|---:|---:|---:|
| app | — | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| feature | ❌ | 同 Feature 内部 | ✅ | ❌ | ❌ | ✅ | ❌ |
| core | ❌ | ❌ | ✅ (+批准纯库) | ❌ | ❌ | ❌ | ❌ |
| data | ❌ | ❌ | ✅ | ✅ | ❌（严格档） | ❌ | 仅纯可移植 |
| platform | ❌ | ❌ | ✅（实现契约） | ✅（实现 Source 端口） | 同层按需 | ❌ | ✅ |
| uikit | ❌ | ❌ | ❌ | ❌ | ❌ | ✅ | UI 框架库 |
| libs | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | 第三方技术库 |

说明：

- **标准档默认遵守以上矩阵**；
- 轻量档的简单功能允许 Feature 直接依赖 Core 只读查询端口，不强制 UseCase；
- 轻量档的纯本地平台小功能允许放在 Platform 或 App Host 的本地设置适配器内，但不得让 Screen 直接写 SQL/HTTP，也不得把平台类型带进 Core 公共契约；
- Core 使用纯可移植库必须有 ADR 评审，禁止 I/O、平台、UI、框架类型进入公共签名；
- Platform 同层依赖不得形成循环，按能力分层（database/network/ruleengine/files/reader/services）保持单向。

### 6.2 硬禁止

1. `core → feature / data / platform / uikit / app`；
2. `data → feature / platform / uikit / app`（严格档）；
3. `platform → feature / app`；
4. Feature 之间默认零直接依赖，禁止互相访问私有组件/StateHolder/ViewModel；
5. Screen/StateHolder 直接访问 DAO、HTTP 客户端、数据库 Entity、网络 DTO、平台 Service；
6. `uikit → core/data/platform/feature`；
7. `libs → 任何业务模块`；
8. Core 公共契约出现平台 API、数据库类型、UI 类型、序列化实体注解；
9. 直接跨模块写其他模块的表；
10. 用全局可变单例绕过端口与依赖注入；
11. 为了“以后可能复用”而提前建设泛型抽象或独立模块。

### 6.3 例外机制

任何偏离矩阵的依赖必须：

- 记录 ADR：范围、原因、不这么做的成本、退出条件；
- 在 CI 中显式加入 allowlist，并设置到期或迁移任务；
- 不允许以“临时”为名长期扩大例外。

---

## 7. 严格档：Core 与 Data

### 7.1 Core 约束

- Core 只表达业务与稳定契约；
- 领域模型不使用平台/JVM/Android 类型；若需时间、ID、文件、字节等跨平台值，使用 Core 自己的值对象或窄契约；
- UseCase 按需建立：
  - 跨平台共享流程必须建立；
  - 多 ViewModel 复用、复杂规则、多步骤编排必须建立；
  - 简单只读直接通过 Core 查询端口；
- 端口按业务能力命名，不按技术命名；
- 书源规则、净化、目录、正文、搜索等兼容行为必须在 Core 有明确 owner 与测试用例；
- JS 引擎只通过 `RuleEngine` 端口调用，Core 不直接依赖 Rhino/QuickJS。

### 7.2 Data 约束

- 每个 Repository 定义唯一 SSOT；
- 用户权威数据（书架、进度、书签、书源、订阅、设置）与内容缓存（章节正文、图片、HTTP 缓存）严格分离；
- 清理缓存、清理下载不得删除用户数据；
- 本地数据源通常是离线场景的权威源；网络刷新先落本地再对外暴露；
- 缓存策略、离线队列、回退、同步与冲突解决放在 Data 层，不塞进 Platform，也不塞进 UI；
- 事务只包裹本地原子写，不跨网络；
- schema、迁移版本、备份/导入导出格式必须共享并测试：
  - 新库安装；
  - 最近 2–3 个旧版本升级；
  - 中断/失败回滚；
  - 旧数据导入后读取；
- 数据源端口按能力拆，不建万能 `DatabasePort`；单一本地数据源允许简化，不必为每个 DAO 建接口。

### 7.3 “离线优先”按能力选择

不要求所有功能都做完整离线优先：

| 数据类型 | 策略 |
|---|---|
| 用户书架、进度、书签、设置、书源 | 本地权威，随时可用，支持备份/恢复 |
| 已下载章节/离线书 | 本地权威或显式离线副本，需配额与清理 |
| 在线搜索、发现、详情 | 缓存 + 网络优先 / 缓存回退，可接受短暂过期 |
| RSS/订阅 | 按需缓存 + 刷新，明确上次更新时间与失败状态 |
| 媒体播放/漫画图集 | 流式/按需缓存，离线下载作为独立能力 |
| 统计/阅读记录 | 本地记录，必要时延后汇总 |

只有真正需要跨设备/离线写入同步的能力才引入队列、冲突解决与 outbox，避免全项目过度复杂。

---

## 8. 标准档：Platform、Feature、App Host

### 8.1 Platform

- 实现 Core 的跨平台能力契约与 Data 的数据源端口；
- 把平台异常翻译为端口错误；
- 做 DTO/Entity ↔ DataRecord 或领域模型的边界映射；
- 不写业务规则、缓存策略、跨模块流程；
- 阅读器保持平台岛：
  - 共享章节内容、分页/位置、渲染状态模型；
  - 手势、翻页动画、字体排版细节、平台视图保留在 `platform/*/reader`；
  - 只通过 `ReaderHost` / `RenderSessionPort` 等窄契约接入。

### 8.2 Feature / UI

- 各平台 UI 可以采用不同框架，但按同一原则组织：Route / State / Intent / Effect / StateHolder / Screen / 私有组件；
- 单向数据流：Screen 只读 UiState、只发 Intent，不直接调用 Port/DAO/HTTP；
- 小功能（设置/关于/一次性导入）可以使用轻量结构，不强制完整 State/Intent/Effect 模板；
- Feature 之间默认零依赖：
  - 跳转：目标 Feature 提供路由描述，App Host 聚合导航图；
  - 多 Feature 业务流程：Core UseCase 或 App Host Coordinator；
  - 共享 UI：无业务组件放 `uikit`；
  - 共享业务：下沉 Core；
- 只有独立模块边界有真实消费时才拆 `api/impl`。

### 8.3 App Host

- 只做入口、DI、根导航、生命周期、系统服务、平台兼容入口；
- Coordinator 只做页面流程编排，不写规则、不访问数据库/网络；
- 不允许 App Host 承接本应属于 Core 的业务逻辑；
- 每个平台宿主保持薄，平台差异在宿主或 Platform 适配器内解决。

---

## 9. 轻量档：外围功能与工具

### 9.1 适用标准

同时满足以下条件可使用轻量档：

- 只服务单一平台或单一 Feature；
- 无跨 Feature 业务复用；
- 不涉及 Legado 兼容规则、数据迁移、同步或共享数据模型；
- 逻辑简单、失败代价低；
- 不会形成新的共享内核。

### 9.2 允许的简化

- 不建 UseCase，直接使用 Core 只读查询端口；
- 不建 `api/impl`；
- 不建 DataRecord 单独映射；
- 不强制独立模块；
- 组件放 Feature 私有目录。

### 9.3 不可简化的底线

- UI 不直接写 SQL、HTTP、文件系统；
- 不绕过 Data 访问权威用户数据；
- 不把平台类型带入 Core/Data 契约；
- 不破坏依赖方向；
- 不新增对旧结构的违规引用。

---

## 10. 多平台专项

### 10.1 规则引擎与 Legado 兼容

- Core 定义统一的规则执行契约与 JS API 版本矩阵；
- 各平台实现 `RuleEngine`（例如 Rhino、QuickJS 或其他引擎）；
- 建立一套**跨平台共享的兼容性测试语料**：
  - 书源发现、搜索、详情、目录、正文；
  - JS 返回字符串/数组/对象/JSON 的差异；
  - 编码、正则、日期、模板函数；
  - 失败/超时/恶意脚本边界；
- 每个引擎实现跑同一套契约测试；如某平台能力缺失，必须在能力矩阵中显式标记，不允许静默降级。

### 10.2 数据库与迁移

- 数据模型与 schema 语义共享；
- 各平台数据库驱动（Room/SQLite/其他）在 Platform 实现；
- 迁移脚本按版本统一，跨平台跑同一组升级测试；
- Android 与桌面端共用导入/导出格式；禁止一端改 schema、另一端不感知；
- 备份/恢复属于 Data/Platform 适配器能力，不放在 Feature 里拼 JSON/写文件。

### 10.3 媒体与订阅

- 订阅条目统一归一化为领域模型（文章/音频/视频/漫画）；
- 抓取、解析、缓存、去重、更新频率在 Data/Core 统一；
- 播放器、解码器、TTS、图片加载、系统媒体控制在 Platform 实现；
- 不要求各平台播放体验一致，但内容模型与订阅状态必须一致。

### 10.4 文件与导入导出

- 文件选择器、权限、SAF、路径解析在 Platform；
- 导入识别（Legado JSON、TXT、EPUB、OPML、备份包）在 Data/Core 流程中定义；
- 格式解析库放 `libs`，无平台依赖；
- 导入失败要给结构化错误，不向 UI 抛平台异常。

### 10.5 平台能力矩阵

每个平台维护一份能力矩阵（建议放 `docs/` 或 Platform README）：

| 能力 | Android | Windows/Desktop | iOS（如支持） |
|---|---|---|---|
| 规则 JS 引擎 | 支持/实现 | 支持/实现 | 待定 |
| 本地数据库 | Room/SQLite | SQLite | 待定 |
| 阅读渲染 | 平台实现 | 平台实现 | 待定 |
| 翻页动画/手势 | 平台实现 | 平台实现 | 待定 |
| TTS/媒体播放 | 平台实现 | 平台实现/降级 | 待定 |
| 后台下载/通知 | 平台实现 | 平台实现/降级 | 待定 |
| 文件选择/权限 | SAF/系统 | 系统对话框 | 待定 |

未实现能力必须有明确降级策略，不能让 Feature 里到处判断平台。

---

## 11. 旧项目迁移策略

采用绞杀式迁移，不做大爆炸重构。

### Phase 0：基线与目录

- 列出 Feature、Core 能力、Repository、Platform 适配器清单；
- 标记每个模块所属档位（严格/标准/轻量）；
- 画出现状依赖图和跨 Feature/跨平台重复逻辑；
- 建立 ADR 与例外登记表。

### Phase 1：门禁先行

- 把 §6 依赖矩阵做成 CI/架构测试：先报告，不阻断；
- 建立违规基线，开启棘轮：允许旧问题存在，新增违规为 0；
- 规定新代码必须走新结构，旧代码只许减不许增。

### Phase 2：共享内核收拢

- 优先收拢书源规则、搜索/目录/正文/净化、JS API 契约；
- 将这些逻辑从 Android/Feature/DAO 中抽到 Core；
- 用共享兼容语料建立跨平台测试基线；
- Core 不允许依赖平台 API。

### Phase 3：Data 与 schema 统一

- Repository、SSOT、缓存/用户数据边界、迁移脚本归位 Data；
- Platform 退化为数据库/网络/文件实现；
- 跑跨平台迁移测试与导入导出兼容测试。

### Phase 4：样板 Feature 与平台继续

- 选一个小 Feature（设置/About）验证轻量档；
- 选一个中型 Feature（书架/搜索）验证标准档；
- 选一个跨 Feature 流程验证 Coordinator/Core UseCase；
- 阅读器先做平台岛契约，不急着重构内部渲染。

### Phase 5：按收益物理拆模块

- 只在独立编译、测试隔离、团队 ownership 有明确收益时拆模块；
- 不按“每一层一个模块”或“每个页面一个模块”机械拆分；
- 每次拆模块记录依赖边变化、旧路径剩余调用方、回滚方式。

---

## 12. 测试与治理

### 12.1 测试矩阵

| 测试 | 范围 |
|---|---|
| Core 单元测试 | 领域模型、规则、书源解析、净化、UseCase、错误路径 |
| 兼容性测试 | Legado 书源规则、JS API、HTML/CSS/XPath/JSONPath、导入导出格式 |
| Data Repository 测试 | SSOT、缓存策略、离线回退、同步冲突、事务 |
| DataSource 契约测试 | Android/JVM/桌面各实现跑同一组断言 |
| schema/迁移测试 | 新库、旧版本升级、中断回滚、旧数据读取 |
| Feature 状态测试 | Intent → UiState / Effect，不依赖 UI |
| Platform Adapter 测试 | 映射、错误翻译、协议/权限边界 |
| 架构测试 | 依赖矩阵、Core/Data 纯度、FEATURE 互引、循环依赖 |

### 12.2 架构门禁指标

- Core 纯度违规 = 0；
- Data 依赖 Platform SDK/DAO/HTTP 违规 = 0；
- Feature 同层互引 = 0（例外必须有 ADR 并到期）；
- 新增旧路径引用 = 0（棘轮）；
- 书源规则兼容语料跨平台通过率一致；
- schema 迁移跨平台通过；
- 关键端口契约测试覆盖完整；
- 大 StateHolder / 大 UseCase / 大 Feature 文件告警。

### 12.3 ADR 触发条件

- 新增/合并架构层；
- 修改依赖矩阵或增加例外；
- 新建跨平台共享模块；
- 选择/替换 JS 引擎、数据库、网络栈、渲染方案；
- 引入全局事件总线、全局状态或跨设备同步；
- 某个平台能力降级或缺失。

---

## 13. 风险与对策

| 风险 | 对策 |
|---|---|
| 过严格导致迁移慢、样板多 | 严格执行范围限定在共享 Core/Data；小功能走轻量档 |
| 过轻量导致平台各自一套逻辑 | 书源规则、数据语义、兼容测试强制共享；新代码禁止把规则写进 UI |
| JS 引擎差异导致行为漂移 | 统一 `RuleEngine` 契约 + 跨平台兼容语料 + 能力矩阵 |
| schema 多平台分叉 | 共享 schema/迁移版本；CI 跑跨平台迁移测试 |
| 共享 UI 拖垮平台体验 | UI 各平台独立，只共享状态/端口/UseCase；不强行共享页面 |
| App Host 膨胀 | Coordinator 只做页面流程；业务编排放 Core UseCase |
| 物理模块拆分过度 | 默认包级边界；满足收益条件才拆模块 |
| 旧代码永久存在 | 违规棘轮 + 例外到期 + 每迁一个 Feature 删除一条旧依赖 |
| 文档规则被绕过 | 依赖检查/纯度检查/架构测试做成 CI，例外 allowlist 显式管理 |

---

## 14. 一页决策表

| 问题 | 决策 |
|---|---|
| 整体档位 | 标准档骨架 + 严格档共享内核 + 轻量档边缘 |
| Core 规则/搜索/目录/正文/净化 | 严格档 |
| Core 简单只读/设置 | 标准或轻量，按复用与复杂度 |
| Data Repository / SSOT / 缓存 / schema 迁移 | 严格偏标准；统一语义 |
| Platform 数据库/网络/规则引擎/文件 | 标准档，只做适配 |
| 阅读渲染/手势/翻页/TTS/服务 | 平台岛，窄契约 |
| Feature/UI | 各平台独立 Feature-first；主要用标准档，小功能轻量 |
| UI 是否共享 | 不强行共享；只共享状态、模型、端口、UseCase |
| 跨 Feature 流程 | Core UseCase 或 App Host Coordinator；Feature 默认零依赖 |
| 物理模块 | 按收益拆，不按层/页面机械拆 |
| 旧代码 | 棘轮迁移，新代码按本文执行 |
| 例外 | ADR + allowlist + 退出条件 |

---

## 15. 依据文档与参考资料

- 项目内参考：`XY-ARCH-003：MD3 优化后的结构体系 v1.1`
- Android Developers — Guide to app architecture：<https://developer.android.google.cn/topic/architecture?hl=en>
- Android Developers — Recommendations for Android architecture：<https://developer.android.google.cn/topic/architecture/recommendations?hl=zh-cn>
- Android Developers — Data layer：<https://developer.android.google.cn/topic/architecture/data-layer?hl=zh_cn>
- Android Developers — Build an offline-first app：<https://developer.android.google.cn/topic/architecture/data-layer/offline-first>
- Android Developers — Common modularization patterns：<https://developer.android.google.cn/topic/modularization/patterns?hl=zh-cn>
- Android Developers — Navigation for multi-module projects：<https://developer.android.google.cn/guide/navigation/integrations/multi-module?hl=zh-cn>
- Martin Fowler — Presentation Domain Data Layering：<https://www.martinfowler.com/bliki/PresentationDomainDataLayering.html>
- Martin Fowler — Separated Presentation：<https://martinfowler.com/eaaDev/SeparatedPresentation.html>
- Hexagonal vs onion vs clean architecture：<https://www.bewiseapps.com/software-architecture-wise/monolithic-styles/hexagonal-and-clean>
- Feature-Sliced Design — Layers：<https://feature-sliced.design/docs/reference/layers>

---

## 16. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 建立多平台 Legado 类项目架构分档依据：标准档骨架 + 严格档共享内核 + 轻量档边缘，含区域分档、共享边界、依赖矩阵、多平台专项与迁移策略 |