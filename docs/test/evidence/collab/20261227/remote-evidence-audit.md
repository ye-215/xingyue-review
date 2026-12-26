# 依赖、许可证、安全公告审计证据（remote）

## 1. Cargo.lock 依赖统计（deps_summary 头 + 重复版本）

```text
Cargo.lock 包总数: 410
registry 包: 388  本地/workspace 包: 22

=== 本地/workspace 包 ===
  p015-typography 0.0.1
  s3-render 0.0.1
  s4-local-books 0.1.0
  xy-cli 0.0.1
  xy-domain 0.0.1
  xy-js 0.0.1
  xy-local 0.0.1
  xy-net 0.0.1
  xy-reader 0.0.1
  xy-reader-app 0.0.1
  xy-reader-js 0.0.1
  xy-reader-model 0.0.1
  xy-reader-net 0.0.1
  xy-reader-platform 0.0.1
  xy-reader-rule 0.0.1
  xy-reader-source 0.1.0
  xy-reader-store 0.0.1
  xy-render 0.0.1
  xy-rule 0.0.1
  xy-source 0.0.1
  xy-storage 0.0.1
  xy-text 0.0.1

=== 重复版本包（多版本并存）===
  base64: 0.22.1, 0.23.1
  bit-set: 0.6.0, 0.8.0
  bit-vec: 0.7.0, 0.8.0
  bitflags: 1.3.2, 2.13.2
  cpufeatures: 0.2.17, 0.3.2
  getrandom: 0.2.17, 0.4.4
  hashbrown: 0.14.5, 0.17.2
  miniz_oxide: 0.8.9, 0.9.1
  phf: 0.11.3, 0.13.1
  phf_codegen: 0.11.3, 0.13.1
  phf_generator: 0.11.3, 0.13.1
  phf_macros: 0.11.3, 0.13.1
  phf_shared: 0.11.3, 0.13.1
  png: 0.17.16, 0.18.1
  rand: 0.8.8, 0.10.5
  rand_core: 0.6.4, 0.10.1
  shlex: 1.3.0, 2.0.1
  syn: 2.0.119, 3.0.10
  windows-link: 0.2.1, 0.101.0
  windows-sys: 0.52.0, 0.61.2, 0.101.0
```

## 2. 直接第三方依赖（44 个）

```text
直接第三方依赖（去重）: 44
  aes                          req=['0.8'] locked=['0.8.4']
  base64                       req=['0.22'] locked=['0.22.1', '0.23.1']
  brotli                       req=['9'] locked=['9.1.6']
  bytes                        req=['1'] locked=['1.12.2']
  cbc                          req=['0.1'] locked=['0.1.2']
  chrono                       req=['0.4'] locked=['0.4.46']
  criterion                    req=['0.5'] locked=None
  des                          req=['0.8'] locked=['0.8.1']
  ebook-rs                     req=['0.23.1'] locked=None
  encoding_rs                  req=['0.8'] locked=['0.8.44']
  fancy-regex                  req=['0.16'] locked=['0.16.2']
  ferrous-opencc               req=['0.4.0'] locked=['0.4.0']
  h2                           req=['0.4'] locked=['0.4.21']
  hex                          req=['0.4'] locked=['0.4.3']
  hmac                         req=['0.12'] locked=['0.12.1']
  http                         req=['1'] locked=['1.6.0']
  httpdate                     req=['1'] locked=['1.0.4']
  md-5                         req=['0.10'] locked=['0.10.6']
  parley                       req=['0.14.0'] locked=['0.14.0']
  png                          req=['0.17'] locked=['0.17.16', '0.18.1']
  regex                        req=['1'] locked=['1.13.2']
  reqwest                      req=['0.12'] locked=['0.12.28']
  roxmltree                    req=['0.21'] locked=['0.21.3']
  rquickjs                     req=['0.9'] locked=['0.13.0']
  rusqlite                     req=['0.32'] locked=['0.32.1']
  rustls                       req=['0.23'] locked=['0.23.49']
  scraper                      req=['0.24'] locked=['0.24.0']
  serde                        req=['1'] locked=['1.0.230']
  serde_json                   req=['1'] locked=['1.0.157']
  sevenz-rust                  req=['0.6.1'] locked=['0.6.1']
  sha1                         req=['0.10'] locked=['0.10.7']
  sha2                         req=['0.10'] locked=['0.10.9']
  slint                        req=['=1.19.1'] locked=None
  slint-build                  req=['=1.19.1'] locked=None
  swash                        req=['0.2.11'] locked=['0.2.11']
  tempfile                     req=['3'] locked=['3.27.0']
  thiserror                    req=['2'] locked=['2.0.21']
  tiny-skia                    req=['0.12'] locked=['0.12.0']
  tokio                        req=['1'] locked=['1.55.0']
  ureq                         req=['2'] locked=None
  url                          req=['2'] locked=['2.5.9']
  uuid                         req=['1'] locked=['1.29.3']
  vello_cpu                    req=['0.5.0'] locked=['0.5.0']
  zip                          req=['2.6.1'] locked=['2.6.1']
```

