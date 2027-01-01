//! 字体下载/导入后台任务（从 `fonts.rs` 拆出，经下载协调线程池执行，不创建每请求临时线程）。
//! 网络与文件 I/O 在 `composition::font_transport`；本模块只发送字体事件与记录失败状态。

use std::sync::mpsc::Sender;
use std::sync::Arc;

use crate::composition::downloads::DownloadGate;
use crate::composition::font_transport::{
    fetch_and_install_builtin, import_font_from_path, FontProxy,
};
use crate::composition::{pick_font_file, BuiltinFontSpec, RegistryFontProvider};

use super::fonts::{send_event, FontEvent};

pub(crate) fn download_font_worker(
    provider: Arc<RegistryFontProvider>,
    spec: BuiltinFontSpec,
    id: String,
    tx: Sender<FontEvent>,
    proxy: FontProxy,
    gate: Arc<DownloadGate>,
) {
    send_event(
        &tx,
        FontEvent::Progress {
            id: id.clone(),
            done: 0,
            total: spec.size_bytes,
        },
    );
    let progress_id = id.clone();
    let mut on_progress = |done: u64, total: u64| {
        send_event(
            &tx,
            FontEvent::Progress {
                id: progress_id.clone(),
                done,
                total,
            },
        );
    };
    let result = fetch_and_install_builtin(&provider, &spec, proxy, &gate, &mut on_progress);
    match result {
        Ok(()) => {
            send_event(&tx, FontEvent::Downloaded { id });
        }
        Err(message) => {
            if let Err(error) = provider.record_failure(&id, message.clone()) {
                crate::log_warn!("记录字体下载失败状态失败：{error}");
            }
            send_event(&tx, FontEvent::DownloadFailed { id, message });
        }
    }
}

pub(crate) fn import_font_worker(provider: Arc<RegistryFontProvider>, tx: Sender<FontEvent>) {
    let path = match pick_font_file() {
        Ok(Some(path)) => path,
        Ok(None) => return,
        Err(error) => {
            send_event(
                &tx,
                FontEvent::Failed {
                    message: format!("导入字体失败：{error}"),
                },
            );
            return;
        }
    };
    match import_font_from_path(&provider, &path) {
        Ok(logical_id) => {
            send_event(&tx, FontEvent::Imported { id: logical_id });
        }
        Err(error) => {
            send_event(
                &tx,
                FontEvent::Failed {
                    message: format!("导入字体失败：{error}"),
                },
            );
        }
    }
}
