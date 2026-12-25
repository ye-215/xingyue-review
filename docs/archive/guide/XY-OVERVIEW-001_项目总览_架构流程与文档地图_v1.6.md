# XY-OVERVIEW-001：星阅项目总览、架构、流程与文档地图 v1.6

| 项目 | 内容 |
|---|---|
| 版本 | v1.6（2026-12-23 同步 DESIGN-003 v0.4 与 PLAN-005 v1.2） |
| 当前状态 | Phase 1a ✅（G2a 带条件通过）→ Phase 1b 🟡；Alpha.3（`0.1.0-alpha.3`）待 K40 确认；`XY-DESIGN-003 v0.4` 待用户确认；执行计划见 `XY-PLAN-005 v1.2` |
| 验证基线 | 根 workspace **131 passed**（11 crate）；`apps/android` 主机 **14 passed**；Alpha.3 APK **20.82 MiB**（sha256 `97d4aa97…`） |
| 唯一入口 | `00-项目文档总索引.md`（v2.0） |

## 1. 定位与边界

- **是什么**：兼容 Legado 3.x 生态的跨平台原生阅读器；**Rust 核心 + Slint UI + 自研中文排版 + Material 3**；Android 优先，Windows 桌面壳延期。
- **不是什么**：不内置任何书源或书籍内容；不承诺 100% 兼容；不支持 WebView 登录态/验证码绕过/RAR/非对称签名（C3）。
- **1.0 范围**：Android 主线（书源导入→搜索→详情/换源→目录→正文→书架/进度）、MD3 五页签与核心二级页、RSS/Atom 订阅与文章阅读、本地阅读统计、本地备份恢复。WebDAV/远程书籍、TTS、EPUB 完整解析、Windows 壳延期 Phase 2。

## 2. 已确认决策（不要重复讨论）

| 决策 | 内容 | 证据 |
|---|---|---|
| 许可 | GPL-3.0-or-later | ADR-0001 |
| 语言 | 全 Rust 核心；Go 只做兼容性工具链，不进安装包 | ADR-0002 |
| 排版/渲染 | Parley/HarfRust + vello_cpu 优先；回退 tiny-skia+swash（已关闭） | ADR-0005 |
| EPUB 路线 | Phase 2 自研受控最小解析器（zip+roxmltree），不引入 ebook-rs | ADR-0006 |
| 规则引擎 | 外部保留 Legado 方言，内部 XY-IR 仅冻结规范、实施待定 | ADR-0008、SPEC-005 |
| S2 兼容口径 | C2 范围收敛；引擎确定性/站点观察双层判定 | ADR-0009、COMPAT-001 v0.4 |
| 平台优先级 | Android 优先（红米 K40 / arm64 / Android 12–13）；Windows 延期 | 用户 2026-12-22 |
| 1.0 功能 | RSS/Atom 订阅、阅读统计纳入 1.0 | 用户 2026-12-23；DESIGN-001 v2.2 |
| 当前实现 UI | Alpha.3 仍是 v0.7 暖纸五页签（书架/发现/订阅/设置/首页）；MD3 新壳待确认后迁移 | 代码与 `XY-DESIGN-002 v0.2` |
| 待确认 | `XY-DESIGN-003 v0.4` §9 六项推荐默认（底栏顺序、订阅设置、首页统计卡、听书、原始 JSON 编辑、WebDAV） | `XY-PLAN-005` Gate B0 |

## 3. 当前真实状态（截至 2026-12-23）

