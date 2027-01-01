use super::*;
use std::sync::mpsc;
use std::sync::Arc;

/// 真实联网核验（Phase 6）：通过生产 `NetHttpFetcher` 抓取思源宋体与许可证 → SHA-256/大小
/// 校验 → 原子安装；默认忽略，避免 CI/离线环境外网波动，可按需手动运行。
#[test]
#[ignore = "live network: downloads official Source Han Serif (~11 MiB) + OFL license"]
fn live_download_builtin_font_through_net_transport() {
    let dir = std::env::temp_dir().join(format!("xy-p015-font-live-{}", std::process::id()));
    let provider = Arc::new(RegistryFontProvider::open(dir.clone()));
    let spec = provider
        .builtin_spec("builtin:source-han-serif-cn")
        .expect("official spec");
    let (_tx, _rx) = mpsc::channel::<FontEvent>();
    let gate = Arc::new(crate::composition::downloads::DownloadGate::new());
    let mut on_progress = |_done: u64, _total: u64| {};
    crate::composition::font_transport::fetch_and_install_builtin(
        &provider,
        &spec,
        xy_reader_net::ProxyHandle::default(),
        &gate,
        &mut on_progress,
    )
    .expect("live font download and install");
    let entry = provider
        .catalog()
        .into_iter()
        .find(|entry| entry.logical_id == spec.logical_id)
        .expect("font catalog entry");
    assert_eq!(entry.status, FontStatus::Ready);
    assert_eq!(entry.size_bytes, spec.size_bytes);
    provider.set_active(&spec.logical_id).expect("set active");
    assert!(provider.system_default_ready());
    std::fs::remove_dir_all(&dir).ok();
}
