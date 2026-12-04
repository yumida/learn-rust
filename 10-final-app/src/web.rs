use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::domain::{now, Auditable, Entity, Status, Task, TaskExt, TaskFilter, TaskId};
use crate::error::AppError;
use crate::repo::TaskRepo;
use crate::service::TaskService;
use crate::stats::Stats;

pub type AnyRepo = Box<dyn TaskRepo + Send + Sync>;
pub type AnyService = TaskService<AnyRepo>;

#[derive(Clone)]
pub struct AppState {
    service: Arc<AnyService>,
}

#[derive(Deserialize)]
struct CreateTask {
    title: String,
    due_at: Option<i64>,
}

#[derive(Deserialize)]
struct StatusInput {
    status: Status,
}

#[derive(Deserialize)]
struct ListQuery {
    status: Option<Status>,
    q: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
}

#[derive(Serialize)]
pub struct TaskResponse {
    id: u64,
    title: String,
    status: Status,
    created_at: i64,
    due_at: Option<i64>,
    overdue: bool,
}

impl From<Task> for TaskResponse {
    fn from(task: Task) -> Self {
        let overdue = task.is_overdue(now());
        Self {
            id: Entity::id(&task).get(),
            title: task.title().to_string(),
            status: task.status(),
            created_at: Auditable::created_at(&task),
            due_at: task.timestamps().due_at,
            overdue,
        }
    }
}

#[derive(Serialize)]
pub struct HealthResponse {
    pub repo: &'static str,
    pub stats: Stats,
}

async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        repo: state.service.repo_name(),
        stats: state.service.stats(),
    })
}

async fn create_task(
    State(state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> Result<(StatusCode, Json<TaskResponse>), AppError> {
    let task = state
        .service
        .create(&payload.title, payload.due_at, now())?;
    Ok((StatusCode::CREATED, Json(TaskResponse::from(task))))
}

async fn list_tasks(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<Json<Vec<TaskResponse>>, AppError> {
    let filter = TaskFilter {
        status: query.status,
        q: query.q,
        limit: query.limit.unwrap_or(50).clamp(1, 200),
        offset: query.offset.unwrap_or(0),
    };
    let tasks = state.service.list(&filter)?;
    Ok(Json(tasks.into_iter().map(TaskResponse::from).collect()))
}

async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<TaskResponse>, AppError> {
    let task = state.service.get(TaskId::new(id))?;
    Ok(Json(TaskResponse::from(task)))
}

async fn update_status(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(payload): Json<StatusInput>,
) -> Result<Json<TaskResponse>, AppError> {
    let task = state
        .service
        .set_status(TaskId::new(id), payload.status)?;
    Ok(Json(TaskResponse::from(task)))
}

async fn delete_task(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<StatusCode, AppError> {
    state.service.delete(TaskId::new(id))?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router(service: AnyService) -> Router {
    let state = AppState {
        service: Arc::new(service),
    };

    Router::new()
        .route("/health", get(health))
        .route("/tasks", get(list_tasks).post(create_task))
        .route(
            "/tasks/{id}",
            get(get_task).patch(update_status).delete(delete_task),
        )
        .with_state(state)
}
