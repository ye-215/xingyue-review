# S5 基线报告（Phase 0）

| 项目 | 内容 |
|---|---|
| 日期 | 2026-12-22 |
| 设备 | 红米 K40（Android 12–13，arm64-v8a，8GB 档）；Linux x86_64 VM（2 核 / 4GB，仅作桌面代理，不等同 Windows 参考机）；Windows 参考机**缺失** |
| 构建 | `星阅Phase0.apk` v2，11,059,951 字节，sha256 `2111f4e8854ed77b…`，release（opt-level=s，strip）；Rust 1.100.1 |
| 复现 | `bash spikes/s5-baseline/scripts/collect_desktop.sh`；Android：`bash spikes/s5-baseline/scripts/collect_android.sh`（需 adb）；结构化数据 `spikes/s5-baseline/out/baseline.json` |
| 关联 | XY-PLAN-001 v1.1 S5；XY-DESIGN-001 §7.1；S1/S2/S3/S4 报告；XY-DOC-00 §5.7/§5.8 |

## 1. 结论

- **S5-A 基线完整性：未通过（当前不完整）**。设计 §7.1 的 8 项指标中：2 项完整达标（章节首屏排版 Android、包体 Android），3 项仅部分/代理数据（阅读内存、翻页响应、JS 宿主开销），3 项未采集（冷启动、多源搜索、帧率）；Windows 侧全部 4 项（冷启动、内存、安装包、排版）无参考机数据。
- **S5-B 差距归因：已完成**。每项缺口均有归因、行动项、负责人与截止日（§3）。
- **S5-C G1 评审表：已填写（见 §4 与 XY-DOC-00 §5.8）**。当前结论：**不通过（暂缓进入 Phase 1）**；补齐 §5 条件后可复评。

## 2. 8 项指标基线（对照设计 §7.1）

| # | 指标 | 设计目标 | 当前基线（实测） | 状态 |
|---|---|---|---|---|
| M1 | 冷启动（到书架可交互） | Win ≤600ms；Android ≤800ms；30 次 P50/P90 | 未采集（0/30） | **未测** |
| M2 | 阅读内存（30 分钟 20 万字） | Android PSS 峰值 ≤180MB；Win 工作集 ≤150MB | K40 无 30 分钟 PSS；代理：K40 PageScene 20 万字上界 14.1MB、PageIndex 113.3KB；Linux `s3-render` 全流程进程峰值 RSS 76,000KB（含 11MB 字体、500 页布局 + PNG 编码） | **部分（代理值）** |
| M3 | 翻页响应 | 预渲染命中 P95 ≤16.7ms；未命中 ≤50ms（手势抬起→上屏） | K40 切图请求 P50 0.30 / P95 0.60ms（n=55，不含上屏）；K40 单页 vello_cpu 光栅 P50 10.1 / P90 10.2ms（n=30）；端到端上屏耗时未埋点 | **部分（分段达标，缺端到端）** |
| M4 | 章节首屏排版（3000 字） | Win ≤150ms；Android ≤250ms | K40 P50 2.8 / P90 5.4ms（n=30，8 页）✓；Linux 中位 1.35ms（n=7）✓；Windows 无数据 | **Android/Linux 通过；Win 未测** |
| M5 | JS 宿主开销 | 空脚本 ≤5ms；`java.ajax` 额外开销 ≤10ms | 空脚本 P50 2.22 / P90 2.45 / max 2.53ms（n=30）✓；`java.ajax` 未单测 | **空脚本通过；ajax 未测** |
| M6 | 多源搜索 | 10 源并发 P90 ≤6s（视网络） | 未采集（S2 仅 20 源单源通过/失败） | **未测** |
| M7 | 包体 | Android arm64 APK ≤25MB；Win 安装包 ≤20MB | Android APK 11,059,951 字节（11.06MB）✓；Windows 安装包未产出 | **Android 通过；Win 未测** |
| M8 | 帧率 | 滚动/动画 ≥60fps | 未采集（无 gfxinfo/Perfetto 帧时间；自动翻页 50 次仅确认完成） | **未测** |

> 说明：M2 的 Linux `s3-render` 峰值 RSS 是原型工具全流程内存（含测试字体与 PNG 编码），不是阅读器常驻 PSS/工作集；不能替代 30 分钟真机 PSS。M3 的切图 P50/P95 来自测试页自动/手动翻页统计，不含上屏；S1-B 硬门槛“手势抬起→新页上屏 P95 ≤33ms”仍缺端到端埋点。

## 3. 差距归因与行动项（S5-B）

