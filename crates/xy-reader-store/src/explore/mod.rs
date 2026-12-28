//! 发现域 Data 层：缓存窄端口、源能力端口、夹具适配器与默认仓储。

mod cache_key;
mod explore_cache_store;
mod explore_source_port;
mod fixture_explore_source;
mod repository;

pub use explore_cache_store::{ExploreCacheEntry, ExploreCacheStore};
pub use explore_source_port::ExploreSourcePort;
pub use fixture_explore_source::FixtureExploreSource;
pub use repository::DefaultExploreRepository;

/// 发现分类/书单派生缓存的默认 TTL（30 分钟）。
pub const EXPLORE_CACHE_TTL_MS: i64 = 30 * 60 * 1000;
