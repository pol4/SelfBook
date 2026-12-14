//! Глава 8. Векторы, строки, срезы: аллокатор, кэш, UTF-8.
//!
//! Запуск: cargo run --example ch08_vec_string

fn main() {
    // --- 8.1/8.2. Vec: ptr+len+cap; удвоение ёмкости ---
    let mut v = Vec::with_capacity(4);
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    let cap_before = v.capacity();
    v.push(5); // буфер полон -> перевыделение
    println!("cap: {cap_before} -> {} (удвоение), len = {}", v.capacity(), v.len());

    // --- 8.3. Два контракта доступа ---
    let x = v[1];          // знаем, что валиден (иначе паника)
    let y = v.get(99);     // Option: безопасно проверяем
    println!("v[1] = {x}, v.get(99) = {y:?}");

    // --- 8.4. String vs &str; UTF-8 ---
    let owned: String = String::from("привет");
    let borrowed: &str = &owned;
    println!("&str = {borrowed}, байт = {}, символов = {}", owned.len(), char_count(&owned));
    // `owned.len()` — это БАЙТЫ, а не символы (6 русских букв = 12 байт).

    // Итераторы по строке:
    let chars: Vec<char> = "мир".chars().collect();
    let bytes: Vec<u8> = "мир".bytes().collect();
    println!("chars = {chars:?}, bytes = {bytes:?}");

    // --- 8.5. Итераторы над контейнером ---
    let sum: i32 = v.iter().filter(|x| *x % 2 == 0).map(|x| x * x).sum();
    println!("сумма квадратов чётных = {sum}");
}

/// Число символов (Unicode scalar values), а не байт.
fn char_count(s: &str) -> usize {
    s.chars().count()
}
