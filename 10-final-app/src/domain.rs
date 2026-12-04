use serde::{Deserialize, Serialize};
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::AppError;

pub const MAX_TITLE_LEN: usize = 120;

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TaskId(u64);

impl TaskId {
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Todo,
    Doing,
    Done,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Todo => "todo",
            Status::Doing => "doing",
            Status::Done => "done",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "todo" => Some(Self::Todo),
            "doing" => Some(Self::Doing),
            "done" => Some(Self::Done),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Timestamps {
    pub created_at: i64,
    pub due_at: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct Task {
    id: TaskId,
    title: String,
    status: Status,
    timestamps: Timestamps,
}

impl Task {
    pub(crate) fn restore(
        id: TaskId,
        title: String,
        status: Status,
        timestamps: Timestamps,
    ) -> Self {
        Self {
            id,
            title,
            status,
            timestamps,
        }
    }

    pub fn id(&self) -> TaskId {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn status(&self) -> Status {
        self.status
    }

    pub fn timestamps(&self) -> &Timestamps {
        &self.timestamps
    }

    pub(crate) fn with_status(&self, status: Status) -> Self {
        let mut task = self.clone();
        task.status = status;
        task
    }
}

// Supertrait: setiap Task adalah Entity dan Auditable.
pub trait Entity {
    fn id(&self) -> TaskId;
}

impl Entity for Task {
    fn id(&self) -> TaskId {
        self.id
    }
}

pub trait Auditable: Entity {
    fn created_at(&self) -> i64;
}

impl Auditable for Task {
    fn created_at(&self) -> i64 {
        self.timestamps.created_at
    }
}

// Extension trait: menambah behaviour tanpa mengubah tipe Task.
pub trait TaskExt {
    fn is_overdue(&self, at: i64) -> bool;
    fn status_label(&self) -> &'static str;
}

impl TaskExt for Task {
    fn is_overdue(&self, at: i64) -> bool {
        self.status() != Status::Done
            && self
                .timestamps
                .due_at
                .is_some_and(|due_at| due_at < at)
    }

    fn status_label(&self) -> &'static str {
        self.status.as_str()
    }
}

#[derive(Debug, Clone)]
pub struct TaskDraft {
    title: String,
    status: Status,
    timestamps: Timestamps,
}

impl TaskDraft {
    pub fn new(title: &str, created_at: i64) -> Result<Self, AppError> {
        let title = validate_title(title)?;
        Ok(Self {
            title,
            status: Status::Todo,
            timestamps: Timestamps {
                created_at,
                due_at: None,
            },
        })
    }

    pub fn with_due(mut self, due_at: Option<i64>) -> Self {
        self.timestamps.due_at = due_at;
        self
    }

    pub fn with_status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }

    pub(crate) fn into_parts(self) -> (String, Status, Timestamps) {
        (self.title, self.status, self.timestamps)
    }
}

#[derive(Debug, Clone)]
pub struct TaskFilter {
    pub status: Option<Status>,
    pub q: Option<String>,
    pub limit: usize,
    pub offset: usize,
}

impl Default for TaskFilter {
    fn default() -> Self {
        Self {
            status: None,
            q: None,
            limit: 50,
            offset: 0,
        }
    }
}

fn validate_title(title: &str) -> Result<String, AppError> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err(AppError::BadRequest("judul tidak boleh kosong".to_string()));
    }
    if trimmed.chars().count() > MAX_TITLE_LEN {
        return Err(AppError::BadRequest(format!(
            "judul maksimal {MAX_TITLE_LEN} karakter"
        )));
    }
    Ok(trimmed.to_string())
}
