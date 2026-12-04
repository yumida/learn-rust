// 04 - Inheritance: tidak ada pewarisan kelas; pakai composition + supertrait + enum
struct Base {
    id: u64,
    created_at: u64,
}

trait Entity {
    fn id(&self) -> u64;
}

trait Auditable: Entity {
    fn created_at(&self) -> u64;
}

struct User {
    base: Base, // composition: User "has-a" Base
    name: String,
}

impl Entity for User {
    fn id(&self) -> u64 {
        self.base.id
    }
}

impl Auditable for User {
    fn created_at(&self) -> u64 {
        self.base.created_at
    }
}

impl User {
    fn new(id: u64, name: &str) -> Self {
        User {
            base: Base {
                id,
                created_at: 1_700_000_000,
            },
            name: name.to_string(),
        }
    }

    fn display(&self) -> String {
        format!(
            "#{} {} (dibuat {})",
            self.id(),
            self.name,
            self.created_at()
        )
    }
}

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
    let user = User::new(1, "Sinta");
    println!("{}", user.display());

    let shapes = vec![Shape2::Circle(1.0), Shape2::Square(2.0)];
    for shape in &shapes {
        println!("area = {:.2}", shape.area());
    }
}