## 3. 过时依赖（直接依赖 vs crates.io 最新稳定版）

```text
直接依赖最新版本对比（crates.io max_stable_version）
name                         locked         latest         license                  status
aes                          0.8.4          None           ERR:The read operation timed out ?
base64                       0.23.1         0.23.1         None                     OK
brotli                       9.1.6          9.1.6          None                     OK
bytes                        1.12.2         1.12.2         None                     OK
cbc                          0.1.2          0.2.1          None                     OUTDATED
chrono                       0.4.46         0.4.46         None                     OK
criterion                    ?              0.8.2          None                     OUTDATED
des                          0.8.1          0.9.0          None                     OUTDATED
ebook-rs                     ?              0.23.1         None                     OUTDATED
encoding_rs                  0.8.44         0.8.44         None                     OK
fancy-regex                  0.16.2         None           ERR:The read operation timed out ?
ferrous-opencc               0.4.0          0.4.0          None                     OK
h2                           0.4.21         0.4.21         None                     OK
hex                          0.4.3          0.4.3          None                     OK
hmac                         0.12.1         0.13.0         None                     OUTDATED
http                         1.6.0          1.6.0          None                     OK
httpdate                     1.0.4          1.0.4          None                     OK
md-5                         0.10.6         0.11.0         None                     OUTDATED
parley                       0.14.0         0.14.0         None                     OK
png                          0.18.1         0.18.1         None                     OK
regex                        1.13.2         None           ERR:The read operation timed out ?
reqwest                      0.12.28        0.13.5         None                     OUTDATED
roxmltree                    0.21.3         0.21.3         None                     OK
rquickjs                     0.13.0         0.15.0         None                     OUTDATED
rusqlite                     0.32.1         0.44.0         None                     OUTDATED
rustls                       0.23.49        0.23.49        None                     OK
scraper                      0.24.0         0.29.0         None                     OUTDATED
serde                        1.0.230        1.0.230        None                     OK
serde_json                   1.0.157        1.0.157        None                     OK
sevenz-rust                  0.6.1          0.6.1          None                     OK
sha1                         0.10.7         None           ERR:The read operation timed out ?
sha2                         0.10.9         0.11.3         None                     OUTDATED
slint                        ?              1.19.1         None                     OUTDATED
slint-build                  ?              1.19.1         None                     OUTDATED
swash                        0.2.11         0.2.11         None                     OK
tempfile                     3.27.0         3.27.0         None                     OK
thiserror                    2.0.21         2.0.24         None                     OUTDATED
tiny-skia                    0.12.0         0.12.0         None                     OK
tokio                        1.55.0         1.55.0         None                     OK
ureq                         ?              3.6.0          None                     OUTDATED
url                          2.5.9          2.5.9          None                     OK
uuid                         1.29.3         1.30.0         None                     OUTDATED
vello_cpu                    0.5.0          0.5.0          None                     OK
zip                          2.6.1          9.10.1         None                     OUTDATED

过时直接依赖数: 17 / 44
```

## 4. 核心依赖许可证抽样（crates.io version.license）

