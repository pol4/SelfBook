//! Chapter 17. The philosophy of errors: Result, panic, custom types.
//!
//! Run: cargo run --example ch17_errors

use std::fmt;

/// A typed error "by hand" (without thiserror — only std).
#[derive(Debug)]
enum ConfigError {
    Io(std::io::Error),
    Parse(std::num::ParseIntError),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io(e) => write!(f, "ошибка ввода-вывода: {e}"),
            ConfigError::Parse(e) => write!(f, "ошибка разбора: {e}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<std::io::Error> for ConfigError {
    fn from(e: std::io::Error) -> Self {
        ConfigError::Io(e)
    }
}
impl From<std::num::ParseIntError> for ConfigError {
    fn from(e: std::num::ParseIntError) -> Self {
        ConfigError::Parse(e)
    }
}

fn load_number(path: &str) -> Result<i64, ConfigError> {
    let text = std::fs::read_to_string(path)?; // io::Error -> ConfigError
    let n: i64 = text.trim().parse()?; // ParseIntError -> ConfigError
    Ok(n)
}

fn main() {
    // An expected failure is a value, not a panic.
    match load_number("/etc/hostname") {
        Ok(n) => println!("число: {n}"),
        Err(e) => println!("ожидаемая ошибка: {e}"),
    }
    match load_number("/nonexistent/path") {
        Ok(n) => println!("{n}"),
        Err(e) => println!("обработали отказ: {e}"),
    }

    // panic! — only for a violated invariant (it is a bug, not data).
    // We catch it in a controlled way to show the difference:
    let r = std::panic::catch_unwind(|| panic!("инвариант нарушен"));
    println!("паника перехвачена? {}", r.is_err());
}
