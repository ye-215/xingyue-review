//! 换源候选补齐/校验共用许可池（`XY-PLAN-030` Phase 3）：固定 8 个 OS 工作线程，不占搜索 lane。
//! 任务队列有界（32），满时由 UI 下一帧再提交，保持候选前部优先且不创建临时线程。

use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread;

use xy_reader_app::{
    BookSwitchEnrichTask, BookSwitchVerifyTask, ReadingError, SwitchCandidateEnrichment,
    VerifiedSourceCandidate,
};

pub(crate) const SWITCH_ENRICH_WORKERS: usize = 8;
const JOB_QUEUE_CAPACITY: usize = 32;
const RESULT_QUEUE_CAPACITY: usize = 256;

enum SwitchJob {
    Enrich {
        generation: u64,
        task: BookSwitchEnrichTask,
    },
    Verify {
        generation: u64,
        detail_key: String,
        task: BookSwitchVerifyTask,
    },
}

pub(crate) struct SwitchEnrichOutcome {
    pub(crate) detail_key: String,
    pub(crate) result: Result<SwitchCandidateEnrichment, ReadingError>,
}

pub(crate) enum SwitchPoolOutcome {
    Enrich(SwitchEnrichOutcome),
    Verify {
        detail_key: String,
        result: Result<VerifiedSourceCandidate, ReadingError>,
    },
}

pub(crate) struct SwitchEnrichPool {
    jobs: SyncSender<(u64, SwitchJob)>,
}

pub(crate) struct SwitchEnrichInbox {
    events: Receiver<(u64, (u64, SwitchPoolOutcome))>,
}

impl SwitchEnrichPool {
    pub(crate) fn new() -> Result<(Self, SwitchEnrichInbox), String> {
        let (jobs_tx, jobs_rx) = sync_channel::<(u64, SwitchJob)>(JOB_QUEUE_CAPACITY);
        let (events_tx, events_rx) =
            sync_channel::<(u64, (u64, SwitchPoolOutcome))>(RESULT_QUEUE_CAPACITY);
        let jobs_rx = Arc::new(Mutex::new(jobs_rx));
        for index in 0..SWITCH_ENRICH_WORKERS {
            let receiver = jobs_rx.clone();
            let results = events_tx.clone();
            thread::Builder::new()
                .name(format!("xy-switch-enrich-{index}"))
                .spawn(move || loop {
                    let job = {
                        let guard = receiver.lock().unwrap_or_else(|e| e.into_inner());
                        guard.recv()
                    };
                    let Ok((enrich_generation, job)) = job else {
                        break;
                    };
                    match job {
                        SwitchJob::Enrich { generation, task } => {
                            let detail_key = task.detail_key().to_string();
                            let result = task.run();
                            let _ = results.send((
                                enrich_generation,
                                (
                                    generation,
                                    SwitchPoolOutcome::Enrich(SwitchEnrichOutcome {
                                        detail_key,
                                        result,
                                    }),
                                ),
                            ));
                        }
                        SwitchJob::Verify {
                            generation,
                            detail_key,
                            task,
                        } => {
                            let result = task.run();
                            let _ = results.send((
                                enrich_generation,
                                (generation, SwitchPoolOutcome::Verify { detail_key, result }),
                            ));
                        }
                    }
                })
                .map_err(|error| format!("启动换源补齐线程失败：{error}"))?;
        }
        Ok((
            Self { jobs: jobs_tx },
            SwitchEnrichInbox { events: events_rx },
        ))
    }

    pub(crate) fn submit(&self, generation: u64, task: BookSwitchEnrichTask) -> bool {
        self.try_send((generation, SwitchJob::Enrich { generation, task }))
    }

    pub(crate) fn submit_verify(&self, generation: u64, task: BookSwitchVerifyTask) -> bool {
        let detail_key = task.detail_key().to_string();
        self.try_send((
            generation,
            SwitchJob::Verify {
                generation,
                detail_key,
                task,
            },
        ))
    }

    fn try_send(&self, job: (u64, SwitchJob)) -> bool {
        match self.jobs.try_send(job) {
            Ok(()) => true,
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => false,
        }
    }
}

impl SwitchEnrichInbox {
    pub(crate) fn drain(&self) -> Vec<(u64, (u64, SwitchPoolOutcome))> {
        self.events.try_iter().collect()
    }
}