| # | 差距 | 归因 | 行动项 | 负责人 | 截止日 |
|---|---|---|---|---|---|
| A1 | 冷启动、30 分钟 PSS 峰值、翻页端到端上屏、帧率未采集 | 当前没有可直连的 K40/Windows；`phase0_metrics.sh` 只做 3 次冷启动与单次 PSS，采样次数不足；阅读页未打 tracing span（手势抬起→上屏），gfxinfo 未抓 | 用 `spikes/s5-baseline/scripts/collect_android.sh` 在 K40 一次跑完 30 次冷启动 + 30 分钟 PSS + framestats；App 阅读页补两个时间戳埋点（S1-B）并入统一验收包 v3 | 项目负责人（用户执行真机） | **2026-12-23** |
| A2 | S4-A Android 100MB 打开耗时未测（≤3s） | S4 只在 Linux 跑样本；未并入真机验收包 | 将 `s4-local-books` 100MB 流式索引基准并入 Phase0 APK v3（运行时生成/写入 100MB 样本后计时），与 A1 一次安装测完 | 项目负责人 | **2026-12-23** |
| A3 | Windows 参考机全部指标缺失 | 环境清单中的 Windows 参考机（4 核/8GB）尚未配置 | 配置 1 台/限频等效环境，运行 S3/S4/S5 脚本与 Windows 打包；若 G1 前不可得，在 G1 记录模拟方式与风险 | 项目负责人 | **2026-12-24** |
| A4 | `java.ajax` 除网络外宿主开销未测 | S2-D 只做空脚本微基准 | 在 `s2-js-host --bench` 加本地 stub HTTP（127.0.0.1）测 30 次 P50/P90 | 项目负责人 | **2026-12-24** |
| A5 | 多源搜索 10 源并发 P90 未测 | 10 源并发搜索属于阅读器搜索功能，原型尚未实现；站点网络波动大 | Phase 1 1a 搜索模块实现并发调度 + 埋点；S5 先用 S2 20 源单源结果作可用性基线，不计入达标 | 项目负责人 | **Phase 1 1a 迭代内（2027-01-15 前）** |
| A6 | 帧率未采集 | 当前仅用 `slint::Image` 页图切换，无滚动动画；未接入 gfxinfo/Perfetto | 先用 `s5-baseline` 脚本抓 framestats；Phase 1 若加入滚动/动画，建立 ≥60fps 帧时间门禁与低端机降级策略 | 项目负责人 | **2026-12-23 采集；Phase 1 门禁** |

**主要差距（≥3 项）**：A1 真机 S5 四项未采集；A2 S4 Android 100MB 耗时；A3 Windows 参考机缺位；A4 ajax 微基准；A5 10 源并发搜索（功能未实现，属 Phase 1）。

## 4. G1 评审表（草稿，待用户确认）

| 评审项 | 结论 | 证据 | 遗留/条件 |
|---|---|---|---|
| S0 语料与兼容扫描 | **通过** | `S0.md`：6 项验收 PASS；4458 语料、API 92 项 | — |
| S1 Slint Android 原型 | **带条件通过（建议）** | `S1.md`：K40 键盘/浮层/返回/显示确认通过；切图 P50 0.30/P95 0.60ms（不含上屏）；自动翻页 50 次、杀进程恢复第 4 页 | 缺手势→上屏端到端 P95 ≤33ms；S1-C 细项（删除/光标/收起/旋转等）未逐项回报；建议 Phase 1 1b 前补埋点 |
| S2 JS 宿主与 20 源 | **不通过（硬门槛未达）** | `S2-user-full.md §7`：20 源分层 4/5、6/12、0/2、0/1；用户库 399 源 109 PASS/81 PARTIAL/209 FAIL（27.3%）；A 档未 100%、B 档解压类未实现 | 建议 **C2 范围收敛**（限定纯静态/JS/编码类，WebView/TTF 列 C3）后带条件进入 Phase 1；若不接受范围收敛，触发 Android Rhino 边车并另立 ADR。需用户拍板 |
| S3 排版与光栅 | **通过** | `S3.md §11`：K40 v2 S3-B P90 5.4ms、S3-C P90 10.2ms、S3-D 194ms/14.1MB、S3-E 指纹一致；S3-A 25/25；ADR-0005 已接受 | v1/v2 S3-C 读数差异（42.4 vs 10.2ms）建议复跑 1–2 次确认；S3-F 为原型级 |
| S4 本地书解析 | **带条件通过（待 Android 补测）** | `S4.md`：TXT 19/19 解码、69/69 分章、100MB 235.7ms（Linux）；EPUB 9/9 + 非法 1/1 + 安全 3/3；ADR-0006 | 唯一硬缺口：S4-A Android 100MB 打开到目录 ≤3s 未测（A2，2026-12-23） |
| S5 基线与差距 | **不通过（基线不完整）** | 本报告 §2：8 项中 M4/M7 完整达标，M2/M3/M5 部分，M1/M6/M8 未采集；Windows 缺位 | 完成 A1–A4（2026-12-23/24）后复评 S5-A；A5 放 Phase 1 1a；A6 先采集再定门禁 |
| **G1 总判定（建议）** | **不通过（当前暂缓进入 Phase 1）** | S2 硬门槛未达 + S5-A 不完整（S4 尚有 Android 补测） | 复审条件：① S4-A Android 补测通过；② S5 A1–A4 完成并复评 S5-A；③ 用户对 S2 C2 范围收敛拍板。满足后 G1 可复评；若用户接受 C2 收敛，可将 S2 记「带条件通过」并附 S2-L1–L6 缓解计划与截止日 |

## 5. 复审清单（最短路径）

1. 安装/连接同一 v3 统一包（含 S4 100MB 基准 + 阅读页上屏时间戳），执行 `collect_android.sh`（30 次冷启动 + PSS 30 分钟 + framestats，可选）；
2. 补 `java.ajax` 本地 stub 微基准（A4）；
3. 配 Windows 参考机或记录等效限频环境，补 Windows 4 项（A3）；
4. 更新本报告 §2/§4 与 `XY-DOC-00 §5.8`，开 G1 复审。

## 6. 产物

| 产物 | 路径 |
|---|---|
| 本报告 | `docs/plan/spike-reports/S5-baseline.md` |
| 结构化基线 | `spikes/s5-baseline/out/baseline.json` |
| 桌面采集脚本/快照 | `spikes/s5-baseline/scripts/collect_desktop.sh`、`out/{env.txt,s3-render-linux.json,s4-report.json,apk-size.txt,apk-sha256.txt}` |
| Android 采集脚本 | `spikes/s5-baseline/scripts/collect_android.sh` |
