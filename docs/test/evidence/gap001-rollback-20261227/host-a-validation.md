# GAP-001 修复主机 A（当前 4 GiB 云主机）验证记录

- 日期：2026-12-27
- 基线：`main 57cc6e3`（工作树基于该提交）
- 分支：`task/gap001-settings-rollback`
- 环境：当前主机约 2 vCPU / 4 GiB RAM / 无 swap，`CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target`
- 说明：按两台主机分工，本机只做改动、定向测试、fmt/门禁与桌面壳编译检查；根 workspace 全量与 `apps/reader-desktop` 完整测试交 8 GiB 主机 B 执行。

## 已执行命令与真实结果

| 命令 | 退出码 | 结果 | 日志 |
|---|---:|---|---|
| `cargo test -p xy-reader-app --lib --offline -j 1` | 0 | **25 passed / 0 failed / 0 ignored**（含新增 3 项设置回滚单测） | `host-a-app-lib.txt` |
| `cargo test -p xy-reader-app --test c_reading_resume --offline -j 1` | 0 | **12 passed / 0 failed**（原 VS-01/VS-02 成功路径不回归） | `host-a-c_reading_resume.txt` |
| `cargo test -p xy-reader-app --test c_reading_settings_rollback --offline -j 1` | 0 | **1 passed / 0 failed**（真实视口失败触发保存成功+重排失败回滚；DB/current/Reader 设置/页码/偏移/重启/成功恢复断言） | `host-a-c_reading_settings_rollback.txt` |
| `cargo check --tests --offline -j 1`（在 `apps/reader-desktop`） | 0 | **编译检查通过**（`Finished dev profile`；Slint 既有未使用组件 warning 非本改动；未执行链接与桌面测试二进制） | 终端输出未落盘，结果按本次会话记录 |
| `cargo fmt --all -- --check` + `apps/reader-desktop/cargo fmt -- --check` | 0 | 通过 | 终端输出 `FMT_OK` |
| `python3 tools/ui_gate.py` | 0 | `app.slint=741 行；errors=0 warnings=0` | 终端 |
| `python3 tools/engine_gate.py` | 0 | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor'] errors=0 warnings=0` | 终端 |

## 受限/未执行项（不冒充通过）

1. **`apps/reader-desktop` 完整 `cargo test`**：当前 4 GiB 主机在链接 `xingyue-reader-desktop` 测试二进制时，`rustc` 常驻约 3.3–3.4 GiB RSS，系统可用内存降到约 5–9 MiB，链接停在单代码生成单元约 7 分钟未完成；为避免 OOM 已停止该进程。已改用 `cargo check --tests` 通过编译检查；**24+ 既有测试 + 3 项新增错误文案单测的实际运行交主机 B**。
2. **根 workspace 全量 `cargo test --workspace --no-fail-fast`**：未在本机运行（4 GiB 资源不适配），交主机 B。
3. **Android NDK / `aarch64-linux-android` check**：当前环境无 NDK，未执行。
4. **fixture 200 源**：当前环境无 `corpus/private/unique.json`，未执行。
5. **托管 GitHub Actions**：未实跑；本机等价命令如上。