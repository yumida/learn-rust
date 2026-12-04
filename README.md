# LearnRust — Dari Pemula sampai Aplikasi

Jalur belajar Rust modular: 10 langkah progresif, dari dasar sampai aplikasi web.
Modul 01–04 dan 09/10 punya `README.md`; 05–08 dijelaskan di `docs/HANDOVER.md`.

## Cara menjalankan

- Linux/macOS: `bash shared/run_exercise.sh <langkah> [nama_file]`
- Windows: `rustc --edition 2021 -o %TEMP%\exer <langkah>\exercises\nama_file.rs && %TEMP%\exer`

Atau buka setiap langkah sebagai crate tersendiri dan jalankan dengan `cargo run`.

## Jalur belajar

1. 01-foundations — instalasi, hello world, variabel, tipe, kontrol
2. 02-ownership-borrowing — ownership, reference, lifetime dasar
3. 03-structs-enums-patterns — struct, enum, match, pattern matching
4. 04-traits-generics — trait, generic, associated types, closures
5. 05-error-handling — Result, Option, ? operator, custom error
6. 06-concurrency — thread, channel, Arc<Mutex>, async intro
7. 07-io-cli-app — file I/O, clap, logging, config
8. 08-final-project — aplikasi CLI kecil (to-do list manager)
9. 09-advanced — playground lanjutan: polymorphism, encapsulation, extend, inheritance (composition/supertrait), newtype/typestate, interior mutability, error/iterator, modul, associated types/const generics, macros, smart pointers, generics. Semua sample std-only dan otomatis muncul di web compiler.
10. 10-final-app — TaskBoard: API HTTP (axum) + SQLite, memakai hampir semua pendekatan dari modul 09.

## Dokumentasi

- [`docs/HANDOVER.md`](docs/HANDOVER.md) — handover lengkap: arsitektur, modul, playground, aplikasi, troubleshooting, checklist.
- [`agents/learn-rust/SKILL.md`](agents/learn-rust/SKILL.md) — AI skill untuk kerja di repo (juga terdaftar sebagai `learn-rust-handover`).

## Web playground (syntax reference)

```bat
cd web-compiler
node server.js
```

Buka `http://localhost:7878/`. Server menjalankan `rustc` lokal (127.0.0.1).
Contoh 01–18 tertanam di `web-compiler/index.html`; contoh 09–12 dimuat dari
`09-advanced/samples` lewat `GET /samples/09` (kode + penjelasan). Playground
tidak memakai crate, jadi sample 09 harus std-only. Konsep yang butuh crate
(framework, database, dependency, package/library utuh) dipraktikkan di `10-final-app`.

## Menjalankan modul 10 (aplikasi)

`10-final-app` adalah crate standalone (punya `[workspace]` sendiri) karena dependensinya berat (axum + rusqlite):

```bat
cd 10-final-app
cargo run
cargo test
```

Default memakai SQLite `taskboard.db`; `set TASK_DB=memory` untuk mode tanpa file.
Lihat `10-final-app/README.md` untuk endpoint dan contoh curl.

Catatan: `08-final-project/dependencies/` adalah hasil `cargo vendor` (tidak ikut git);
untuk offline vendor ulang dengan `cargo vendor`. `target/` dan file runtime
(`todos.json`, `*.db`) juga di-ignore.
