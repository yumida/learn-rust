use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

use rusqlite::{params, Connection, OptionalExtension, Row};
use rusqlite::types::Type;

use crate::domain::{Task, TaskDraft, TaskFilter, TaskId, Timestamps, Status};
use crate::error::AppError;

pub trait TaskRepo: Send + Sync {
    fn name(&self) -> &'static str;
    fn add(&self, draft: TaskDraft) -> Result<Task, AppError>;
    fn get(&self, id: TaskId) -> Result<Task, AppError>;
    fn list(&self, filter: &TaskFilter) -> Result<Vec<Task>, AppError>;
    fn update_status(&self, id: TaskId, status: Status) -> Result<Task, AppError>;
    fn delete(&self, id: TaskId) -> Result<(), AppError>;
}

pub struct MemoryRepo {
    inner: Mutex<MemoryInner>,
}

struct MemoryInner {
    next_id: u64,
    tasks: BTreeMap<u64, Task>,
}

impl MemoryRepo {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(MemoryInner {
                next_id: 0,
                tasks: BTreeMap::new(),
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, MemoryInner> {
        self.inner.lock().unwrap_or_else(|error| error.into_inner())
    }
}

impl Default for MemoryRepo {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskRepo for MemoryRepo {
    fn name(&self) -> &'static str {
        "memory"
    }

    fn add(&self, draft: TaskDraft) -> Result<Task, AppError> {
        let mut inner = self.lock();
        inner.next_id += 1;
        let (title, status, timestamps) = draft.into_parts();
        let task = Task::restore(TaskId::new(inner.next_id), title, status, timestamps);
        inner.tasks.insert(task.id().get(), task.clone());
        Ok(task)
    }

    fn get(&self, id: TaskId) -> Result<Task, AppError> {
        self.lock()
            .tasks
            .get(&id.get())
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("task {}", id)))
    }

    fn list(&self, filter: &TaskFilter) -> Result<Vec<Task>, AppError> {
        let inner = self.lock();
        let mut items: Vec<Task> = inner
            .tasks
            .values()
            .filter(|task| {
                filter
                    .status
                    .map(|status| task.status() == status)
                    .unwrap_or(true)
            })
            .filter(|task| {
                filter
                    .q
                    .as_ref()
                    .map(|query| task.title().to_lowercase().contains(&query.to_lowercase()))
                    .unwrap_or(true)
            })
            .cloned()
            .collect();

        items.sort_by_key(|task| std::cmp::Reverse(task.id().get()));
        let total = items.len();
        let start = filter.offset.min(total);
        items = items.split_off(start);
        items.truncate(filter.limit);
        Ok(items)
    }

    fn update_status(&self, id: TaskId, status: Status) -> Result<Task, AppError> {
        let mut inner = self.lock();
        let updated = {
            let task = inner
                .tasks
                .get_mut(&id.get())
                .ok_or_else(|| AppError::NotFound(format!("task {}", id)))?;
            task.with_status(status)
        };
        inner.tasks.insert(id.get(), updated.clone());
        Ok(updated)
    }

    fn delete(&self, id: TaskId) -> Result<(), AppError> {
        if self.lock().tasks.remove(&id.get()).is_some() {
            Ok(())
        } else {
            Err(AppError::NotFound(format!("task {}", id)))
        }
    }
}

pub struct SqliteRepo {
    conn: Mutex<Connection>,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    status TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    due_at INTEGER
);";

impl SqliteRepo {
    pub fn open(path: &str) -> Result<Self, AppError> {
        let conn = Connection::open(path)?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|error| error.into_inner())
    }
}

fn row_to_task(row: &Row<'_>) -> rusqlite::Result<Task> {
    let status_text: String = row.get(2)?;
    let status = Status::parse(&status_text).ok_or_else(|| {
        rusqlite::Error::InvalidColumnType(2, "status".to_string(), Type::Text)
    })?;

    Ok(Task::restore(
        TaskId::new(row.get::<_, i64>(0)? as u64),
        row.get(1)?,
        status,
        Timestamps {
            created_at: row.get(3)?,
            due_at: row.get(4)?,
        },
    ))
}

