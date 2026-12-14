//! Chapter 10. Option and Result: emptiness and errors as type values.
//!
//! Run: cargo run --example ch10_option_result

fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

fn parse_u32(s: &str) -> Option<u32> {
    s.trim().parse().ok() // Result -> Option, discarding the error details
}

/// Task 10.3: operations that can fail return a Result.
fn read_and_parse(path: &str) -> Result<i32, std::io::Error> {
    let text = std::fs::read_to_string(path)?; // ? — early return of Err
    let n: i32 = text.trim().parse().map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::InvalidData, e)
    })?;
    Ok(n)
}

fn main() {
    // --- 10.2. Option: emptiness as a type ---
    match divide(10.0, 0.0) {
        Some(x) => println!("{x}"),
        None => println!("деление на ноль"),
    }
    if let Some(x) = divide(10.0, 2.0) {
        println!("if let: {x}");
    }

    // --- task 10.1: parsing via match and if let ---
    match parse_u32("42") {
        Some(n) => println!("число: {n}"),
        None => println!("не число"),
    }
    let parsed = parse_u32("  не число  ");
    println!("parse_u32(\"не число\") = {parsed:?}");

    // --- 10.3. Result + ? ---
    match read_and_parse("/etc/hostname") {
        Ok(n) => println!("прочитали число {n}"),
        Err(e) => println!("ожидаемая ошибка: {e}"),
    }

    // --- 10.5. unwrap_or and handling without a panic ---
    println!("unwrap_or(0) = {}", parse_u32("bad").unwrap_or(0));
}