| 能力 | 状态 | 说明 |
|---|---|---|
| 核心库 | ✅ | 11 crate：domain/storage/net/rule/js/source/local/text/render/reader/cli；131 测试 |
| 本地 TXT 阅读 | ✅ | 示例书 3 章、翻页/切章、500ms 进度合并、返回手势；K40 Alpha.1 已确认启动 |
| 书源导入/搜索 | 🟡 | JSON 导入、启停/删除/导出；搜索仅在设置页出结果列表，未进详情/阅读 |
| 在线书源闭环 | ⬜ | T25 计划：搜索→详情→目录→正文→加入书架/阅读 |
| MD3 重设计 | 📝 | `XY-DESIGN-003 v0.4` + 原型 v0.4 已交付：书架删除续读卡/右下 FAB/管理入口，分组改下划线 Tabs；重做「我的」及 S18–S24 二三级页，共 28 全屏；尚未改代码 |
| 书源管理 v2 | ⬜ | T31：6 筛选、详情三 Tab、逐阶段测试、4 种导入、批量/清理 |
| 订阅/统计 | ⬜ | 当前仅占位；T32–T34 落地 |
| 我的/备份 | 🟡 | 目前为「设置」页（主题/显示首页/书源/搜索）；T35 落「我的」二级页与本地备份 |
| 引擎缺口 | 🟡 | 50 源 PASS 18/50；引擎 23、站点 9；T24/T36 收敛 |
| K40 验收 | 🟡 | Alpha.3 清单 `PHASE1B-T22-DEVICE-CHECKLIST.md` 待回传；G2a 完整手工复核待补录 |

## 4. 架构与数据流

```
Slint UI（apps/android/ui）
   │ 纯数据 property / callback
   ▼
UiContext（apps/android/src/lib.rs；app_core.rs 承载 UI 无关状态）
   ├─ ReaderSession → crates/xy-reader → xy-text（排版分页）→ xy-render（vello_cpu 页图）
   ├─ SourceEngine（xy-source）→ xy-net（rustls HTTP/编码/重试/取消）
   │                              ├─ xy-rule（Legado 规则子集：CSS/XPath/JSONPath/模板/@js）
   │                              └─ xy-js（rquickjs 宿主池，超时/内存上限）
   ├─ xy-local（TXT 编码/分章/按需读章；EPUB 接口占位）
   ├─ xy-storage（SQLite WAL + FTS5：书源/书/章/进度/设置；RSS/统计表待 T23/T32/T34）
   └─ xy-cli（调试命令行：五链路/离线回放/阅读）
```

- **线程边界**：UI 线程只更新 Slint 属性；HTTP/JS/解析在后台线程/宿主池；当前页图排版/光栅在 UI 线程同步（单页约毫秒级），大章/预取优化列后续。
- **数据边界**：所有状态落本地 SQLite；不内置源；统计不上传；WebDAV 延期；备份 1.0 仅本地文件。

## 5. 流程（精简版）

```
需求/缺陷 → 记入 XY-PLAN-005 backlog → 评估范围/影响
  → 设计：改 XY-DESIGN-003 + 原型（若涉及 UI）或改 SPEC-001/003（接口/表）
  → 实现：代码 + 单元/集成测试（根 workspace 或 apps/android）
  → 验证：L1/L2 全绿；里程碑构建 1 个 APK + 1 份 K40 清单
  → 文档/状态：同 commit 更新 PLAN-005 + 索引快照 + 变更记录
  → 用户确认：真机项转 ✅；未回传保持 🟡
```

- 任务状态只在 `XY-PLAN-005 §4` 维护；索引只放快照；README 只放现状与入口。
- 文档被替代即移入 `docs/archive/` 并在 `docs/archive/README.md` 登记；活动目录不保留同编号多版本。
- 每个里程碑只发一个 APK + 一份清单；历史 APK 留在 `dist/` 供回滚。

## 6. 文档地图（活动目录）

