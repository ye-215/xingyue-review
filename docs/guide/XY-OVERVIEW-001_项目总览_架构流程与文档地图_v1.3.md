# XY-OVERVIEW-001：星阅 XingYue 项目总览 —— 架构、流程、进度与文档地图 v1.3

| 项目 | 内容 |
|---|---|
| 编号 | XY-OVERVIEW-001 |
| 版本 | v1.3（2026-12-23 T22 UI Token 与导航壳回填） |
| 状态 | 已定稿（随阶段演进更新；架构/范围变更须升版） |
| 定位 | 给人看的「一张图看懂星阅」：定位与已确认决策、当前真实状态、系统架构、研发/产品流程、文档地图、未决事项。**执行细节以各专项文档为准**，本文只做全景索引与口径统一 |
| 事实截止 | 2026-12-23（代码/测试/文档实测） |
| 关联 | XY-DOC-00 v1.43；XY-DESIGN-001 v2.2；XY-DESIGN-002 v0.2；XY-PLAN-003 v1.3；XY-PLAN-004 v1.5；XY-SPEC-001 v0.6；XY-SPEC-003 v1.2；XY-RUNBOOK-001 v0.1；XY-TEST-001 v0.2；XY-TEST-002 v1.0；`docs/design/ui-prototype-phase1b.html` |

---

## 1. 项目是什么

**星阅（XingYue）**是一个兼容 Legado（开源阅读）生态的跨平台原生阅读器：**Rust 业务核心 + Slint UI + 自研中文排版 + Material 3**，Android 优先、Windows/桌面后续；GPL-3.0-or-later。

| 维度 | 已确认口径 |
|---|---|
| 差异化 | 原生排版与渲染零 WebView（登录/验证码类 C3 源才用受控平台 WebView 回退）；Legado 书源 JSON 直接可用；Rust 单内核跨平台 |
| 平台 | Phase 1a Android（红米 K40 / arm64）→ 1b 补 Windows 桌面壳 → Phase 3 macOS/Linux → 远期 iOS/鸿蒙评估 |
| 技术栈 | Rust edition 2021；SQLite（rusqlite bundled，WAL）；reqwest + rustls；rquickjs（QuickJS-NG）执行书源 JS；Parley 整形断行 + vello_cpu 光栅（tiny-skia+swash 回退）；Slint 1.19.1（Android activity 后端）+ cargo-apk2 |
| 许可 | GPL-3.0-or-later（XY-ADR-0001）；不复制 AGPL 项目代码 |
| 核心定位 | 不做书城/账号/内容分发，不内置书源；不做 DRM；不做 PDF 重排/OCR；不做 AI（远期插件化） |
| 1.0 已确认范围 | 书源五链路 + TXT/EPUB + 自研排版 + 书架/进度/阅读设置 + 备份导出 + **RSS/Atom 订阅（2026-12-23 确认进 1.0）** + **阅读统计（确认进 1.0）** + MD3/动态取色 + 书签/笔记/高亮/TTS（优先级待定） |
| 待拍板 | WebDAV 是否随 1.0、深链、1122 Web 服务；见 §6 |

**用户已确认的 UI/产品决策**（2026-12-22 至 2026-12-23，不可擅自回退）：
1. Material You 动态取色用于 UI 壳；阅读正文色板独立。
2. 底栏五项顺序：**书架 / 发现 / 订阅 / 设置 / 首页**，首页固定第 5 页；设置「外观与阅读 → 显示首页」可隐藏。
3. 书架默认列表，右上 ⋮ 八项菜单，可切 3 列网格；**保留紧凑版「继续阅读」卡**；顶部搜索图标。
4. 发现为来源手风琴（展开内嵌分类 Chips）+ 右上 8 项状态筛选菜单；筛选为空显示「当前没有发现源！」；分类书单为大标题 + 封面/作者/两行简介列表 +「已经到底了~」。
5. 首页阅读统计优先，含统计详情页；RSS/订阅与阅读统计进 1.0。
6. 阅读页只沿用参考图布局（正文贴顶贴底、左右 18px、首行缩进、顶部透明书名/章节、底部渐变毛玻璃圆钮与五项工具），**背景不照搬浅绿色**：默认纸张、护眼暖米黄 `#EADCC4`、深色。
7. **UI 以原型 v0.7 定稿为准，仅修缺陷不再改版**；窄屏正文右侧大块空白已修复（正文容器 `max-width:none; width:100%`）。

