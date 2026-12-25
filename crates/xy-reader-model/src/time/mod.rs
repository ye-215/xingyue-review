//! 时间相关端口：本地日期（统计归日、首页今日）。

pub mod local_date_provider;

pub use local_date_provider::{FixedOffsetLocalDateProvider, LocalDateProvider};
