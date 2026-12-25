//! 步骤级 Trace（XY-SPEC-005 v0.2 §5）：默认关闭；环形缓冲限长；只记摘要与耗时，不落正文与敏感头。

use std::collections::VecDeque;
use std::time::Instant;

const DIGEST_CHARS: usize = 24;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceEvent {
    pub seq: u64,
    pub step: String,
    pub input_digest: String,
    pub output_digest: String,
    pub elapsed_us: u64,
}

#[derive(Debug, Clone)]
pub struct TraceBuffer {
    cap: usize,
    next_seq: u64,
    events: VecDeque<TraceEvent>,
}

impl TraceBuffer {
    pub fn new(cap: usize) -> Self {
        Self {
            cap: cap.max(1),
            next_seq: 0,
            events: VecDeque::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn events(&self) -> &VecDeque<TraceEvent> {
        &self.events
    }

    pub fn record(&mut self, step: &str, input: &str, output: &str, elapsed_us: u64) {
        if self.events.len() >= self.cap {
            self.events.pop_front();
        }
        let event = TraceEvent {
            seq: self.next_seq,
            step: step.to_string(),
            input_digest: digest(input),
            output_digest: digest(output),
            elapsed_us,
        };
        self.next_seq += 1;
        self.events.push_back(event);
    }
}

/// 摘要：只保留前 24 个字符并把换行/控制符压成空格；不对正文做持久化。
pub fn digest(s: &str) -> String {
    let mut out: String = s
        .chars()
        .take(DIGEST_CHARS)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if s.chars().count() > DIGEST_CHARS {
        out.push('…');
    }
    out
}

/// 包一层计时记录（trace 关闭时直接返回）。
pub fn timed<T: std::fmt::Debug, F: FnOnce() -> T>(
    trace: Option<&mut TraceBuffer>,
    step: &str,
    input: &str,
    f: F,
) -> T {
    let Some(trace) = trace else { return f() };
    let start = Instant::now();
    let out = f();
    let elapsed = start.elapsed().as_micros() as u64;
    trace.record(step, input, &format!("{:?}", out), elapsed);
    out
}