---

## 2. 当前真实状态（2026-12-23）

### 2.1 阶段与门禁

```
阶段0 ✅ ──► Phase 0 ✅(G1) ──► Phase 1a ✅(G2a 带条件通过) ──► Phase 1b 🟡 进行中(T22 待 K40 确认) ──► Phase 2 ⬜ ──► Phase 3 ⬜ ──► Phase 4 ⬜
                                   ▲ 当前在这里：T01–T21 完成；T22 已实现/Alpha.2 待 K40 确认；完整手工复核在 1b 首轮补录
```

| 项目 | 状态 | 证据/备注 |
|---|---|---|
| 阶段 0 / Phase 0（S0–S5） | ✅ 已完成，G1 通过（S2 按 ADR-0009 收敛 C2；S5 部分指标延期至 Phase 1 首轮） | `docs/plan/spike-reports/S0..S5*.md`、ADR-0005/0006/0008/0009 |
| 核心 crate（11 个） | ✅ 已实现，`cargo test --workspace` **131 通过 / 0 失败**（2026-12-23 T21 实测；需 `export PATH="$HOME/.cargo/bin:$PATH"`） | T21 新增 URL/规则回归测试 2 项；domain 8、storage 5、net 8、rule 2、js 6、source 32、local 15、text 30、render 10、reader 12、cli 3 |
| Android 壳（T19） | ✅ 实现完成；用户 2026-12-23 确认 K40 可安装启动、图标/版本显示正常 | `apps/android`（独立 workspace，Slint 单 crate + `app_core`）；`apps/android/PHASE1A-T19-DEVICE-CHECKLIST.md`；apps/android 主机测试 10 通过 |
| T20 Alpha APK | ✅ K40 安装/启动/图标/版本确认通过 | `apps/android/scripts/build-alpha.sh`；版本 `0.1.0-alpha.1`；`dist/星阅Alpha-v0.1.0-alpha.1-arm64.apk`（21,833,114 字节 / 20.82 MiB，sha256 `3346c086…`）；NOTICE / RUNBOOK-001 v0.1 / TEST-001 v0.2 |
| T21 50 源冒烟 + G2a | ✅ 完成；**G2a 带条件通过**（K40 完整手工复核转 1b 首轮） | `tools/t21_smoke.py`；`XY-TEST-002 v1.0`：JS 26/STATIC 17/ENCODING 7；PASS 18 / PARTIAL 11 / FAIL 21（36.0%）；引擎 23、站点 9；修复 URL/规则 6 类缺口；G2a 条件见 §7 |
| T22 UI Token 与导航壳 | 🟡 已实现；Alpha.2 待 K40 确认 | `ui/tokens.slint` 暖纸/MD3 Token；底栏 书架/发现/订阅/设置/首页；阅读页独立全屏；`show_home` 持久化与隐藏回退；发现/订阅/首页占位，设置暂留书源/搜索入口；主机测试 11 通过；`dist/星阅Alpha-v0.1.0-alpha.2-arm64.apk`（20.87 MiB，sha256 `ddb3dc2e…`）+ `PHASE1B-T22-DEVICE-CHECKLIST.md` |
| 旧壳遗留 | 🟡 完整手工复核待补录 | 安装/启动/图标/版本已确认；阅读翻页/搜索输入法/进度恢复/返回手势按 `XY-TEST-001 v0.2` §5 在 Alpha.2 真机回归补截图 |
| UI 原型 | ✅ **v0.7 已定稿**（commit `551be2a`）；阅读页窄屏空白修复已提交 `a2fe3ee` 并重新发布 | `docs/design/ui-prototype-phase1b.html`、看板 `assets/design/ui-prototype-phase1b-board.png`（12 屏，2580×5082）；在线应用 `app_17mgdm79c64` |
| 1b 实现 | 🟡 **进行中：T22 待 K40 确认（下一任务 T23）** | PLAN-004 §7 T22–T28：Token/导航壳→书架→发现→订阅→首页统计→设置/书源→阅读页三主题 |
| 文档体系 | ✅ 重梳理 + T20/T21 回填 | 设计 v2.2 / UI 规范 v0.2 / PLAN-003 v1.3 / PLAN-004 v1.5 / SPEC-001 v0.6 / 索引 v1.43 / TEST-001 v0.2 / TEST-002 v1.0 / README 同步 |

