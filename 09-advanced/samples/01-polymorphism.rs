// 01 - Polimorfisme: generic (statis) vs dyn (dinamis) vs enum (tertutup)
trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &'static str {
        "shape"
    }
}

struct Circle {
    r: f64,
}

struct Square {
    side: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }

    fn name(&self) -> &'static str {
        "circle"
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }

    fn name(&self) -> &'static str {
        "square"
    }
}

// 1. Generics: dispatch statis, monomorphisasi per tipe
fn total_generic<T: Shape>(items: &[T]) -> f64 {
    items.iter().map(|s| s.area()).sum()
}

// 2. Trait object: dispatch dinamis lewat v-tabel
fn total_dynamic(items: &[Box<dyn Shape>]) -> f64 {
    items.iter().map(|s| s.area()).sum()
}

// 3. Enum + match: himpunan varian tertutup, exhaustive check
enum Shape2 {
    Circle(f64),
    Square(f64),
}

impl Shape2 {
    fn area(&self) -> f64 {
        match self {
            Shape2::Circle(r) => std::f64::consts::PI * r * r,
            Shape2::Square(s) => s * s,
        }
    }
}

fn main() {
    let circles = vec![Circle { r: 1.0 }, Circle { r: 2.0 }];
    println!("generic   = {:.2}", total_generic(&circles));

    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { r: 2.0 }),
        Box::new(Square { side: 3.0 }),
    ];
    for s in &shapes {
        println!("dyn       = {} {:.2}", s.name(), s.area());
    }
    println!("dyn total = {:.2}", total_dynamic(&shapes));

    let all = [Shape2::Circle(1.0), Shape2::Square(2.0)];
    let sum: f64 = all.iter().map(|s| s.area()).sum();
    println!("enum      = {:.2}", sum);
}