```text
核心直接依赖许可证（crates.io 最新版 version.license）
  aes                  latest=0.9.4      license=MIT OR Apache-2.0
  base64               latest=0.23.1     license=MIT OR Apache-2.0
  brotli               latest=9.1.6      license=BSD-3-Clause AND MIT
  cbc                  latest=0.2.1      license=MIT OR Apache-2.0
  chrono               latest=0.4.46     license=MIT OR Apache-2.0
  des                  latest=0.9.0      license=MIT OR Apache-2.0
  encoding_rs          latest=0.8.44     license=(Apache-2.0 OR MIT) AND BSD-3-Clause
  fancy-regex          latest=0.22.0     license=MIT
  ferrous-opencc       latest=0.4.0      license=Apache-2.0
  hmac                 latest=0.13.0     license=MIT OR Apache-2.0
  md-5                 latest=0.11.0     license=MIT OR Apache-2.0
  parley               latest=0.14.0     license=Apache-2.0 OR MIT
  png                  latest=0.18.1     license=MIT OR Apache-2.0
  regex                latest=None       license=ERR:TimeoutError
  reqwest              latest=None       license=ERR:TimeoutError
  roxmltree            latest=0.21.3     license=MIT OR Apache-2.0
  rquickjs             latest=0.15.0     license=MIT
  rusqlite             latest=0.44.0     license=MIT
  rustls               latest=0.24.0-dev.4 license=Apache-2.0 OR ISC OR MIT
  scraper              latest=0.29.0     license=ISC
  serde                latest=None       license=ERR:TimeoutError
  serde_json           latest=1.0.157    license=MIT OR Apache-2.0
  sevenz-rust          latest=0.6.1      license=Apache-2.0
  sha1                 latest=0.10.7     license=MIT OR Apache-2.0
  sha2                 latest=0.11.3     license=MIT OR Apache-2.0
  slint                latest=1.19.1     license=GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0
  swash                latest=0.2.11     license=Apache-2.0 OR MIT
  tempfile             latest=3.27.0     license=MIT OR Apache-2.0
  thiserror            latest=2.0.24     license=MIT OR Apache-2.0
  tiny-skia            latest=None       license=ERR:TimeoutError
  tokio                latest=1.55.0     license=MIT
  url                  latest=2.5.9      license=MIT OR Apache-2.0
  uuid                 latest=1.30.0     license=Apache-2.0 OR MIT
  vello_cpu            latest=0.5.0      license=Apache-2.0 OR MIT
  zip                  latest=None       license=ERR:TimeoutError
```

## 5. RustSec 安全公告匹配（13 条受影响 + 21 条信息性）

数据源：`RustSec/advisory-db` main（1674 条公告），与 `Cargo.lock` 388 个 registry 包按包名+版本区间匹配。

