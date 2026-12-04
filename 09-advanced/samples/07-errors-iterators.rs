// 07 - Error custom + iterator pipeline
use std::fmt;

#[derive(Debug)]
enum AppError {
    Parse { value: String },
    Negative(i32),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Parse { value } => write!(f, "bukan angka: {value}"),
            AppError::Negative(value) => write!(f, "nilai negatif tidak diizinkan: {value}"),
        }
    }
}

impl std::error::Error for AppError {}

fn parse(value: &str) -> Result<i32, AppError> {
    value
        .trim()
        .parse::<i32>()
        .map_err(|_| AppError::Parse {
            value: value.to_string(),
        })
}

fn add_positive(left: &str, right: &str) -> Result<i32, AppError> {
    let a = parse(left)?;
    let b = parse(right)?;
    if a < 0 || b < 0 {
        return Err(AppError::Negative(a.min(b)));
    }
    Ok(a + b)
}

fn main() {
    let nums = ["1", "2", "3", "4", "5", "6"];
    let numbers: Vec<i32> = nums.iter().map(|n| n.parse::<i32>().unwrap()).collect();
    let sum: i32 = numbers.iter().filter(|n| **n != 3).sum();
    let doubled: Vec<i32> = numbers.iter().map(|n| *n * 2).collect();
    let total = doubled.iter().fold(0, |acc, value| acc + value);
    let first_even = numbers.iter().copied().find(|n| *n % 2 == 0);

    let Some(value) = first_even else {
        println!("tidak ada genap");
        return;
    };

    println!("sum = {sum}, total doubled = {total}, first even = {value}");
    println!("add_positive(2,3) = {:?}", add_positive("2", "3"));
    println!("add_positive(-1,2) = {:?}", add_positive("-1", "2"));
    println!("add_positive(1,x) = {:?}", add_positive("1", "x"));
    println!("matches! Ok(3): {}", matches!(add_positive("1", "2"), Ok(3)));
}
