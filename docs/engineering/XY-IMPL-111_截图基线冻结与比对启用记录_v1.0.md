# XY-IMPL-111：截图基线冻结与比对启用记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-111 |
| 日期 | 2027-01-02 |
| 状态 | **已完成**：基线清单与 16 张截图已落盘并置 `state=active`；本地清单/路径/哈希与门禁校验通过；`ci #153` 与 `windows-build #27` 成功并产出含基线的新测试包；Windows 10 真机默认 `all` 复验 `PASS`（`report-0.1.0-20270102-172630.zip`），16 项基线比较全部 `pass`、`diff_ratio=0`、`diff_count=0`，证据归档至 `docs/test/evidence/windows-real-test-wp4-baseline-20270102/` |
| 关联 | `XY-PLAN-034 §13/§15`、`XY-IMPL-110`、`XY-IMPL-106 §7.4/§8`、`XY-PLAN-038`（已归档） |
| 约束 | 仅冻结基线清单与截图、启用既有比较逻辑；不改脚本比较算法、不改阈值、不改应用代码与 UI |

## 1. 目标与范围

关闭 `XY-PLAN-034 §13` / `XY-IMPL-106 §8` 保留项中的第一项 **截图基线人工确认**：

1. 以最近一次 Windows 10 真机默认 `all` 报告（`build-win-wp4-reader-20270102a`，`report-0.1.0-20270102-165727.zip`）的 16 张候选截图作为基线来源；
2. 将 16 张截图放入 `tools/windows-real-test/baseline/screenshots/`，在 `baseline/manifest.json` 登记 `screenshots[].file` 并置 `state=active`；
3. 保持既有 `pixel_diff_ratio=0.01`、`channel_delta=24` 与比较脚本逻辑不变。

不在本次范围：高 DPI 125%/150% 与系统字体回退观感确认、`discover-shelf` 可见窗口卡片/列表切换交互驱动、搜索页 `ListView` 78px 行高断言与专属截图、520×480 最小宽度口径评审、`external-*`、性能阈值冻结。

## 2. 改动内容

### 2.1 基线清单与截图

- `tools/windows-real-test/baseline/manifest.json`
  - `state`：`pending` → `active`；
  - `pages`：`shelf/discover/search` → `shelf/discover/search/reader`（反映 `XY-IMPL-110` 新增的 reader 截图）；
  - `screenshots`：登记 16 项（4 页面 × `default/1050x660/720x520/520x480`），`file` 为相对 `baseline/screenshots/` 的 `<page>/<page>-<size>.png`；
  - `thresholds` 保持 `pixel_diff_ratio=0.01`、`channel_delta=24` 不变。
- `tools/windows-real-test/baseline/screenshots/<page>/<page>-<size>.png`：复制自 `docs/test/evidence/windows-real-test-wp4-reader-20270102/all/screenshots/candidates/` 的 16 张候选图（125% 缩放、米白主题、font_scale=1）。
- `tools/windows-real-test/baseline/screenshots/README.txt`：更新为当前已冻结说明、文件布局、阈值与后续有意改版时的基线更新口径。

### 2.2 说明与计划文档

- `tools/windows-real-test/README.txt`：
  - 标题更新为 WP2–WP4；
  - 截图段改为基线已冻结（16 张、`state=active`）并说明自动比较与 diff-list；
  - 修正两处与真机事实不符的旧表述：原写“当前最小窗口 720x520，520x480 目标会按 min_window_clamped 记 skip”，实际 125% DPI 感知下已采到 520x480 客户区（仍低于声明的 `min-width:720px`，属已登记口径偏差；仅在无法达到目标客户区时才记 `min_window_clamped` skip）。
- `docs/plan/XY-PLAN-034_已登记页面改版整合方案_v1.0.md`：§13 进展说明与 §15 同步基线冻结状态；高 DPI/字体、discover-shelf、搜索 78px、520×480 口径等保留项不变。

## 3. 验证

