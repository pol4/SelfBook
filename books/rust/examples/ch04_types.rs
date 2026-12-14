//! Глава 4. Переменные и типы: представление данных в памяти.
//!
//! Запуск: cargo run --example ch04_types

use std::mem::size_of;

fn main() {
    // --- 4.2. Переполнение: четыре семантики, все определённые ---
    let a: u8 = 200;
    println!("200u8.wrapping_mul(2) = {}", a.wrapping_mul(2)); // 144 (mod 256)
    println!("200u8.checked_mul(2)  = {:?}", a.checked_mul(2)); // None
    println!("200u8.saturating_mul(2)= {}", a.saturating_mul(2)); // 255
    println!("200u8.overflowing_mul(2)= {:?}", a.overflowing_mul(2)); // (144, true)
    // `200u8 * 2` в debug-сборке — паника; в release — 144 (см. главу 4.2).

    // --- 4.3. Плавающая точка — не действительные числа ---
    println!("0.1 + 0.2 == 0.3 ? {}", 0.1 + 0.2 == 0.3); // false
    let x = f64::NAN;
    #[allow(clippy::eq_op)] // сравнение с самим собой здесь намеренно
    let is_not_nan = x == x;
    println!("NaN == NaN ? {is_not_nan} (false: проверка «не NaN» = (x == x))");

    // --- 4.4. Неизменяемость по умолчанию и затенение ---
    let n = 5;              // неизменяемая
    let n = n + 1;          // shadowing: новая привязка
    let n = n.to_string();  // можно даже сменить тип
    println!("shadowing: n = {}", n);

    // --- 4.5. Массивы: [T; N] без заголовка, целиком в стеке ---
    let arr: [u8; 4] = [1, 2, 3, 4];
    println!(
        "arr = {arr:?}, размер [u8; 4] = {}, [i32; 4] = {}",
        size_of::<[u8; 4]>(),
        size_of::<[i32; 4]>()
    );

    // --- 4.6. Нет неявных приведений: используйте as / try_into ---
    let big: i64 = 300;
    let small: u8 = big as u8; // явный каст: 44 (усечение!)
    let checked: Result<u8, _> = u8::try_from(big);
    println!("i64 300 as u8 = {small}; try_from = {checked:?}");

    // --- задача 4.3: удвоение баланса с проверкой переполнения ---
    println!("double_balance(100) = {:?}", double_balance(100));
    println!("double_balance(u64::MAX) = {:?}", double_balance(u64::MAX));
}

/// Удваивает баланс; None при переполнении (данные важнее тихого переноса).
fn double_balance(cents: u64) -> Option<u64> {
    cents.checked_mul(2)
}
