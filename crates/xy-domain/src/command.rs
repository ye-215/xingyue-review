use serde::{Deserialize, Serialize};

use crate::error::XyError;
use crate::model::{Anchor, Book, Chapter, SourcePhase};
use crate::traits::CancelToken;

/// UI → 核心命令（XY-SPEC-003 §4 最小集）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    ImportSources {
        request_id: u64,
        json: String,
    },
    Search {
        request_id: u64,
        source_keys: Vec<String>,
        keyword: String,
        page: u32,
    },
    LoadDetail {
        request_id: u64,
        source_key: String,
        book_url: String,
    },
    LoadToc {
        request_id: u64,
        source_key: String,
        book_url: String,
    },
    LoadContent {
        request_id: u64,
        source_key: String,
        book_url: String,
        chapter_idx: usize,
    },
    OpenLocalBook {
        request_id: u64,
        path: String,
    },
    SaveProgress {
        request_id: u64,
        book_id: i64,
        anchor: Anchor,
    },
    Cancel {
        request_id: u64,
    },
}

impl Command {
    pub fn request_id(&self) -> u64 {
        match self {
            Command::ImportSources { request_id, .. }
            | Command::Search { request_id, .. }
            | Command::LoadDetail { request_id, .. }
            | Command::LoadToc { request_id, .. }
            | Command::LoadContent { request_id, .. }
            | Command::OpenLocalBook { request_id, .. }
            | Command::SaveProgress { request_id, .. }
            | Command::Cancel { request_id } => *request_id,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchItem {
    pub source_key: String,
    pub name: String,
    pub author: String,
    pub book_url: String,
    pub kind: Option<String>,
    pub latest_chapter_title: Option<String>,
    /// 列表页简介（可选，规则未配置时为空）。
    #[serde(default)]
    pub intro: Option<String>,
}

/// 核心 → UI 事件；`request_id` 关联命令。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    SourcesImported {
        request_id: u64,
        added: usize,
        updated: usize,
        failed: usize,
    },
    SearchProgress {
        request_id: u64,
        source_key: String,
        done: usize,
        total: usize,
        status: String,
    },
    SearchDone {
        request_id: u64,
        items: Vec<SearchItem>,
    },
    DetailLoaded {
        request_id: u64,
        book: Book,
    },
    TocLoaded {
        request_id: u64,
        chapters: Vec<Chapter>,
    },
    ContentLoaded {
        request_id: u64,
        text: String,
        cached: bool,
    },
    LocalBookOpened {
        request_id: u64,
        book_id: i64,
        chapters: usize,
    },
    ProgressSaved {
        request_id: u64,
        book_id: i64,
    },
    Cancelled {
        request_id: u64,
    },
    Error {
        request_id: u64,
        phase: Option<SourcePhase>,
        error: XyError,
    },
}

impl Event {
    pub fn request_id(&self) -> u64 {
        match self {
            Event::SourcesImported { request_id, .. }
            | Event::SearchProgress { request_id, .. }
            | Event::SearchDone { request_id, .. }
            | Event::DetailLoaded { request_id, .. }
            | Event::TocLoaded { request_id, .. }
            | Event::ContentLoaded { request_id, .. }
            | Event::LocalBookOpened { request_id, .. }
            | Event::ProgressSaved { request_id, .. }
            | Event::Cancelled { request_id }
            | Event::Error { request_id, .. } => *request_id,
        }
    }
}

/// 事件总线形状（有界 channel，由 ui/app 实现；只冻结接口）。
pub trait EventSink: Send + Sync {
    fn emit(&self, event: Event);
}

/// 请求注册表：request_id → CancelToken；`Cancel` 命令命中后取消对应任务。
#[derive(Debug, Default)]
pub struct CancelRegistry {
    inner: std::sync::Mutex<std::collections::HashMap<u64, CancelToken>>,
}

impl CancelRegistry {
    pub fn register(&self, request_id: u64) -> CancelToken {
        let token = CancelToken::new();
        if let Ok(mut map) = self.inner.lock() {
            map.insert(request_id, token.clone());
        }
        token
    }

    pub fn cancel(&self, request_id: u64) -> bool {
        if let Ok(map) = self.inner.lock() {
            if let Some(t) = map.get(&request_id) {
                t.cancel();
                return true;
            }
        }
        false
    }

    pub fn finish(&self, request_id: u64) {
        if let Ok(mut map) = self.inner.lock() {
            map.remove(&request_id);
        }
    }
}