impl TaskRepo for SqliteRepo {
    fn name(&self) -> &'static str {
        "sqlite"
    }

    fn add(&self, draft: TaskDraft) -> Result<Task, AppError> {
        let (title, status, timestamps) = draft.into_parts();
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "INSERT INTO tasks (title, status, created_at, due_at) VALUES (?1, ?2, ?3, ?4)",
        )?;
        stmt.execute(params![
            title.clone(),
            status.as_str(),
            timestamps.created_at,
            timestamps.due_at
        ])?;
        let id = conn.last_insert_rowid();
        Ok(Task::restore(TaskId::new(id as u64), title, status, timestamps))
    }

    fn get(&self, id: TaskId) -> Result<Task, AppError> {
        let conn = self.lock();
        let row = conn
            .query_row(
                "SELECT id, title, status, created_at, due_at FROM tasks WHERE id = ?1",
                [id.get() as i64],
                row_to_task,
            )
            .optional()?;
        row.ok_or_else(|| AppError::NotFound(format!("task {}", id)))
    }

    fn list(&self, filter: &TaskFilter) -> Result<Vec<Task>, AppError> {
        let conn = self.lock();
        let status = filter.status.map(Status::as_str);
        let query = filter.q.as_deref();
        let mut stmt = conn.prepare(
            "SELECT id, title, status, created_at, due_at FROM tasks
             WHERE (?1 IS NULL OR status = ?1)
               AND (?2 IS NULL OR title LIKE '%' || ?2 || '%')
             ORDER BY id DESC
             LIMIT ?3 OFFSET ?4",
        )?;
        let rows = stmt.query_map(
            params![
                status,
                query,
                filter.limit as i64,
                filter.offset as i64
            ],
            row_to_task,
        )?;

        let mut tasks = Vec::new();
        for row in rows {
            tasks.push(row?);
        }
        Ok(tasks)
    }

    fn update_status(&self, id: TaskId, status: Status) -> Result<Task, AppError> {
        let conn = self.lock();
        let changed = conn.execute(
            "UPDATE tasks SET status = ?1 WHERE id = ?2",
            params![status.as_str(), id.get() as i64],
        )?;
        if changed == 0 {
            return Err(AppError::NotFound(format!("task {}", id)));
        }

        let row = conn
            .query_row(
                "SELECT id, title, status, created_at, due_at FROM tasks WHERE id = ?1",
                [id.get() as i64],
                row_to_task,
            )
            .optional()?
            .ok_or_else(|| AppError::NotFound(format!("task {}", id)))?;
        Ok(row)
    }

    fn delete(&self, id: TaskId) -> Result<(), AppError> {
        let conn = self.lock();
        let changed = conn.execute("DELETE FROM tasks WHERE id = ?1", [id.get() as i64])?;
        if changed == 0 {
            Err(AppError::NotFound(format!("task {}", id)))
        } else {
            Ok(())
        }
    }
}

impl TaskRepo for Box<dyn TaskRepo + Send + Sync> {
    fn name(&self) -> &'static str {
        (**self).name()
    }

    fn add(&self, draft: TaskDraft) -> Result<Task, AppError> {
        (**self).add(draft)
    }

    fn get(&self, id: TaskId) -> Result<Task, AppError> {
        (**self).get(id)
    }

    fn list(&self, filter: &TaskFilter) -> Result<Vec<Task>, AppError> {
        (**self).list(filter)
    }

    fn update_status(&self, id: TaskId, status: Status) -> Result<Task, AppError> {
        (**self).update_status(id, status)
    }

    fn delete(&self, id: TaskId) -> Result<(), AppError> {
        (**self).delete(id)
    }
}
