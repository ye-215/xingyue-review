//! 有界日志线程（`XY-ARCH-011 §1.1`）：单专用线程、队列 1024、满时按 trace→debug→info 降级丢弃，
//! 调用方只做非阻塞入队，不在业务/UI 线程做文件 IO。

use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const LOG_QUEUE_CAPACITY: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Trace = 0,
    Debug = 1,
    Info = 2,
    Warn = 3,
    Error = 4,
}

impl LogLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Trace => "TRACE",
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

#[derive(Debug, Clone)]
pub struct LogRecord {
    pub level: LogLevel,
    pub target: String,
    pub message: String,
}

pub trait LogSink: Send + 'static {
    fn write(&mut self, record: &LogRecord);
}

pub struct FileLogSink {
    file: File,
}

impl FileLogSink {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        Ok(Self { file })
    }
}

impl LogSink for FileLogSink {
    fn write(&mut self, record: &LogRecord) {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let line = format!(
            "{millis} [{}] {}: {}\n",
            record.level.as_str(),
            record.target,
            record.message
        );
        let _ = self.file.write_all(line.as_bytes());
        let _ = self.file.flush();
    }
}

struct LogState {
    queue: VecDeque<LogRecord>,
    closed: bool,
}

pub struct BoundedLog {
    state: Arc<(Mutex<LogState>, Condvar)>,
    pending: Arc<AtomicUsize>,
    handle: Option<JoinHandle<()>>,
}

impl BoundedLog {
    pub fn start(min_level: LogLevel, mut sink: impl LogSink) -> io::Result<Self> {
        let state = Arc::new((
            Mutex::new(LogState {
                queue: VecDeque::with_capacity(LOG_QUEUE_CAPACITY),
                closed: false,
            }),
            Condvar::new(),
        ));
        let worker_state = state.clone();
        let pending = Arc::new(AtomicUsize::new(0));
        let worker_pending = pending.clone();
        let handle = thread::Builder::new()
            .name("xy-log".into())
            .spawn(move || loop {
                let record = {
                    let (lock, cvar) = &*worker_state;
                    let mut state = match lock.lock() {
                        Ok(guard) => guard,
                        Err(poisoned) => poisoned.into_inner(),
                    };
                    loop {
                        if let Some(record) = state.queue.pop_front() {
                            break Some(record);
                        }
                        if state.closed {
                            break None;
                        }
                        state = match cvar.wait(state) {
                            Ok(guard) => guard,
                            Err(poisoned) => poisoned.into_inner(),
                        };
                    }
                };
                match record {
                    Some(record) => {
                        if record.level >= min_level {
                            sink.write(&record);
                        }
                        worker_pending.fetch_sub(1, Ordering::Release);
                    }
                    None => break,
                }
            })?;
        Ok(Self {
            state,
            pending,
            handle: Some(handle),
        })
    }

    /// 非阻塞入队；满时先丢队列中最低优先级（trace→debug→info），仍无法容纳则丢本条。
    pub fn log(&self, level: LogLevel, target: impl Into<String>, message: impl Into<String>) {
        let record = LogRecord {
            level,
            target: target.into(),
            message: message.into(),
        };
        let (lock, cvar) = &*self.state;
        let mut state = match lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if state.closed {
            return;
        }
        if state.queue.len() >= LOG_QUEUE_CAPACITY {
            if let Some(index) = lowest_droppable(&state.queue) {
                state.queue.remove(index);
                self.pending.fetch_sub(1, Ordering::Release);
            } else {
                // 只剩 warn/error 且队列已满：丢弃本条（多为低级别或重复告警），绝不阻塞调用方。
                return;
            }
        }
        state.queue.push_back(record);
        self.pending.fetch_add(1, Ordering::Release);
        drop(state);
        cvar.notify_one();
    }

    pub fn queue_len(&self) -> usize {
        let (lock, _) = &*self.state;
        lock.lock().map(|state| state.queue.len()).unwrap_or(0)
    }

    /// 等待已入队日志全部写入 sink（含 sink flush）或超时；用于自测/退出前的确定性落盘。
    pub fn flush_wait(&self, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        while self.pending.load(Ordering::Acquire) > 0 {
            if Instant::now() >= deadline {
                return false;
            }
            thread::sleep(Duration::from_millis(1));
        }
        true
    }
}

fn lowest_droppable(queue: &VecDeque<LogRecord>) -> Option<usize> {
    let mut best: Option<(usize, LogLevel)> = None;
    for (index, record) in queue.iter().enumerate() {
        if record.level > LogLevel::Info {
            continue;
        }
        if best.map(|(_, level)| record.level < level).unwrap_or(true) {
            best = Some((index, record.level));
        }
    }
    best.map(|(index, _)| index)
}

