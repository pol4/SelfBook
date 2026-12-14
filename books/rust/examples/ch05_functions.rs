//! Глава 5. Функции: выражения, кадры стека, тип `!`.
//!
//! Запуск: cargo run --example ch05_functions

fn square(x: i64) -> i64 {
    x * x // без `;` — это возвращаемое значение
}

/// Сумма 1..=n итеративно: O(1) памяти, один кадр стека.
fn sum_to_iter(n: u64) -> u64 {
    (1..=n).sum()
}

/// Та же сумма рекурсивно. НЕ используйте для больших n: каждый вызов — кадр
/// стека (~десятки байт), при n ~ 10^6 будет переполнение стека.
fn sum_to_rec(n: u64) -> u64 {
    if n == 0 {
        0
    } else {
        n + sum_to_rec(n - 1)
    }
}

/// Функция-«никогда»: тип `!` совместим с любым типом.
fn fail() -> ! {
    panic!("эта ветвь не возвращает значение")
}

fn parse_or_fail(s: &str) -> i64 {
    match s.parse::<i64>() {
        Ok(n) => n,
        Err(_) => fail(), // тип `!` подходит под `i64`
    }
}

fn main() {
    println!("square(5) = {}", square(5));

    // Итеративно — безопасно даже для больших n.
    println!("sum_to_iter(1000) = {}", sum_to_iter(1000));
    // Рекурсивно — только для небольших n.
    println!("sum_to_rec(1000)  = {}", sum_to_rec(1000));

    println!("parse_or_fail(\"42\") = {}", parse_or_fail("42"));
    // parse_or_fail("не число") -> panic! с точным местом

    // Задача 5.2: один и тот же &[u8] обслуживает массив, Vec и строку.
    let arr = [1u8, 2, 3];
    let vec = vec![4u8, 5, 6];
    println!("sum_bytes(arr) = {}", sum_bytes(&arr));
    println!("sum_bytes(vec) = {}", sum_bytes(&vec));
    println!("sum_bytes(\"abc\") = {}", sum_bytes("abc".as_bytes()));
}

fn sum_bytes(data: &[u8]) -> u32 {
    data.iter().map(|&b| b as u32).sum()
}
