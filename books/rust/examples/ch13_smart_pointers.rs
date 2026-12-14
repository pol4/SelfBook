//! Глава 13. Умные указатели: когда платить осознанно.
//!
//! Запуск: cargo run --example ch13_smart_pointers

#![allow(dead_code)] // часть полей иллюстративна и не читается намеренно

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};

// --- 13.1. Box: рекурсивный тип ---
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

// --- задача 13.2: цикл ссылок разрывается через Weak ---
struct Node {
    value: i32,
    next: RefCell<Option<Rc<Node>>>,
    prev: RefCell<Weak<Node>>,
}

fn main() {
    // Box разрывает рекурсию размера.
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
    println!("list = {list:?}");

    // --- 13.2. Rc: общий доступ в одном потоке ---
    let a = Rc::new(5);
    let b = Rc::clone(&a); // счётчик 1 -> 2, значение одно
    println!("Rc strong_count = {}", Rc::strong_count(&a));
    drop(b);
    println!("после drop: strong_count = {}", Rc::strong_count(&a));

    // Цикл + Weak:
    let n1 = Rc::new(Node {
        value: 1,
        next: RefCell::new(None),
        prev: RefCell::new(Weak::new()),
    });
    let n2 = Rc::new(Node {
        value: 2,
        next: RefCell::new(None),
        prev: RefCell::new(Rc::downgrade(&n1)),
    });
    *n1.next.borrow_mut() = Some(Rc::clone(&n2)); // n1 <-> n2
    println!(
        "цикл: strong(n1)={}, weak(n1)={}",
        Rc::strong_count(&n1),
        Rc::weak_count(&n1)
    );

    // --- 13.3. RefCell: внутренняя изменяемость с проверкой в рантайме ---
    let cell = RefCell::new(vec![1, 2, 3]);
    cell.borrow_mut().push(4);
    println!("RefCell -> {:?}", cell.borrow());

    // --- 13.4. Arc<Mutex>: разделяемое изменяемое между потоками ---
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        let c = Arc::clone(&counter);
        handles.push(std::thread::spawn(move || {
            *c.lock().unwrap() += 1;
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("counter = {}", *counter.lock().unwrap());
}
