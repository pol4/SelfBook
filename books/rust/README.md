# Rust: From Transistors to Security

The book and its code. Part of the [SelfBook](../../README.md) project.

- 📖 **Finished book (PDF, English):** [`Rust_from_transistors_to_security.pdf`](Rust_from_transistors_to_security.pdf)
- 📝 **Source (markdown, English):** [`Rust_from_transistors_to_security.md`](Rust_from_transistors_to_security.md)
- 🇷🇺 **Russian original:** [`Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.md`](Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.md) · [PDF](Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.pdf)
- 💻 **All the code** is laid out so that every example and every solution runs with a single command.

```
.
├── Rust_from_transistors_to_security.md            # the book (English)
├── Rust_from_transistors_to_security.pdf           # the book, PDF (English)
├── Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.md   # the book (Russian)
├── Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.pdf  # the book, PDF (Russian)
├── Cargo.toml                                    # package with examples and solutions
├── src/lib.rs                                    # stub (keeps the package valid)
├── examples/                                     # ALL examples from the book (one file per chapter)
│   ├── c/dangers.c                               #   C examples from Chapter 2 (illustrative)
│   └── ch01_memory_model.rs   … ch20_review.rs
└── solutions/                                    # ANSWERS to the practicum (per part)
    ├── part1_machine.rs       # part I:   machine, the cost of memory, security
    ├── part2_core.rs          # part II:  ownership / borrowing / lifetimes
    ├── part3_abstractions.rs  # part III: iterators, generics, an enum parser
    ├── part4_concurrency.rs   # part IV:  threads, atomics, FFI
    └── part5_practice.rs      # part V:   minikv with a write-ahead log (WAL), CI, profiling
```

No dependencies — standard library only.

## Requirements

- Rust (stable) — installed via [rustup](https://rustup.rs):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  rustc --version   # 1.70+ (recent is preferable, for `div_ceil`, C strings, etc.)
  ```

## Running the examples

Every file in `examples/` is a standalone program:

```bash
cargo run --example ch06_ownership          # ownership
cargo run --example ch07_borrowing          # borrowing
cargo run --release --example ch01_memory_model   # a locality benchmark (better in release)
cargo run --example ch16_unsafe_ffi         # unsafe + FFI
```

List all examples: `cargo run --example` (or `ls examples/*.rs`).

## Running the practicum solutions

```bash
cargo run --release --example sol_part1_machine
cargo run --release --example sol_part2_core
cargo run --release --example sol_part3_abstractions
cargo run --release --example sol_part4_concurrency
cargo run --release --example sol_part5_practice
```

## Tests and checks

```bash
cargo test --example ch18_tooling      # tests from Chapter 18
cargo test --example ch19_minikv       # tests for the minikv project
cargo clippy --examples                # linter (should be clean)
cargo fmt                              # formatting
```

## Useful tools mentioned in the book

```bash
cargo install cargo-audit && cargo audit          # vulnerabilities in dependencies (Ch. 18)
rustup +nightly component add miri
cargo +nightly miri run --example ch16_unsafe_ffi # checking unsafe code (Ch. 16)
```

Compiler Explorer for comparing assembly: <https://godbolt.org> (choose `rustc`).

## Building the PDF

The finished PDF is in this folder: `Rust_from_transistors_to_security.pdf`
(book layout, A4: cover, table of contents with page numbers, each part/chapter/appendix
on a new page, colored callouts, syntax-highlighted code, diagrams).

Rebuild it from markdown:

```bash
python3 tools/pdf/build.py
```

Requires `pandoc` and `weasyprint` (Mermaid diagrams are rendered via `npx`):

```bash
sudo apt install pandoc        # or: sudo snap install pandoc
pip install weasyprint         # or: sudo apt install weasyprint
```

The book style is `tools/pdf/style.css`; the cover and skeleton are `tools/pdf/template.html`.
To build the Russian edition, point `SRC`/`OUT_PDF` in `tools/pdf/build.py` at the Russian files.

## Chapter → file map

| Chapter | Example |
|---|---|
| 1 | `examples/ch01_memory_model.rs` |
| 2 | `examples/c/dangers.c`, `examples/ch02_c_dangers.rs` |
| 3 | `examples/ch03_approaches.rs` |
| 4 | `examples/ch04_types.rs` |
| 5 | `examples/ch05_functions.rs` |
| 6 | `examples/ch06_ownership.rs` |
| 7 | `examples/ch07_borrowing.rs` |
| 8 | `examples/ch08_vec_string.rs` |
| 9 | `examples/ch09_enums.rs` |
| 10 | `examples/ch10_option_result.rs` |
| 11 | `examples/ch11_traits_generics.rs` |
| 12 | `examples/ch12_iterators.rs` |
| 13 | `examples/ch13_smart_pointers.rs` |
| 14 | `examples/ch14_threads.rs` |
| 15 | `examples/ch15_atomics.rs` |
| 16 | `examples/ch16_unsafe_ffi.rs` |
| 17 | `examples/ch17_errors.rs` |
| 18 | `examples/ch18_tooling.rs` |
| 19 | `examples/ch19_minikv.rs` |
| 20 / App. E | `examples/ch20_review.rs` |

Practicum: `solutions/part1_machine.rs` … `part5_practice.rs` (corresponding to Parts I–V).

> Some C examples in `examples/c/` are deliberately vulnerable — they demonstrate what
> Rust's model is set against. Do not use them as a code sample.
