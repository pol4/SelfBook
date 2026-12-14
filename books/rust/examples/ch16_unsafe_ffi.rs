//! Глава 16. `unsafe`: контракты, инварианты и FFI.
//!
//! Запуск: cargo run --example ch16_unsafe_ffi
//!
//! Рекомендуется прогнать под Miri:  cargo +nightly miri run --example ch16_unsafe_ffi

use std::ffi::c_void;

extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
}

/// Safe-обёртка над C-массивом. Весь `unsafe` локализован в new/set/get/Drop.
pub struct RawBuffer {
    ptr: *mut u8,
    len: usize,
}

impl RawBuffer {
    pub fn new(len: usize) -> Option<Self> {
        // SAFETY: malloc возвращает либо валидный указатель, либо NULL.
        let raw = unsafe { malloc(len) as *mut u8 };
        if raw.is_null() {
            None
        } else {
            // Обнуляем, чтобы чтение было определённым.
            // SAFETY: raw валиден для len байт, уникальное владение.
            unsafe { std::ptr::write_bytes(raw, 0, len) };
            Some(RawBuffer { ptr: raw, len })
        }
    }

    pub fn get(&self, i: usize) -> Option<u8> {
        if i < self.len {
            // SAFETY: i < len, ptr валиден для len байт (инвариант new).
            Some(unsafe { *self.ptr.add(i) })
        } else {
            None
        }
    }

    pub fn set(&mut self, i: usize, v: u8) -> bool {
        if i < self.len {
            // SAFETY: i < len; &mut self гарантирует уникальность.
            unsafe { *self.ptr.add(i) = v };
            true
        } else {
            false
        }
    }
}

impl Drop for RawBuffer {
    fn drop(&mut self) {
        // SAFETY: ptr получен из malloc в new и ещё не освобождён.
        unsafe { free(self.ptr as *mut c_void) };
    }
}

// FFI: раскладка, понятная C.
#[repr(C)]
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    let mut b = RawBuffer::new(4).expect("alloc");
    assert_eq!(b.get(0), Some(0));
    assert!(b.set(1, 42));
    assert_eq!(b.get(1), Some(42));
    assert_eq!(b.get(99), None); // выход за границы -> None, а не UB
    println!("RawBuffer работает, весь unsafe локализован");

    let p = Point { x: 1, y: 2 };
    println!("Point = {p:?}");
    // SAFETY: abs — чистая функция libc, безопасна для вызова.
    let y = unsafe { abs(-3) };
    println!("abs(-3) через FFI = {y}");
}
