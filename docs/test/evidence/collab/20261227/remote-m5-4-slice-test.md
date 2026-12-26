# M5-4 后 apps/reader-slice 全量测试补跑报告

- 基线提交：`a1c8a894a2279a95c2f550a02fb7ca27d6410b0c`（`main`，M5-4 迁移及文档同步后）
- 任务分支：`task/m5-4-slice-test`（从 `a1c8a89` 新建，未修改源码、未推送 `main`）
- 执行日期：2026-12-27（+08）
- 环境：Ubuntu 24.04.5 LTS 容器，x86_64，AMD EPYC 9K65（cgroup 4 核 / 8 GiB 内存），rustc/cargo 1.99.1
- 复现命令：

```bash
cd apps/reader-slice
CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_TEST_CODEGEN_UNITS=1 CARGO_TARGET_DIR=$HOME/.cache/xy-slice-target cargo test --offline -j 1
```

## 结果

**通过** ✅，与预期基线一致：`test result: ok. 24 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.93s`，进程退出码 `EXIT=0`。

- 2 个 ignored 为标注的预期跳过项：`bindings::fonts::live_network_tests::live_download_builtin_font_through_net_transport`（live network 下载约 11 MiB 思源宋体 + OFL）、`reader_render::tests::phase6_page_turn_and_selection_drag_bench`（P015 Phase 6 性能基准，手动按阶段运行）。
- 编译耗时 7m45s（`-j 1` 单线程、离线 `--offline`）；期间 `--offline` 未触发任何网络请求，依赖全部命中本地缓存。
- 编译告警 11 行（Slint `border-color` 等无害警告），0 error。
- 完整原始日志（578 行）附于下方，未做删改。

## 完整日志

