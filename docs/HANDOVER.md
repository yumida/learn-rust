# Handover — LearnRust

**Status:** jalur belajar 10 modul + playground web (30 sample) + aplikasi TaskBoard.
**Update:** 4 Desember 2026
**Upstream:** `https://github.com/yumida/learn-rust`
**Fork:** `https://github.com/maftuhriza-yumida/learn-rust`
**PR aktif:** [#1 — Add advanced Rust playground and TaskBoard app](https://github.com/yumida/learn-rust/pull/1)

> Dokumen ini untuk handover manusia dan AI. Aturan operasi AI yang ringkas ada di
> [`agents/learn-rust/SKILL.md`](../agents/learn-rust/SKILL.md) — file repo ini adalah
> sumber; salinan yang sama juga terdaftar di Hermes sebagai skill `learn-rust-handover`
> untuk sesi ini.

## Isi

1. Apa ini
2. Mulai cepat
3. Peta repo
4. Modul
5. Playground web
6. Aplikasi 10 — TaskBoard
7. Modul 08 — CLI to-do
8. Script bersama
9. Konvensi & aturan kerja
10. Git, PR, dan status
11. Troubleshooting
12. Menambahkan sesuatu — checklist
13. Handover / fresh clone
14. Keterbatasan / kerja lanjut

## 1. Apa ini

Repo ini adalah jalur belajar Rust modular: dari sintaks dasar sampai aplikasi web
ber-database. Ada tiga lapisan penggunaan:

1. **Modul 01–08** — materi dan latihan Rust dasar–menengah (CLI).
2. **09-advanced** — 12 sample lanjutan yang dijalankan di playground web
   (polymorphism, encapsulation, extend, inheritance/composition, newtype/typestate,
   interior mutability, error/iterator, modules, associated types/const generics,
   macros, smart pointers, generics).
3. **10-final-app** — aplikasi TaskBoard (axum + SQLite) sebagai misi akhir, memakai
   hampir semua pendekatan dari modul 09.

Tujuan repo: bukan library produk, melainkan belajar Rust dengan contoh yang bisa
dijalankan langsung, plus satu aplikasi utuh yang menunjukkan arsitektur dan pola.

## 2. Mulai cepat

### Prasyarat

- Windows 11, Rust 1.100.1 (rustup), MSVC Build Tools (rusqlite bundled memakai C compiler),
  Node.js 18+ (yang dipakai saat pengujian: Node 24), git.
- `rustc`/`cargo` di PATH. Jika tidak ada di shell:

```bat
set PATH=%USERPROFILE%\.cargo\bin;%PATH%
```

Untuk bash/MSYS:

```bash
export PATH="/c/Users/Engineer/.cargo/bin:$PATH"
```

### Playground web

```bat
cd web-compiler
node server.js
```

Buka `http://127.0.0.1:7878/`. Server hanya bind `127.0.0.1`, menjalankan `rustc`
lokal, dan memuat 30 sample (18 tertanam + 12 dari `09-advanced/samples`).

### Aplikasi 10

```bat
cd 10-final-app
cargo test
cargo run
```

`cargo test` → 4 passed. Aplikasi listen `http://127.0.0.1:3000/health`.
Mode tanpa file database: `set TASK_DB=memory` (PowerShell:
`$env:TASK_DB="memory"`). Port bisa diubah dengan `BIND`.

### Modul 01–08

```bat
bash shared/run_exercise.sh 01-foundations
```

atau:

```bat
cargo run --manifest-path 01-foundations/Cargo.toml
```

Root Cargo workspace berisi 01–08. `09-advanced` tidak punya Cargo project
(hanya sample std-only); `10-final-app` punya `[workspace]` sendiri.

### Sample 09

```bat
rustc --edition 2021 -O 09-advanced/samples/01-polymorphism.rs -o target/01.exe
target\01.exe
```

Atau pilih sample di playground lalu tekan Run. Playground tidak memakai crate,
jadi sample 09 harus std-only, tanpa `stdin`, dan selesai cepat.

## 3. Peta repo

```
LearnRust/
├─ 01-foundations/              # hello, variabel, tipe, kontrol
├─ 02-ownership-borrowing/      # move/copy, borrow, exercise
├─ 03-structs-enums-patterns/   # struct, enum, match, pattern
├─ 04-traits-generics/          # trait, generic, associated types, closures
├─ 05-error-handling/           # Result, Option, ?, custom error
├─ 06-concurrency/              # thread, channel, Arc<Mutex>, async intro
├─ 07-io-cli-app/               # file I/O, clap, logging, config
├─ 08-final-project/            # CLI to-do (clap + serde + chrono + uuid), JSON
├─ 09-advanced/                 # 12 sample std-only + README + notes.json
├─ 10-final-app/                # TaskBoard: axum + rusqlite, lib + bin + tests
├─ web-compiler/                # server Node + editor + runner rustc
├─ shared/                      # run_exercise.sh, compile.sh
├─ docs/HANDOVER.md             # dokumen ini
├─ agents/learn-rust/SKILL.md    # AI skill (copy untuk handover)
├─ index.html                   # onboarding 01–08
├─ Cargo.toml                   # workspace 01–08
└─ README.md                    # panduan singkat
```

File hasil/build yang di-ignore: `target/`, `10-final-app/target/`,
`08-final-project/dependencies/` (vendor), `08-final-project/todos.json`,
`10-final-app/taskboard.db`, `*.db`, `web-compiler/nul`, `.DS_Store`.
Catatan: `08-final-project/dependencies/` adalah hasil `cargo vendor` dan tidak
ikut ikut git; untuk build offline setelah clone fresh, jalankan `cargo vendor`
atau hapus/rename `08-final-project/.cargo/config.toml` agar memakai crates.io
(jaringan diperlukan).

## 4. Modul

| # | Modul | Isi utama | Cara jalankan/verifikasi |
| :--- | :--- | :--- | :--- |
| 01 | foundations | hello world, variabel/mutability/shadowing, tipe, array/slice/Vec, kontrol, fungsi | `run_exercise.sh 01-foundations` atau `cargo run --manifest-path 01-foundations/Cargo.toml` |
| 02 | ownership-borrowing | move, copy, borrow, referensi, lifetime dasar; latihan `02_move_vs_copy.rs` | sama, plus file exercise |
| 03 | structs-enums-patterns | struct, enum, match, pattern matching | `cargo run` |
| 04 | traits-generics | trait, generic, associated types, closures | `cargo run` |
| 05 | error-handling | `Result`, `Option`, `?`, custom error | `cargo run` |
| 06 | concurrency | thread, channel, `Arc<Mutex>`, async intro | `cargo run` |
| 07 | io-cli-app | file I/O, clap, logging, config | `cargo run` |
| 08 | final-project | CLI to-do: `add`, `list [--status]`, `done <id>`, `delete <id>`; simpan `todos.json` | `cargo run --manifest-path 08-final-project/Cargo.toml` |
| 09 | advanced | 12 sample std-only + README + notes | playground / `rustc` |
| 10 | final-app | TaskBoard HTTP + SQLite | `cargo test`, `cargo run` |

Catatan dokumentasi modul:

- 01–04 dan 09/10 punya `README.md` masing-masing.
- 05–08 belum punya modul `README.md`; istilah, cara jalankan, dan keterbatasan
  dijelaskan di sini (10 punya README sendiri; 08 lihat bagian 7).

## 5. Playground web

### Arsitektur

- `web-compiler/server.js`: HTTP statis untuk `index.html`, endpoint `/run`
  (menulis kode ke temp, memanggil `rustc --edition 2021 -O`, menjalankan exe
  dengan batas 5 detik), `/version`, dan `/samples/09`.
- `/samples/09` membaca `09-advanced/samples/notes.json` dan setiap file `.rs`
  yang dirujuk, lalu mengembalikan `{ name, title, code, notes }`.
- `web-compiler/index.html`: 18 sample/notes tertanam di JS (`SAMPLES`, `NOTES`);
  setelah load, fetch `/samples/09`, merge, rebuild dropdown, dan render notes.
  Total: 30 sample.
- Server membatasi output/waktu dan hanya bind loopback. Kode yang dijalankan adalah
  kode pengguna/trusted; jangan exposed ke internet.

### Menambah sample 09

1. Buat `09-advanced/samples/NN-name.rs`: std-only, deterministic, tanpa `stdin`,
   tanpa file eksternal, output jelas, selesai < 5 detik. Tambahkan komentar header
   yang menjelaskan konsep.
2. Tambah entri di `09-advanced/samples/notes.json`:

```json
{
  "file": "13-new-sample.rs",
  "name": "13 New Sample",
  "title": "Judul singkat",
  "notes": ["Poin 1", "Poin 2", "Poin 3"]
}
```

3. Verifikasi:

```bat
curl http://127.0.0.1:7878/samples/09
```

Pastikan jumlah entri bertambah, POST kodenya ke `/run`, lalu buka playground:
dropdown harus menunjukkan sample baru, notes ter-render, dan Run memberi output.
Perbarui tabel di `09-advanced/README.md` dan root README bila perlu.

Jangan menambahkan crate ke sample playground; framework/database/package yang
perlu crate dipraktikkan di `10-final-app` atau project Cargo terpisah.

## 6. Aplikasi 10 — TaskBoard

### Stack

axum 0.8, tokio, rusqlite 0.43 (SQLite bundled), serde/serde_json, thiserror 2.
`10-final-app` adalah crate standalone dengan `[workspace]` sendiri.

### Struktur

```
10-final-app/
├─ Cargo.toml / Cargo.lock
├─ README.md
├─ src/domain.rs      # TaskId (newtype), Status, Task (field privat), TaskDraft,
│                     # TaskFilter, Entity/Auditable, TaskExt
├─ src/repo.rs        # trait TaskRepo; MemoryRepo, SqliteRepo; row mapping
├─ src/service.rs     # TaskService<R> generik; stats
├─ src/stats.rs       # Stats + StatsStore (Mutex)
├─ src/web.rs         # router, handler, DTO, AppError -> HTTP
├─ src/error.rs       # AppError + IntoResponse
├─ src/main.rs        # buka repo (SQLite/memory), serve
├─ src/lib.rs         # ekspor modul
└─ tests/taskboard.rs # 4 tes: memory CRUD, validasi, SQLite, not-found
```

Alur: `main` membuka repo dan membuat `TaskService<Box<dyn TaskRepo + Send + Sync>>`,
router memakai state; handler memanggil service; service memvalidasi/membangun draft
dan memanggil repo; repo menyimpan ke memory atau SQLite; stats dicatat via
`Arc<Mutex<Stats>>`.

### SQLite

Satu tabel `tasks`:

```sql
id INTEGER PRIMARY KEY AUTOINCREMENT,
title TEXT NOT NULL,
status TEXT NOT NULL,
created_at INTEGER NOT NULL,
due_at INTEGER
```

Tidak ada migration framework; skema dibuat dengan `CREATE TABLE IF NOT EXISTS`
saat membuka repo. Mode `TASK_DB=memory` memakai `MemoryRepo` (BTreeMap) dan tidak
menulis file.

### API

| Method | Path | Isi |
| :--- | :--- | :--- |
| GET | `/health` | Nama repo + statistik |
| POST | `/tasks` | `{"title":"...","due_at":null}` → 201 |
| GET | `/tasks?status=done&q=rust&limit=20&offset=0` | List/filter |
| GET | `/tasks/{id}` | Detail |
| PATCH | `/tasks/{id}` | `{"status":"doing"}` |
| DELETE | `/tasks/{id}` | Hapus → 204 |

Error: `{"error":"..."}` dengan 400/404/500. Lihat `10-final-app/README.md` untuk
contoh curl.

### Pola yang dipakai

| Pendekatan | Penerapan |
| :--- | :--- |
| library/package | crate `taskboard` (lib + bin) |
| include/modul | `domain`, `repo`, `service`, `stats`, `web`, `error` |
| framework | axum router/handler |
| database | `SqliteRepo` + `MemoryRepo` |
| dependency | `Cargo.toml` + `Cargo.lock` |
| polymorphism | `TaskService<R>` generik, `TaskRepo` + `Box<dyn ...>`, enum `Status` |
| encapsulation | field privat, modul, akses via method |
| extend | `TaskExt` (`is_overdue`, `status_label`) |
| inheritance | tidak ada pewarisan kelas; composition (`Task` memuat `TaskId`/`Timestamps`) + supertrait `Entity`/`Auditable` |
| newtype | `TaskId(u64)` |
| interior mutability | `Mutex` di repo/stats, `Arc` untuk shared state |
| error | enum `AppError` + `IntoResponse` |
| async | axum/tokio (handler async) |

Typestate dijelaskan di sample 09 (`05-newtype-typestate.rs`); app memakai builder/
validasi di `TaskDraft`, bukan typestate penuh.

### Tes

`cargo test` → 4 passed:

- `memory_crud_and_stats`: create/list/get/update/delete, stats, extension trait,
  supertrait, not-found.
- `rejects_empty_and_long_titles`: validasi judul kosong/>120 karakter.
- `sqlite_roundtrip`: create/list/get/update di SQLite `:memory:`.
- `missing_task_returns_not_found`.

## 7. Modul 08 — CLI to-do

- `src/main.rs`: clap CLI (`add`, `list --status all|open|done`, `done <id>`,
  `delete <id>`), simpan ke `todos.json` di working directory.
- `src/todo.rs`, `src/storage.rs`: model dan penyimpanan JSON.
- Dependensi: clap, serde, serde_json, chrono, uuid; dependencies di-vendor di
  `08-final-project/dependencies/` (tidak ikut git) dan `.cargo/config.toml`
  memindahkan crates-io ke folder itu.
- Jalankan:

```bat
cd 08-final-project
cargo run -- add "belajar rust" --priority high
cargo run -- list
cargo run -- done <id>
cargo run -- delete <id>
```

- Fresh clone: karena `dependencies/` di-ignore, build offline butuh `cargo vendor`
  lagi, atau rename `.cargo/config.toml` agar memakai crates.io (jaringan).
- 08 tidak punya `README.md`; dokumentasi ada di sini.

## 8. Script bersama

- `shared/run_exercise.sh <modul> [file]`: jika `modul/exercises/file.rs` ada, compile
  dengan `rustc --edition 2021` dan jalankan (default `file=main`); jika tidak ada,
  jalankan `cargo run` untuk modul.
- `shared/compile.sh <modul>`: `cargo build --manifest-path <modul>/Cargo.toml`.

## 9. Konvensi & aturan kerja

- Rust edition 2021; kode/documentasi utama dalam bahasa Indonesia, identifier/CLI
  dalam bahasa Inggris.
- Playground: std-only, tanpa crate/`stdin`/file eksternal; sample harus deterministik
  dan cepat.
- Aplikasi: `Result` untuk error yang bisa dikembalikan, `unwrap` hanya di test/
  titik yang memang tidak boleh gagal; `AppError` untuk HTTP.
- Setiap perubahan sample/module/endpoint: perbarui README yang relevan dan
  `docs/HANDOVER.md` bila perilaku/struktur berubah.
- Default kerja: **modify files only, jangan commit/push/PR kecuali diminta
  eksplisit**. User review diff dan menjalankan e2e sendiri. Jika diminta commit,
  gunakan pesan ringkas, pastikan `git status` bersih dari file ikutan, dan jangan
  sertakan token/kredensial.
- Verifikasi dengan perintah nyata, bukan asumsi. Laporkan pass/total (mis. 4/4,
  12/12, 30 sample).

## 10. Git, PR, dan status

Status saat ini (saat dokumentasi ini ditulis):

- Upstream `yumida/learn-rust`: initial commit `bf6e868` (README saja).
- Local `main`: `e15bbce` — rebase atas `bf6e868`, berisi seluruh isi 01–10.
- Fork `maftuhriza-yumida/learn-rust`: branch `add-playground-and-app` = `e15bbce`.
- PR #1: open, mergeable, 1 commit, 64 files, +5240/−2.
- Push langsung ke upstream: **403** untuk akun `maftuhriza-yumida` (tidak punya
  izin write). Push ke fork: sukses. PR dibuat dengan kredensial GitHub tersimpan;
  jangan commit token.

Alur jika ada perubahan:

```bat
git fetch origin
git rebase origin/main
git push fork add-playground-and-app
```

`main` lokal sudah tracking `fork/add-playground-and-app`, jadi `git push` memperbarui
PR. Kalau ada konflik README (upstream seed vs README kita), pilih versi yang diinginkan;
jangan force push. Untuk PR baru: push branch ke fork, buka PR via GitHub/API, jangan
merge tanpa permintaan.

`git add` bisa gagal pada file `nul` (file sampah di Windows). Hapus file itu
(`del` / `rm`) lalu `git add .`; jangan di-commit.

## 11. Troubleshooting

| Gejala | Penyebab/atasi |
| :--- | :--- |
| `rustc: command not found` | PATH belum memuat `.cargo\bin`; set PATH atau gunakan full path. |
| `cargo build --workspace` gagal setelah 09/10 ditambahkan ke root `members` | 09 tidak punya `Cargo.toml`; 10 punya `[workspace]` sendiri. 09 tetap sample; 10 standalone — jangan masukkan 09 ke root `members`. |
| 08 build offline gagal karena `dependencies/` | `dependencies/` di-ignore; `cargo vendor` ulang, atau rename `.cargo/config.toml` untuk build online. |
| Port 7878 sudah dipakai | Proses server lama: `netstat -ano | findstr :7878`, `taskkill /PID <pid> /F`, jalankan ulang `node server.js`. |
| Sample 09 tidak muncul di dropdown | Server belum menjalankan kode baru / `/samples/09` error. Cek `curl .../samples/09`; restart server. |
| `git add` gagal di `nul` | File sampah; hapus, lalu add ulang. |
| Error path `/c/Users/...` pada rustc/cargo | Tool native tidak menerjemahkan path MSYS; pakai `C:/...` (forward slash) untuk argumen native. |
| Error `u64: ToSql/FromSql` di rusqlite | SQLite memakai i64; konversi id `as i64`/`as u64`. |
| Hang di test SQLite | Jangan pegang `Mutex` lalu memanggil method yang lock lagi; query dalam guard yang sama atau lepas dulu (bug lama sudah diperbaiki). |
| Warning LF→CRLF | `core.autocrlf`; tidak mengubah hasil, hanya normalisasi checkout. |
| `python3` tidak ditemukan | Gunakan node/curl; environment ini tidak punya Python di PATH. |
| Build pertama lambat | rusqlite bundled mengompilasi SQLite; normal. |

## 12. Menambahkan sesuatu — checklist

**Sample playground:** file .rs std-only → entri notes.json → `/samples/09` → POST `/run`
semua sample → browser (dropdown + notes + run) → perbarui 09 README/root README.

**Modul belajar:** `NN-name/` dengan `Cargo.toml`, `README.md`, `src/main.rs`,
`exercises/` bila perlu; tambah ke root `members` bila modul kecil/std; untuk crate
berat, pakai `[workspace]` sendiri seperti 10. Jangan membuat member kosong (butuh
`src/main.rs` atau `src/lib.rs`).

**Endpoint app:** DTO/handler di `web.rs`, rute, tes di `tests/taskboard.rs`; pertahankan
pemetaan `AppError` (400/404/500) dan jangan lock nested.

**Dokumen:** perbarui README modul/root + `docs/HANDOVER.md`; bila perilaku AI/tooling
berubah, perbarui `agents/learn-rust/SKILL.md` dan skill terdaftar.

**Git:** cek `git status`, jangan staging `target/`, vendor, `*.db`, `todos.json`,
`nul`; verifikasi test/sample; commit hanya bila diminta; PR hanya bila diminta.

## 13. Handover / fresh clone

1. Install Rust 1.100.1 + MSVC Build Tools; pastikan `rustc --version`/`cargo --version`.
2. `git clone` (upstream atau fork), `cd LearnRust`.
3. Playground: `cd web-compiler && node server.js`; buka `http://127.0.0.1:7878/`;
   pastikan 30 sample dan jalankan satu sample 09.
4. App: `cd 10-final-app && cargo test && cargo run`; uji `/health`, POST/GET/PATCH/DELETE
   `/tasks`.
5. Modul: jalankan `shared/run_exercise.sh` atau `cargo run` per modul; 08 butuh
   vendor/config seperti bagian 7.
6. Baca `README.md`, `09-advanced/README.md`, `10-final-app/README.md`, dan PR #1.
7. Untuk kerja lanjutan: ikuti aturan no-commit default, verifikasi sebelum melaporkan,
   dan perbarui dokumen bila struktur berubah.

## 14. Keterbatasan / kerja lanjut

- 05–08 belum punya modul README; dokumentasi terkumpul di sini (dan 10 punya README).
- 08 bergantung pada vendor folder yang di-ignore; fresh clone butuh `cargo vendor`/
  konfigurasi agar build offline jalan.
- 09 hanya sample std-only; async/unsafe tidak diberi sample (app memakai async via
  axum/tokio; unsafe tidak dicover).
- Onboarding `index.html` hanya memuat 01–08; 09/10 dipakai via playground/docs.
- Tidak ada CI; verifikasi adalah perintah yang tercantum di dokumen ini.
- Dokumen/AI skill ini ditambahkan setelah PR #1; kalau ingin ikut PR, buat commit
  terpisah dan push branch yang sama (bila diminta).
