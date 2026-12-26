# 依赖治理轻量任务报告（remote-deps-governance）

## 0. 基本信息

| 项目 | 值 |
|------|-----|
| 基线提交（`origin/main`） | `a1c8a894a2279a95c2f550a02fb7ca27d6410b0c`（`a1c8a89`，fetch 后确认未前进） |
| 任务分支 | `task/deps-governance-a1c8a89`（从 `origin/main` 新建） |
| 执行日期 | 2026-12-27（+08） |
| 主机参数 | Ubuntu 24.04.5 LTS，x86_64，内核 `6.6.69-cube.guest.3.3.1.2`；AMD EPYC 9K65（系统 5 核，cgroup 硬限 **4 核** `400000/100000`）；内存 8.2 GiB（cgroup 硬限 **8 GiB** `8589934592`，无 Swap）；125 GB overlay（可用 113 GB）；rustc/cargo `1.99.1` |
| 工具版本 | `cargo-audit 0.23.0`、`cargo-deny 0.22.3`、`cargo-outdated 0.20.0`（本轮通过 `cargo install --locked` 新装） |
| 前置条件 | `task/m5-4-slice-test` 已完成推送、无运行中的 cargo 进程，未发生 CPU/内存/Cargo 缓存争抢 |
| 任务边界 | 仅文档/证据/NOTICE 口径；**未改业务源码、未升级生产依赖、未改 Cargo.lock、未推送 main、未 force push** |

复现命令（工具安装）：

```bash
cargo install cargo-audit --locked   # 0.23.0
cargo install cargo-deny --locked    # 0.22.3
cargo install cargo-outdated --locked # 0.20.0
```

证据附件（同目录）：`remote-deps-cargo-audit.txt`、`remote-deps-cargo-deny.txt`、`remote-deps-cargo-outdated.txt`。

---

## 1. 安全公告复核结果与旧报告差异

### 1.1 本次官方工具复核（`cargo audit`）

`cargo audit` 使用 RustSec advisory-db **1691 条公告**（`bc59f0e1`，2026-12-24），扫描 `Cargo.lock` **410 个依赖**：

- **9 条实际安全漏洞**（`error: 9 vulnerabilities found!`）：`zip` 6、`sevenz-rust` 1、`libsqlite3-sys` 1、`rquickjs-sys` 1。与旧报告的 9 条实际漏洞**逐条完全一致**（RUSTSEC 编号、crate/版本、修复版本均相同）。
- **3 条 unmaintained 信息性告警**（`warning: 3 allowed warnings found`）：`chrono 0.4.46`、`fxhash 0.2.1`、`sevenz-rust 0.6.1`。

### 1.2 与旧报告（`remote-report.md` / `remote-evidence-audit.md`）的差异

| 对比项 | 旧报告（自写脚本 × advisory-db 1674 条） | 本次（`cargo audit` × 1691 条） | 差异说明 |
|--------|------------------------------------------|--------------------------------|----------|
| 实际安全漏洞 | 9 条 | **9 条** | 完全一致，无新增、无消失 |
| unmaintained（计入「受影响」） | 4 条（含 `ring` RUSTSEC-2025-0007） | **3 条** | **关键差异**：`RUSTSEC-2025-0007`（*ring* unmaintained）已于 `2025-02-22` **withdrawn**（作者将安全维护移交给 rustls 团队）；旧脚本按文件名匹配未排除 `withdrawn` 字段，误计入。官方工具正确排除 |
| 「受影响公告」总数 | 13（9+4） | **12（9+3）** | 仅因上述 `ring` 撤回公告，实质结论不变 |
| 另 21 条 unsound/unmaintained 信息性告警 | 21 条（自写脚本宽松区间匹配） | 官方 `cargo audit` 不输出 | 属 `unsound` 等信息性类别，与 9 条漏洞**无重叠、不重复计数**；不作为本轮治理对象 |