```text
   Compiling proc-macro2 v1.0.107
   Compiling quote v1.0.47
   Compiling unicode-ident v1.0.27
   Compiling syn v3.0.10
   Compiling cfg-if v1.0.5
   Compiling libc v0.2.192
   Compiling syn v2.0.119
   Compiling smallvec v1.16.7
   Compiling synstructure v0.14.0
   Compiling zerofrom-derive v0.1.8
   Compiling bitflags v2.13.2
   Compiling yoke-derive v0.8.4
   Compiling portable-atomic v1.15.0
   Compiling bytemuck_derive v1.12.1
   Compiling critical-section v1.2.0
   Compiling log v0.4.35
   Compiling once_cell v1.21.4
   Compiling pkg-config v0.3.34
   Compiling autocfg v1.5.2
   Compiling version_check v0.9.5
   Compiling zerovec-derive v0.11.7
   Compiling displaydoc v0.2.7
   Compiling serde_derive v1.0.230
   Compiling pin-project-lite v0.2.19
   Compiling stable_deref_trait v1.2.1
   Compiling siphasher v1.0.5
   Compiling foldhash v0.2.0
   Compiling zerofrom v0.1.8
   Compiling serde_core v1.0.230
   Compiling yoke v0.8.4
   Compiling find-msvc-tools v0.1.18
   Compiling shlex v2.0.1
   Compiling cc v1.15.0
   Compiling hashbrown v0.17.2
   Compiling bytemuck v1.25.2
   Compiling libm v0.2.16
   Compiling rustix v1.1.7
   Compiling num-traits v0.2.19
   Compiling libloading v0.8.9
   Compiling serde v1.0.230
   Compiling memchr v2.8.4
   Compiling linux-raw-sys v0.12.1
   Compiling crc32fast v1.5.6
   Compiling getrandom v0.4.4
   Compiling allocator-api2 v0.2.22
   Compiling equivalent v1.0.3
   Compiling dlib v0.5.3
   Compiling futures-core v0.3.34
   Compiling icu_properties_data v2.4.0
   Compiling zerovec v0.11.9
   Compiling icu_normalizer_data v2.4.0
   Compiling winnow v1.0.5
   Compiling writeable v0.6.4
   Compiling slab v0.4.12
   Compiling indexmap v2.15.0
   Compiling toml_parser v1.1.7+spec-1.1.0
   Compiling toml_datetime v1.1.3+spec-1.1.0
   Compiling toml_writer v1.2.0+spec-1.1.0
   Compiling toml_edit v0.25.22+spec-1.1.0
   Compiling tinystr v0.8.5
   Compiling litemap v0.8.3
   Compiling icu_locale_core v2.4.0
   Compiling proc-macro-crate v3.5.0
   Compiling potential_utf v0.1.6
   Compiling zerotrie v0.2.5
   Compiling thiserror-impl v2.0.24
   Compiling icu_provider v2.4.0
   Compiling utf_types v1.0.0
   Compiling futures-io v0.3.34
   Compiling icu_locale_fallback_data v2.4.0
   Compiling utf8_iter v1.1.0
   Compiling tracing-attributes v0.1.32
   Compiling zmij v1.0.23
   Compiling tracing-core v0.1.37
   Compiling tracing v0.1.45
   Compiling icu_collections v2.4.0
   Compiling font-types v0.12.7
   Compiling simd-adler32 v0.3.10
   Compiling uuid v1.30.0
   Compiling polling v3.12.0
   Compiling serde_json v1.0.157
   Compiling arrayvec v0.7.9
   Compiling enumflags2_derive v0.7.12
   Compiling thiserror v2.0.24
   Compiling adler2 v2.0.1
   Compiling itoa v1.0.19
   Compiling icu_properties v2.4.0
   Compiling zvariant_utils v4.2.0
   Compiling wayland-sys v0.31.11
   Compiling parking v2.2.1
   Compiling zvariant_derive v5.15.1
   Compiling miniz_oxide v0.9.1
   Compiling crossbeam-utils v0.8.23
   Compiling rustversion v1.0.23
   Compiling unicode-segmentation v1.14.0
   Compiling convert_case v0.10.0
   Compiling icu_normalizer v2.4.0
   Compiling flate2 v1.1.11
   Compiling wayland-backend v0.3.17
   Compiling memmap2 v0.9.12
   Compiling unicode-xid v0.2.6
   Compiling derive_more-impl v2.1.1
   Compiling downcast-rs v1.2.1
   Compiling scoped-tls v1.0.1
   Compiling futures-sink v0.3.34
   Compiling fastrand v2.5.0
   Compiling atomic-waker v1.1.2
   Compiling quick-xml v0.41.0
   Compiling wayland-client v0.31.15
   Compiling cfg_aliases v0.2.2
   Compiling wayland-scanner v0.31.11
   Compiling concurrent-queue v2.5.0
   Compiling event-listener v5.4.2
   Compiling enumflags2 v0.7.12
   Compiling zcheapstr v1.4.0
   Compiling generic-array v0.14.7
   Compiling icu_decimal_data v2.4.0
   Compiling linebender_resource_handle v0.1.1
   Compiling scopeguard v1.2.0
   Compiling endi v1.1.1
   Compiling zvariant v5.15.1
   Compiling event-listener-strategy v0.5.4
   Compiling futures-lite v2.7.0
   Compiling futures-channel v0.3.34
   Compiling percent-encoding v2.3.2
   Compiling typenum v1.20.1
   Compiling rand_core v0.6.4
   Compiling rand v0.8.8
   Compiling zbus_names v4.3.5
   Compiling read-fonts v0.47.0
   Compiling phf_shared v0.11.3
   Compiling memoffset v0.9.1
   Compiling async-io v2.7.0
   Compiling futures-macro v0.3.34
   Compiling float-cmp v0.9.0
   Compiling pulldown-cmark v0.13.6
   Compiling futures-task v0.3.34
   Compiling futures-util v0.3.34
   Compiling strict-num v0.1.1
   Compiling phf_generator v0.11.3
   Compiling euclid v0.22.14
   Compiling yeslogic-fontconfig-sys v6.0.2
   Compiling errno v0.3.15
   Compiling arrayref v0.3.9
   Compiling async-task v4.8.0
   Compiling heck v0.5.0
   Compiling signal-hook-registry v1.4.9
   Compiling icu_locale_fallback v2.4.0
   Compiling async-channel v2.5.0
   Compiling polycool v0.4.0
   Compiling parlance v0.1.2
   Compiling ptr_meta_derive v0.3.2
   Compiling bytes v1.12.2
   Compiling icu_segmenter_data v2.4.0
   Compiling kurbo v0.13.2
   Compiling async-signal v0.2.15
   Compiling read-fonts v0.41.0
   Compiling async-lock v3.5.0
   Compiling piper v0.2.5
   Compiling miniz_oxide v0.8.9
   Compiling fdeflate v0.3.7
   Compiling slotmap v1.1.1
   Compiling parking_lot_core v0.9.12
   Compiling hex v0.4.3
   Compiling subtle v2.6.1
   Compiling png v0.18.1
   Compiling blocking v1.7.0
   Compiling async-process v2.6.0
   Compiling async-executor v1.14.1
   Compiling zbus_macros v5.19.0
   Compiling crypto-common v0.1.7
   Compiling wayland-protocols v0.32.13
   Compiling async-broadcast v0.7.2
   Compiling ordered-stream v0.2.1
   Compiling async-recursion v1.2.0
   Compiling async-trait v0.1.92
   Compiling serde_repr v0.1.21
   Compiling khronos_api v3.1.0
   Compiling tiny-skia-path v0.12.0
   Compiling zbus v5.19.0
   Compiling icu_segmenter v2.4.0
   Compiling strum_macros v0.28.0
   Compiling lock_api v0.4.14
   Compiling socket2 v0.6.7
   Compiling mio v1.2.6
   Compiling tokio-macros v2.7.2
   Compiling tinyvec v1.13.3
   Compiling byteorder-lite v0.1.0
   Compiling base64 v0.23.1
   Compiling zerocopy v0.8.66
   Compiling zune-core v0.5.6
   Compiling zune-jpeg v0.5.19
   Compiling fontdb v0.24.0
   Compiling tokio v1.55.0
   Compiling parking_lot v0.12.5
   Compiling svgtypes v0.16.2
   Compiling harfrust v0.12.0
   Compiling skrifa v0.44.0
   Compiling phf_codegen v0.11.3
   Compiling form_urlencoded v1.2.3
   Compiling derive_more v2.1.1
   Compiling idna_adapter v1.2.2
   Compiling simplecss v0.2.2
   Compiling roxmltree v0.21.3
   Compiling ahash v0.8.17
   Compiling bytecheck_derive v0.8.3
   Compiling simdutf8 v0.1.5
   Compiling unicode-bidi v0.3.18
   Compiling data-url v0.3.2
   Compiling unicode-script v0.5.9
   Compiling weezl v0.1.12
   Compiling unicode-vo v0.1.0
   Compiling pico-args v0.5.0
   Compiling xml-rs v0.8.29
   Compiling xmlwriter v0.1.0
   Compiling thiserror v1.0.69
   Compiling rustix v0.38.44
   Compiling color_quant v1.1.0
   Compiling imagesize v0.15.0
   Compiling quick-error v2.0.1
   Compiling image-webp v0.2.5
   Compiling usvg v0.49.0
   Compiling gif v0.14.2
   Compiling gl_generator v0.14.0
   Compiling idna v1.1.0
   Compiling tiny-skia v0.12.0
   Compiling skrifa v0.50.0
   Compiling zbus_xml v5.2.1
   Compiling fixed_decimal v0.7.3
   Compiling rgb v0.8.53
   Compiling thiserror-impl v1.0.69
   Compiling iana-time-zone v0.1.65
   Compiling linux-raw-sys v0.4.15
   Compiling xkeysym v0.2.1
   Compiling crossbeam-epoch v0.9.21
   Compiling xcursor v0.3.12
   Compiling fnv v1.0.7
   Compiling new_debug_unreachable v1.0.6
   Compiling cursor-icon v1.2.0
   Compiling unicase v2.10.0
   Compiling wayland-csd-frame v0.3.0
   Compiling wayland-cursor v0.31.14
   Compiling fontique v0.12.0
   Compiling chrono v0.4.46
   Compiling resvg v0.49.0
   Compiling icu_decimal v2.4.0
   Compiling zbus-lockstep v0.5.2
   Compiling url v2.5.9
   Compiling xy-reader-model v0.0.1 (/workspace/xingyue-review/crates/xy-reader-model)
   Compiling wayland-protocols-wlr v0.3.12
   Compiling phf_macros v0.11.3
   Compiling block-buffer v0.10.4
   Compiling accesskit v0.25.2
   Compiling x11-dl v2.21.0
   Compiling munge_macro v0.4.7
   Compiling crossbeam-deque v0.8.8
   Compiling htmlparser v0.2.1
   Compiling as-raw-xcb-connection v1.0.1
   Compiling i-slint-common v1.19.1
   Compiling digest v0.10.7
   Compiling phf v0.11.3
   Compiling zbus-lockstep-macros v0.5.2
   Compiling calloop v0.13.0
   Compiling http v1.6.0
   Compiling ptr_meta v0.3.2
   Compiling lyon_geom v1.0.20
   Compiling string_cache_codegen v0.5.4
   Compiling gethostname v1.1.0
   Compiling ring v0.17.14
   Compiling phf_shared v0.14.0
   Compiling fst v0.4.7
   Compiling anyhow v1.0.105
   Compiling static_assertions v1.1.0
   Compiling precomputed-hash v0.1.1
   Compiling ttf-parser v0.25.1
   Compiling x11rb-protocol v0.13.2
   Compiling rayon-core v1.13.0
   Compiling smithay-client-toolkit v0.19.2
   Compiling x11rb v0.13.2
   Compiling owned_ttf_parser v0.25.3
   Compiling atspi-common v0.13.0
   Compiling phf_generator v0.14.0
   Compiling field-offset v0.3.7
   Compiling web_atoms v0.1.3
   Compiling lyon_path v1.0.19
   Compiling rancor v0.1.3
   Compiling calloop-wayland-source v0.3.0
   Compiling snafu-derive v0.8.9
   Compiling tiny-skia-path v0.11.4
   Compiling parley_data v0.12.0
   Compiling aho-corasick v1.1.5
   Compiling phf_shared v0.13.1
   Compiling const-field-offset-macro v0.2.1
   Compiling rkyv_derive v0.8.18
   Compiling mac v0.1.1
   Compiling regex-syntax v0.8.12
   Compiling yazi v0.2.2
   Compiling pxfm v0.2.3
   Compiling unicode-width v0.2.3
   Compiling raw-window-handle v0.6.2
   Compiling rspolib v0.1.2
   Compiling either v1.19.0
   Compiling ab_glyph_rasterizer v0.1.10
   Compiling zeno v0.3.3
   Compiling zeroize v1.9.2
   Compiling parley_emoji v0.12.0
   Compiling cpufeatures v0.2.17
   Compiling alloc-no-stdlib v3.0.0
   Compiling byteorder v1.5.1
   Compiling alloc-stdlib v0.3.0
   Compiling parley_engine v0.12.0
   Compiling rustls-pki-types v1.16.0
   Compiling moxcms v0.8.2
   Compiling swash v0.2.11
   Compiling bytecheck v0.8.3
   Compiling ab_glyph v0.2.33
   Compiling regex-automata v0.4.19
   Compiling futf v0.1.5
   Compiling const-field-offset v0.2.1
   Compiling phf_generator v0.13.1
   Compiling tiny-skia v0.11.4
   Compiling snafu v0.8.9
   Compiling phf_macros v0.14.0
   Compiling string_cache v0.8.9
   Compiling http-body v1.1.0
   Compiling glutin_glx_sys v0.6.1
   Compiling glutin_egl_sys v0.7.1
   Compiling tokio-util v0.7.20
   Compiling winit v0.30.13
   Compiling encoding_rs v0.8.44
   Compiling arc-swap v1.9.5
   Compiling crossbeam-queue v0.3.14
   Compiling num_enum_derive v0.7.6
   Compiling hashbrown v0.16.1
   Compiling task-local v0.1.1
   Compiling getrandom v0.2.17
   Compiling vtable-macro v0.5.1
   Compiling pin-project-internal v1.2.0
   Compiling i-slint-compiler v1.19.1
   Compiling lazy_static v1.5.1
   Compiling rustc-hash v1.1.0
   Compiling untrusted v0.9.0
   Compiling natord v1.0.9
   Compiling dtoa v1.0.11
   Compiling text-size v1.1.1
   Compiling anstyle v1.0.15
   Compiling pastey v0.2.3
   Compiling utf-8 v0.7.6
   Compiling countme v3.0.1
   Compiling httparse v1.10.1
   Compiling hashbrown v0.14.5
   Compiling unicode-linebreak v0.1.5
   Compiling rowan v0.17.0
   Compiling tendril v0.4.3
   Compiling ksni v0.3.9
   Compiling annotate-snippets v0.12.18
   Compiling dtoa-short v0.3.5
   Compiling pin-project v1.2.0
   Compiling vtable v0.5.1
   Compiling clru v0.6.3
   Compiling num_enum v0.7.6
   Compiling phf v0.14.0
   Compiling lyon_extra v1.1.0
   Compiling sctk-adwaita v0.10.1
   Compiling rayon v1.12.0
   Compiling image v0.25.10
   Compiling rend v0.5.4
   Compiling parley v0.12.0
   Compiling brotli-decompressor v6.4.2
   Compiling itertools v0.15.0
   Compiling lyon_algorithms v1.0.22
   Compiling atspi-proxies v0.13.0
   Compiling munge v0.4.7
   Compiling accesskit_consumer v0.39.3
   Compiling xkbcommon-dl v0.4.2
   Compiling selectors v0.31.0
   Compiling taffy v0.15.1
   Compiling i-slint-core-macros v1.19.1
   Compiling strum v0.28.0
   Compiling wayland-protocols-plasma v0.3.12
   Compiling block-padding v0.3.3
   Compiling femtovg v0.28.0
   Compiling glutin v0.32.3
   Compiling calloop v0.14.5
   Compiling sync_wrapper v1.0.3
   Compiling tiny-xlib v0.2.5
   Compiling cssparser-macros v0.6.1
   Compiling core_detect v1.0.0
   Compiling smithay-client-toolkit v0.20.0
   Compiling smol_str v0.2.2
   Compiling try-lock v0.2.5
   Compiling tower-service v0.3.3
   Compiling multiversion_no_op v1.0.0
   Compiling dpi v0.1.2
   Compiling by_address v1.2.1
   Compiling pin-utils v0.1.1
   Compiling smol_str v0.3.7
   Compiling rustls v0.23.49
   Compiling typed-index-collections v3.5.0
   Compiling pin-weak v1.1.0
   Compiling sys-locale v0.3.2
   Compiling i-slint-core v1.19.1
   Compiling spin_on v0.1.1
   Compiling want v0.3.2
   Compiling cssparser v0.35.0
   Compiling calloop-wayland-source v0.4.2
   Compiling inout v0.1.4
   Compiling accesskit_atspi_common v0.21.2
   Compiling rkyv v0.8.18
   Compiling atspi v0.29.0
   Compiling brotli v9.1.6
   Compiling markup5ever v0.35.0
   Compiling rustls-webpki v0.103.17
   Compiling h2 v0.4.21
   Compiling regex v1.13.2
   Compiling fxhash v0.2.1
   Compiling sha2 v0.10.9
   Compiling wayland-protocols-misc v0.3.12
   Compiling wayland-protocols-experimental v20250721.0.1
   Compiling harfrust v0.16.2
   Compiling glutin-winit v0.5.0
   Compiling parley_data v0.14.0
   Compiling color v0.3.3
   Compiling rquickjs-sys v0.13.0
   Compiling servo_arc v0.4.3
   Compiling match_token v0.35.0
   Compiling glow v0.18.0
   Compiling num-conv v0.2.2
   Compiling vcpkg v0.2.15
   Compiling time-core v0.1.9
   Compiling filetime v0.2.30
   Compiling compression-core v0.4.34
   Compiling parley_emoji v0.14.0
   Compiling ctor v0.10.1
   Compiling imgref v1.12.3
   Compiling parley_engine v0.14.0
   Compiling compression-codecs v0.4.49
   Compiling time-macros v0.2.32
   Compiling libsqlite3-sys v0.30.1
   Compiling getopts v0.2.24
   Compiling html5ever v0.35.0
   Compiling peniko v0.6.1
   Compiling tempfile v3.27.0
   Compiling ferrous-opencc-compiler v0.4.0
   Compiling hyper v1.13.1
   Compiling accesskit_unix v0.24.2
   Compiling cipher v0.4.4
   Compiling phf_codegen v0.13.1
   Compiling fontique v0.14.0
   Compiling guillotiere v0.7.0
   Compiling etagere v0.3.1
   Compiling futures-executor v0.3.34
   Compiling i-slint-backend-winit v1.19.1
   Compiling fearless_simd_macros v0.1.0
   Compiling openssl-probe v0.2.2
   Compiling ipnet v2.12.3
   Compiling fearless_simd v1.4.0
   Compiling bit-vec v0.8.0
   Compiling ego-tree v0.10.0
   Compiling deranged v0.5.9
   Compiling tower-layer v0.3.3
   Compiling powerfmt v0.2.1
   Compiling time v0.3.55
   Compiling tower v0.5.3
   Compiling scraper v0.24.0
   Compiling bit-set v0.8.0
   Compiling vello_common v0.5.0
   Compiling hyper-util v0.1.22
   Compiling rustls-native-certs v0.8.5
   Compiling futures v0.3.34
   Compiling parley v0.14.0
   Compiling ferrous-opencc v0.4.0
   Compiling accesskit_winit v0.34.3
   Compiling tokio-rustls v0.26.6
   Compiling smithay-clipboard v0.7.3
   Compiling async-compression v0.4.54
   Compiling softbuffer v0.4.8
   Compiling i-slint-renderer-femtovg v1.19.1
   Compiling i-slint-renderer-software v1.19.1
   Compiling http-body-util v0.1.5
   Compiling phf_macros v0.13.1
   Compiling arboard v3.7.0
   Compiling i-slint-backend-selector v1.19.1
   Compiling webbrowser v1.2.8
   Compiling scoped-tls-hkt v0.1.5
   Compiling base64 v0.22.1
   Compiling zip v2.6.1
   Compiling ryu v1.0.23
   Compiling bit-vec v0.7.0
   Compiling crc-catalog v2.5.0
   Compiling bumpalo v3.20.4
   Compiling zopfli v0.8.4
   Compiling crc v3.4.0
   Compiling bit-set v0.6.0
   Compiling serde_urlencoded v0.7.1
   Compiling phf v0.13.1
   Compiling hashlink v0.9.1
   Compiling tower-http v0.6.11
   Compiling filetime_creation v0.2.0
   Compiling rquickjs-core v0.13.0
   Compiling hyper-rustls v0.27.11
   Compiling xy-reader-text v0.0.1 (/workspace/xingyue-review/crates/xy-reader-text)
   Compiling glifo v0.6.0
   Compiling fancy-regex v0.16.2
   Compiling nt-time v0.8.1
   Compiling slint-build v1.19.1
   Compiling lzma-rust v0.1.7
   Compiling fallible-streaming-iterator v0.1.9
   Compiling fallible-iterator v0.3.0
   Compiling rusqlite v0.32.1
   Compiling sevenz-rust v0.6.1
   Compiling xingyue-reader-slice v0.1.0 (/workspace/xingyue-review/apps/reader-slice)
   Compiling xy-reader-rule v0.0.1 (/workspace/xingyue-review/crates/xy-reader-rule)
   Compiling vello_cpu v0.5.0
   Compiling reqwest v0.12.28
   Compiling rquickjs v0.13.0
   Compiling aes v0.8.4
   Compiling des v0.8.1
   Compiling cbc v0.1.2
   Compiling slint-macros v1.19.1
   Compiling sha1 v0.10.7
   Compiling md-5 v0.10.6
   Compiling hmac v0.12.1
   Compiling httpdate v1.0.4
   Compiling xy-reader-net v0.0.1 (/workspace/xingyue-review/crates/xy-reader-net)
   Compiling xy-reader-js v0.0.1 (/workspace/xingyue-review/crates/xy-reader-js)
   Compiling slint v1.19.1
   Compiling xy-reader-app v0.0.1 (/workspace/xingyue-review/crates/xy-reader-app)
   Compiling xy-reader-render v0.0.1 (/workspace/xingyue-review/crates/xy-reader-render)
   Compiling xy-reader-source v0.1.0 (/workspace/xingyue-review/crates/xy-reader-source)
warning: xingyue-reader-slice@0.1.0: Component is neither used nor exported
warning: xingyue-reader-slice@0.1.0:   --> /workspace/xingyue-review/apps/reader-slice/ui/pages/ReaderPage.slint:49:1
warning: xingyue-reader-slice@0.1.0:    |
warning: xingyue-reader-slice@0.1.0: 49 | / component ReaderAction inherits Rectangle {
warning: xingyue-reader-slice@0.1.0: 50 | |     in property <string> label;
warning: xingyue-reader-slice@0.1.0: 51 | |     in property <color> fg;
warning: xingyue-reader-slice@0.1.0: 52 | |     in property <color> chip;
warning: xingyue-reader-slice@0.1.0: ...  |
warning: xingyue-reader-slice@0.1.0: 86 | |     if scope.has-focus : Rectangle { border-width: 2px; border-radius: 12px; border-color: root.fg; background: transparent; }
warning: xingyue-reader-slice@0.1.0: 87 | | }
warning: xingyue-reader-slice@0.1.0:    | |_^
   Compiling xy-reader-store v0.0.1 (/workspace/xingyue-review/crates/xy-reader-store)
   Compiling xy-reader-platform v0.0.1 (/workspace/xingyue-review/crates/xy-reader-platform)
   Compiling xy-reader-local v0.0.1 (/workspace/xingyue-review/crates/xy-reader-local)
    Finished `test` profile [unoptimized] target(s) in 7m 45s
     Running unittests src/main.rs (/root/.cache/xy-slice-target/debug/deps/xingyue_reader_slice-91f9b2307ad932ed)

running 26 tests
test async_tasks::tests::request_generations_advance_independently_and_skip_zero ... ok
test bindings::book_switch::tests::source_line_shows_live_verify_states ... ok
test async_tasks::tests::worker_runs_job_and_queues_callback_for_ui_drain ... ok
test bindings::font_catalog::tests::fallback_catalog_has_fixed_order_and_complete_builtin_metadata ... ok
test bindings::fonts::live_network_tests::live_download_builtin_font_through_net_transport ... ignored, live network: downloads official Source Han Serif (~11 MiB) + OFL license
test layout::tests::breakpoints_match_design_doc ... ok
test bindings::font_catalog::tests::progress_and_imported_font_status_are_projected_from_backend ... ok
test layout::tests::reader_viewport_caps_desktop_content_width ... ok
test navigation::tests::discover_explore_books_reconciles_to_wide_pane ... ok
test navigation::tests::page_ids_are_unique_for_existing_routes ... ok
test navigation::tests::search_detail_reconciles_with_origin ... ok
test navigation::tests::stack_forward_preserves_remaining_targets ... ok
test navigation::tests::stack_tracks_reader_and_back_to_shelf ... ok
test navigation::tests::subscription_reconciles_both_directions ... ok
test navigation::tests::top_destination_has_no_unmapped_page ... ok
test reader_render::tests::phase6_page_turn_and_selection_drag_bench ... ignored, P015 Phase 6 性能基准，手动按阶段运行
test reader_page::tests::geometry_uses_real_scene_coordinates_and_skips_synthetic_title ... ok
test reader_page::tests::selection_text_and_rect_cover_range_across_lines ... ok
test shell::overlay::tests::closes_top_overlay_first ... ok
test shell::overlay::tests::confirm_is_highest_priority ... ok
test shell::overlay::tests::dismiss_priority_matches_design_order ... ok
test shell::overlay::tests::pushing_existing_overlay_does_not_duplicate ... ok
test shell::overlay::tests::reader_dictionary_sits_between_settings_and_more ... ok
test shell::overlay::tests::reader_font_closes_before_settings_and_settings_cleans_child ... ok
test reader_render::tests::renders_current_page_from_layout_snapshot ... ok
test reader_render::tests::scroll_viewport_renders_tiles_from_continuous_layout ... ok

test result: ok. 24 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.93s

EXIT=0
```
