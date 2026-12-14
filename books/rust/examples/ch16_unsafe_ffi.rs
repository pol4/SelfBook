//! Chapter 16. `unsafe`: contracts, invariants, and FFI.
//!
//! Run: cargo run --example ch16_unsafe_ffi
//!
//! It is recommended to run it under Miri:  cargo +nightly miri run --example ch16_unsafe_ffi

use std::ffi::c_void;

extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
}

/// A safe wrapper over a C array. All `unsafe` is localized in new/set/get/Drop.
pub struct RawBuffer {
    ptr: *mut u8,
    len: usize,
}

impl RawBuffer {
    pub fn new(len: usize) -> Option<Self> {
        // SAFETY: malloc returns either a valid pointer or NULL.
        let raw = unsafe { malloc(len) as *mut u8 };
        if raw.is_null() {
            None
        } else {
            // Zero it out so that reading is deterministic.
            // SAFETY: raw is valid for len bytes, unique ownership.
            unsafe { std::ptr::write_bytes(raw, 0, len) };
            Some(RawBuffer { ptr: raw, len })
        }
    }

    pub fn get(&self, i: usize) -> Option<u8> {
        if i < self.len {
            // SAFETY: i < len, ptr is valid for len bytes (the new invariant).
            Some(unsafe { *self.ptr.add(i) })
        } else {
            None
        }
    }

    pub fn set(&mut self, i: usize, v: u8) -> bool {
        if i < self.len {
            // SAFETY: i < len; &mut self guarantees uniqueness.
            unsafe { *self.ptr.add(i) = v };
            true
        } else {
            false
        }
    }
}

impl Drop for RawBuffer {
    fn drop(&mut self) {
        // SAFETY: ptr was obtained from malloc in new and has not been freed yet.
        unsafe { free(self.ptr as *mut c_void) };
    }
}

// FFI: a layout understandable by C.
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
    assert_eq!(b.get(99), None); // out of bounds -> None, not UB
    println!("RawBuffer работает, весь unsafe локализован");

    let p = Point { x: 1, y: 2 };
    println!("Point = {p:?}");
    // SAFETY: abs is a pure libc function, safe to call.
    let y = unsafe { abs(-3) };
    println!("abs(-3) через FFI = {y}");
}
