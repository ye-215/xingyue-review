//! 壳层组合根（XY-PLAN-014 M5-2）：把 Storage/Platform/新引擎实现装配后注入 `xy_reader_app::ReaderSliceHost`。
//! 只有本模块与平台启动装配认识具体实现 crate，应用层默认只依赖 `xy-reader-model`。

mod bootstrap;
pub(crate) mod browser_assist;
mod cover_decode;
pub(crate) mod cover_jobs;
mod dictionary_router;
pub(crate) mod downloads;
mod engine_adapters;
mod font_provider;
pub(crate) mod font_transport;
mod image_assets;
mod image_base64;
pub(crate) mod logging;
mod network_bootstrap;
pub(crate) use network_bootstrap::apply_proxy_policy;
mod seed;
mod seed_subscription;
pub(crate) mod self_test;
pub(crate) mod source_import_input;
mod startup;
pub(crate) mod storage_location;
pub(crate) mod tier;
mod work_area;
pub(crate) use font_provider::{
    builtin_license_text, official_builtin_specs, BuiltinFontSpec, FontEntry, FontStatus,
    RegistryFontProvider,
};
pub(crate) use xy_reader_platform::pick_font_file;
pub(crate) use xy_reader_platform::{is_web_url, open_external_url};
pub(crate) use xy_reader_platform::{pick_text_file, read_text_limited, MAX_TEXT_FILE_BYTES};
mod native_source;
mod subscription_ports;

pub use bootstrap::open_with_viewport_and_fixture_options;
pub(crate) use startup::prepare_process;
pub(crate) use work_area::{primary_work_area, work_areas};
