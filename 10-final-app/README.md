# 10 - Final App: TaskBoard (axum + SQLite)

Aplikasi kecil sebagai misi akhir: memakai hampir semua pendekatan dari modul 09 —
library/package (crate lib + bin), include (modul), framework (axum), database
(SQLite), dependency (Cargo), polymorphism (generic + `dyn` + enum), encapsulation
(field privat + modul), extend (extension trait), dan "inheritance" lewat
composition/supertrait (Rust tidak punya class inheritance).

## Stack

- axum 0.8 (HTTP), tokio (async runtime)
- rusqlite 0.43 dengan SQLite bundled (tidak butuh system SQLite)
- serde / serde_json, thiserror

## Struktur

- `src/main.rs` — entry, membuka repo (SQLite atau memory), mendengar HTTP
- `src/lib.rs` — ekspor modul
- `src/domain.rs` — `TaskId` (newtype), `Status`, `Task` (field privat),
  `TaskDraft`, `TaskFilter`, trait `Entity`/`Auditable`, extension `TaskExt`
- `src/repo.rs` — trait `TaskRepo`, implementasi `MemoryRepo` dan `SqliteRepo`
- `src/service.rs` — `TaskService<R>` generik, mencatat stats
- `src/stats.rs` — `Stats` dengan `Mutex` (interior mutability)
- `src/web.rs` — router, handler, DTO, pemetaan error ke HTTP
- `tests/taskboard.rs` — tes memory dan SQLite

## Menjalankan

```bat
cd 10-final-app
cargo run
```

Buka `http://127.0.0.1:3000/health`.

Mode tanpa file database (statis per proses):

```bat
set TASK_DB=memory
cargo run
```

PowerShell:

```powershell
$env:TASK_DB="memory"; cargo run
```

Lokasi file SQLite default: `taskboard.db` (di folder kerja). Ganti dengan
`TASK_DB_PATH=path\to\task.db`. Port: `BIND=127.0.0.1:3000`.

Build pertama butuh waktu (rusqlite bundled mengompilasi SQLite).

## Tes

```bat
cargo test
```

4 tes: CRUD memory, validasi judul, roundtrip SQLite, dan not-found.

## API

| Method | Path | Isi |
| :--- | :--- | :--- |
| GET | `/health` | Nama repo + statistik |
| POST | `/tasks` | `{"title":"...","due_at":null}` |
| GET | `/tasks?status=done&q=rust&limit=20&offset=0` | List/filter |
| GET | `/tasks/{id}` | Detail |
| PATCH | `/tasks/{id}` | `{"status":"doing"}` |
| DELETE | `/tasks/{id}` | Hapus (204) |

Contoh (cmd):

```bat
curl -X POST http://127.0.0.1:3000/tasks -H "Content-Type: application/json" -d "{\"title\":\"belajar rust\"}"
curl http://127.0.0.1:3000/tasks
curl -X PATCH http://127.0.0.1:3000/tasks/1 -H "Content-Type: application/json" -d "{\"status\":\"done\"}"
curl -X DELETE http://127.0.0.1:3000/tasks/1
```

Error dikembalikan sebagai `{"error":"..."}` dengan status yang sesuai
(400/404/500).

## Pemetaan pendekatan

| Pendekatan | Lokasi |
| :--- | :--- |
| library/package | crate `taskboard` (lib + bin) |
| include | modul `domain`, `repo`, `service`, `stats`, `web` |
| framework | axum router/handler |
| database | `SqliteRepo` (SQLite), `MemoryRepo` |
| dependency | `Cargo.toml` |
| polymorphism | `TaskService<R>`, `TaskRepo` + `Box<dyn ...>`, `Status` |
| package/lib/bin | `src/lib.rs` + `src/main.rs` |
| encapsulation | field privat, modul, akses lewat method |
| extend | `TaskExt` (`is_overdue`, `status_label`) |
| inheritance (tanpa pewarisan) | composition `Task` memuat `TaskId`/`Timestamps`, supertrait `Entity`/`Auditable` |
| newtype | `TaskId(u64)` |
| interior mutability | `Arc<Mutex<Stats>>` / `Mutex` di repo |
| error | enum `AppError` + `IntoResponse` |
