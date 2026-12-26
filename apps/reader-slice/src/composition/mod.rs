//! 壳层组合根（XY-PLAN-014 M5-2）：把 Storage/Platform/新引擎实现装配后注入 `xy_reader_app::ReaderSliceHost`。
//! 只有本模块与平台启动装配认识具体实现 crate，应用层默认只依赖 `xy-reader-model`。

mod bootstrap;
mod dictionary_router;
mod engine_adapters;
mod font_picker;
mod font_provider;
pub(crate) use font_picker::pick_font_file;
pub(crate) use font_provider::{
    official_builtin_specs, BuiltinFontSpec, FontEntry, FontStatus, RegistryFontProvider,
};
mod native_source;

pub use bootstrap::open_with_viewport_and_fixture_options;
