# ADR-0020 Phase 2 验证证据

日期：2026-12-31
分支：`task/adr0020-search-session-20261231`

## 本地轻量验证

- `cargo fmt --all` 与 `cd apps/reader-desktop && cargo fmt -- --check`：通过。
- `cargo check -p xy-reader-app --lib --offline`：通过，0 warning。
- `cargo test -p xy-reader-app --lib --offline`：47 passed / 0 failed；搜索相关 9 项（含新增会话 5 项：暂停继续单次防连点、停止终态拒绝继续与令牌取消、新搜索替换取消旧会话、Draining 投影、取消令牌状态）。
- `cargo test -p xy-reader-source --offline`：40 passed / 0 failed（lib 18、phase1 7、content 5、core 6、failures 4），验证 `SyncSource::search_session` 超时语义调整未回归。
- `cargo check --manifest-path apps/reader-desktop/Cargo.toml --offline`：通过。
- `cargo check --manifest-path apps/reader-desktop/Cargo.toml --tests --offline`：通过、0 warning。
- `python3 tools/engine_gate.py`：`v1.6 members=15 target_crates=11/11`，errors=0 warnings=0。
- `python3 tools/ui_gate.py`：`app.slint=752`，errors=0 warnings=0。
- `git diff --check`：通过。

## 覆盖边界

- App 会话：暂停→继续仅一次、停止终态不可继续、新搜索替换取消旧会话、Draining 事件投影、旧流式 API 回归。
- 桌面：搜索 lane 独立线程/有界事件队列代码路径；16ms drain 当前代次并单帧合并刷新；停止即时刷新；绑定状态码测试。
- 未执行：Xvfb/Windows 真机 GUI 交互；换源两轮/补齐、批量校验、共享 runtime 与压测（归 Phase 3～6）。

## GitHub Actions

- 最终通过：run `52915562478`（`ci.yml` #104，commit `d7e7d84`，分支 `task/adr0020-search-session-20261231`）：**success**（总时长 8m 2s，`fmt-test-gates` 7m 57s）。
- 迭代失败：run `52914661473`（#103，commit `aa5acee`）因独立桌面壳 `cargo fmt -- --check` 失败；根 `cargo fmt --all` 不覆盖被排除的 `apps/reader-desktop`，在桌面目录单独格式化后 #104 转绿。
- 说明：CI 通过不等同于 Xvfb/Windows 真机 GUI 验收；Phase 2 GUI 交互验证仍未执行。
