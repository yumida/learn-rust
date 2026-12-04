// 03 - Extend: extension trait + From/Into (tidak ada inheritance)
trait StrExt {
    fn shout(&self) -> String;
    fn word_count(&self) -> usize;
}

impl StrExt for str {
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }

    fn word_count(&self) -> usize {
        self.split_whitespace().count()
    }
}

trait IntExt {
    fn is_even(&self) -> bool;
    fn squared(&self) -> i64;
}

impl IntExt for i32 {
    fn is_even(&self) -> bool {
        self % 2 == 0
    }

    fn squared(&self) -> i64 {
        let v = *self as i64;
        v * v
    }
}

// Extension trait untuk tipe sendiri
struct Wrapper(i32);

trait WrapperExt {
    fn doubled(&self) -> i32;
    fn label(&self) -> String;
}

impl WrapperExt for Wrapper {
    fn doubled(&self) -> i32 {
        self.0 * 2
    }

    fn label(&self) -> String {
        format!("W({})", self.0)
    }
}

struct Minutes(u64);

impl From<u32> for Minutes {
    fn from(value: u32) -> Self {
        Minutes(value as u64)
    }
}

impl std::fmt::Display for Minutes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} menit", self.0)
    }
}

fn main() {
    let text = "halo rust";
    println!("{} (kata = {})", text.shout(), text.word_count());

    let n = 7;
    println!("{} even={}, squared={}", n, n.is_even(), n.squared());

    let wrapper = Wrapper(21);
    println!("{} doubled={}", wrapper.label(), wrapper.doubled());

    let minutes: Minutes = 90.into();
    println!("from: {}", minutes);

    let direct = Minutes::from(30u32);
    println!("direct: {}", direct);
}
