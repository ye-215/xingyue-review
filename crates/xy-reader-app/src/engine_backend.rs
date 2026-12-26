//! 在线书源引擎后端标识（XY-PLAN-014 E5；M5-5 已删除 `Legacy` 回退变体）：
//! - `Native`（唯一）：`xy-reader-source` + `xy-reader-net` + `xy-reader-js` 新引擎。
//!
//! 回退方式：M5-5 起不再保留运行时双引擎；整体回退按 `pre-e6-m5` tag / 上一发布版本进行
//! （schema 未变、无数据库回滚）；用户界面无任何引擎开关。

/// 在线书源引擎后端；M5-5 起仅保留 `Native`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EngineBackend {
    /// 新 `xy-reader-source` 引擎（唯一后端）。
    #[default]
    Native,
}

impl EngineBackend {
    pub fn label(self) -> &'static str {
        match self {
            Self::Native => "native",
        }
    }
}
