//! Глава 18. Инструменты: тесты, профили сборки.
//!
//! Запуск: cargo run --example ch18_tooling
//! Тесты:  cargo test --example ch18_tooling
//! Линтер: cargo clippy --example ch18_tooling

fn add(a: i64, b: i64) -> i64 {
    a + b
}

/// Инвариант: сумма элементов неотрицательного вектора неотрицательна.
fn sum_nonneg(v: &[u64]) -> u64 {
    v.iter().sum()
}

fn main() {
    println!("add(2, 3) = {}", add(2, 3));
    println!("sum_nonneg([1,2,3]) = {}", sum_nonneg(&[1, 2, 3]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_works() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn sum_matches_naive() {
        let v = [1u64, 2, 3, 4, 5];
        let naive: u64 = v.iter().fold(0, |a, b| a + b);
        assert_eq!(sum_nonneg(&v), naive);
    }

    // property-стиль: прогоняем несколько случаев (в реальном проекте — proptest).
    #[test]
    fn sum_is_monotonic() {
        let base = vec![1u64, 2, 3];
        let mut longer = base.clone();
        longer.push(10);
        assert!(sum_nonneg(&longer) >= sum_nonneg(&base));
    }

    #[test]
    #[should_panic]
    fn overflow_panics_in_debug() {
        // В debug-сборке переполнение во время исполнения — паника (гл. 4.2).
        // black_box мешает свернуть это на этапе компиляции.
        let x = std::hint::black_box(i32::MAX);
        let _ = x + 1;
    }
}
