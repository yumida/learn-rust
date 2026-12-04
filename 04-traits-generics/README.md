# Langkah 4 — Trait, Generic, Closure

Tujuan: menulis kode reusable dan type-safe.

## Generic
```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut biggest = &list[0];
    for item in list { if item > biggest { biggest = item; } }
    biggest
}
```
C: `void*` + macro; tidak ada type-safe generic tanpa boilerplate.
Go: `func Largest[T any](list []T) T` (Go 1.18+)

## Trait (interface + default impl)
```rust
trait Summary {
    fn summarize(&self) -> String;
    fn brief(&self) -> String { format!("{}", self.summarize().chars().take(20).collect::<String>()) }
}
impl Summary for Article { fn summarize(&self) -> String { ... } }
```
C: tidak ada trait; function pointer atau vtable manual.
Go: `interface { Summarize() string }` — tidak ada default method sejak Go 1.23.

## Derive Macros
```rust
#[derive(Debug, Clone, PartialEq, Eq)] struct Point { x: i32, y: i32 }
```
C: tidak ada derive; manual `toString`, `equals`.
Go: tidak ada derive; implement `String()`, `Equal()` manual.

## Closure
```rust
let add = |a, b| a + b;        // infer type dari penggunaan
let multiply = |a: i32, b: i32| -> i32 { a * b };
numbers.iter().map(|n| n * 2).collect::<Vec<_>>();
```
C: function pointer / lambda terbatas.
Go: `func(a, b int) int` — tidak capture lingkungan.

## Iterator vs Loop
```rust
let v: Vec<i32> = (1..=10).filter(|n| n % 2 == 0).collect();
```
C: manual loop.
Go: `for _, n := range numbers { ... }`
