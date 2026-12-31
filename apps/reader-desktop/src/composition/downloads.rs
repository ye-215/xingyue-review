//! 下载协调平台能力的壳层转出口：UI 模块只经组合根引用，不直接依赖 `xy-reader-platform`。

pub(crate) use xy_reader_platform::{host_key, DownloadCoordinator, DownloadGate};