| 文档 | 作用 | 现状态 |
|---|---|---|
| `00-项目文档总索引.md` | 唯一入口：快照、地图、归档规则 | v2.0 |
| `docs/plan/XY-PLAN-005_Phase1b与1.0总计划_v1.2.md` | 唯一执行计划：T23–T38、B0–B5、门禁、流程 | 生效 |
| `docs/guide/XY-OVERVIEW-001_..._v1.6.md` | 本文件：定位/决策/状态/架构/流程 | 生效 |
| `docs/design/星阅跨平台阅读器-项目设计文档-v2.2.md` | 总体设计（XY-DESIGN-001） | 已定稿 |
| `docs/design/XY-DESIGN-002_..._v0.2.md` | 当前 Alpha.3 实现基线（v0.7 壳） | 已被 003 提议替代，T23 归档 |
| `docs/design/XY-DESIGN-003_..._v0.4.md` | MD3 全界面重设计（5 主 + 19 二级 + 4 三级 = 28 全屏 + 13 浮层） | 待确认；确认后生效 |
| `docs/design/ui-prototype-md3-v1.html` | MD3 可交互原型 v0.4（28 屏/书架无续读卡与 FAB、分组下划线 Tabs/我的三组/S18–S24 可交互/6 筛选/3 Tab/默认隐藏 chrome） | 评审中 |
| `docs/design/ui-prototype-phase1b.html` | 现行实现原型 v0.7 | 历史基线 |
| `docs/spec/XY-SPEC-001 v0.6` | 数据模型与互通协议 | 草案；T23 补 RSS/统计表 |
| `docs/spec/XY-SPEC-002 v0.2` / `XY-SPEC-003 v1.2` | 排版引擎 / 内部接口契约 | 评审中 |
| `docs/spec/XY-SPEC-005 v0.1` | XY-IR 规范（实施待定） | 备查 |
| `docs/compat/XY-COMPAT-001 v0.4` | Legado 兼容性契约 | 基线 |
| `docs/adr/` | 架构决策索引与 6 条已接受 ADR | 生效 |
| `docs/test/XY-AUDIT-001 v1.1` | 全面复核与设计修订补记 | 生效 |
| `docs/test/XY-TEST-001 v0.3` | 测试分层/门禁/模板 | 生效 |
| `docs/test/XY-TEST-002 v1.0` | T21 50 源冒烟与 G2a 报告 | 已完成 |
| `docs/runbook/XY-RUNBOOK-001 v0.2` | 构建/发布/故障手册 | 生效 |
| `docs/plan/spike-reports/` | Phase 0 S0–S5 报告 | 归档证据保留 |
| `docs/archive/` | 被替代计划/规范/原型/旧索引 | 只读 |

## 7. 下一步（B0 → B1）

1. **K40 验收 Alpha.3**：按 `apps/android/PHASE1B-T22-DEVICE-CHECKLIST.md` 回传 11 项；通过后 T22.1 转 ✅，补录 G2a 完整手工复核。
2. **确认 6 项默认**：`XY-DESIGN-003 v0.4 §9`（底栏顺序、订阅设置、首页统计卡、听书、原始 JSON 编辑、WebDAV 范围）。
3. **T23 设计冻结**：同步规范/原型、建 `XY-SPEC-004`、补 `XY-SPEC-001` RSS/统计表。
4. **T24 引擎第一批 → T25 在线闭环**：形成 B1 验收包（1 APK + 1 清单）。

## 8. 待确认与风险（摘要）

- 待确认：6 项 UI/范围默认；K40 Alpha.3 11 项结果。
- 风险：在线站点不稳定；23 条引擎缺口；APK 余量 4.18MiB；UI 页面多导致返工；K40 回传等待。缓解见 `XY-PLAN-005 §7`。

## 9. 变更记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-23 | v1.4 | 重整版：回填 T22.1/Alpha.3、131/14 测试基线与 MD3 待确认状态；合并架构/流程/文档地图；链接切到 PLAN-005、DESIGN-003 v0.2、TEST-001 v0.3、RUNBOOK v0.2；旧版归档 |
| 2026-12-23 | v1.5 | 同步 DESIGN-003 v0.3（删除书架管理、重做我的及二三级页、28 全屏）与 PLAN-005 v1.1；更新文档地图与待确认口径 |
| 2026-12-23 | v1.6 | 同步 DESIGN-003 v0.4 与 PLAN-005 v1.2：书架再精简（无续读卡/无右下 FAB/分组下划线 Tabs/全局 tonal 圆形图标） |
