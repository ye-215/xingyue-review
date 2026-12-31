//! 搜索 lane（`XY-ADR-0020`、`XY-PLAN-030` Phase 2）：1 个专用 OS 线程，同一时刻只归属一个搜索会话。
//! Paused 时 `block_on` 返回，lane 线程自动回到待命；继续时由 UI 重新提交任务。

use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::thread;

use xy_reader_app::{ReadingError, SearchEvent, SearchSessionTask};

/// 搜索事件队列容量（与引擎有界事件队列同量级；满时阻塞 lane，由 UI 16ms drain 释放）。
pub(crate) const SEARCH_EVENT_QUEUE_CAPACITY: usize = 256;
const SEARCH_JOB_QUEUE_CAPACITY: usize = 2;

struct LaneJob {
    generation: u64,
    task: SearchSessionTask,
}

/// 搜索 lane 事件：引擎事件或适配器级错误（由 UI 投影为错误态）。
pub(crate) enum SearchLaneEvent {
    Event(SearchEvent),
    Failed(ReadingError),
}

pub(crate) struct SearchLane {
    jobs: SyncSender<LaneJob>,
}

pub(crate) struct SearchEventInbox {
    events: Receiver<(u64, SearchLaneEvent)>,
}

impl SearchLane {
    pub(crate) fn new() -> Result<(Self, SearchEventInbox), String> {
        let (jobs_tx, jobs_rx) = sync_channel::<LaneJob>(SEARCH_JOB_QUEUE_CAPACITY);
        let (events_tx, events_rx) =
            sync_channel::<(u64, SearchLaneEvent)>(SEARCH_EVENT_QUEUE_CAPACITY);
        thread::Builder::new()
            .name("xy-search-lane".into())
            .spawn(move || lane_loop(jobs_rx, events_tx))
            .map_err(|error| format!("启动搜索 lane 失败：{error}"))?;
        Ok((
            Self { jobs: jobs_tx },
            SearchEventInbox { events: events_rx },
        ))
    }

    /// 提交一次运行（首搜或继续）；队列满返回 false，由调用方显示忙态，不创建临时线程。
    pub(crate) fn submit(&self, generation: u64, task: SearchSessionTask) -> bool {
        match self.jobs.try_send(LaneJob { generation, task }) {
            Ok(()) => true,
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => false,
        }
    }
}

impl SearchEventInbox {
    pub(crate) fn drain(&self) -> Vec<(u64, SearchLaneEvent)> {
        self.events.try_iter().collect()
    }
}

fn lane_loop(jobs: Receiver<LaneJob>, events: SyncSender<(u64, SearchLaneEvent)>) {
    while let Ok(job) = jobs.recv() {
        let generation = job.generation;
        let result = job.task.run(&|event| {
            events
                .send((generation, SearchLaneEvent::Event(event)))
                .map(|_| ())
                .unwrap_or(())
        });
        if let Err(error) = result {
            let _ = events.send((generation, SearchLaneEvent::Failed(error)));
        }
    }
}
