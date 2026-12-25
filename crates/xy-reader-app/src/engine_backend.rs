//! 在线书源引擎后端标识（XY-PLAN-014 E5；M5-2 保留枚举供测试/过渡，M5-5 删除 Legacy）：
//! - `Native`（默认）：`xy-reader-source` + `xy-reader-net` + `xy-reader-js` 新引擎；
//! - `Legacy`（回退）：保留旧 `LegacySourceDiscovery`/`LegacyChapterSource` 供回退演练。
//!
//! 回退方式：把 `EngineBackend::default()` 改回 `Legacy`（或调用带 backend 的构造）重启；
//! 两种后端共用同一 `BookDiscoveryPort`/`ChapterSourceAdapter` 端口与同一 UI，无 UI 引擎开关。

/// 在线书源引擎后端；默认 `Native`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EngineBackend {
    /// 旧 `xy-source` 适配器（回退路径）。
    Legacy,
    /// 新 `xy-reader-source` 引擎（默认）。
    #[default]
    Native,
}

impl EngineBackend {
    pub fn label(self) -> &'static str {
        match self {
            Self::Legacy => "legacy",
            Self::Native => "native",
        }
    }
}