> 结论：旧报告「13 条受影响 = 9 漏洞 + 4 unmaintained」的口径需按官方工具修正为 **9 漏洞 + 3 unmaintained（ring 公告已撤回）**；其余 21 条信息性告警维持不计入。

### 1.3 9 条实际安全漏洞明细表

| # | crate / version | RUSTSEC 编号 | 类别 / CVSS | 修复版本 | 实际调用文件与行号 | 不可信输入触发面 | 可达性判定 | 建议优先级 |
|---|----------------|--------------|-------------|----------|-------------------|------------------|------------|------------|
| 1 | `rquickjs-sys 0.13.0` | **RUSTSEC-2026-0709** | memory-corruption / code-execution（quickjs-ng UAF） | `>= 0.15.0` | `crates/xy-js/src/js.rs:342,358,511`；`crates/xy-reader-js/src/worker.rs:77-78`；`crates/xy-reader-js/src/runtime_eval.rs:8,78,83` | **是**：直接执行用户导入/网络书源的 JS 脚本 | **高（实际可达）** | **P0** |
| 2 | `sevenz-rust 0.6.1` | **RUSTSEC-2026-0245** | file-disclosure（解压路径遍历，CVSS 8.3） | **无补丁版本** | `crates/xy-js/src/host.rs:260,265,306,310,351,353`；`crates/xy-reader-js/src/host/archive.rs:79,84,125,129,170,172` | 书源 JS 可经 `un7z_file` 触发 7z 解压 | **低**：公告缺陷在 `decompress_impl`（`de_funcs.rs::101`，供 `decompress*` API），本项目只用 `SevenZReader::for_each_entries` 自行校验并写文件，未调用受影响 API；但无补丁且已 unmaintained | **P1**（替换/移出） |
| 3 | `libsqlite3-sys 0.30.1` | **RUSTSEC-2026-0459** | memory-exposure（CVE-2026-119375，CVSS 6.8） | `>= 0.39.0`（bundled SQLite ≥3.54.0） | `crates/xy-storage/Cargo.toml:10`、`crates/xy-reader-store/Cargo.toml:15`（`rusqlite 0.32` + `bundled`）；`crates/xy-storage/src/lib.rs:248`；`crates/xy-reader-store/src/database/connection.rs:38` | 需打开攻击者可控的 `.db` + 异 page size `-wal` 文件对；当前仅打开应用自有数据库，备份恢复为 JSON 快照（`backup_store.rs:200`） | **低（未确认生产可利用）**：bundled 配置属实受影响，但无外部 `.db`/`-wal` 导入入口 | **P1** |
| 4 | `zip 2.6.1` | **RUSTSEC-2026-0369** | privilege-escalation（符号链接权限，CVSS 9.1） | `>= 9.0.0` | `crates/xy-js/src/host.rs:226,343`；`crates/xy-reader-js/src/host/archive.rs:45,162` | 书源 JS 可经 `unzip_file` 提供 ZIP | **不可达**：仅 `ZipArchive::extract()` / `ZipStreamReader::extract()`；本项目用 `by_index()` 手动写文件 | **P2**（随 zip 升级一并解决） |
| 5 | `zip 2.6.1` | **RUSTSEC-2026-0367** | privilege-escalation（SUID/SGID，CVSS 7.3） | `>= 9.0.0` | 同上 | 同上 | **不可达**：仅 `ZipArchive::extract()`，本项目不设置 Unix 权限 | **P2** |
| 6 | `zip 2.6.1` | **RUSTSEC-2026-0368** | privilege-escalation（符号链接越界） | `>= 9.0.0` | 同上 | 同上 | **不可达**：仅 `ZipArchive::extract()`；项目用 `enclosed_name()` 校验 | **P2** |
| 7 | `zip 2.6.1` | **RUSTSEC-2026-0429** | denial-of-service（symlink 大尺寸 abort，CVSS 7.5） | `>= 9.0.0` | 同上 | 同上 | **不可达**：仅 `ZipArchive::extract()` | **P2** |
| 8 | `zip 2.6.1` | **RUSTSEC-2026-0545** | crypto-failure（AES HMAC 未校验，CVSS 6.5） | `>= 9.0.0` | 同上 | 同上 | **不可达**：需 `aes-crypto` feature + `by_name_decrypt`；本项目 zip 仅 `default-features=false, features=["deflate"]` | **P2** |
| 9 | `zip 2.6.1` | **RUSTSEC-2026-0548** | privilege-escalation（本地头/中央目录差异） | `>= 9.0.5` | 同上 | 同上 | **不可达**：仅 `ZipStreamReader::visit/extract`；本项目未使用 `ZipStreamReader` | **P2** |

