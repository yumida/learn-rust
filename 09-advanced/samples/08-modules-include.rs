// 08 - Modules "include": mod + use + pub/private (tanpa #include)
mod math {
    pub mod v1 {
        pub fn add(a: i32, b: i32) -> i32 {
            a + b
        }

        pub fn mul(a: i32, b: i32) -> i32 {
            a * b
        }
    }

    mod private {
        pub fn secret() -> &'static str {
            "hanya di dalam modul"
        }
    }

    pub use self::v1::add;

    pub fn call_secret() -> &'static str {
        private::secret()
    }
}

mod app {
    use super::math::add;

    pub fn run() -> i32 {
        add(20, 22) + super::math::v1::mul(2, 3)
    }
}

fn main() {
    println!("add = {}", math::v1::add(1, 2));
    println!("re-export = {}", math::add(3, 4));
    println!("secret = {}", math::call_secret());
    println!("app::run = {}", app::run());
}
