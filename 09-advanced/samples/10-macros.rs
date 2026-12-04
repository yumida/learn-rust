// 10 - Macro: macro_rules! dengan repetition dan metavariable
macro_rules! report {
    ($name:expr => $value:expr) => {
        println!("{}: {}", $name, $value)
    };
}

macro_rules! make_vec {
    ($($value:expr),* $(,)?) => {
        vec![$($value),*]
    };
}

macro_rules! assert_not_empty {
    ($value:expr) => {
        assert!(
            !($value).is_empty(),
            "value kosong: {}",
            stringify!($value)
        );
    };
}

macro_rules! count_and_print {
    ($($value:expr),* $(,)?) => {{
        let items: Vec<i32> = make_vec![$($value),*];
        println!("count = {}, values = {:?}", items.len(), items);
    }};
}

fn main() {
    report!("jumlah" => 42);

    let values = make_vec![1, 2, 3];
    assert_not_empty!(&values);
    println!("{:?}", values);

    count_and_print!(10, 20, 30,);
    count_and_print!();
}
