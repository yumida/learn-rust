# 09 - Advanced Patterns (Playground)

Modul playground untuk pendekatan lanjutan: library, include, framework, database,
dependency, polymorphism, package, encapsulation, extend, dan inheritance (plus
pola yang dipakai di aplikasi akhir).

Semua sample di `samples/` **std-only**, jadi bisa dijalankan langsung di web compiler
(`/run` memanggil `rustc`) tanpa crate. Sampel 09 dimuat otomatis oleh server lewat
`GET /samples/09`; nomor urut 01–12 tambah daftar dropdown.

## Peta istilah → Rust

| Istilah | Di Rust | Catatan |
| :--- | :--- | :--- |
| library | crate (`src/lib.rs`) | Package bisa berisi lib + bin. |
| include | `mod` / `use` | Tanpa `#include`; `include!` untuk sumber, `include_str!` untuk data. |
| framework | crate aplikasi (axum, actix) | Rust lebih composable; framework bukan satu-satunya cara. |
| database | rusqlite / sqlx / seaORM | SQLite paling ringan untuk belajar. |
| dependency | `Cargo.toml` | `cargo add`, SemVer, features, `Cargo.lock`, `cargo vendor`. |
| polymorphism | generic (`T: Trait`), `dyn Trait`, enum + match | Tiga jenis dispatch; pilih sesuai kebutuhan. |
| package | Cargo package | Lib crate, bin crate, workspace. |
| encapsulation | privati by default + modul + `pub` | Batas modul, bukan class. |
| extend | extension trait + `From`/`Into` | Tanpa inheritance/extends. |
| inheritance | tidak ada | Composition, supertrait, trait default method, enum. |

## Sample

| File | Topik | Yang dipelajari |
| :--- | :--- | :--- |
| `01-polymorphism.rs` | polymorphism | generic statis vs `dyn` vs enum tertutup |
| `02-encapsulation.rs` | encapsulation | field privat, modul, sealed trait |
| `03-extend.rs` | extend | extension trait untuk `str`/`i32`, `From`/`Into` |
| `04-inheritance-composition.rs` | inheritance | composition + supertrait + enum |
| `05-newtype-typestate.rs` | newtype/typestate | `TaskId`, state `New`→`Valid` di level tipe |
| `06-interior-mutability.rs` | interior mutability | `Cell`, `RefCell`, `Rc<RefCell>`, `Arc<Mutex>` |
| `07-errors-iterators.rs` | error + iterator | error custom, `?`, `let-else`, filter/map/fold |
| `08-modules-include.rs` | include | modul inline, `pub use`, `use`, private module |
| `09-associated-types-const-generics.rs` | generics | associated type + const generics |
| `10-macros.rs` | macros | `macro_rules!`, repetition, `stringify!` |
| `11-smart-pointers-deep.rs` | smart pointers | `Arc`, `Cow`, `Deref` |
| `12-generics-traits.rs` | generics | blanket impl, trait bound, `where` |

## Menjalankan

Dari root repo:

```bat
rustc --edition 2021 -O 09-advanced\samples\01-polymorphism.rs -o /tmp/01.exe
/tmp/01.exe
```

Atau pilih sample di web compiler (`http://localhost:7878/`) lalu tekan Run.

## Yang belum bisa di playground

Sample single-file tidak bisa memakai crate. Konsep **library/package, dependency,
framework, dan database** dipraktikkan di `10-final-app` (axum + rusqlite + Cargo),
plus `src/lib.rs` (lib crate) dan `src/main.rs` (bin crate) sebagai contoh
package/library/include yang utuh.

## Misi akhir

Gunakan semua pendekatan di modul ini (plus `10-final-app`) untuk membangun aplikasi
kecil: domain dengan tipe baru, repository ber-trait, service generik, state/store
ber-`Arc`/`Mutex`, error domain, dan HTTP. Baca `10-final-app/README.md`.