### 2.2 仓库现状

```
/home/user/Doubao/chats/38461405970773506   （git main；GPL-3.0-or-later）
├─ crates/          11 个 xy-*（见 §3.1）
├─ apps/android/    独立 workspace：Android 最小壳（Slint + app_core + IME JNI），含 DEVICE-CHECKLIST
├─ docs/            design/ plan/ spec/ adr/ compat/ guide/ runbook/ test/
├─ assets/          design/(原型看板 PNG)  fonts/  icons/(3 套图标候选)  testdata/
├─ spikes/          s1-slint-android、s2-js-host、s3-render、s4-ebookrs-eval、s4-local-books、s5-baseline
├─ tools/           Go 兼容性工具链（corpus、compat-scan）+ T21 冒烟驱动 `t21_smoke.py`（不进 App 产物）
├─ corpus/          语料与快照（部分 gitignore）
├─ dist/            星阅T19-shell.apk、星阅Alpha-v0.1.0-alpha.1 / alpha.2 arm64.apk（+ .sha256/.info.txt）
├─ target/          Rust 构建产物（不提交）
├─ README.md、00-项目文档总索引.md、Cargo.toml、LICENSE、NOTICE
```

---

## 3. 项目架构

### 3.1 代码架构（实测依赖，2026-12-23）

```
apps/android (Slint 1.19.1 壳 + app_core 纯逻辑 + IME JNI；独立 workspace)
   │ 依赖：xy-domain storage local reader source net js
   ▼
crates/xy-reader    ReadingService / ChapterSource / LocalBookSource / ProgressManager / ReaderViewModel
   │→ xy-domain, xy-local, xy-storage, xy-text, xy-render
crates/xy-source    AnalyzeUrl 兼容、搜索/详情/目录/正文/发现编排、章节缓存
   │→ xy-domain, xy-rule, xy-net, xy-js
crates/xy-js        rquickjs 宿主池、java.* 垫片、Rhino 差异（trait JsEvaluator 反转，不直接依赖调用方）
   │→ xy-domain, xy-rule, xy-net
crates/xy-rule      规则切分与求值（CSS/XPath/JSONPath/正则/模板/替换）
   │→ xy-domain, xy-net
crates/xy-local     TXT 编码识别/分章/流式索引；EPUB 占位（Phase 2）
crates/xy-net       HTTP、Cookie、字符集、重定向、限速（rustls）
crates/xy-storage   SQLite(WAL)、迁移、DAO（rusqlite bundled）
crates/xy-text      文档模型、Parley 整形/断行/避头尾/分页/锚点
   │→ xy-text 被 xy-render、xy-reader 依赖
crates/xy-render    ReaderSurface、vello_cpu CPU 光栅、PageCache LRU、主题
   │→ xy-domain, xy-text
crates/xy-domain    实体、错误、trait 定义（无重依赖，最底层）
crates/xy-cli       调试/离线回放 CLI（依赖 core 各 crate）
```

**规则**：业务依赖严格单向（domain 在最底）；`xy-rule → JsEvaluator ← xy-js` trait 反转避免环；`xy-text`/`xy-render` 不依赖窗口系统与 Slint；UI 不直连数据库/网络；主阅读链路不经过 WebView。

**目标架构中尚未落地的模块**（设计文档 §3.2 为长期目标）：`xy-library`（部分职责当前由 `xy-reader`/`xy-storage` 承担）、`xy-sync`（备份 ZIP/WebDAV）、`xy-tts`、`xy-web`（1122 服务）、`xy-platform`、`xy-ui`、`xy-app`、`apps/desktop`。新增时按设计文档边界落位，不提前造空壳。

### 3.2 运行时数据流（阅读主链路）

