# XY-IMPL-054：排版 Phase 8 文档收口与验收记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-IMPL-054 v1.0 |
| 日期 | 2026-12-27 |
| 对应计划 | `XY-PLAN-015` Phase 8（文档、测试与旧路径清理） |
| 设计/架构依据 | `XY-ADR-0016`、`XY-SPEC-002 v0.3`、`XY-SPEC-003 v1.5`、`XY-ARCH-007/008`、`XY-DESIGN-006 v1.0（补充 7）`、整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` |
| 状态 | 文档与清单收口完成；旧兼容排版生产回退路径已按用户确认删除（2026-12-27）；仅剩人工 UI 验收与计划关闭确认 |

## 1. 已完成

| 项 | 结果 | 位置 |
|---|---|---|
| 排版规格升 v0.3 | 新增 §11 新基线口径：内置优先/薄自研/单一真源、字体来源与唯一回退、章首标题/字距/繁简、连续滚动坐标与瓦片缓存、验证与边界 | `docs/spec/XY-SPEC-002_排版引擎规格书_v0.3.md` |
| 新建 ADR-0016 | 确认“Parley 内置优先 + 薄自研兜底 + 单一真源 + 系统默认/多来源字体”，补充修订 `XY-ADR-0005` 决策 1 与跨端一致表述 | `docs/adr/XY-ADR-0016_排版内置优先与单一真源及多来源字体_v1.0.md` |
| ADR 索引升 v1.6 | 登记 `XY-ADR-0016`；`XY-ADR-0005` 追加修订记录 | `docs/adr/XY-ADR-0000_ADR模板与决策索引_v1.6.md` |
| 内部接口契约同步 | §2.13.4 增滚动模式平台投影补充（`ReaderUi` 4 属性/4 回调与 `ReaderText` 滚动输入、字符进度保存、回退口径） | `docs/spec/XY-SPEC-003_内部接口契约_v1.5.md` |
| 字体清单/许可/SHA 归档 | 三款内置字体逻辑 ID/大小/SHA-256/OFL/URL 与校验口径 | `docs/test/evidence/typography-plan015/p015_phase8_fonts_manifest_20261227.md` |
| 设计规范同步 | 补充 7：滚动卡可用、连续滚动口径、坐标以整章顶边为 0、验收与能力状态 | `docs/design/XY-DESIGN-006_纸墨阅读界面设计规范_v1.0.md` |
| Phase 7 证据与记录 | 实现记录、性能/检查证据、差异报告；计划状态/执行记录/版本补充 10 | `docs/engineering/XY-IMPL-053_*`、`docs/test/evidence/typography-plan015/p015_phase7_*`、`XY-PLAN-015` |
| 测试与门禁（Phase 8 删除旧路径后） | 根 workspace 106 目标 **484 passed**（含 store 30 测试）；`xy-reader-app` 147 passed；`apps/reader-slice` 生产与 `--tests` `cargo check` 通过（4 GiB 环境全量 test 链接/codegen OOM 未重跑，Phase 7 为 24 passed/2 ignored；本轮 slice 仅改装配与测试专用导入）；`ui_gate` 741 行 0/0；`engine_gate` 22 0/0；rustfmt 通过 | `p015_phase8_checks_20261227.txt`、`p015_phase7_checks_20261227.txt` |

## 2. 边界与未完成

- `XY-ARCH-007`：本阶段无新增目录/模块结构调整（仅既有 crate 内文件与 UI 组件/回调增补），无需改写目录规范；如后续旧路径清理调整目录再同步。
- `XY-ARCH-008` / 整合原型：滚动卡与滚动交互已在 Phase 7 同步；本轮未改界面结构与视觉 token。
- **旧兼容排版生产回退路径已删除（2026-12-27，用户确认）**：`bootstrap.rs` 去掉 `XY_LEGACY_LAYOUT` 与系统字体缺失回退，始终 `TextChapterLayout::with_font_provider`；`TextChapterLayout` 删除旧 `LayoutEngine` 字段/`new`/`with_options`/`is_parley`/内嵌旧字体与旧分页映射，仅保留 `ParleyChapterAdapter`；`xy-reader-app/src/test_support/bootstrap.rs` 改用测试字体栈 `EmbeddedTestFontProvider`；`xy-text::LayoutEngine` 仅保留于黄金/对比测试与 `spikes/s3-render`，不再接入生产。系统默认字体缺失时由字体注册表返回明确 `LayoutFailed` 错误。
- **人工 UI 验收未执行**：无显示环境，未做覆盖/滑动/滚动真实手感、四主题、三尺寸窗口与 Android 真机帧率验收；验收清单中对应自动项已通过，人工项待有显示环境补证。
- 本计划退出条件要求用户确认关闭；当前 Phase 0–7 与 Phase 8 文档、证据、旧兼容生产回退路径清理均已完成，等待人工 UI 验收与用户确认关闭计划。
