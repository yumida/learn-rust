use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Stats {
    pub created: u64,
    pub updated: u64,
    pub deleted: u64,
}

#[derive(Default)]
pub struct StatsStore {
    inner: Mutex<Stats>,
}

impl StatsStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_created(&self) {
        if let Ok(mut stats) = self.inner.lock() {
            stats.created += 1;
        }
    }

    pub fn record_updated(&self) {
        if let Ok(mut stats) = self.inner.lock() {
            stats.updated += 1;
        }
    }

    pub fn record_deleted(&self) {
        if let Ok(mut stats) = self.inner.lock() {
            stats.deleted += 1;
        }
    }

    pub fn snapshot(&self) -> Stats {
        self.inner.lock().map(|stats| *stats).unwrap_or_default()
    }
}