```
书源 JSON ──导入/解析──► xy-storage(book_sources.raw_json)
   │
搜索/发现/详情/目录/正文 请求
   ▼
xy-source 编排 ──► xy-net(HTTP/Cookie/编码) ──► xy-rule(按规则阶段求值) ──► xy-js(rquickjs 宿主 API)
   │                         │(失败可归因到阶段/字段/规则片段)
   ▼
正文 HTML → 清洗/替换 ──► xy-text(分块排版/分页/锚点) ──► xy-render(页图 PageScene/CPU 光栅) ──► Slint 页图显示
   │                                                              ▲
   └──章节缓存(chapter_cache) / 进度(chapter_idx, char_offset)──┘
本地 TXT：xy-local(编码/分章/索引) → xy-storage(books/chapters, source_url=local://local) → xy-text → xy-render
```

### 3.3 分层视角（长期目标，与现状对应）

| 层 | 职责 | 当前实现 |
|---|---|---|
| 应用壳层（薄） | 生命周期、系统能力（IME/返回手势/SAF/通知/TTS/WebView 回退） | `apps/android`（1a 最小壳：IME JNI、`NavState` 返回手势、`app_core`） |
| UI 表现层 | Slint 视图、MD3 Token、导航、动效；ViewModel 纯数据 | `apps/android/ui` + `app_core`；目标五页签 v0.7 在 1b 落地 |
| 业务核心 | 书源/规则/JS/网络/本地书/阅读服务/进度 | xy-source、xy-rule、xy-js、xy-net、xy-local、xy-reader、xy-storage |
| 阅读核心 | 排版、分页、锚点、光栅、页缓存 | xy-text、xy-render |
| 平台桥 | 文件/TTS/通知/剪贴板/取色/窗口等 trait | `xy-domain` 定义 trait；Android 现由壳内直接实现；`PlatformBridge` 完善在 1b |
| 工具链 | 语料、兼容扫描、调试 | xy-cli（Rust）、tools/（Go：corpus、compat-scan） |

---

## 4. 项目流程

### 4.1 阶段流程（详见 XY-PLAN-003 v1.3）

```
阶段0 准备 ─► Phase 0 技术验证 ─► Phase 1a Android 核心闭环 ─► Phase 1b UI落地/桌面/打磨 ─► Phase 2 功能完整 1.0 ─► Phase 3 生态多端 ─► Phase 4 远期
              G1                   G2a（K40 alpha APK+50源）        G2（200源+内测）            G3（1000源+1.0发布）      G4
```

| 阶段 | 核心内容 | 状态 |
|---|---|---|
| Phase 1a | 核心 crate + 五链路 + TXT/排版/渲染 + Android 最小壳 + alpha APK + 50 源冒烟 | ✅ 完成（G2a 带条件通过；K40 完整手工复核转 1b 首轮） |
| Phase 1b | 按 UI 原型 v0.7 落地五页签/新页面（T22–T28）；Windows 桌面壳后补；双端一致性；性能稳定；G2 | ⬜ |
| Phase 2（1.0） | EPUB、替换净化全量、书签/笔记/高亮、TTS、翻页动画、备份导入导出、调试台、**RSS/订阅完善、阅读统计完善**、发布准备 | ⬜ |
| Phase 3 | WebDAV（待定是否随 1.0）、深链、1122 服务、全文搜索、macOS/Linux、仿真翻页 | ⬜ |
| Phase 4 | iOS/鸿蒙、MOBI/AZW3/FB2、PDF、插件/AI、双栏/竖排 | ⬜ |

### 4.2 每轮研发闭环（PLAN-003 §3.1）

读计划与规范 → 自查上一轮状态 → 实现/迁入 → 单测/集成 + Android 交叉 `cargo check` → 更新文档/索引/变更记录 → git commit → 需要真机时合并进**单个 APK + 清单**由用户一次回传。

### 4.3 产品/UI 流程（本轮固化）

1. 现状与问题梳理（如阅读页右侧空白：定位到遗留 `@media (max-width:900px)` 的 `max-width:250px`）。
2. 参考图/开源产品对比 → 单文件交互原型 HTML（`docs/design/ui-prototype-phase1b.html`）。
3. 版本迭代 v0.2 → … → v0.7，每版跑溢出/交互回归脚本并截 12 屏看板。
4. 用户逐屏确认 → 定稿 PNG 归档（`assets/design/`）→ 明确「只修缺陷不再改版」。
5. 回写规范（XY-DESIGN-002 v0.2）与设计文档（v2.2）→ 拆 1b 实现任务（T22–T28）→ 实现验收对照原型。
- **冲突处理**：原型是交互事实源，规范是执行口径；冲突以原型为准并回写规范。