| 检查 | 结果 |
|---|---|
| 16 张候选图逐张复核 | 已用 4 张拼图逐页核对 `shelf/discover/search/reader` × 4 尺寸：页面内容、固定导航/页眉/页脚与缩放正常；`reader` 为“第一章 初见星阅”阅读页；未把 `search` 页面壳写成搜索结果页或 78px 行高已验 |
| 清单与文件一致性（本地 Python 校验） | 16 项 `screenshots` 与 16 个文件一一对应，页面/尺寸集合为 4×4，基线文件与证据候选逐字节 SHA-256 相同；JSON 可解析 |
| 本地门禁 `python3 tools/doc_gate.py` | 通过（`errors=0 warnings=0`） |
| 本地门禁 `python3 tools/ui_gate.py` | 通过（`errors=0 warnings=2`，均为既有规模告警） |
| 本地门禁 `python3 tools/engine_gate.py` | 通过（`errors=0 warnings=13`，均为既有规模告警） |
| `git diff --check` | 通过 |
| GitHub Actions `ci #153`（commit `1bceb43`，run `53276076136`） | 成功（2m35s） |
| GitHub Actions `windows-build #27`（tag `build-win-wp4-baseline-20270102a`，commit `1bceb43`，run `53276093957`） | 成功（11m59s） |
| 新测试包 | `xingyue-windows-test-pack-build-win-wp4-baseline-20270102a.zip`，23,108,639 字节，SHA-256 `e148bf22b6773a27b39b9828fdb0854445c87fe009ffdee5b89c1898f74b8297`；包内 `VERSION.txt` 记录 commit `1bceb430a5df6d6ef360f97c7d93d6b7521c9215`、tag `build-win-wp4-baseline-20270102a`；包内 `baseline/manifest.json` 为 `state=active`、16 条 `screenshots`、`pages` 含 `reader`，16 张基线 PNG 均在包内 |
| Windows 真机默认 `all`（`build-win-wp4-baseline-20270102a`，`report-0.1.0-20270102-172630.zip`，`run_id=20270102-172630-c8dbaadf`，报告 zip SHA-256 `d9393d9cb0a005a5f6339ea51bba14565a4e437a650733cf4491d0d362163dc6`） | `PASS`（34,086 ms；7 个场景全部通过；`pack_hash` 39 项通过；`fixture_port=52041`）；`baseline_state=active`，16 张候选/16 项比较全部 `pass`、`diff_ratio=0`、`diff_count=0`；16 张候选与包内基线逐字节 SHA-256 相同；`reader-ui/*` 与全部截图步骤 `pass`；证据 `docs/test/evidence/windows-real-test-wp4-baseline-20270102/` |

## 4. 文档缺口与口径反馈

1. `tools/windows-real-test/README.txt` 的“520x480 目标会按 min_window_clamped 记 skip”与 WP3/WP4 真机报告（520×480 候选均 `pass`，650×600 物理）矛盾，已修正为“低于声明 min-width 的口径偏差；无法达到目标客户区时才 skip”。520×480 是否保留为正式覆盖仍需评审。
2. 基线 manifest 的 `pages` 在 `XY-IMPL-110` 增加 reader 截图后只列了 `shelf/discover/search`，本次已补 `reader`。
3. 基线确认前只存在候选图与 `pending` 说明，没有记录“确认人/确认日期/来源构建”的字段；本次在 `note` 与本文记录来源，后续若需审计可考虑给 manifest 增加结构化来源字段（本次不改 schema）。
4. 搜索页候选图仅为页面壳；基线冻结不等于搜索结果行高/结果截图已验证，仍保持原保留项。

## 5. 未验项与保留边界

- 本次未改比较脚本，本地未执行 PowerShell 比较；`state=active` 路径已由新测试包在 Windows 真机默认 `all` 复验确认（16 项全 `pass`、`diff_count=0`），证据见 `docs/test/evidence/windows-real-test-wp4-baseline-20270102/`。
- 截图基线冻结项关闭；高 DPI 125%/150% 与字体回退观感仍为人工项，`discover-shelf` 切换、搜索 78px 行高断言与专属截图、520×480 口径、`external-*`、性能阈值冻结继续保留，不写成通过。
