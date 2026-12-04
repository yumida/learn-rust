// ============================================================
// Langkah 3 — Struct, Enum, Pattern Matching
// ============================================================
// rustc --edition 2021 -o /tmp/step3 main.rs && /tmp/step3
// ============================================================

#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rectangle(w, h) => w * h,
        }
    }
}

fn main() {
    // TODO 1: Vec<Shape>, total area.
    // let shapes = vec![Shape::Circle(2.0), Shape::Rectangle(3.0, 4.0)];
    // println!("total area = {}", shapes.iter().map(|s| s.area()).sum::<f64>());

    // TODO 2: Buat enum `Status { Pending, Active, Suspended }`
    // dengan method `is_active(&self) -> bool`.

    // TODO 3: Fungsi `describe_shape(s: &Shape) -> &'static str`.

    // TODO 4: Struct `Config { port: u16, debug: bool }` + associated `Config::from_args`.
}