### 4.4 文档治理流程（本轮固化）

- 状态机：计划中 → 起草中 → 评审中 → 已定稿 → 被取代（已废弃）。
- 升版：文件名版本号随内容变（`git mv` 保留历史），旧版本由新版本替代，不并行保留两份正文；`XY-DOC-00` 台账登记新文件名与版本。
- **范围/决策变更后必须做口径审计**：全局 grep 旧口径（如 RSS、阅读统计、local://、旧主色、旧页签），列冲突清单 → 逐份修订 → 更新 README/索引/总览 → 复核测试 → 提交。
- 不把未实测项目写成通过；真机未回传只记 🟡。

---

## 5. 文档地图与本次重梳理

### 5.1 现行文档地图

| 类别 | 文档（版本） | 作用 | 状态 |
|---|---|---|---|
| 总入口 | `00-项目文档总索引.md`（XY-DOC-00 v1.43） | 台账、状态速览、评审/变更记录 | 已定稿 |
| 总览 | `docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v1.3.md`（本文） | 全景：定位/状态/架构/流程/文档地图/待决 | 已定稿 |
| 设计 | `docs/design/星阅跨平台阅读器-项目设计文档-v2.2.md`（XY-DESIGN-001） | 定位、兼容契约、架构、子系统、路线图、风险 | 已定稿 |
| UI 规范 | `docs/design/XY-DESIGN-002_UI视觉与交互规范_v0.2.md`（XY-DESIGN-002） | 对齐原型 v0.7 的 Token、组件、12 屏规格与验收 | 已定稿 |
| 原型 | `docs/design/ui-prototype-phase1b.html`（v0.7+空白修复）、`assets/design/ui-prototype-phase1b-board.png` | 交互事实源（单文件 HTML）与 12 屏看板 | 已定稿（在线应用 `app_17mgdm79c64`） |
| 历史原型 | `docs/design/ui-prototype.html`、`assets/design/ui-prototype-board.png` | Phase 1a 五屏原型（历史归档） | 归档 |
| 流程 | `docs/plan/XY-PLAN-003_项目流程与文档地图_v1.3.md` | 阶段步骤、门禁、横切流程、文档矩阵 | 已定稿 |
| 迭代计划 | `docs/plan/XY-PLAN-004_Phase1迭代计划与任务拆解_v1.5.md` | 1a T01–T21 + 1b T22–T28 | 执行中（1a 完成；T22 🟡 待 K40 确认） |
| 运维手册 | `docs/runbook/XY-RUNBOOK-001_构建发布与故障处置手册_v0.1.md` | Android Alpha 构建/签名/归档/回滚/故障处置 | 初稿（T20） |
| 测试计划 | `docs/test/XY-TEST-001_测试计划与兼容性周报模板_v0.2.md` | 测试分层、缺陷分级、T21 50 源模板、周报模板 | 执行中（T21 回填） |
| 测试报告 | `docs/test/XY-TEST-002_T21_50源冒烟与G2a评审报告_v1.0.md` | 50 源实测、逐源归因、G2a 评审记录 | T21 定稿 |
| 规范 | `docs/spec/XY-SPEC-001` v0.6（数据模型）、`XY-SPEC-002` v0.2（排版）、`XY-SPEC-003` v1.2（内部接口）、`XY-SPEC-005` v0.1（XY-IR，暂缓） | 数据/排版/接口/IR 契约 | 随实现同步 |
| 兼容 | `docs/compat/XY-COMPAT-001` v0.4 + api-list.json + corpus | Legado JS 宿主 API 矩阵、C0–C4 契约 | 评审中（基线） |
| ADR | `docs/adr/XY-ADR-0000` 索引 + 0001/0002/0005/0006/0008/0009 | 许可、语言、排版渲染、EPUB、规则引擎、S2 口径 | 已接受 |
| 验证证据 | `docs/plan/spike-reports/S0..S5*.md`、`spikes/s2-js-host/out/` | Phase 0 实测报告与数据 | 已归档 |
| 计划 | `docs/plan/XY-PLAN-001` v1.1、`XY-PLAN-002` v1.1 | Phase 0 计划、Go 兼容工具链 | 已定稿 |
| 待建 | XY-SPEC-004 功能需求与验收清单、XY-GUIDE-001 贡献者指南、XY-GUIDE-002 用户帮助 | — | 计划中 |