### 1.4 4 条 unmaintained（信息性，含已撤回项说明）

| crate / version | RUSTSEC 编号 | 状态 | 调用位置 | 备注 |
|----------------|--------------|------|----------|------|
| `chrono 0.4.46` | RUSTSEC-2026-0543 | **现行计入** | 传递依赖 | 无补丁版本；信息性告警 |
| `fxhash 0.2.1` | RUSTSEC-2025-0057 | **现行计入** | `crates/xy-rule`、`crates/xy-reader-rule`、`crates/xy-reader-js` | 无补丁版本；信息性告警 |
| `sevenz-rust 0.6.1` | RUSTSEC-2026-0246 | **现行计入** | 见 1.3 #2 | 与 0245 属同一 crate 的不同公告，不重复计为漏洞 |
| `ring 0.17.14` | RUSTSEC-2025-0007 | **已撤回，不计入** | `reqwest` rustls 传递依赖 | `withdrawn = "2025-02-22"`；rustls 团队接管安全维护；仅旧报告脚本误计 |

> 计数口径提醒：**9 条实际漏洞 + 3 条现行 unmaintained = 12 条**（旧报告的 13 条含已撤回的 ring）。另 21 条 unsound 信息性告警单列、不与上述数字相加。

---

## 2. 调用路径与可达性分析（zip / 7z 是否处理用户可提供的压缩包）

**结论：确实处理用户可提供的 ZIP/7z 文件，但入口受 JS 宿主 API 与 cache 目录约束；6 条 zip 公告与 1 条 sevenz-rust 公告指向的易受攻击 API 均未被直接调用，现有解压路径自带路径穿越与体积限制。**

调用链（两套并行实现，代码几乎一致）：

