use std::sync::Arc;

use crate::domain::{Status, Task, TaskDraft, TaskFilter, TaskId};
use crate::error::AppError;
use crate::repo::TaskRepo;
use crate::stats::{Stats, StatsStore};

pub struct TaskService<R: TaskRepo> {
    repo: R,
    stats: Arc<StatsStore>,
}

impl<R: TaskRepo> TaskService<R> {
    pub fn new(repo: R, stats: Arc<StatsStore>) -> Self {
        Self { repo, stats }
    }

    pub fn repo_name(&self) -> &'static str {
        self.repo.name()
    }

    pub fn create(
        &self,
        title: &str,
        due_at: Option<i64>,
        created_at: i64,
    ) -> Result<Task, AppError> {
        let draft = TaskDraft::new(title, created_at)?.with_due(due_at);
        let task = self.repo.add(draft)?;
        self.stats.record_created();
        Ok(task)
    }

    pub fn get(&self, id: TaskId) -> Result<Task, AppError> {
        self.repo.get(id)
    }

    pub fn list(&self, filter: &TaskFilter) -> Result<Vec<Task>, AppError> {
        self.repo.list(filter)
    }

    pub fn set_status(
        &self,
        id: TaskId,
        status: Status,
    ) -> Result<Task, AppError> {
        let task = self.repo.update_status(id, status)?;
        self.stats.record_updated();
        Ok(task)
    }

    pub fn delete(&self, id: TaskId) -> Result<(), AppError> {
        self.repo.delete(id)?;
        self.stats.record_deleted();
        Ok(())
    }

    pub fn stats(&self) -> Stats {
        self.stats.snapshot()
    }
}