### 5.2 推荐阅读顺序

新人/接手：本文 → `00-项目文档总索引` §0 → 设计文档 v2.2 §1/§3/§5/§8 → UI 规范 v0.2 + 打开原型 HTML → PLAN-003/PLAN-004 → 按需查 SPEC/COMPAT/ADR。

### 5.3 本次重梳理做了什么（审计→修复清单）

| # | 发现的问题 | 处理 |
|---|---|---|
| 1 | 阅读页窄屏正文右侧大块空白：遗留媒体查询 `@media (max-width:900px){.paper-page{max-width:250px}}` 覆盖阅读容器 | 原型 HTML 增加 `.reader-screen .reader-stage .paper-page{max-width:none;width:100%}`；浏览器验证正文满宽（~20 字/行）；UI 其余不变 |
| 2 | 设计文档 v2.1 §1.4 写「不做 RSS（2.0 再评估）」、§8 把阅读统计放 Phase 3，与已确认「RSS/统计进 1.0」冲突 | 设计文档升 **v2.2**：新增 G7，删除 RSS 非目标，Phase 2 纳入 RSS/统计，Phase 3 移除统计；同步 §3.2 落地映射、§5.1 色板、§5.2 IA、§5.3、§6.1、§8 |
| 3 | UI 规范 v0.1 停留在旧主色 `#1A73E8` 与四页签，未同步 v0.4–v0.7 | 重写为 **v0.2**：暖纸色系 `#355685`、五页签（首页第 5 页可隐藏）、书架/发现/分类/订阅/首页/统计/阅读页规则与 12 屏验收清单 |
| 4 | PLAN-003 v1.2 将阅读统计列 Phase 3、无 UI 原型流程与文档审计流程 | 升 **v1.3**：Phase 1b/2/3 范围同步；新增 1b-0；§3.1 增补两条流程；矩阵加 XY-OVERVIEW-001；§5.1 审计记录 |
| 5 | PLAN-004 v1.1 排除清单未反映 RSS/统计进 1.0；状态仍停在评审中；无 1b 任务 | 升 **v1.2**：状态回填（T19 🟡、T20/T21 ⬜）；范围更新；新增 §7 T22–T28、§8 变更记录 |
| 6 | SPEC-001 §2 写本地书 `source_url=local://<id>`，与 SPEC-003 §2.10 和 T18 实现 `local://local` 不一致（T18 复查遗留） | SPEC-001 升 **v0.6**：统一为 `local://local`；注明 RSS/统计表在 1b/2 增补；标注 WebDAV 待定 |
| 7 | 缺少一份贯通架构/流程/文档/待决的总览；`docs/guide/` 只有 `.gitkeep` | 新增本文 **XY-OVERVIEW-001 v1.0** |
| 8 | README、索引 v1.39 状态与版本滞后 | README 同步现状与 v0.7；索引升 **v1.40** 更新台账/地图/当前工作/变更记录 |
| 9 | 其余文档仍引用旧版本文件名（DESIGN-001 v2.1、DESIGN-002 v0.1、PLAN-003 v1.2、PLAN-004 v1.1、SPEC-001 v0.5） | 全局替换为现行版本；历史变更记录中的旧版本号保留（历史事实不篡改） |

> 变更文件均通过 `git mv` 保留历史；核心代码本轮未改（除原型 HTML 的 CSS 修复），`cargo test --workspace` 129 通过复核无回归。

---

## 6. 未拍板事项（不阻塞当前阶段，实现前需确认）

