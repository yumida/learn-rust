# Langkah 3 — Struct, Enum, Pattern Matching

Tujuan: modeling data dengan tipe yang expressive.

## Struct
```rust
struct User { id: u32, name: String, active: bool }
let u = User { id: 1, name: String::from("a"), active: true };
let u2 = User { name: String::from("b"), ..u };    // struct update
```
C: `struct User { int id; char name[50]; bool active; }` — tidak ada method bawaan.
Go: `type User struct { ID uint; Name string; Active bool }`

## Tuple Struct & Newtype
```rust
struct Point(f64, f64);
struct Wrapper(String);
```

## Enum (ADT)
```rust
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle { a: f64, b: f64, c: f64 },
}
fn area(s: &Shape) -> f64 { match s { ... } }
```
C: `enum` hanya integer; union unsafe.
Go: tidak ada enum bawaan; gunakan `int` constant atau `interface`.

## Pattern Matching
```rust
match value {
    0 => println!("nol"),
    1..=5 => println!("sedikit"),
    _ => println!("lainnya"),
}
if let Shape::Circle(r) = shape { println!("radius {r}"); }
```

## Method & Impl
```rust
impl Shape {
    fn area(&self) -> f64 { ... }
}
```
C: function menerima pointer struct.
Go: `func (s Shape) Area() float64 { ... }`

## Associated Function (constructor)
```rust
impl User {
    fn new(id: u32, name: &str) -> Self { ... }
}
let u = User::new(1, "alice");
```
C/Go: factory biasanya fungsi bebas.
