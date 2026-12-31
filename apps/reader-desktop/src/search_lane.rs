//! 搜索/换源 lane（`XY-ADR-0020`、`XY-PLAN-030` Phase 2/3）：1 个专用 OS 线程，同一时刻只归属
//! 一个搜索或换源会话；Paused 时 `block_on` 返回，lane 线程自动回到待命，继续由 UI 重新提交。

use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::thread;

use xy_reader_app::{
    BookSwitchEvent, BookSwitchSearchTask, ReadingError, SearchEvent, SearchSessionTask,
};

/// 搜索事件队列容量（与引擎有界事件队列同量级；满时阻塞 lane，由 UI 16ms drain 释放）。
pub(crate) const SEARCH_EVENT_QUEUE_CAPACITY: usize = 256;
const SEARCH_JOB_QUEUE_CAPACITY: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SearchLaneKind {
    Search,
    Switch,
}

enum LaneTask {
    Search(SearchSessionTask),
    Switch(BookSwitchSearchTask),
}

struct LaneJob {
    kind: SearchLaneKind,
    generation: u64,
    task: LaneTask,
}

/// lane 事件：引擎搜索事件、换源事件或适配器级错误（由 UI 投影为错误态）。
pub(crate) enum SearchLaneEvent {
    Event(SearchEvent),
    SwitchEvent(BookSwitchEvent),
    Failed(ReadingError),
}

pub(crate) struct SearchLane {
    jobs: SyncSender<LaneJob>,
}

pub(crate) struct SearchEventInbox {
    events: Receiver<(SearchLaneKind, u64, SearchLaneEvent)>,
}

impl SearchLane {
    pub(crate) fn new() -> Result<(Self, SearchEventInbox), String> {
        let (jobs_tx, jobs_rx) = sync_channel::<LaneJob>(SEARCH_JOB_QUEUE_CAPACITY);
        let (events_tx, events_rx) =
            sync_channel::<(SearchLaneKind, u64, SearchLaneEvent)>(SEARCH_EVENT_QUEUE_CAPACITY);
        thread::Builder::new()
            .name("xy-search-lane".into())
            .spawn(move || lane_loop(jobs_rx, events_tx))
            .map_err(|error| format!("启动搜索 lane 失败：{error}"))?;
        Ok((
            Self { jobs: jobs_tx },
            SearchEventInbox { events: events_rx },
        ))
    }

    /// 提交一次搜索运行（首搜或继续）；队列满返回 false，不创建临时线程。
    pub(crate) fn submit(&self, generation: u64, task: SearchSessionTask) -> bool {
        self.send(LaneJob {
            kind: SearchLaneKind::Search,
            generation,
            task: LaneTask::Search(task),
        })
    }

    /// 提交一次换源运行（首搜或继续）；与搜索共用同一 lane 与单会话约束。
    pub(crate) fn submit_switch(&self, generation: u64, task: BookSwitchSearchTask) -> bool {
        self.send(LaneJob {
            kind: SearchLaneKind::Switch,
            generation,
            task: LaneTask::Switch(task),
        })
    }

    fn send(&self, job: LaneJob) -> bool {
        match self.jobs.try_send(job) {
            Ok(()) => true,
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => false,
        }
    }
}

impl SearchEventInbox {
    pub(crate) fn drain(&self) -> Vec<(SearchLaneKind, u64, SearchLaneEvent)> {
        self.events.try_iter().collect()
    }
}

fn lane_loop(jobs: Receiver<LaneJob>, events: SyncSender<(SearchLaneKind, u64, SearchLaneEvent)>) {
    while let Ok(job) = jobs.recv() {
        let kind = job.kind;
        let generation = job.generation;
        match job.task {
            LaneTask::Search(task) => {
                let result = task.run(&|event| {
                    let _ = events.send((kind, generation, SearchLaneEvent::Event(event)));
                });
                if let Err(error) = result {
                    let _ = events.send((kind, generation, SearchLaneEvent::Failed(error)));
                }
            }
            LaneTask::Switch(task) => {
                let result = task.run(&|event| {
                    let _ = events.send((kind, generation, SearchLaneEvent::SwitchEvent(event)));
                });
                if let Err(error) = result {
                    let _ = events.send((kind, generation, SearchLaneEvent::Failed(error)));
                }
            }
        }
    }
}
