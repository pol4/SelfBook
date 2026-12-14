# Rust: от транзисторов до безопасности

Книга и код к ней. Часть проекта [SelfBook](../../README.md).

- 📖 **Готовая книга (PDF):** [`Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.pdf`](Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.pdf)
- 📝 **Исходник (markdown):** [`Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.md`](Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.md)
- 💻 **Весь код** разложен так, чтобы каждый пример и каждое решение запускались одной командой.

```
.
├── Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.md   # сама книга
├── Cargo.toml                                         # пакет с примерами и решениями
├── src/lib.rs                                         # заглушка (чтобы пакет был валиден)
├── examples/                                          # ВСЕ примеры из книги (по главам)
│   ├── c/dangers.c                                    #   C-примеры из главы 2 (иллюстративные)
│   ├── ch01_memory_model.rs   … ch20_review.rs        #   по одному файлу на главу
└── solutions/                                         # ОТВЕТЫ на практикум (по частям)
    ├── part1_machine.rs       # часть I:   машина, цена памяти, безопасность
    ├── part2_core.rs          # часть II:  владение/заимствование/время жизни
    ├── part3_abstractions.rs  # часть III: итераторы, дженерики, enum-парсер
    ├── part4_concurrency.rs   # часть IV:  потоки, атомики, FFI
    └── part5_practice.rs      # часть V:   minikv с журналом (WAL), CI, профиль
```

Зависимостей нет — только стандартная библиотека Rust.

## Требования

- Rust (stable) — устанавливается через [rustup](https://rustup.rs):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  rustc --version   # 1.70+ (для `div_ceil`, `C`-строк и т. п. желательно свежее)
  ```

## Запуск примеров

Каждый файл в `examples/` — самостоятельная программа:

```bash
cargo run --example ch06_ownership          # владение
cargo run --example ch07_borrowing          # заимствования
cargo run --release --example ch01_memory_model   # бенчмарк локальности (лучше в release)
cargo run --example ch16_unsafe_ffi         # unsafe + FFI
```

Список всех примеров: `cargo run --example` (или `ls examples/*.rs`).

## Запуск ответов на практикум

```bash
cargo run --release --example sol_part1_machine
cargo run --release --example sol_part2_core
cargo run --release --example sol_part3_abstractions
cargo run --release --example sol_part4_concurrency
cargo run --release --example sol_part5_practice
```

## Тесты и проверки

```bash
cargo test --example ch18_tooling      # тесты из главы 18
cargo test --example ch19_minikv       # тесты проекта minikv
cargo clippy --examples                # линтер (должен быть чистым)
cargo fmt                              # форматирование
```

## Полезные инструменты, упомянутые в книге

```bash
cargo install cargo-audit && cargo audit          # уязвимости в зависимостях (гл. 18)
rustup +nightly component add miri
cargo +nightly miri run --example ch16_unsafe_ffi # проверка unsafe-кода (гл. 16)
```

Compiler Explorer для сравнения ассемблера: <https://godbolt.org> (выбирайте `rustc`).

## Сборка PDF

Готовый PDF лежит в корне: `Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.pdf`
(книжный формат A4: обложка, оглавление с номерами страниц, каждая часть/глава/
приложение — с новой страницы, цветные врезки, подсветка кода, диаграммы).

Пересобрать из markdown:

```bash
python3 tools/pdf/build.py
```

Нужны `pandoc` и `weasyprint` (диаграммы Mermaid рендерятся через `npx`):

```bash
sudo apt install pandoc        # или: sudo snap install pandoc
pip install weasyprint         # или: sudo apt install weasyprint
```

Стиль книги — `tools/pdf/style.css`, обложка и каркас — `tools/pdf/template.html`.

## Соответствие «глава → файл»

| Глава | Пример |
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
| 20 / Прил. E | `examples/ch20_review.rs` |

Практикум: `solutions/part1_machine.rs` … `part5_practice.rs` (соответствуют частям I–V).

> Часть C-примеров в `examples/c/` намеренно уязвима — это демонстрация того, чему
> Rust противопоставляет свою модель. Не используйте их как образец кода.
