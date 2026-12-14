//! Практикум, часть II — решения: ядро модели (владение/заимствование/время жизни).
//!
//! Запуск: cargo run --example sol_part2_core
//!
//! З1. Двусвязный список тремя способами: арена, Rc<RefCell>, unsafe.
//! З2. split_at_mut: две непересекающиеся изменяемые половины.
//! З3. Parse-don't-validate: тип, в котором недопустимое состояние невыразимо.
//! З4. Ниша: Option<&T> == &T, Option<i32> — нет.

#![allow(dead_code)] // часть полей/методов иллюстративна

use std::cell::RefCell;
use std::mem::size_of;
use std::rc::Rc;

// ===========================================================================
// З1а. Двусвязный список через арену (индексы в Vec) — идиоматично и быстро.
//     Никаких Rc/RefCell: владение — у Vec, «ссылки» — это индексы usize.
// ===========================================================================
mod arena {
    pub struct Node {
        pub value: i32,
        pub prev: Option<usize>,
        pub next: Option<usize>,
    }
    pub struct Arena {
        pub nodes: Vec<Node>,
        pub head: Option<usize>,
    }
    impl Arena {
        pub fn new() -> Self {
            Arena { nodes: Vec::new(), head: None }
        }
        pub fn push_front(&mut self, value: i32) {
            let idx = self.nodes.len();
            let old_head = self.head;
            self.nodes.push(Node { value, prev: None, next: old_head });
            if let Some(h) = old_head {
                self.nodes[h].prev = Some(idx);
            }
            self.head = Some(idx);
        }
        pub fn to_vec(&self) -> Vec<i32> {
            let mut out = Vec::new();
            let mut cur = self.head;
            while let Some(i) = cur {
                out.push(self.nodes[i].value);
                cur = self.nodes[i].next;
            }
            out
        }
    }
}

// ===========================================================================
// З1б. Двусвязный список через Rc<RefCell> — ценой счётчиков и рантайм-проверок.
// ===========================================================================
mod rc_list {
    use super::*;
    pub struct Node {
        pub value: i32,
        pub prev: RefCell<Option<Rc<Node>>>,
        pub next: RefCell<Option<Rc<Node>>>,
    }
    pub fn node(value: i32) -> Rc<Node> {
        Rc::new(Node { value, prev: RefCell::new(None), next: RefCell::new(None) })
    }
    pub fn link(a: &Rc<Node>, b: &Rc<Node>) {
        *a.next.borrow_mut() = Some(Rc::clone(b));
        *b.prev.borrow_mut() = Some(Rc::clone(a));
    }
}

// ===========================================================================
// З2. split_at_mut: компилятор знает, что половины не пересекаются.
// ===========================================================================
fn double_both_halves(data: &mut [i32]) {
    let mid = data.len() / 2;
    let (left, right) = data.split_at_mut(mid);
    for x in left {
        *x *= 2;
    }
    for x in right {
        *x *= 3;
    }
    // Если бы мы попытались получить две &mut на один элемент — компилятор
    // бы отказал. split_at_mut — это способ доказать непересечение компилятору.
}

// ===========================================================================
// З3. Parse-don't-validate: недопустимое состояние невыразимо.
//     Пароль гарантированно непуст и не длиннее 64 байт — это в типе.
// ===========================================================================
#[derive(Debug)]
pub struct NonEmptyPassword(String);

impl NonEmptyPassword {
    pub fn parse(s: &str) -> Result<Self, &'static str> {
        let t = s.trim();
        if t.is_empty() {
            return Err("пустой пароль");
        }
        if t.len() > 64 {
            return Err("слишком длинный пароль (>64)");
        }
        Ok(NonEmptyPassword(t.to_string()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
// Функция, принимающая NonEmptyPassword, не может получить пустую строку —
// проверка выполнена один раз в parse, а не разбросана по коду.

// ===========================================================================
// З4. Ниша.
// ===========================================================================
fn main() {
    println!("== З1. Двусвязный список: три способа ==");
    let mut arena = arena::Arena::new();
    for v in [3, 2, 1] {
        arena.push_front(v);
    }
    println!("  арена (индексы usize): {:?}", arena.to_vec());

    let a = rc_list::node(1);
    let b = rc_list::node(2);
    rc_list::link(&a, &b);
    println!(
        "  Rc<RefCell> цикл: strong(a)={}, weak(a)={}",
        Rc::strong_count(&a),
        Rc::weak_count(&a)
    );
    println!("  (третий способ — unsafe с сырыми указателями — см. главу 16;");
    println!("   он даёт максимум контроля и максимум ответственности.)");
    println!("  Вывод: арена — быстрее и проще; Rc<RefCell> — когда нужны общие узлы;");
    println!("  unsafe — только когда первые два не годятся, и всегда с аудитом.");

    println!("\n== З2. split_at_mut ==");
    let mut data = [1, 2, 3, 4];
    double_both_halves(&mut data);
    println!("  [1,2,3,4] -> {data:?} (левая *2, правая *3)");

    println!("\n== З3. Parse-don't-validate ==");
    for s in ["  secret  ", "", "   ", &"x".repeat(65)] {
        match NonEmptyPassword::parse(s) {
            Ok(p) => println!("  ok: {:?}", p.as_str()),
            Err(e) => println!("  отклонено: {e}"),
        }
    }

    println!("\n== З4. Ниша ==");
    println!("  size Option<&i32> = {}, &i32 = {}", size_of::<Option<&i32>>(), size_of::<&i32>());
    println!("  size Option<i32>  = {}, i32  = {}", size_of::<Option<i32>>(), size_of::<i32>());
    println!("  size Option<bool> = {} (ниша: bool — только 0/1)", size_of::<Option<bool>>());
    println!("  size Option<char> = {} (ниша: не все 32-битные значения валидны)", size_of::<Option<char>>());
}
