use std::sync::Arc;

use taskboard::repo::{MemoryRepo, SqliteRepo, TaskRepo};
use taskboard::service::TaskService;
use taskboard::stats::StatsStore;
use taskboard::web;

fn open_repo() -> Result<Box<dyn TaskRepo + Send + Sync>, Box<dyn std::error::Error>> {
    match std::env::var("TASK_DB").as_deref() {
        Ok("memory") => Ok(Box::new(MemoryRepo::new())),
        _ => {
            let path = std::env::var("TASK_DB_PATH").unwrap_or_else(|_| "taskboard.db".to_string());
            Ok(Box::new(SqliteRepo::open(&path)?))
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let repo = open_repo()?;
    let stats = Arc::new(StatsStore::new());
    let service = TaskService::new(repo, stats);
    let app = web::router(service);

    let addr = std::env::var("BIND").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("taskboard listening on http://{addr}");
    axum::serve(listener, app).await?;

    Ok(())
}
