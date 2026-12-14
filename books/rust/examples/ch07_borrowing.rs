//! Глава 7. Заимствования: правило & XOR &mut, времена жизни, срезы.
//!
//! Запуск: cargo run --example ch07_borrowing

/// Разворот на месте: принимает любой непрерывный буфер, меняет данные.
/// `&mut [i32]` — точное выражение намерения (изменить, любой контейнер).
fn reverse(slice: &mut [i32]) {
    let n = slice.len();
    for i in 0..n / 2 {
        slice.swap(i, n - 1 - i);
    }
}

/// Возвращает две изменяемые половины, не пересекающиеся между собой.
/// Компилятор знает, что они не пересекаются, — поэтому это безопасно.
fn split_and_double(data: &mut [i32]) {
    let mid = data.len() / 2;
    let (left, right) = data.split_at_mut(mid);
    for x in left {
        *x *= 2;
    }
    for x in right {
        *x *= 2;
    }
}

fn main() {
    // --- 7.1. Много читателей ИЛИ один писатель ---
    let mut s = String::from("hello");
    {
        let r1 = &s;
        let r2 = &s;
        println!("много читателей: {r1} {r2}");
    } // читатели кончились
    {
        let r3 = &mut s;
        r3.push('!'); // теперь можно писателя
    }
    println!("после записи: {s}");

    // --- 7.4. Срез = «толстый» указатель ptr + len ---
    #[allow(clippy::useless_vec)] // демонстрируем срез именно от Vec
    let v = vec![10, 20, 30, 40];
    let mid: &[i32] = &v[1..3];
    println!("срез [1..3] = {mid:?}, длина = {}", mid.len());

    // --- задача 7.2: reverse на месте ---
    let mut data = [1, 2, 3, 4, 5];
    reverse(&mut data);
    println!("reverse -> {data:?}");

    // --- задача: split_at_mut без нарушения правила заимствования ---
    let mut data2 = [1, 2, 3, 4];
    split_and_double(&mut data2);
    println!("split_and_double -> {data2:?}");
}
