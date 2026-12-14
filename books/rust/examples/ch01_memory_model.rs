//! Chapter 1. The computer through an engineer's eyes: memory hierarchy and locality.
//!
//! Run: cargo run --example ch01_memory_model
//!
//! Idea: the same asymptotics (O(n)) at different physical cost —
//! traversing a Vec sequentially is faster than traversing a linked list and "column-wise".

use std::hint::black_box;
use std::time::Instant;

/// Traversal of a contiguous buffer: sequential cache lines.
fn sum_vec(v: &[u64]) -> u64 {
    v.iter().copied().sum()
}

/// Traversal of a linked list: each node is a separate allocation.
fn sum_list(head: &Option<Box<Node>>) -> u64 {
    let mut sum = 0;
    let mut cur = head;
    while let Some(n) = cur {
        sum += n.value;
        cur = &n.next;
    }
    sum
}

struct Node {
    value: u64,
    next: Option<Box<Node>>,
}

fn main() {
    const N: usize = 1_000_000;

    // Contiguous buffer.
    let vec: Vec<u64> = (0..N as u64).collect();
    // The same data set, but as a linked list.
    let mut list: Option<Box<Node>> = None;
    for v in (0..N as u64).rev() {
        list = Some(Box::new(Node { value: v, next: list }));
    }

    // Warm up and measure (the difference is more noticeable in a release build: --release).
    let t0 = Instant::now();
    let s1 = black_box(sum_vec(black_box(&vec)));
    let d_vec = t0.elapsed();

    let t1 = Instant::now();
    let s2 = black_box(sum_list(black_box(&list)));
    let d_list = t1.elapsed();

    assert_eq!(s1, s2);
    println!("сумма совпала: {s1}");
    println!("Vec   : {:>10?}", d_vec);
    println!("List  : {:>10?}  (обычно в разы медленнее из-за промахов кэша/TLB)", d_list);

    // IMPORTANT (also an illustration of chapter 1): for a long list of Box, the destructor
    // is recursive — a normal drop would overflow the stack. We "straighten" the list,
    // taking the tail one node at a time: deallocation becomes iterative.
    let mut cur = list;
    while let Some(mut node) = cur {
        cur = node.next.take(); // node without a tail is dropped non-recursively
    }
}