| # | 事项 | 当前默认/影响 | 何时需定 |
|---|---|---|---|
| 1 | WebDAV 进度互通/备份是否随 1.0 | 暂按 Phase 3，设计 §1.4/§8 已标待定；影响 2b 范围 | 1b 启动前 |
| 2 | 全屏阅读是否保留挖孔/刘海安全区 | 暂保留系统安全区 | T28 阅读页实现前 |
| 3 | 音量键翻页是否默认开启 | 暂默认关闭 | T28 |
| 4 | 首页统计卡是否保留 7 天柱状图与今日目标环 | 原型有；形态待定 | T26 |
| 5 | 阅读统计详情是否默认时间轴 | 原型为时间轴；待定 | T26 |
| 6 | 笔记/书签/高亮、TXT 目录规则、字典规则、朗读 TTS 的优先级 | 默认 Phase 2，不阻塞 1a/1b 主链路 | G2 后 |
| 7 | 关闭「显示首页」后是否保留其他入口（如设置内统计入口） | 暂按仅隐藏底栏页签，首页回退书架 | T22 |
| 8 | 分类页筛选/排序具体项 | 原型先放布局/筛选图标 | T24 |
| 9 | 新旧文档口径冲突（本轮已清） | 已统一；若再发现以本文 §5.3 与索引变更为准 | 持续 |

---

## 7. 接下来做什么（按顺序）

1. **T22 K40 确认（先做）**：安装 `dist/星阅Alpha-v0.1.0-alpha.2-arm64.apk`，按 `apps/android/PHASE1B-T22-DEVICE-CHECKLIST.md` 确认五页签顺序、显示首页开关/隐藏回退、深/浅色不崩与阅读/搜索/导入回归；同时补录 G2a 完整手工复核截图。
2. **T23 书架列表/网格与 ⋮ 菜单（T22 确认后）**：默认列表、6 项书籍行、未读角标、继续阅读卡、搜索图标、更多菜单 8 项与网格切换；之后按 PLAN-004 §7 推进 T24–T28；同步补 RSS/统计表结构与 `XY-SPEC-004` 验收清单。
4. **引擎缺口收敛（1b backlog）**：`XY-TEST-002 v1.0` §4 的 23 条引擎侧缺口按优先级修：① `@js:` exploreUrl 返回分类数组（8 条）；② JS 宿主 `Parser`/全局函数（4 条）；③ 目录/正文 JS 空串容错与 `0` 选择器等规则残留；G2（内测版）前跑 200 源回归。
5. **待拍板**：WebDAV 是否随 1.0、挖孔安全区、音量键翻页、统计卡形态、统计时间轴、笔记/高亮/TTS 优先级等（§6），在 T22/T26/T28 启动前确认。

## 8. 修订记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-23 | v1.3 | T22 回填：1b 启动——暖纸/MD3 Token（`ui/tokens.slint`）、新五页签导航壳（书架/发现/订阅/设置/首页）、阅读页独立全屏、`show_home` 持久化与隐藏回退；Alpha.2 APK（20.87 MiB，sha256 `ddb3dc2e…`）构建完成、主机测试 11 通过；T22 记 🟡 待 K40 确认；文档地图/§7 更新为 T22 确认→T23；新增 `PHASE1B-T22-DEVICE-CHECKLIST.md` | 项目负责人 |
| 2026-12-23 | v1.2 | T21 回填：阶段图更新为 1a ✅ / G2a 带条件通过 / 1b 待开始 T22；T19/T20 转 ✅（用户 K40 确认安装/启动/图标/版本）；T21 完成并新增 TEST-002；测试数 131；文档地图/§7 下一任务更新为 T22 及 1b 顺序；K40 完整手工复核转 1b 首轮补录 | 项目负责人 |
| 2026-12-23 | v1.1 | T20 回填：状态表更新 T20 🟡（脚本/版本/图标/NOTICE/APK 20.82 MiB）、T21 依赖与文档；架构图 dist；文档地图新增 RUNBOOK-001 v0.1 与 TEST-001 v0.1；§7 更新为 K40 回传→图标确认→T21→1b | 项目负责人 |
| 2026-12-23 | v1.0 | 首版：定位与已确认决策、当前真实状态（含测试/APK/原型）、代码与运行时架构、阶段/研发/UI/文档流程、文档地图、本次 9 项审计修复清单、9 项待决事项、后续步骤 |
