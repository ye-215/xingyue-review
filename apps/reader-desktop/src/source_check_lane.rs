//! 书源校验 lane（`XY-PLAN-030` Phase 4）：1 个专用 OS 线程承接 App 校验任务并回投事件。
//! 任务本身在共享 `SyncSource` runtime 上执行；软截止 Paused 时 `block_on` 返回，lane 回到待命。

use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::thread;

use xy_reader_app::{ReadingError, SourceCheckTask};
use xy_reader_model::SourceCheckEvent;

const SOURCE_CHECK_JOB_QUEUE_CAPACITY: usize = 2;
const SOURCE_CHECK_EVENT_QUEUE_CAPACITY: usize = 256;

struct SourceCheckJob {
    generation: u64,
    task: SourceCheckTask,
}

pub(crate) enum SourceCheckLaneEvent {
    Event(SourceCheckEvent),
    Failed(ReadingError),
}

pub(crate) struct SourceCheckLane {
    jobs: SyncSender<SourceCheckJob>,
}

pub(crate) struct SourceCheckInbox {
    events: Receiver<(u64, SourceCheckLaneEvent)>,
}

impl SourceCheckLane {
    pub(crate) fn new() -> Result<(Self, SourceCheckInbox), String> {
        let (jobs_tx, jobs_rx) = sync_channel::<SourceCheckJob>(SOURCE_CHECK_JOB_QUEUE_CAPACITY);
        let (events_tx, events_rx) =
            sync_channel::<(u64, SourceCheckLaneEvent)>(SOURCE_CHECK_EVENT_QUEUE_CAPACITY);
        thread::Builder::new()
            .name("xy-source-check-lane".into())
            .spawn(move || lane_loop(jobs_rx, events_tx))
            .map_err(|error| format!("启动书源校验 lane 失败：{error}"))?;
        Ok((
            Self { jobs: jobs_tx },
            SourceCheckInbox { events: events_rx },
        ))
    }

    /// 提交一次校验运行；队列满或断开返回 false，不创建临时线程。
    pub(crate) fn submit(&self, generation: u64, task: SourceCheckTask) -> bool {
        match self.jobs.try_send(SourceCheckJob { generation, task }) {
            Ok(()) => true,
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => false,
        }
    }
}

impl SourceCheckInbox {
    pub(crate) fn drain(&self) -> Vec<(u64, SourceCheckLaneEvent)> {
        self.events.try_iter().collect()
    }
}

fn lane_loop(jobs: Receiver<SourceCheckJob>, events: SyncSender<(u64, SourceCheckLaneEvent)>) {
    while let Ok(job) = jobs.recv() {
        let generation = job.generation;
        let result = job.task.run(&|event| {
            let _ = events.send((generation, SourceCheckLaneEvent::Event(event)));
        });
        if let Err(error) = result {
            let _ = events.send((generation, SourceCheckLaneEvent::Failed(error)));
        }
    }
}
