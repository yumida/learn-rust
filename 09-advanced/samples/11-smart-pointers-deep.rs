// 11 - Smart pointer lanjutan: Arc, Cow, Deref
use std::borrow::Cow;
use std::ops::Deref;
use std::sync::Arc;

struct Wrapper(Box<i32>);

impl Deref for Wrapper {
    type Target = i32;

    fn deref(&self) -> &i32 {
        &self.0
    }
}

fn main() {
    let boxed = Box::new(5);
    println!("box = {}", *boxed + 1);

    let shared: Arc<Vec<String>> = Arc::new(vec!["rust".to_string(), "wasm".to_string()]);
    let first = Arc::clone(&shared);
    let second = Arc::clone(&shared);
    println!("arc strong = {}", Arc::strong_count(&shared));
    println!("{:?} / {:?}", first, second);

    let owned = String::from("kata panjang");
    let text: Cow<str> = if owned.len() > 3 {
        Cow::Owned(owned.to_uppercase())
    } else {
        Cow::Borrowed("pendek")
    };
    println!("cow = {text}");

    let wrapped = Wrapper(Box::new(42));
    println!("deref = {}", *wrapped + 8);
    println!("deref method = {}", (*wrapped).saturating_add(1));
}
