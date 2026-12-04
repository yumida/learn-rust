// Demonstrasi Copy vs Move
fn main() {
    let a = 42u32;     // Copy
    let b = a;
    println!("a={a}, b={b}");

    let s = String::from("rust");
    let t = s;         // move
    // println!("{s}"); // uncomment untuk error
    println!("{t}");
}
