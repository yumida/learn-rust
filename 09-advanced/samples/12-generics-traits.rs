// 12 - Generics: blanket impl, trait bound, where clause
trait Summary {
    fn summarize(&self) -> String;
}

// Blanket impl: semua tipe Display dapat Summary
impl<T: std::fmt::Display> Summary for T {
    fn summarize(&self) -> String {
        format!("<< {} >>", self)
    }
}

trait Largest {
    fn largest(&self) -> i32;
}

impl<T: Ord + Copy + Into<i32>> Largest for Vec<T> {
    fn largest(&self) -> i32 {
        self.iter().copied().max().unwrap().into()
    }
}

struct Point(i32, i32);

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}

fn combine<T>(left: T, right: T) -> T
where
    T: std::ops::Add<Output = T>,
{
    left + right
}

fn main() {
    let values = vec![3, 9, 2, 7];
    println!("largest = {}", values.largest());
    println!("summary = {}", 42.summarize());
    println!("point = {}", Point(1, 2).summarize());
    println!("combine = {}", combine(2, 3));
}
