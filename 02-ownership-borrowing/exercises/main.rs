// ============================================================
// Langkah 2 — Ownership, Borrowing, Lifetime
// ============================================================
// rustc --edition 2021 -o /tmp/step2 main.rs && /tmp/step2
// ============================================================

fn main() {
    // TODO 1: Demo move ownership — ubah agar kode ini compile.
    // let s1 = String::from("hello");
    // let s2 = s1;
    // println!("{s1}, {s2}");

    // TODO 2: Buat fungsi `first_word(s: &str) -> &str`
    // yang mengembalikan substring sebelum spasi pertama.
    // fn first_word(s: &str) -> &str { ... }
    // let w = first_word("hello rust world");
    // println!("first word: {w}");

    // TODO 3: Buat fungsi `append_world(s: &mut String)`
    // yang menambahkan " world" ke string yang di-borrow mutable.
    // fn append_world(s: &mut String) { ... }
    // let mut greeting = String::from("hello");
    // append_world(&mut greeting);
    // println!("{greeting}");

    // TODO 4: Tulis fungsi `longest` seperti di README,
    // lalu uji dengan dua string berbeda panjang.
}
