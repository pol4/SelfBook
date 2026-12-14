//! Глава 20 и Приложение E. Всё вместе: обзор конструкций языка.
//!
//! Запуск: cargo run --example ch20_review

use std::collections::HashMap;

#[derive(Debug, Clone)] // E.13, E.14: derive-макрос
enum Event {
    Set(String, i32), // E.2: enum-вариант с данными
    Clear,            // вариант без данных
}

struct Store {
    data: HashMap<String, i32>, // E.5: составной тип
}

impl Store {
    fn new() -> Self {
        Store { data: HashMap::new() }
    }

    /// Применяет событие; возвращает предыдущее значение (E.8, E.9).
    fn apply(&mut self, ev: &Event) -> Option<i32> {
        match ev {
            // E.4, E.6: match с полным разбором и деструктуризацией
            Event::Set(k, v) => self.data.insert(k.clone(), *v),
            Event::Clear => {
                self.data.clear();
                None
            }
        }
    }
}

fn main() {
    let mut s = Store::new();
    let events = vec![
        Event::Set("a".into(), 1),
        Event::Set("b".into(), 2),
        Event::Clear,
    ];
    for ev in &events {
        // E.4, E.6: цикл и паттерн
        if let Some(prev) = s.apply(ev) {
            // E.6: if let
            println!("перезаписано: {prev}");
        }
    }
    assert!(s.data.is_empty());
    println!("всё собрано воедино: модель работает как единое целое");
}