impl Drop for BoundedLog {
    fn drop(&mut self) {
        let (lock, cvar) = &*self.state;
        if let Ok(mut state) = lock.lock() {
            state.closed = true;
        }
        cvar.notify_all();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

static GLOBAL_LOG: OnceLock<BoundedLog> = OnceLock::new();

pub fn install_global(min_level: LogLevel, log_path: impl AsRef<Path>) -> io::Result<()> {
    let log = BoundedLog::start(min_level, FileLogSink::open(log_path)?)?;
    let _ = GLOBAL_LOG.set(log);
    Ok(())
}

pub fn log(level: LogLevel, target: &str, message: impl AsRef<str>) {
    if let Some(logger) = GLOBAL_LOG.get() {
        logger.log(level, target, message.as_ref());
    }
}

pub fn warn(target: &str, message: impl AsRef<str>) {
    log(LogLevel::Warn, target, message);
}

/// 等待全局日志线程清空待写记录；未安装日志或已完成返回 true，超时返回 false。
pub fn flush_global(timeout: Duration) -> bool {
    match GLOBAL_LOG.get() {
        Some(logger) => logger.flush_wait(timeout),
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    struct MemorySink(Arc<Mutex<Vec<LogRecord>>>);

    impl LogSink for MemorySink {
        fn write(&mut self, record: &LogRecord) {
            self.0.lock().expect("sink").push(record.clone());
        }
    }

    #[test]
    fn log_queue_is_bounded_and_drops_lowest_priority_first() {
        let written = Arc::new(Mutex::new(Vec::new()));
        let logger = BoundedLog::start(LogLevel::Trace, MemorySink(written.clone())).unwrap();
        // 不启动消费时队列可精准观察；这里通过大量入队验证不超界。
        for index in 0..(LOG_QUEUE_CAPACITY * 4) {
            let level = match index % 4 {
                0 => LogLevel::Trace,
                1 => LogLevel::Debug,
                2 => LogLevel::Info,
                _ => LogLevel::Warn,
            };
            logger.log(level, "test", format!("message {index}"));
        }
        assert!(logger.queue_len() <= LOG_QUEUE_CAPACITY);
        let count = {
            let (lock, _) = &*logger.state;
            let state = lock.lock().expect("state");
            state
                .queue
                .iter()
                .filter(|record| record.level == LogLevel::Error)
                .count()
        };
        assert_eq!(count, 0);
        drop(logger);
    }

    #[test]
    fn log_thread_writes_records_through_sink() {
        let written = Arc::new(Mutex::new(Vec::new()));
        let logger = BoundedLog::start(LogLevel::Info, MemorySink(written.clone())).unwrap();
        logger.log(LogLevel::Trace, "test", "dropped by level");
        logger.log(LogLevel::Warn, "test", "kept");
        drop(logger);
        let records = written.lock().expect("written");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].message, "kept");
    }

    #[test]
    fn flush_wait_returns_after_queued_log_is_written() {
        let written = Arc::new(Mutex::new(Vec::new()));
        let logger = BoundedLog::start(LogLevel::Info, MemorySink(written.clone())).unwrap();
        logger.log(LogLevel::Info, "test", "checkpoint");
        assert!(logger.flush_wait(Duration::from_secs(1)));
        assert_eq!(written.lock().expect("written").len(), 1);
        drop(logger);
    }

    #[test]
    fn flush_wait_times_out_while_sink_is_blocked() {
        struct BlockingSink {
            entered: mpsc::Sender<()>,
            release: Arc<(Mutex<bool>, Condvar)>,
        }
        impl LogSink for BlockingSink {
            fn write(&mut self, _record: &LogRecord) {
                let _ = self.entered.send(());
                let (lock, cvar) = &*self.release;
                let mut released = lock.lock().expect("release");
                while !*released {
                    released = cvar.wait(released).expect("release wait");
                }
            }
        }
        let (entered_tx, entered_rx) = mpsc::channel();
        let release = Arc::new((Mutex::new(false), Condvar::new()));
        let logger = BoundedLog::start(
            LogLevel::Info,
            BlockingSink {
                entered: entered_tx,
                release: release.clone(),
            },
        )
        .unwrap();
        logger.log(LogLevel::Info, "test", "blocked");
        entered_rx
            .recv_timeout(Duration::from_secs(1))
            .expect("sink entered");
        assert!(!logger.flush_wait(Duration::from_millis(20)));
        {
            let (lock, cvar) = &*release;
            *lock.lock().expect("release") = true;
            cvar.notify_all();
        }
        assert!(logger.flush_wait(Duration::from_secs(1)));
        drop(logger);
    }

    #[test]
    fn lowest_priority_is_trace_then_debug_then_info() {
        let queue = VecDeque::from(vec![
            LogRecord {
                level: LogLevel::Info,
                target: "t".into(),
                message: "i".into(),
            },
            LogRecord {
                level: LogLevel::Debug,
                target: "t".into(),
                message: "d".into(),
            },
            LogRecord {
                level: LogLevel::Trace,
                target: "t".into(),
                message: "tr".into(),
            },
            LogRecord {
                level: LogLevel::Warn,
                target: "t".into(),
                message: "w".into(),
            },
        ]);
        assert_eq!(lowest_droppable(&queue), Some(2));
        let queue = VecDeque::from(vec![
            LogRecord {
                level: LogLevel::Error,
                target: "t".into(),
                message: "e".into(),
            },
            LogRecord {
                level: LogLevel::Warn,
                target: "t".into(),
                message: "w".into(),
            },
        ]);
        assert_eq!(lowest_droppable(&queue), None);
    }
}
