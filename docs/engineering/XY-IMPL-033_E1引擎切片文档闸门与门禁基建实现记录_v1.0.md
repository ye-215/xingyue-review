# XY-IMPL-033：E1 引擎切片文档闸门、夹具/基准/门禁与 S-1/S-2 Spike 实现记录 v1.0

> 日期：2026-12-25｜阶段：`XY-PLAN-014 §5 E1`（对应 `XY-PLAN-013` M0 + §12.2 关闭）｜状态：✅ E1 全部检查项完成，**待用户确认进入 E2**
> 范围约束：不改生产代码（`crates/xy-*`、`apps/reader-slice` 零改动）；不改 UI/数据库/Route/Overlay；不改 `XY-PLAN-009` R-1～R-7 的内容（仅 G0 衔接已在 E0 落库）。
> 提交：`dbf1aa2`（E1-a 文档闸门）、`43a5810`（E1-b 夹具/基准/门禁/CI 骨架）、E1-c 本记录提交见 git log。

## 1. E1-a 文档闸门（关闭 013 §12.2 冲突）

| 类别 | 落库内容 |
|---|---|
| 新建 ADR | `XY-ADR-0012`（新引擎立项 + 1.0 前白名单 5 crate + `XY-PLAN-011` 归档 + 部分取代 ADR-0008/0010/0011 名称清单）；`XY-ADR-0013`（每线程 1 Runtime、每 job 新 Context、默认 4 线程、超限重建、64MB/3s） |
| 升版（旧版入 `docs/archive/`） | `XY-ARCH-007 v1.3`（§2.7 引擎 crate 落位、白名单、≤400 行门禁）、`XY-ARCH-010 v1.1`、`XY-ARCH-011 v1.1`、`XY-ENG-001 v1.1`（§5.5）、`XY-ENG-002 v1.1`、`XY-SPEC-003 v1.5`（`SourceErrorKind` 10 类含 `Challenge`/`RateLimited`）、`XY-SPEC-005 v0.2`（整文件重写：节点/词法器/正则三档/LRU 版本键/Put-Get 存活域）、`XY-COMPAT-001 v0.5`（§12 三套 JS 口径 + 覆盖矩阵 + Rhino + B-1～B-10）、`XY-ADR-0000 v1.4` |
| 就地补注 | `XY-ARCH-009`（CookieJar 仅内存不落盘/不入备份诊断）、`XY-SPEC-006`/`XY-SPEC-007`（`concurrent_rate` 1.0 保持 INTEGER，类型定论 1.0 后）、`XY-ADR-0008` 加注（实施时点与范围被 013/014 修订） |
| 归档 | `XY-PLAN-011` 顶部归档声明 + 状态行改为"已归档·被 XY-PLAN-013/014 取代"；`docs/archive/README.md` 追加 9 条归档 |
| 口径同步 | 013 状态行改"已立项/实施中"、§12.2 前加"E1 闸门关闭记录"、§15 变更记录；`00-项目文档总索引.md` 升 v4.49；`README.md` 同步 |

关闭结果：冲1–冲7、张1、张3、张4、缺2、缺4 已关闭；张2、缺1（新行）、缺3 定论、名1–名4 已明确后置时点（1.0 后；缺1 的现状段 E6 先改）。

## 2. E1-b 夹具、基准、门禁与 CI 骨架

### 2.1 200 源夹具（`docs/compat/engine-slice-200/`）

- 生成/校验脚本：`tools/engine_fixture.py`（`--check` 通过；seed=`20261225`，输入 `corpus/private/unique.json` 4458 条，gitignored 不入库）；
- 产物：`manifest.json`（ES-0001～ES-0200，只含 id/hash/name/host/特征/边界/入选原因，**不含书源正文**）+ `README.md`（抽样口径、分层配额、复现命令、脱敏说明）；
- 标签口径：corpus 主标签 `STATIC 1770 / JS 1208 / JSON 3 / ENCODING 989 / WEBVIEW 7 / LOGIN 481`；manifest 实际入选 `STATIC 60 / JS 71 / JSON 3 / ENCODING 31 / WEBVIEW 7 / LOGIN 28`（=200）；特征 `has_js 137 / uses_webview 7 / needs_login 28 / cookie_jar 48 / js_lib 1 / boundary_b1 127 / concurrent_rate_nonempty 0 / encoding 36 / json_api 3`；
- 用途：E1 夹具就绪；S-3 差分（E2）与 R-1 验收集共用同一 200 条（`XY-PLAN-009`）。

### 2.2 criterion 基准骨架与旧引擎基线（`tools/engine-bench/`）

- 独立 workspace（不占根 members，`[workspace]` 空表）；`xy-rule` 路径依赖 + `criterion 0.5`（`default-features=false, cargo_bench_support`）；`tools/README.md` 追加章节；
- 基准（`benches/engine_baseline.rs`，组 `rule_eval/legacy`，7 项）：`json_list_200_items` 181.19µs、`static_content_extract_120_paras` 219.15µs、`static_content_replace_chain` 223.19µs、`static_css_field_list_200` 12755.57µs、`static_css_field_on_list_item` 66.00µs、`static_css_list_200_items` 989.16µs、`template_basic` 2.76µs（中位数，criteria 0.5，Linux x86_64；原始 `e1-legacy` 基线已存）；
- 证据：`docs/test/evidence/engine-slice/e1/engine_bench_baseline_20261225.md` + `engine_bench_baseline_e1-legacy.json`；
- 未在 E1 跑通项（如实记录）："20 源本地回环并发搜索 + 含 ajax 源"的端到端基准依赖新 `xy-reader-source`/host，E1 尚无被测对象；其基准入口在 S-7（E5 退出）以同一 bench 包追加，E1 只交付规则层基线骨架；JS 单次调用/Context 创建成本已由 S-2 另测（`s2_js_thread_model.json`）。

