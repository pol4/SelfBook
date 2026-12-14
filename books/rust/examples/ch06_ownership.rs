//! Глава 6. Владение: move, Copy, детерминированное освобождение.
//!
//! Запуск: cargo run --example ch06_ownership

fn takes_ownership(s: String) {
    println!("  взяли владение: {s} (освободим при выходе)");
}

fn borrows(s: &str) -> usize {
    s.len()
}

fn main() {
    // --- 6.2. Move ---
    let s1 = String::from("hello");
    let s2 = s1; // владение перешло к s2; s1 аннулирован
    // println!("{s1}"); // error[E0382]: borrow of moved value
    println!("после move доступен s2 = {s2}");

    // Чтобы напечатать оба — клонируйте заранее или заимствуйте.
    let a = String::from("мир");
    let b = a.clone(); // настоящая копия кучи
    println!("a = {a}, b = {b} (клонированы)");

    // --- 6.3. Copy: скаляры копируются побитово ---
    let x = 5;
    let y = x; // копия; x остаётся валидным
    println!("x = {x}, y = {y} (Copy)");

    // --- 6.4. Передача как контракт ---
    let owned = String::from("данные");
    let len = borrows(&owned); // только смотрим
    println!("длина (заимствование) = {len}, владелец жив: {owned}");
    takes_ownership(owned); // забираем владение — после этого owned недоступен

    // --- ДИАГНОСТИКА: почему String не Copy, а i32 — Copy ---
    fn is_copy<T: Copy>() {}
    is_copy::<i32>();
    is_copy::<[u8; 32]>();
    // is_copy::<String>(); // ошибка: String владеет кучей
    println!("i32 и [u8; 32] — Copy; String/Vec — нет");
}
