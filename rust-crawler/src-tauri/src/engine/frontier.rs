use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::sync::Mutex;

use tokio::sync::Notify;

#[derive(Debug, Clone)]
pub struct FrontierItem {
    pub url: String,
    pub depth: usize,
    pub priority: f64,
    pub(crate) seq: u64,
}

impl FrontierItem {
    pub fn new(url: String, depth: usize, priority: f64) -> Self {
        Self {
            url,
            depth,
            priority,
            seq: 0,
        }
    }
}

impl PartialEq for FrontierItem {
    fn eq(&self, other: &Self) -> bool {
        self.depth == other.depth
            && self.priority.total_cmp(&other.priority) == Ordering::Equal
            && self.seq == other.seq
    }
}

impl Eq for FrontierItem {}

impl Ord for FrontierItem {
    fn cmp(&self, other: &Self) -> Ordering {
        // BinaryHeap في Rust هو Max-Heap: العمق الأصغر أولاً (BFS)، ثم الأولوية الأعلى، ثم الأقدم دخولاً
        other
            .depth
            .cmp(&self.depth)
            .then_with(|| self.priority.total_cmp(&other.priority))
            .then_with(|| other.seq.cmp(&self.seq))
    }
}

impl PartialOrd for FrontierItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct FrontierState {
    heap: BinaryHeap<FrontierItem>,
    next_seq: u64,
    in_flight: usize,
    max_queue: usize,
    closed: bool,
}

pub struct Frontier {
    state: Mutex<FrontierState>,
    notify: Notify,
}

impl Frontier {
    pub fn new(max_queue: usize) -> Self {
        let cap = if max_queue == 0 { 250_000 } else { max_queue };
        Self {
            state: Mutex::new(FrontierState {
                heap: BinaryHeap::new(),
                next_seq: 0,
                in_flight: 0,
                max_queue: cap,
                closed: false,
            }),
            notify: Notify::new(),
        }
    }

    pub fn push(&self, mut item: FrontierItem) -> bool {
        let pushed = {
            let mut st = self.state.lock().expect("frontier lock poisoned");
            if st.closed || st.heap.len() >= st.max_queue {
                false
            } else {
                st.next_seq += 1;
                item.seq = st.next_seq;
                st.heap.push(item);
                true
            }
        };
        if pushed {
            self.notify.notify_one();
        }
        pushed
    }

    pub async fn pop(&self) -> Option<FrontierItem> {
        loop {
            let notified = self.notify.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();

            {
                let mut st = self.state.lock().expect("frontier lock poisoned");
                if st.closed {
                    return None;
                }
                if let Some(item) = st.heap.pop() {
                    st.in_flight += 1;
                    return Some(item);
                }
                if st.in_flight == 0 {
                    return None;
                }
            }

            notified.await;
        }
    }

    pub fn done(&self) {
        let wake_all = {
            let mut st = self.state.lock().expect("frontier lock poisoned");
            st.in_flight = st.in_flight.saturating_sub(1);
            st.heap.is_empty() && st.in_flight == 0
        };
        if wake_all {
            self.notify.notify_waiters();
        }
    }

    pub fn close(&self) {
        {
            let mut st = self.state.lock().expect("frontier lock poisoned");
            st.closed = true;
        }
        self.notify.notify_waiters();
    }

    pub fn len(&self) -> usize {
        self.state.lock().map(|s| s.heap.len()).unwrap_or(0)
    }
}