```text
lock registry 包: 388 / 367 名称；公告库: 1674 条；包名命中: 130 条

=== 受影响（版本落入未修复区间）: 13 条 ===
[RUSTSEC-2025-0007] ring lock=['0.17.14'] AFFECTED=['0.17.14'] sev=None info=unmaintained cat=None patched=[] unaffected=[]
    *ring* is unmaintained
    https://github.com/briansmith/ring/discussions/2414
[RUSTSEC-2025-0057] fxhash lock=['0.2.1'] AFFECTED=['0.2.1'] sev=None info=unmaintained cat=None patched=[] unaffected=[]
    fxhash - no longer maintained
    https://github.com/cbreeden/fxhash/issues/20
[RUSTSEC-2026-0245] sevenz-rust lock=['0.6.1'] AFFECTED=['0.6.1'] sev=None info=None cat=['file-disclosure'] patched=[] unaffected=[]
    Relative/Absolute Path Traversal (CWE-23/CWE-36) in `decompress_impl` that enables an arbitrary file write.
    
[RUSTSEC-2026-0246] sevenz-rust lock=['0.6.1'] AFFECTED=['0.6.1'] sev=None info=unmaintained cat=None patched=[] unaffected=[]
    `sevenz-rust` is unmaintained
    
[RUSTSEC-2026-0367] zip lock=['2.6.1'] AFFECTED=['2.6.1'] sev=None info=None cat=['privilege-escalation'] patched=['>= 9.0.0'] unaffected=[]
    Insecure Preservation of SUID/SGID Bits during ZIP Extraction Leading to Potential Privilege Escalation
    
[RUSTSEC-2026-0368] zip lock=['2.6.1'] AFFECTED=['2.6.1'] sev=None info=None cat=['privilege-escalation'] patched=['>= 9.0.0'] unaffected=[]
    zip: `ZipArchive::extract` creates symbolic links whose attacker-controlled targets are outside the destination directory
    
[RUSTSEC-2026-0369] zip lock=['2.6.1'] AFFECTED=['2.6.1'] sev=None info=None cat=['privilege-escalation'] patched=['>= 9.0.0'] unaffected=[]
    ZipStreamReader::extract() and ZipArchive::extract() apply Unix permissions through symlinks without confining the target
    
[RUSTSEC-2026-0429] zip lock=['2.6.1'] AFFECTED=['2.6.1'] sev=None info=None cat=['denial-of-service'] patched=['>= 9.0.0'] unaffected=[]
    zip: `ZipArchive::extract` aborts the process on a symlink entry with a large declared size
    
[RUSTSEC-2026-0459] libsqlite3-sys lock=['0.30.1'] AFFECTED=['0.30.1'] sev=None info=None cat=['memory-exposure'] patched=['>= 0.39.0'] unaffected=['< 0.6.0']
    `libsqlite3-sys` via C SQLite CVE-2026-119375
    https://nvd.nist.gov/vuln/detail/CVE-2026-119375
[RUSTSEC-2026-0543] chrono lock=['0.4.46'] AFFECTED=['0.4.46'] sev=None info=unmaintained cat=None patched=[] unaffected=[]
    chrono is unmaintained
    https://github.com/chronotope/chrono/issues/1768
[RUSTSEC-2026-0545] zip lock=['2.6.1'] AFFECTED=['2.6.1'] sev=None info=None cat=['crypto-failure'] patched=['>= 9.0.0'] unaffected=['< 0.6.0']
    AES entries returned without checking their authentication code when the data ends early or is empty
    https://github.com/zip-rs/zip2/commit/ec265db0b0602f8ffb9479327397bddefb7e2216
[RUSTSEC-2026-0548] zip lock=['2.6.1'] AFFECTED=['2.6.1'] sev=None info=None cat=['privilege-escalation'] patched=['>= 9.0.5'] unaffected=[]
    `ZipStreamReader` extracts entries under local-header names that can differ from the central directory
    https://github.com/zip-rs/zip2/commit/8068ab480ccf8daa7411424e365fcdbe6d09443e
[RUSTSEC-2026-0709] rquickjs-sys lock=['0.13.0'] AFFECTED=['0.13.0'] sev=None info=None cat=['memory-corruption', 'code-execution'] patched=['>= 0.15.0'] unaffected=[]
    `rquickjs-sys` before 0.15.0 vendors a quickjs-ng snapshot with known use-after-free bugs
    https://github.com/quickjs-ng/quickjs/issues/2051

=== 仅信息性告警（unmaintained/unsound，非安全漏洞）: 21 条 ===
[RUSTSEC-2018-0018] smallvec lock=['1.16.7'] info=unsound smallvec creates uninitialized value of any type
[RUSTSEC-2019-0035] rand_core lock=['0.10.1', '0.6.4'] info=unsound Unaligned memory access
[RUSTSEC-2020-0070] lock_api lock=['0.4.14'] info=unsound Some lock_api lock guard objects can cause data races
[RUSTSEC-2020-0079] socket2 lock=['0.6.7'] info=unsound `socket2` invalidly assumes the memory layout of std::net::SocketAddr
[RUSTSEC-2020-0081] mio lock=['1.2.6'] info=unsound `mio` invalidly assumes the memory layout of std::net::SocketAddr
[RUSTSEC-2021-0035] quinn lock=['0.11.12'] info=unsound `quinn` invalidly assumes the memory layout of std::net::SocketAddr
[RUSTSEC-2022-0008] windows lock=['0.62.2'] info=unsound Delegate functions are missing `Send` bound
[RUSTSEC-2022-0022] hyper lock=['1.13.1'] info=unsound Parser creates invalid uninitialized value
[RUSTSEC-2022-0041] crossbeam-utils lock=['0.8.23'] info=unsound Unsoundness of AtomicCell<*64> arithmetics on 32-bit targets that support Atomic*64
[RUSTSEC-2022-0049] iana-time-zone lock=['0.1.65'] info=unsound Use after free in MacOS / iOS implementation
[RUSTSEC-2022-0078] bumpalo lock=['3.20.4'] info=unsound Use-after-free due to a lifetime error in `Vec::into_iter()`
[RUSTSEC-2023-0005] tokio lock=['1.55.0'] info=unsound `tokio::io::ReadHalf<T>::unsplit` is Unsound
[RUSTSEC-2023-0078] tracing lock=['0.1.45'] info=unsound Potential stack use-after-free in `Instrumented::into_inner`
[RUSTSEC-2025-0010] ring lock=['0.17.14'] info=unmaintained Versions of *ring* prior to 0.17 are unmaintained.
[RUSTSEC-2025-0023] tokio lock=['1.55.0'] info=unsound Broadcast channel calls clone in parallel, but does not require `Sync`
[RUSTSEC-2026-0097] rand lock=['0.10.5', '0.8.8'] info=unsound Rand is unsound with a custom logger using `rand::rng()`
[RUSTSEC-2026-0122] rkyv lock=['0.8.18'] info=unsound Potential use-after-free due to lack of panic safety in `InlineVec::clear` and `SerVec::clear`
[RUSTSEC-2026-0186] memmap2 lock=['0.9.12'] info=unsound Unchecked pointer offset in crate `memmap2`
[RUSTSEC-2026-0190] anyhow lock=['1.0.105'] info=unsound Unsoundness in `Error::downcast_mut()`
[RUSTSEC-2026-0386] tokio lock=['1.55.0'] info=unsound `AsyncFd::new` and related constructors violate I/O safety
[RUSTSEC-2026-0486] rustix lock=['1.1.7'] info=unsound xattr functions mark unwritten bytes as initialized when given a zero-length buffer
```

原始宽松匹配明细（130 条包名命中）已在主报告汇总，未全量附入以保持精简。
