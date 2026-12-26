# Phase 5 书源管理双栏与导入弹窗实测证据（2026-12-26）

- 环境：`vm`，Xvfb `:101` 1920×1080，窗口 1280×800（默认）及通过 `window-state.conf` 以 880×640、720×520 启动；fixture 数据目录 `/home/user/ui-p5-data`，`XINGYUE_SLICE_SEED_SOURCES_DEMO=1`（库内无书源时写入 5 条演示书源：示例书源/本地测试源/墨香书阁/旧站快照/备用书源）。
- 入口：启动书架 → 右上头像账户菜单 →「书源管理」（`01-account-menu.png`、`02-sources-initial-1280.png`）。

## 1280×800

- 初始双栏：页头返回/「书源」/「导入书源」；左栏搜索 + `全部 5 / 已启用 4 / 已停用 1` chips + 5 条书源行（行内开关居中）；右栏空态「选择左侧书源」。
- 选中示例书源：详情头（图标/名称/已启用 pill/更多）完整显示；五项校验「搜索✓ 详情✓ 目录✓ 正文✓ 发现部分」；名称/分组两列、地址/备注整行、发现分类开关、重置/保存修改（`03-source-example-selected.png`）。
- 行内启停：点击示例书源开关 → 计数 `全部 5 / 已启用 3 / 已停用 2`，行开关关闭，详情 pill「已停用」，五项校验全部变为「—」，底部 toast「已停用「示例书源」」（`04-toggle-off-toast.png`）；再次点击恢复启用。
- 筛选联动：切「已停用」仅显示旧站快照，且原选中示例书源被移出可见列表后详情自动收起为空态（`05-filter-disabled-cleared.png`）；切回「全部」选中墨香书阁 → 五项校验「搜索✓ 详情✓ 目录✓ 正文— 发现✓」（`06-source-moxiang-partial.png`）。
- 导入弹窗：点击「导入书源」打开模态（textarea、Legado 说明条、取消/开始导入，`07-import-dialog.png`）；空提交 → 弹窗内错误条「导入内容为空」（`08-import-empty-error.png`）；输入 `{bad` → 「JSON 解析失败：key must be a string at line 1 column 2」（`09-import-badjson-error.png`）；输入合法 Legado 单对象 JSON `[{"bookSourceName":"JsonSource","bookSourceUrl":"https://example.com/jsonsrc","ruleSearch":{"bookList":"//a"}}]` → 弹窗关闭、列表新增 JsonSource、计数 `全部 6 / 已启用 5 / 已停用 1`、toast「导入完成：新增 1，更新 0，失败 0」（`11-import-success-toast.png`）。
- 保存/校验/更多：选中 JsonSource（五项：搜索✓ 发现部分，其余—）→ 点击保存修改 toast「已保存「JsonSource」」（`12-save-toast.png`）；点击重新校验 toast「已重新校验「JsonSource」」（`13-recheck-toast.png`）；点击更多 toast「当前书源暂无可用的更多操作」（`14-more-toast.png`）。
- 搜索过滤：输入 `local` → 仅剩本地测试源（按地址匹配），原选中 JsonSource 被过滤后详情收起为空态（`15-search-local.png`）。

## 880×640

- `window-state.conf`：`width=880`、`height=640` 启动；书源管理为双栏，左栏 6 条可在列表内滚动（`16-sources-880x640.png`）。
- 选中示例书源（`17-source-selected-880x640.png`）；右栏详情可滚动到底部露出「重置 / 保存修改」（`17b-detail-scrolled-880x640.png`）。

## 720×520

- `window-state.conf`：`width=720`、`height=520` 启动；书源管理为单列全宽列表（`18-sources-720x520.png`）。
- 点击示例书源 → 居中详情模态（带返回、遮罩、内部可滚动）（`19-source-modal-720x520.png`）；模态向下滚动到底部可见发现分类开关与「重置 / 保存修改」（`19b-source-modal-bottom-720x520.png`）；点击返回箭头关闭模态回到单列列表（`19c-modal-closed-720x520.png`）。
- 导入弹窗在 720×520 下居中完整显示，不溢出（`20-import-dialog-720x520.png`）。

## 门禁 / 构建 / 测试

- `python3 tools/ui_gate.py`：`ui_gate: app.slint=703 行；errors=0 warnings=0`。
- `taskset -c 0 cargo build -j 1 --manifest-path apps/reader-slice/Cargo.toml`：成功（最终 3m54s；仅既有 ReaderPage `ReaderAction` 未使用警告）。
- `taskset -c 0 cargo test -j 1 --manifest-path apps/reader-slice/Cargo.toml`：`23 passed; 0 failed; 2 ignored`。
- 归档截图：`phase5-sources/` 共 22 张（01–09、11–20，跳过未使用的 10）。