### 2.3 门禁 `tools/engine_gate.py` 与 CI 骨架

- G1 `members` 白名单（只允许新增 `xy-reader-model/rule/js/net/source`）；G2 新引擎不依赖旧 `xy-*`；G3 内部依赖矩阵；G4 新 crate 无 `cfg(target_os)`；G5 新文件 ≤400 行；G6 禁 `utils/helpers/common/misc`；G7 旧引擎边只限 `platform`/`host` 过渡；G8 引擎 crate 须在 members；
- 基线输出：`members=18 engine_crates=[] errors=0 warnings=0`；负向验证（临时违规 crate 被捕获 4 errors 后清理）；
- CI：`.github/workflows/ci.yml`（fmt / test / slice build / `ui_gate.py` / `engine_gate.py` / 夹具条件校验 / `bench --test`）；**仓库无 remote，尚未在远端实际执行，不得写"已由 CI 验证"**；
- `ui_gate` 基线未退化：`app.slint=686`（上限 760，16 项单测）。

## 3. E1-c Spike（S-1 / S-2）

| Spike | 报告 | 结论 |
|---|---|---|
| S-1 | `docs/plan/spike-reports/S-1.md` | `spikes/s6-rquickjs013/`（`crates/xy-js` 副本、独立 workspace、仅 `Cargo.toml` 0.9→0.13，源码零改动）`cargo test` **6/6 通过**；`rquickjs 0.13.0` MSRV 1.87；不改 0.15；Android `bindgen` feature 待 `XY-PLAN-010` 交叉验证 |
| S-2 | `docs/plan/spike-reports/S-2.md` + `docs/test/evidence/engine-slice/e1/s2_js_thread_model.json` | 维持 **D3（每 job 新 Context）+ 默认 4 线程**：`Runtime::new()` 9.7µs、`Context::full()` 91.8µs、每 job 新 Context 108.0µs vs 持久 13.3µs（Context 占 85%）；隔离探针：新 Context 无泄漏（false）、持久 Context 泄漏（true）；吞吐 1/4/6 线程 8,809 / 17,200 / 17,183 jobs/s；ajax 模拟 8×20ms：1 线程 161.3ms、4 线程 40.5ms、6 线程 40.4ms（真实网络并发留 E3/E4 与 S-7） |

## 4. E1 核查项对照（`XY-PLAN-014 §5 E1`）

| 检查项 | 状态 | 证据 |
|---|---|---|
| 冲1–冲7 七条关闭 | ✅ | 本记录 §1 + `XY-PLAN-014 §6` 状态列 |
| 张1/张3/张4/缺2/缺4 处理；其余有后置时点；缺5 实现已由 032 完成 | ✅ | §1 + `XY-PLAN-014 §6` |
| `XY-ADR-0012/0013` 落库并索引 | ✅ | `XY-ADR-0000 v1.4` |
| `XY-PLAN-011` 归档并同步索引/README | ✅ | PLAN-011 顶部、总索引 v4.49→v4.50 |
| 行数阈值同一句（新 5 crate ≤400 门禁；存量 300/600 棘轮） | ✅ | `XY-ARCH-007 v1.3` + `XY-ENG-002 v1.1` |
| `XY-ENG-002` allowlist 列入 tokio/rquickjs 0.13/reqwest(h2+br)/fancy_regex | ✅ | `XY-ENG-002 v1.1` |
| 200 条夹具提交 + 基准跑通产出旧引擎基线 | ✅ | `engine-slice-200/`、`engine_bench_baseline_20261225.md` |
| `engine_gate.py` 基线通过并接入 CI；`ui_gate.py` 通过（686） | ✅（CI 仅骨架） | 见 §2.3 |
| S-1/S-2 报告且结论支持；冲突按 D4 | ✅ 维持 013 无冲突 | `S-1.md`/`S-2.md`、`XY-ADR-0013` 修订记录 |
| 基线未退化：根 310 / 切片 18 / 两个 workspace `cargo fmt --check` 通过 | ✅ 已复跑（2026-12-25） | 根 310（76 个测试二进制）、切片 18、两 workspace fmt 0；`ui_gate` app.slint=686 errors=0；`engine_gate` errors=0；`engine_fixture --check` OK（b1=127）；`bench --test` 冒烟 Success |

## 5. 退出与下一步

- E1 退出条件：全部检查项 ✅ + **用户确认进入 E2**（当前等待确认）；
- E2 首步（`XY-PLAN-014 §5 E2`）：拆分 `xy-reader-model`（模型/错误/ports 移出，`xy-reader-core` re-export 保持旧路径）；新增 `crates/xy-reader-rule`（`ir/` + `exec/`）；`engine_gate.py` 将从 `engine_crates=[]` 起开始约束新 crate；
- 回退：E1 纯文档/夹具/脚本/独立 spike，无生产影响；如需回退单个提交，`git revert` 对应 `E1-a`/`E1-b`/`E1-c` 提交即可，不影响 `crates/` 与 `apps/`。