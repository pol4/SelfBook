//! Глава 9. Перечисления: размеченные союзы, ниша, полнота match.
//!
//! Запуск: cargo run --example ch09_enums

use std::mem::size_of;

#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rect(f64, f64),
    Point,
}

fn area(s: &Shape) -> f64 {
    match s {
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rect(w, h) => w * h,
        Shape::Point => 0.0,
    }
}

// Задача 9.3: обработчик с полным match.
#[derive(Debug)]
enum Message {
    Text(String),
    Data(Vec<u8>),
    Quit,
}

fn handle(m: &Message) {
    match m {
        Message::Text(s) => println!("  текст: {s}"),
        Message::Data(d) => println!("  данные: {} байт", d.len()),
        Message::Quit => println!("  выход"),
    }
}

fn main() {
    // --- 9.1. Размер enum = наибольший вариант + место под метку ---
    println!("size_of::<Shape>() = {} (Rect=16 + метка, округл. до 8)", size_of::<Shape>());

    // --- 9.2. Ниша: Option<&T> не тяжелее &T ---
    assert_eq!(size_of::<Option<&i32>>(), size_of::<&i32>());
    assert_eq!(size_of::<Option<Box<i32>>>(), size_of::<Box<i32>>());
    assert_eq!(size_of::<Option<String>>(), size_of::<String>());
    println!("Option<&i32> = {} байт (ниша)", size_of::<Option<&i32>>());
    println!("Option<i32>  = {} байт (ниши нет)", size_of::<Option<i32>>());
    println!("Option<bool> = {} байт", size_of::<Option<bool>>());

    // --- 9.3/9.4. Полнота и разрушение ---
    for s in [Shape::Circle(1.0), Shape::Rect(2.0, 3.0), Shape::Point] {
        println!("площадь = {:.2}", area(&s));
    }

    for m in [Message::Text("hi".into()), Message::Data(vec![1, 2]), Message::Quit] {
        handle(&m);
    }
}
