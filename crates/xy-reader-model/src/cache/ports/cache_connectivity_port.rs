/// 仅 Wi-Fi 缓存判断端口（XY-PLAN-025 §6）；返回 `None` 表示平台未知，保守视为不可缓存。
pub trait CacheConnectivityPort: Send + Sync {
    fn is_wifi(&self) -> Option<bool>;
}

pub struct UnknownConnectivity;

impl CacheConnectivityPort for UnknownConnectivity {
    fn is_wifi(&self) -> Option<bool> {
        None
    }
}
