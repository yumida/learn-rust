use std::sync::Arc;

use taskboard::domain::{now, Auditable, Entity, Status, TaskExt, TaskFilter, TaskId};
use taskboard::repo::{MemoryRepo, SqliteRepo};
use taskboard::service::TaskService;
use taskboard::stats::StatsStore;
use taskboard::AppError;

fn memory_service() -> TaskService<MemoryRepo> {
    TaskService::new(MemoryRepo::new(), Arc::new(StatsStore::new()))
}

#[test]
fn memory_crud_and_stats() {
    let service = memory_service();

    let task = service.create("  belajar rust  ", None, now()).unwrap();
    assert_eq!(task.title(), "belajar rust");
    assert_eq!(task.status(), Status::Todo);
    assert_eq!(service.stats().created, 1);

    let fetched = service.get(task.id()).unwrap();
    assert_eq!(fetched.id(), task.id());

    let updated = service
        .set_status(task.id(), Status::Done)
        .unwrap();
    assert_eq!(updated.status(), Status::Done);
    assert_eq!(service.stats().updated, 1);

    let filter = TaskFilter {
        status: Some(Status::Done),
        q: None,
        limit: 10,
        offset: 0,
    };
    assert_eq!(service.list(&filter).unwrap().len(), 1);

    assert!(!task.is_overdue(0));
    assert_eq!(task.status_label(), "todo");
    assert_eq!(Entity::id(&task).get(), task.id().get());
    assert_eq!(Auditable::created_at(&task), task.timestamps().created_at);

    service.delete(task.id()).unwrap();
    assert!(matches!(
        service.get(task.id()),
        Err(AppError::NotFound(_))
    ));
    assert_eq!(service.stats().deleted, 1);
}

#[test]
fn rejects_empty_and_long_titles() {
    let service = memory_service();

    assert!(matches!(
        service.create("   ", None, 0),
        Err(AppError::BadRequest(_))
    ));

    let long = "x".repeat(121);
    assert!(matches!(
        service.create(&long, None, 0),
        Err(AppError::BadRequest(_))
    ));
}

#[test]
fn sqlite_roundtrip() {
    let service = TaskService::new(
        SqliteRepo::open(":memory:").unwrap(),
        Arc::new(StatsStore::new()),
    );

    let first = service.create("sqlite", None, now()).unwrap();
    let second = service
        .create("database", Some(now() + 60), now())
        .unwrap();

    assert_eq!(service.list(&TaskFilter::default()).unwrap().len(), 2);
    assert_eq!(service.get(first.id()).unwrap().title(), "sqlite");
    assert_eq!(
        service.get(second.id()).unwrap().timestamps().due_at,
        Some(now() + 60)
    );

    let done = service
        .set_status(first.id(), Status::Doing)
        .unwrap();
    assert_eq!(done.status(), Status::Doing);
}

#[test]
fn missing_task_returns_not_found() {
    let service = memory_service();
    assert!(matches!(
        service.get(TaskId::new(999)),
        Err(AppError::NotFound(_))
    ));
    assert!(service.delete(TaskId::new(999)).is_err());
}
