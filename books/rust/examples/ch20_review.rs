//! Chapter 20 and Appendix E. All together: an overview of language constructs.
//!
//! Run: cargo run --example ch20_review

use std::collections::HashMap;

#[derive(Debug, Clone)] // E.13, E.14: derive macro
enum Event {
    Set(String, i32), // E.2: enum variant with data
    Clear,            // variant without data
}

struct Store {
    data: HashMap<String, i32>, // E.5: composite type
}

impl Store {
    fn new() -> Self {
        Store { data: HashMap::new() }
    }

    /// Applies an event; returns the previous value (E.8, E.9).
    fn apply(&mut self, ev: &Event) -> Option<i32> {
        match ev {
            // E.4, E.6: match with full analysis and destructuring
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
        // E.4, E.6: loop and pattern
        if let Some(prev) = s.apply(ev) {
            // E.6: if let
            println!("перезаписано: {prev}");
        }
    }
    assert!(s.data.is_empty());
    println!("всё собрано воедино: модель работает как единое целое");
}
