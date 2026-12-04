# Langkah 2 — Ownership, Borrowing, Lifetime

Tujuan: memahami aturan memori Rust yang membuatnya aman tanpa garbage collector.

## Ownership Rules
1. Setiap nilai punya exactly satu owner
2. Ketika owner keluar scope, nilai di-drop (di-free)
3. Assign `let b = a;` memindahkan (move) ownership, bukan menyalin

## Contoh Move
```rust
let s1 = String::from("halo");
let s2 = s1;
// println!("{s1}"); // ERROR: s1 sudah di-move
println!("{s2}");    // OK
```
C: `char *s = strdup("halo"); char *t = s;` — dua pointer ke heap yang sama (shallow copy), double-free risk.
Go: slice/string header di-copy, menunjuk buffer yang sama; GC menangani.

## Borrow (Referensi)
```rust
let s = String::from("halo");
let len = calculate_len(&s);       // immutable borrow
// s masih usable
fn calculate_len(s: &String) -> usize { s.len() }

let mut s = String::from("halo");
change(&mut s);                    // mutable borrow
// s masih usable
fn change(s: &mut String) { s.push_str("!"); }

// Aturan: satu mutable borrow ATAU banyak immutable borrow,
// tidak boleh campur saat mutable borrow aktif.
```
C: pointer biasa, tidak ada enforcement.
Go: tidak ada enforced borrowing rules; races detected oleh race detector, bukan compile-time.

## Lifetime
```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```
Anotasi `'a` menyatakan return reference valid selama input yang lebih pendek.

## String vs &str
```rust
let owned = String::from("text");  // owned, growable, heap
let slice = "text";                // &str, borrowed, often inlined
```
C: `char*` + `size_t` manual.
Go: `string` adalah immutable byte slice + length header.

## Ownership pada Primitive
```rust
let a = 5;
let b = a;    // Copy (i32, u64, bool, f64, char, tuple of Copy)
println!("{a}"); // OK — bukan move, karena Copy trait
```
