//! Глава 12. Итераторы и замыкания: почему не медленнее циклов.
//!
//! Запуск: cargo run --example ch12_iterators

/// Через итераторы: цепочка адаптеров сольётся в один цикл.
fn sum_even_squares_iter(v: &[i32]) -> i32 {
    v.iter().filter(|x| *x % 2 == 0).map(|x| x * x).sum()
}

/// Ручной цикл: тот же машинный код после оптимизаций.
fn sum_even_squares_loop(v: &[i32]) -> i32 {
    let mut s = 0;
    for &x in v {
        if x % 2 == 0 {
            s += x * x;
        }
    }
    s
}

fn main() {
    let v: Vec<i32> = (1..=10).collect();

    assert_eq!(sum_even_squares_iter(&v), sum_even_squares_loop(&v));
    println!("итератор = цикл = {}", sum_even_squares_iter(&v));

    // --- 12.4. Ленивость и короткое замыкание ---
    let first_big = v.iter().find(|&&x| x > 5);
    println!("find(>5) = {first_big:?} (остановится на 6, не обходя всё)");

    // --- 12.5. Замыкания и захват ---
    let bias = 100;
    let add_bias = |x: i32| x + bias; // захват по ссылке (только читает)
    println!("add_bias(1) = {}", add_bias(1));

    let mut counter = 0;
    let mut inc = || counter += 1; // захват по &mut
    inc();
    inc();
    println!("counter = {counter}");

    let owned: Vec<i32> = v.clone();
    let consume = move || owned.iter().sum::<i32>(); // захват по значению
    println!("sum (move) = {}", consume());

    // --- задача 12.2: take не создаёт промежуточный вектор ---
    let head: Vec<i32> = v.iter().copied().take(3).collect();
    println!("take(3) = {head:?}");
}
