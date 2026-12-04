# Langkah 1 — Dasar: Hello World, Variabel, Tipe, Kontrol

Tujuan: menulis program Rust pertama dan memahami blok kunci sintaks.

## Hello World

```rust
fn main() {
    println!("Hello, World!");
}
```
C/C++: `int main() { std::cout << "Hello"; }` / `printf("Hello")`
Go: `fmt.Println("Hello")`

## Mutability
```rust
let x = 10;        // immutable by default
let mut y = 20;    // mutable
x = 5;             // ERROR
y = 5;             // OK
```
C: `int x = 10; x = 5; // mutable by default`
Go: `x := 10; x = 5; // mutable`

## Shadowing
```rust
let x = 5;
let x = x + 1;     // OK, new binding
let x = "text";    // OK, type can change
```
C/Go: tidak ada shadowing; assignment mengubah nilai, bukan binding baru.

## Tipe Primitif
```rust
let a: i32 = 1;     // explicit
let b = 2;          // inferred i32
let c: f64 = 3.14;
let flag: bool = true;
let ch: char = 'R';
let s = "hello";    // &str
```
C: tipe harus dideklarasi kecuali di C23 `auto`
Go: `:=` melakukan inferensi; `var x int` untuk explicit

## Array, Slice, Vector
```rust
let arr = [1, 2, 3];            // fixed-size array [T; N]
let sli = &arr[0..2];           // slice &[T]
let mut vec = vec![1, 2, 3];    // growable Vec<T>
vec.push(4);
```
C: `int arr[3] = {1,2,3};` (tidak ada slice bawaan)
Go: `a := [3]int{1,2,3}`; `s := a[0:2]` (slice)

## Kontrol: if / for / while / loop
```rust
let n = 7;
if n % 2 == 1 { println!("ganjil"); }
else if n == 0 { println!("nol"); }
else { println!("genap"); }

for i in 0..5 { println!("{i}"); }       // range, exclusive

let mut i = 0;
while i < 3 { i += 1; }                  // ada, tapi kurang idiomatic

loop { i -= 1; if i == 0 { break; } }    // infinite + break
```
C: `for (int i=0; i<5; i++)`, `while`, `do {} while`
Go: `for i := 0; i < 5; i++ {}`, `for _, v := range vec {}`

## Fungsi
```rust
fn add(a: i32, b: i32) -> i32 {
    a + b              // ekspresi, bukan statement
}
```
C: `int add(int a, int b) { return a + b; }`
Go: `func add(a int, b int) int { return a + b }`