1. **文件来源**：`download_file(url)`（旧 `crates/xy-js/src/host.rs:1649-1659`；新 `crates/xy-reader-js/src/host/dispatch_io.rs:78-88`）经 `do_http` 下载内容写入 `cache_dir()`（`std::env::temp_dir()/xingyue-s2-cache`），文件名由 URL 的 MD5 派生；`ext` 仅当 URL 含 `.zip` 时为 `zip`。注意此处使用 `r.text.as_bytes()` 而非原始字节，二进制 ZIP/7z 完整性依赖文本内容保真度。
2. **JS 宿主 API 分派**：`unzip_file` / `un7z_file` / `unarchive_file` / `get_zip_string_content` / `get_zip_byte_array_content` / `get_7z_string_content` / `get_7z_byte_array_content`（`crates/xy-js/src/host.rs:1693-1731`；`crates/xy-reader-js/src/host/dispatch_io.rs:116-156`），路径经 `safe_cache_path()` 限制在 `cache_dir()` 内（拒绝空名、`..`、绝对路径：`host.rs:194`、`archive.rs:18`）。
3. **解压实现**：`unpack_archive()` 读取前 6 字节魔数 `PK\x03\x04` / `7z\xBC\xAF\x27\x1C` 分派（旧 `host.rs:325-338`；新 `archive.rs:144-157`）：
   - `extract_zip`（旧 `host.rs:223-258`；新 `archive.rs:43-76`）：`zip::ZipArchive::new` → `by_index(i)` → `entry.enclosed_name()` 做路径穿越校验（返回 `None` 则 `zip_path_traversal_blocked`）→ 单条 ≤32 MiB、总 ≤128 MiB（`ARCHIVE_MAX_TOTAL`）、条目 ≤2048。**未调用 `ZipArchive::extract()` 或 `ZipStreamReader`**，且未设置 Unix 权限位。
   - `extract_7z`（旧 `host.rs:260-323`；新 `archive.rs:78-142`）：`SevenZReader::open` → `for_each_entries` → 将 `\` 归一化为 `/`，组件级拒绝 `ParentDir`/`RootDir`/`Prefix`（`7z_path_traversal_blocked`）→ 单条 ≤32 MiB、总 ≤128 MiB、条目 ≤2048。**未调用 `sevenz_rust::decompress*` / `decompress_impl`**。
   - `read_named_zip_entry` / `read_named_7z_entry`（旧 `host.rs:341-378`；新 `archive.rs:160-187`）：仅按名读取单条至 `limited_read`（≤32 MiB），不落盘解压。

**判定**：这两个 crate 的解压路径确实可被不可信书源 JS 触发（书源可下载压缩包并请求解压），但正因为项目未使用各公告指向的高危 `extract` / `decompress_impl` API，且自建了路径/体积防护，**不能凭依赖树命中就判定为生产可利用**；反过来，自建解压逻辑的正确性需另行审计，且 `sevenz-rust` 无补丁+unmaintained、`zip` 跨大版本升级不可避免，仍建议在后续任务中按第 4 节升级。

---

## 3. `cargo-deny` / `cargo-audit` / `cargo-outdated` 执行结果

| 工具 | 命令 | 结果 |
|------|------|------|
| `cargo-audit 0.23.0` | `cargo audit --no-fetch` / `cargo audit --json` | **FAILED（9 vulnerabilities, 3 allowed warnings）**；首次 `--json` 未带 `--no-fetch` 时 yanked 检查因代理超时报错，但漏洞清单完整输出 |
| `cargo-deny 0.22.3` | `cargo deny check`（现状，无 `deny.toml`） | **FAILED**：`advisories FAILED, bans ok, licenses FAILED, sources ok`（回退默认配置，拒绝所有未显式允许的许可；并报出 9 条漏洞 + 3 条 unmaintained） |
| `cargo-deny 0.22.3` | `cargo deny --config <候选> check licenses bans sources` | **bans ok, sources ok, licenses FAILED**（仅 1 项：`error[unlicensed] xy-reader-source = 0.1.0 is unlicensed`） |
| `cargo-deny 0.22.3` | `cargo deny --config <候选> check advisories` / `check` | **advisories FAILED**（9 条真实漏洞 + 3 条 unmaintained，**未做任何 ignore**）→ 整体 `cargo deny check` **未通过** |
| `cargo-outdated 0.20.0` | `cargo outdated --workspace --format json` | 输出 18 条安全治理相关重点依赖过时记录；关键与安全相关：`zip 2.6.1→9.10.1`、`rusqlite 0.32.1→0.44.0`、`libsqlite3-sys 0.30.1→0.41.0`、`rquickjs/rquickjs-sys 0.13.0→0.15.0`、`reqwest 0.12.28→0.13.5`；并提示 `reqwest 0.13.5` 移除 `rustls-tls*`、`zip 9.10.1` 移除 `deflate-miniz` |

候选 `deny.toml` 全文（含许可白名单、bans、sources；`[advisories]` **不 ignore 任何真实漏洞**）见 `remote-deps-cargo-deny.txt`。因 9 条真实漏洞客观存在，`cargo deny check` 在不忽略真实漏洞的前提下**无法通过**，按任务约束**未提交 `deny.toml`**（避免提交必然失败或靠 blanket ignore 掩盖漏洞的配置）。

---

## 4. NOTICE / deny.toml / CI 现状核对与修正说明

**现状核实**：

- 仓库根目录**无 `deny.toml`**，也无 `.cargo/config.toml`。
- `.github/workflows/ci.yml` 全文（36 行）**无 `cargo-deny` / `cargo-audit` / 许可白名单步骤**；文件头部注释甚至明确写明「本文件只做等价命令清单；首次启用 CI 后须以实际运行结果回填（未跑不得写"已由 CI 验证"）」。
- `NOTICE:36` 原有「**CI 使用 cargo-deny 做许可白名单检查**」与仓库现状不符，属未落地的过早声明。
- 其他文档中的相关表述均属**规划/决策**而非"已启用"：`docs/adr/XY-ADR-0001:31,46`、`docs/adr/XY-ADR-0005:41,82`（"待随 cargo deny 固化"）、`docs/design/星阅跨平台阅读器-项目设计文档-v2.2.md:699,749,775`。

**本轮修正**：已将 `NOTICE:35-36` 改为：

> 实际随版本二进制分发或静态链接的第三方组件及其许可，以对应发布版本的 Cargo.lock / SBOM 与发布说明为准；**当前尚未在 CI 接入 cargo-deny 许可白名单检查，相关接入属规划项（见 docs/adr/XY-ADR-0001 与 XY-ADR-0005），不得视为已启用。**

**建议版 CI 接入方案（供主工作区评估，本轮未提交）**：

1. 先补齐 `crates/xy-reader-source/Cargo.toml` 的 `license = "GPL-3.0-or-later"` 字段，消除 `error[unlicensed]`。
2. 采用 `remote-deps-cargo-deny.txt` 中的候选 `deny.toml`，先以 `cargo deny check licenses bans sources` 接入 CI（此时可通过）。
3. 完成第 5 节组 A~D 升级、9 条漏洞清零后，再在 CI 启用 `cargo deny check`（含 `advisories`）；过渡期如必须启用，只允许带具体 RUSTSEC 编号、理由和到期日的限时 `ignore`，**禁止 blanket ignore**。

---

## 5. 后续升级拆分方案（可直接另开实施任务）

| 分组 | 涉及 crate / 目标版本 | 修复公告 | 预计 API 断裂点 | 需同步修改的模块 | 应运行的测试与门禁 | 优先级 |
|------|----------------------|----------|-----------------|------------------|--------------------|--------|
| **A** | `rquickjs` / `rquickjs-sys` `0.13 → 0.15`（`rquickjs-core`、`rquickjs-macro` 同步） | RUSTSEC-2026-0709 | `Runtime`/`Context` 初始化、`bindgen` feature、host function 签名、`EvalOptions` | `crates/xy-js/src/js.rs`、`crates/xy-reader-js/src/{worker.rs,runtime_eval.rs,host/*}`；`spikes/s6-rquickjs013`（非 workspace，按需） | `cargo test -p xy-js -p xy-reader-js`、`cargo test --workspace`、`apps/reader-slice cargo test`、`ui_gate.py`、`engine_gate.py` | **P0** |
| **B** | `zip 2.6.1 → 9.10.1` | 6 条（0367/0368/0369/0429/0545/0548） | feature `deflate-miniz` 已移除（改用 `deflate`）；`ZipArchive`/`ZipFile` 签名；新增 `enforce_header_consistency` 建议显式开启 | `crates/xy-js/src/host.rs`、`crates/xy-reader-js/src/host/archive.rs`、`crates/xy-reader-app/tests/e3_js_compat.rs`、`crates/xy-js/tests/rule_js.rs`；spikes | 归档相关单测 + `cargo test --workspace` + slice 测试 + 双门禁 | **P1** |
| **C** | `sevenz-rust 0.6.1` → 维护中的替代/fork，或移除 7z 解压支持 | RUSTSEC-2026-0245、0246（无补丁） | `SevenZReader`/`for_each_entries` 签名与错误类型 | 同 B 的两处 `extract_7z` / `read_named_7z_entry` 及 JS host API 兼容层（需评估是否保留 `un7z_file` 等 API） | 同 B，另加压缩格式分派冒烟 | **P1** |
| **D** | `rusqlite 0.32.1 → 0.41+`（`libsqlite3-sys ≥0.39.0`，bundled SQLite ≥3.54.0） | RUSTSEC-2026-0459 | `params`/`Row`/`Transaction` 少量签名变化；MSRV 提升（`libsqlite3-sys 0.39` 需 Rust ≥1.88、`rusqlite 0.41` 需 ≥1.89，当前 1.99.1 满足） | `crates/xy-storage/src/lib.rs`、`crates/xy-reader-store/src/database/**`（connection、mappers、stores 约 20 文件）、`apps/reader-slice` 依赖 | `cargo test -p xy-storage -p xy-reader-store`、`cargo test --workspace`、slice 测试 + 双门禁 | **P1** |
| **E** | `chrono 0.4.46`、`fxhash 0.2.1`、`ring 0.17.14`（已撤回）、21 条 unsound 信息性 | 信息性，无安全漏洞 | 视替换目标而定（如 `fxhash→rustc-hash`、`chrono→jiff/time`） | 按实际引用点逐个评估 | 对应 crate 单测 | **P2**（非本轮） |
| **F** | 配置治理：`crates/xy-reader-source/Cargo.toml` 补 `license`；提交候选 `deny.toml` 并分阶段接入 CI | — | 无 | `NOTICE`（本轮已修正）、`deny.toml`、`ci.yml` | `cargo deny check licenses bans sources` → 升级完成后 `cargo deny check` | **P1** |

> 本轮**不要求直接升级**，也未修改任何依赖版本或 `Cargo.lock`；过时依赖仅列与上述安全治理相关的重点，未要求一次性批量升级其余版本。

---

## 6. 未执行项、失败项、环境受限项及原因

| 类别 | 项目 | 原因 / 说明 |
|------|------|-------------|
| **失败（预期，按约束保留）** | `cargo deny check`（现状与候选配置） | `advisories FAILED`（9 条真实漏洞）、`licenses FAILED`（`xy-reader-source` 缺 license 字段）；按约束未 ignore 真实漏洞、未提交必然失败的 `deny.toml` |
| **失败（预期）** | `cargo audit` | 检出 9 vulnerabilities，退出码 1，属审计发现而非工具故障 |
| **环境受限** | `cargo audit --json` 的 yanked 检查 | 首次未带 `--no-fetch` 时因沙箱代理超时报 `registry: request could not be completed in the allotted timeframe`；漏洞/告警数据已完整输出，改用 `--no-fetch` 得到完整文本结果。yanked 状态核查未成功执行 |
| **未执行（非本任务范围）** | Android NDK / 10 crate `aarch64-linux-android check` | 本任务为依赖治理轻量调查，不含交叉编译；且环境无 NDK / `aarch64-linux-android` target |
| **未执行（按约束）** | 依赖升级、Cargo.lock 变更、业务源码修改、CI/deny.toml 提交 | 任务明确禁止；仅给出方案与候选配置 |
| **未复核** | `unsound` 类 21 条信息性告警的逐条可利用性 | 与 9 条实际漏洞无重叠，属信息性类别，不作为本轮治理对象 |

---

## 7. 主工作区需另行处理的事项

本轮**未发现业务代码缺陷**，但有以下**依赖与配置问题**需主工作区另行开任务处理：

1. **P0**：`rquickjs-sys 0.13.0` 的 RUSTSEC-2026-0709 位于不可信书源 JS 的直接执行路径，建议优先按组 A 升级至 `0.15.0`。
2. **P1**：`sevenz-rust 0.6.1`（无补丁、unmaintained）与 `zip 2.6.1`（6 条）、`libsqlite3-sys 0.30.1`（1 条）按组 B/C/D 升级。
3. **P1**：`crates/xy-reader-source/Cargo.toml` 缺少 `license` 字段，导致 `cargo deny check licenses` 失败，需补齐。
4. **P1**：`NOTICE` 的 cargo-deny 声明本轮已修正；后续按第 4 节方案落地 `deny.toml` 与 CI 接入（不可在 9 条漏洞清零前以忽略真实漏洞的方式强行通过）。
