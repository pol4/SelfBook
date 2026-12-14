# Rust: From Transistors to Security
### A Textbook for Engineers Who Understand the Machine but Don't Write Code Professionally

---

## Preface: Who This Book Is For

This book is written for people who **have no formal education in programming**, yet think fluently in terms of:

- **digital electronics** — flip-flops, buses, clocking, the memory hierarchy;
- **operating systems** — processes, virtual memory, pages, system calls, the scheduler;
- **information security** — threat models, vulnerabilities, principles of defence-in-depth;
- **mathematics** — discrete mathematics, algorithms, probability theory, Boolean algebra.

You already know what a cache line is, why accessing RAM is tens to hundreds of times more expensive than accessing a register, what a context switch is, and why a system call costs hundreds of nanoseconds. You **do not need** to have it explained what a pointer or a stack is. You need something else: to understand **why the language is designed exactly the way Rust is designed**, and how practical properties — speed, predictability, safety — follow from those decisions.

That is why this book has almost no phrases like "this is syntactic sugar" or "you'd better just remember the rule." Instead, it asks questions:

1. **What happens at the hardware level** with this construct?
2. **What is the algorithmic cost** — in time, in memory, in energy?
3. **What class of errors** does it make impossible or cheap?
4. **Why would an alternative implementation be worse?**

> [!IMPORTANT] The Central Thesis of the Whole Book
> A computer is a state machine over an array of bytes. A program is a sequence of transformations of that state. Any programming language is a **contract about who checks the correctness of that state, and when**.
>
> In the C language the contract reads: "no one checks — not the compiler, not the hardware, not the runtime." Rust changes that contract: it moves the maximum of checks **to the compilation stage**, where they are free, and leaves in the runtime only those checks that cannot be performed statically.

From this single thesis follow all the "strange" features of Rust: ownership, borrowing, the absence of a garbage collector by default, strictness of types, panicking instead of failing silently. The book will walk you through this derivation step by step.

### The Model of the Language We Will Build

It is easy to lose sight of the whole behind the individual "why is it this way?" questions. So from the first pages the book builds **a single model of Rust** and enriches it after each part. At the finale (Chapter 20) the model is assembled into a short summary that follows explicitly from everything before it.

The whole model is an answer to one question:

> [!IMPORTANT] The Central Question of the Model
> **Who has the right to access a given byte of memory — when and how?**

Rust is a language that answers this question **at the compilation stage, by proof**. The answer decomposes into five orthogonal rules (axes):

1. **Ownership.** Every resource has exactly one owner. The owner frees the resource deterministically when it goes out of scope. Transferring ownership is a move, not a copy.
2. **Borrowing.** Access is handed out "on loan": either many readers (`&`) or one writer (`&mut`), but never both at once.
3. **Lifetime.** A borrow cannot outlive its owner: a reference lives no longer than the value it points to.
4. **Divisibility across threads.** The same rules carry over to multithreading: the traits `Send`/`Sync` answer the questions "what can be transferred to another thread" and "what can be shared."
5. **Generalization.** The rules also work for parametric types (generics, traits), without losing provability in the process.

From these five rules follow two consequences — and in them lies the whole essence of Rust:

- **Safety.** If safe code compiles, then it *cannot have* use-after-free, double-free, dangling references, or data races. This is a consequence of the model, not a promise and not statistics.
- **Zero cost.** The rules exist only at the compilation stage. In the machine code nothing remains of them — no instructions, no memory: you pay only where you explicitly asked for a check.

When the compiler is unable to *prove* safety, there remain exactly two honest exits: **move the check to the runtime** (`RefCell`, `Mutex`, `Result`) or **explicitly take responsibility yourself** (`unsafe`). Both exits are visible and auditable — you cannot accidentally "slip past" the model. This is the meaning of the picture that the book will fill with meaning chapter by chapter:

```mermaid
graph TD
    Q["One question:<br/>who, when, and how accesses memory?"]
    Q --> R1["1. Ownership: one owner"]
    Q --> R2["2. Borrowing: read XOR write"]
    Q --> R3["3. Lifetime: borrow no longer than owner"]
    Q --> R4["4. Concurrency: Send / Sync"]
    Q --> R5["5. Generalization: traits / generics"]
    R1 --> T["Theorem: safe code without UAF, double-free,<br/>dangling references, and data races"]
    R2 --> T
    R3 --> T
    R4 --> T
    R5 --> T
    T --> Z["Zero cost:<br/>checks live only in the compiler"]
    Z --> E["Escape hatches:<br/>runtime-check (RefCell / Mutex) or unsafe"]
```

### How the Book Is Organized

- **Part I** — the foundation: what the machine does and why C is dangerous. Without this part the rest will look like a set of dogmas.
- **Part II** — types, memory, ownership: the core of the model, explained through computer architecture.
- **Part III** — zero-cost abstractions: generics, iterators, smart pointers.
- **Part IV** — concurrency and safety at the processor level.
- **Part V** — practice: errors, build, delivery, the final project.

Besides the ordinary chapters, the book contains a **running thread** — four **"Part synthesis"** sections and a final **Chapter 20 "The Complete Map of the Language."** After each part the synthesis draws an intermediate conclusion: what has already been established, what principles follow from it, and what the model looks like at that point. In this way the overall picture of the language grows along with the text, rather than appearing at the end "on faith." Every chapter ends with the sections **"Why This Way and Not Otherwise"** and **"Exercises"** with worked solutions.

The book is designed for working **hands-on**:

- **Introduction** — how to install Rust and run code. All the example code is put in the `examples/` directory, the practicum answers in `solutions/` (structure and commands — in `README.md` and in the Introduction).
- **Part VII. Practicum** — creative tasks on the topics of the parts; **Appendix F** — separately placed answers and worked solutions for them.
- **Appendix E** — a compact overview of the entire syntax and a table of "features that surprise you after C/Java"; convenient to keep at hand alongside the chapters.

> [!TIP] How to Read the Highlights in the Book
> So that important thoughts don't get lost in the text, the book uses colored callouts — the standard Markdown "alerts" (understood by GitHub, Obsidian, and many editors). There are five types:
>
> - **NOTE** (blue) — a clarification or an additional fact worth knowing.
> - **TIP** (green) — a practical technique, an idiom, what to do "hands-on."
> - **IMPORTANT** (purple) — the key thesis of a chapter, from which everything is derived.
> - **WARNING** (yellow) — a common mistake or trap that is easy to fall into.
> - **CAUTION** (red) — a dangerous practice leading to undefined behavior or a vulnerability.
>
> If your viewer doesn't color the alerts, they still read as ordinary quotes — the meaning is not lost.

---

## Table of Contents

**Preface.** The model of the language we will build (the central question and five rules)

**Introduction.** The working environment and running the example code

**Part I. Foundation**
1. The computer through an engineer's eyes: memory, registers, cache, OS
2. Chronicle of failures: why C/C++ are dangerous at the level of the machine model
3. Three answers of the industry to the memory problem and Rust's choice
· *Part I Synthesis: Statement of the Problem — What Guarantees a Language Is Obliged to Give*

**Part II. The Core of the Language Through the Lens of Hardware**
4. Variables and types: representing data in memory
5. Functions: stack frames, calling conventions, zero cost
6. Ownership: deterministic deallocation without a garbage collector
7. Borrowing: alias analysis at the compilation stage
· *Part II Synthesis: The Core of the Model — Ownership + Borrowing + Lifetime*

**Part III. Zero-Cost Abstractions**
8. Vectors, strings, and slices: working with the allocator and the cache
9. Enums and pattern matching: tagged unions and exhaustiveness as a mathematical property
10. `Option` and `Result`: the death of the NULL pointer and the cost of error handling
11. Traits and generics: monomorphization versus virtual tables
12. Iterators and closures: why they aren't slower than loops
13. Smart pointers: when to pay overhead consciously
· *Part III Synthesis: Generalizing the Model — Abstractions That Preserve the Proof*

**Part IV. Concurrency and Safety at the Processor Level**
14. Threads, cache coherence, and "fearless concurrency"
15. Atomic operations and memory ordering: what the hardware promises
16. `unsafe`: contracts, invariants, and FFI with C
· *Part IV Synthesis: The Model in the Concurrent World — the Same Algebra over Threads*

**Part V. Practice**
17. The philosophy of errors: panic, `Result`, recovery
18. Tools and delivery security: cargo, clippy, dependency audit
19. The final project: a mini key–value store
· *Part V Synthesis: How the Model Turns into an Engineering Discipline*

**Part VI. The Complete Picture**
20. The complete map of the language: a summary of the concept

**Part VII. Practicum: Creative Tasks**
· *I. The machine, the cost of memory, safety*
· *II. The core of the model: ownership, borrowing, lifetimes*
· *III. Abstractions: iterators, generics, enum parser*
· *IV. Concurrency: channels, atomics, FFI*
· *V. Engineering: log (WAL), CI, profiling*

**Appendices**
A. Glossary: hardware terms ↔ Rust terms
B. Decoder of Rust compiler errors (the 8 most common)
C. Summary table: construct → runtime cost → why it is needed
D. Rust in one spread: a cheat sheet of the model
E. Overview of the syntax and key features of the language
F. Practicum: answers and worked solutions

---

# Introduction. The Working Environment and Running the Example Code

Before going through the chapters, let's set up the working environment. This introductory part answers practical questions: how to install Rust, how to run the examples and exercises from the book, what to measure with, and how to test your hypotheses. Ten minutes of setup is enough to then read with an editor and a terminal open.

### Intro.1. Installing Rust

Rust is installed through the official installer **rustup** (which also manages versions and components):

```bash
# Linux / macOS
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# Windows: download rustup-init.exe from https://rustup.rs
```

Check:

```bash
rustc --version    # for example: rustc 1.100.0
cargo --version    # for example: cargo 1.100.0
```

`rustup` immediately brings three tools that the book talks about:

| Tool | What for | Chapter |
|---|---|---|
| `rustc` | compiler | — |
| `cargo` | build, run, tests, dependencies, examples | 18 |
| `clippy` / `rustfmt` | linter / formatter (included in stable) | 18 |
| `miri` | interpreter that catches UB in `unsafe` | 16 |

`miri` is installed separately (the nightly channel is required):

```bash
rustup +nightly component add miri
```

> [!TIP] Version
> The book targets modern stable (edition 2021). Certain techniques (`div_ceil`, `C` strings `c"..."`, `if let` chains) require a recent compiler — update via `rustup update` and don't struggle with outdated versions.

### Intro.2. The Minimal Cycle: cargo

`cargo` is at once the build system, the dependency manager, and the runner for tests and examples.

```bash
cargo new myproj      # create a project
cd myproj
cargo run             # build and run
cargo run --release   # with optimizations (mandatory for benchmarks)
cargo test            # run the tests
cargo check           # quick type checking without code generation
```

Project structure:

```
myproj/
├── Cargo.toml        # manifest: name, version, dependencies, profiles
├── Cargo.lock        # exact versions (for binaries — commit it)
└── src/
    └── main.rs       # entry point
```

> [!NOTE] Build Profiles
> By default `cargo run` builds the **debug** profile: overflow checks (`overflow-checks`) and debug assertions are enabled. This is what you need while learning: overflow panics rather than "silently wrapping around." The release profile (`--release`) keeps no checks — compare behavior consciously (Chapters 4.2, 18.2).

### Intro.3. How the Code for This Book Is Organized

All the code for the examples and answers is put in separate directories next to the book:

```
Rust/
├── Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.md   # the book
├── README.md                                          # this instruction in a file
├── Cargo.toml                                          # one package for all examples
├── examples/                                           # ALL examples, by chapter
│   ├── c/dangers.c                                     #   C examples of chapter 2 (intentionally vulnerable)
│   └── ch01_memory_model.rs … ch20_review.rs
└── solutions/                                          # ANSWERS to the practicum, by part
    └── part1_machine.rs … part5_practice.rs
```

Running an example by chapter name:

```bash
cargo run --example ch06_ownership
cargo run --example ch07_borrowing
cargo run --release --example ch01_memory_model   # benchmark — better in release
```

Running the practicum answers:

```bash
cargo run --release --example sol_part2_core        # and other sol_part*
```

The complete correspondence tables "chapter → file" and "practicum part → file" are in `README.md` in the root of the directory. Every example has the run command in the file header.

> [!TIP] Your Own Sandbox
> Set up a `scratch/` directory (or use `examples/`) for experiments: modify the examples, break them, watch the compiler's reaction. The value of a textbook is precisely that its code can be turned over by hand, rather than read as dead text.

### Intro.4. Tools for Experiments

- **Compiler Explorer** (<https://godbolt.org>) — compile a function to assembly and see what the abstractions turned into. Indispensable for Chapters 5, 7, 11, 12.
- **`miri`** — running under an interpreter that checks for undefined behavior even within a single page. Mandatory for `unsafe` code (Chapter 16):
  ```bash
  cargo +nightly miri run --example ch16_unsafe_ffi
  ```
- **Benchmarks** — `criterion` or just `std::time::Instant`; run in `--release` and measure, don't guess.
- **Profiling** — `perf`, `flamegraph`, `heaptrack`/`dhat` (Chapter 19).
- **Dependency audit** — `cargo install cargo-audit && cargo audit` (Chapter 18).
- **Local documentation** — `rustup doc` opens the offline books and the standard library; `cargo doc --open` builds the documentation for your code.

### Intro.5. The Working Cycle "Hypothesis → Measurement → Conclusion"

For the book's topics to "settle in," it helps to stick to one cycle per chapter:

1. **Run the example** as is and look at the output.
2. **Break it consciously** — remove `mut`, change `&` to `&mut`, pass `move` to a thread — and read the compiler error. This is exactly the material of Chapters 6–7.
3. **Look at the machine code** (godbolt) — where the abstractions disappeared.
4. **Measure** the cost: time, binary size, number of allocations.
5. **Formulate a conclusion** in your own words — just as in the section "Why This Way and Not Otherwise."

Debugging:

```bash
RUST_BACKTRACE=1 cargo run        # full panic stack
```

and in the code — `dbg!(x);` prints the value with its position in the file. For serious debugging `gdb`/`lldb` works (Rust generates standard DWARF).

### Intro.6. Setting Up the Editor

Recommendations (not dogma):

- **VS Code** + the **rust-analyzer** extension: autocompletion, navigation, type hints. Enable `rust-analyzer.inlayHints.typeHints` — you'll see the inferred types (`Vec<u8>`, lifetimes), which helps at first.
- **A build profile for checks**: keep in `Cargo.toml`:
  ```toml
  [profile.release]
  debug = true          # symbols for the profiler in release
  ```
  And remember that the debug profile catches overflows and `debug_assert!`.
- **Formatting and linting on save**: `cargo fmt` and `cargo clippy` in CI (Chapter 18) teach idiomatic style effortlessly.

> [!IMPORTANT] The Environment Is Ready — Now for the Experiment
> Everything you need to work with the book is an installed Rust, an editor with rust-analyzer, and an open terminal. From here on, every chapter is a hypothesis about the machine's behavior that can be verified with code; the practicum (Part VII) and its answers (Appendix F) provide ready-made tasks for this.

---

# Part I. Foundation

## Chapter 1. The Computer Through an Engineer's Eyes

### 1.1. What a Program Is from the Point of View of Your Experience

You already know the hardware base, so let's get right to the point. A program is:

1. **State**: the contents of the processor registers (a few dozen cells of several bytes each) and the contents of main memory (a giant array of bytes, addressed by numbers).
2. **A transition rule**: a processor instruction reads bytes at some addresses, transforms them, and writes them to other addresses.
3. **Control**: the operating system, through the memory management unit (MMU, Memory Management Unit), gives each process its own *virtual* address space, which is translated into *physical*. One process cannot read the bytes of another — this is a hardware guarantee, the foundation of all isolation.

The key observation from which the whole design of Rust grows:

> [!IMPORTANT] The Hardware Does Not Check What the Program Does
> The MMU protects a process from *other* processes, but does not protect it from *itself*. If a program writes a byte to an address that is "its own" (in the MMU's opinion) — it will do so. If it accesses a freed region within its own space — nothing will happen (or it will happen silently). The hardware is not a "police force": it simply executes commands at the addresses it considers permissible.

Compare with digital electronics: if you designed a circuit without a reset chain for the flip-flops, it won't "break nicely" — it will behave unpredictably, and you'll have to find the cause with an oscilloscope, not by the user. Programs in C/C++ historically behave the same way: correctness rests entirely on the engineer, and he has almost no verification tools.

It is useful to fix a more precise formulation than "the hardware doesn't check": **the hardware checks exactly those invariants that are encoded in the memory pages.** The present bit, the read-only bit, the "no execute" bit (NX) — that is all the MMU can do. Everything else — array bounds, object lifetimes, type consistency — is on the software's conscience. It is precisely on this "everything else" that Rust builds its safety model.

### 1.2. The Memory Hierarchy — It Determines Everything in Performance

Remember the order of cost (orders of magnitude, modern x86 server CPUs):

| Level | Size | Latency | Analogy from electronics |
|---|---|---|---|
| Registers | ~16–32 × 8 bytes | 0 cycles | output flip-flop |
| L1 cache | 32–64 KB | ~4 cycles | a register board next to the chip |
| L2 cache | 0.5–2 MB | ~12 cycles | the module's local bus |
| L3 cache | 8–64 MB | ~40 cycles | the processor's shared bus |
| RAM | 8–512 GB | ~200–300 cycles | a long printed circuit board |
| SSD | TB | ~100,000+ cycles (in microseconds) | an external drive |

From this follow two practical laws that we will keep returning to.

> [!NOTE] The Law of Locality
> Data that was accessed recently or at neighboring addresses is already in the cache. The processor reads memory not byte by byte but in blocks — **cache lines** of 64 bytes. That is why traversing an array of `int` consecutively is many times faster than traversing a linked list of the same elements: in the list, each next element may lie in a different memory page → cache miss → TLB miss (translation lookaside buffer) → access to RAM.

> [!NOTE] The Law of System Calls
> Entering kernel mode (a syscall) costs from hundreds of nanoseconds to microseconds: saving registers, switching the privileged mode, checking permissions. That is why any serious language groups small operations into large buffers — `println!` doesn't write a byte to disk, `Vec` doesn't request memory from the kernel for each element.

### 1.3. The Stack and the Heap: Two Zones with Different Costs

The operating system allocates a virtual address space to a process. Inside it there are two regions that are especially important to us:

- **The stack (call stack)** — a region of fixed size (usually 1–8 MB per thread), growing downward. Allocating a stack frame is subtracting from the stack pointer (`rsp`). **Cost: almost zero.** Freeing is adding it back. Deterministic, without an allocator.
- **The heap** — a region of dynamic memory of arbitrary size. Allocation is a call to the allocator (inside `malloc`), which itself talks to the kernel via `brk`/`mmap`, searches for a free block in its bookkeeping structures, and may take a mutex. **Cost: from hundreds of nanoseconds to microseconds + the risk of fragmentation.**

Hence the first main rule of systems programming:

> [!IMPORTANT] The Stack by Default, the Heap When Necessary
> Everything that can be allocated on the stack and freed deterministically should be done on the stack. The heap is a tool for data of unknown or variable size and for data that lives longer than a function frame.

C/C++/Rust free the heap **deterministically**: memory is returned to the allocator at the moment the program *explicitly* decides to free it (in Rust — when the owner goes out of scope). This is the opposite of garbage collectors (Java, Go, Python), which find dead objects automatically but pay for it with background work, pauses, and unpredictability. In Chapter 3 we will examine the cost of both approaches; in Chapter 6 we will see how Rust gets C++'s determinism **for free and by force**.

### 1.4. Why "Just Adding Checks" Doesn't Work

The tried-and-true reflex of a security engineer: "since the problem is incorrect memory accesses — let's add runtime bounds checks, like in Java." Why this is not enough:

1. **A runtime check costs.** Checking the index on every operation in a hot loop is a comparison + a conditional branch, which break branch prediction and hinder vectorization. In Java a bounds check is always present; in C it is absent; Rust *sometimes* adds it, and sometimes proves its absence at compile time (see Chapter 12 — this is called **bounds-check elimination**, and it is one of the reasons why Rust iterators are no slower than loops).
2. **A bounds check solves only one of the four problems.** The complete classification of memory errors:
   - **spatial**: going out of buffer bounds → corrupting neighboring data;
   - **temporal**: accessing freed memory (use-after-free) → the data may be overwritten by an attacker;
   - **aliasing**: two "different" pointers to the same memory with different types → violation of invariants;
   - **data race**: two threads simultaneously writing to the same cell without synchronization → an undefined state at the level of hardware cache coherence.
   A bounds check closes only the first item. Rust closes all four — *statically*, that is, before the program runs.
3. **Runtime checks are too late.** An error that fires once in a million iterations under load is the worst kind of bug: it shows up in production, not on the debugging bench. A static check finds it *before* the binary even exists.

> [!TIP] Why This Matters Specifically to You
> You are already used to the fact that in electronics, correctness is laid in at the synthesis stage, rather than found with a soldering iron in a finished product. Rust is the first widely used attempt to apply the same principle to a program's memory: "synthesis" (compilation) rejects unbuildable solutions, rather than debugging in the runtime.

### 1.5. Chapter Summary: A Map of the Minefield

Keep this table before your eyes throughout the book. Each subsequent chapter of Rust closes one or more of its columns:

| Error class | Example | How it's treated in C | How it's treated in Rust |
|---|---|---|---|
| Buffer overflow | `buf[10]` when the length is 5 | manually, often forgotten | indices + bounds checks or slices with a proven length |
| Use-after-free | a pointer to freed memory | manually, sometimes for years | ownership: a value cannot be used after deallocation |
| Double free | `free(p); free(p);` | manually | ownership: a single owner cannot free twice |
| Corruption through aliases | `char*` and `int*` to one buffer | trusting the programmer | borrowing rules: `&mut` is unique |
| Data race | two threads writing to one cell | documentation + discipline | the `Send`/`Sync` type system: it won't compile |
| Integer overflow (UB) | `i32::MAX + 1` | undefined behavior | deterministic overflow or panic — your choice |

**Self-check exercises.**

1. Why is traversing a two-dimensional array "by rows" faster than "by columns"? Build your answer through cache lines and the law of locality.
2. Estimate: a function is called 10⁹ times per second and each time allocates 64 bytes on the heap and frees them. Why is this bad even with a fast allocator? (Hint: the allocator's mutexes, fragmentation, cache misses on bookkeeping headers.)
3. Formulate in your own words: what exactly does the MMU forbid, and what does it not forbid?

<details>
<summary><strong>Solutions</strong> (click to expand)</summary>

**1. Traversal "by rows" versus "by columns."**
In the C language a two-dimensional array `int a[R][C]` is stored by rows (row-major): first all `C` elements of row 0, then of row 1, and so on. The address of element `(i, j)` is `base + (i*C + j) * sizeof(int)`. When traversing by rows (`for i { for j }`), consecutive accesses go to neighboring addresses — one cache line per ~16 `int` (64 bytes / 4). When traversing by columns (`for j { for i }`), each next access is `C * 4` bytes away — with `C = 1024` that is 4 KB, that is, *a different cache line almost every time*. The result: L1 cache misses at every step, and performance drops severalfold — with the same number of operations. This is a pure illustration of the law of locality: the algorithmic complexity is the same, but the physical complexity is not.

**2. Allocating/freeing 64 bytes 10⁹ times per second.**
Even an "instantaneous" allocator spends tens of nanoseconds on this (the rule of ten: `malloc`+`free` is writing/reading bookkeeping headers, updating the free list, often atomic operations inside the allocator for thread safety). 10⁹ × ~50 ns = 50 seconds of processor time per second — that is, 50 cores busy with nothing but allocation. Plus: (a) the allocator has its own cache misses — its bookkeeping structures aren't in L1; (b) fragmentation over time makes allocation more expensive; (c) under multithreading — contention on the allocator's internal mutexes. Conclusion: a hot path should use the stack, an object pool, or an arena, not `malloc` per iteration.

**3. What the MMU forbids and permits.**
The MMU forbids a process from accessing the physical memory of *other* processes and pages that aren't in its table (→ segfault), as well as modifying pages marked read-only and executing pages without the NX bit. The MMU does *not* forbid: going out of an object's bounds within a single page, accessing freed (but still mapped) memory, reading uninitialized data, races between threads within a process. All of this is the task of the software, and it is exactly this that Rust solves (statically).

</details>

---

## Chapter 2. Chronicle of Failures: Why C/C++ Are Dangerous at the Level of the Machine Model

This chapter is motivational. It contains no Rust syntax; it contains four real classes of crashes, analyzed down to the level of bytes and registers. If you have worked in infosec, you have already seen all four; here they are systematized.

### 2.1. Buffer Overflow: A Classic of the Genre

Classic C code:

```c
void copy_name(char *dst, char *src) {
    int i = 0;
    while (src[i] != '\0') {   /* copy until the null terminator */
        dst[i] = src[i];
        i++;
    }
    dst[i] = '\0';
}
```

What happens at the memory level: the function doesn't know the length of `dst`. If `src` is longer, the loop will keep writing **beyond** the allocated block. Where will the bytes land? It depends on the allocator: in the block's bookkeeping headers, in a neighboring object, in the function's return address (the address the stack will return to after `ret`). An attacker controlling the contents of `src` can write *arbitrary bytes* to those addresses — including replacing the return address with code of his choosing. This is what a buffer overflow is: not "data corruption," but a **hijacking of the control flow**.

Why isn't this fixed by "being careful"? Because in the C model, a buffer's length is a *programmer's convention*, not data. There isn't a single bit in `dst` that carries information about its size. The language doesn't store metadata that could be checked.

> [!NOTE] Why the Function "Doesn't Know" the Length — It's Not Laziness, It's the Model
> In C an array as a function parameter "decays" to a pointer: `char dst[64]` in the signature is really `char *dst`. The size information is lost already at the function's entry. This is exactly why a whole class of functions with an explicit length appeared (`strncpy`, `snprintf`) and the rule "never use `strcpy`." But this treats the symptom: the language model itself still doesn't tie a buffer to its length.

### 2.2. Heartbleed: The Check That Didn't Happen

OpenSSL, vulnerability CVE-2014-0160 (2014). The TLS protocol contains a heartbeat request: the client sends a data string and *declares* its length; the server must return the same data. Here is a simplified reconstruction of the vulnerable code (`tls1_process_heartbeat`):

```c
/* hb_len — the length DECLARED by the client in the packet: */
unsigned int hb_len = (p[1] << 8) | p[2];

/* The server should have checked that the buffer really has hb_len bytes: */
/* if (1 + 2 + hb_len > buffer_length) { error: not enough data } */

/* ...but that check was ABSENT. Instead, immediately: */
memcpy(bp, pl, hb_len);   /* copies hb_len bytes — however many there are */
/* bp — the response to the client, pl — the start of the payload in the received packet */
```

The check of `hb_len` against the actual size of the received buffer **was absent**: the value was taken from the packet header and used blindly. As a result, the server copied up to 64 KB of *neighboring memory* into the response and sent it to the client. One request — up to 64 KB of secrets: keys, passwords, cookies. The vulnerability lived in the code for about two years and was found by an engineer in a matter of days.

> [!WARNING] The Lesson for Us
> Even when a check exists, it must check **the right thing**: the actual size of the buffer, not the promise of the remote side. And one more thing: in C there is no way to express "copy exactly as much as fits" such that the compiler checks it for you. In Rust, "copying with a bounds check" is not extra code, but the only possible operation on a slice.

### 2.3. Use-after-free: Memory That Went Back to the Bank

```c
char *p = malloc(64);
free(p);                 /* memory returned to the allocator */
printf("%s", p);         /* access to freed memory */
```

After `free(p)` the pointer `p` is not nulled — the hardware doesn't touch those bits. The allocator may have already handed that block to another request. Now there are three scenarios:

1. The block was not reused → we read "fresh" data, the bug manifests rarely and inconsistently;
2. The block was reused by legitimate code → we read someone else's data (an information leak);
3. The block was reused by an attacker (for example, through another network request) → **the attacker controls what the program reads as its own data**. This is the class of vulnerabilities used to execute foreign code: replacing a function pointer in a freed object.

In browsers and system services, use-after-free is one of the most frequent attack vectors. Note: the problem is not with `free` (it's needed!), but with the fact that **the pointer continues to live after deallocation**, and the language permits this.

### 2.4. Data Races: Uncertainty at the Level of Silicon

Two threads write to the same memory cell without synchronization. The intuition "the writer will win" is wrong for three reasons, all of them hardware:

1. **Store buffer.** A modern CPU doesn't write to the cache immediately: the write goes into a store buffer and is flushed asynchronously. Another core may see the old value even after the first has already "executed" the write.
2. **Cache coherence (MESI/MOESI protocols).** Each cache line has a state (Modified / Exclusive / Shared / Invalid). When writing to a line, one core must broadcast invalidation messages to the others — that's tens to hundreds of cycles. Without memory barriers, the order in which writes become visible is guaranteed by nothing.
3. **Reordering.** The processor and the compiler have the right to change the order of operations if the result is "not observable" in a single-threaded model. In a multithreaded model, "not observable" is a lie.

In the C language a data race is **undefined behavior** (UB): the standard doesn't describe what should happen, so the compiler has the right to assume it never happens and to optimize the code *on the basis of that assumption*. The result is a paradox: the better the optimizations, the stranger the bug.

> [!NOTE] Callout: Why MESI Is Called That
> Four line states: **M**odified (changed, "dirty," present only in this cache — on eviction it must be written to memory), **E**xclusive (the same as in memory, but only here — can be written without notification), **S**hared (possibly present in other caches — writing requires invalidating everyone), **I**nvalid (invalid). The transition between states is the hardware mechanism that forces one thread to "see" another's writes; the delays on these transitions are what the programmer sees as the "cost" of sloppy synchronization.

### 2.5. The Scale of the Problem: Numbers

- According to Microsoft (MSRC), about **70% of all CVEs** in their products are memory-safety errors.
- Google gave similar estimates for Chromium and for the Linux kernel code.
- Heartbleed (CVE-2014-0160, 2014), and then Spectre and Meltdown (2018), showed that the class of problems is not exhausted, but merely evolving.

The conclusion the industry draws: **the problem must be solved at the level of the language, not of checking libraries**. A library can be not called; a language cannot.

### 2.6. Why "Teaching Programmers to Be Careful" Didn't Work

C++ has existed since the mid-1980s; over that time dozens of standards, analyzers, sanitizers (AddressSanitizer, UBSan), and fuzzers have been added. The share of memory-safety vulnerabilities in large codebases has not fallen to zero — it has migrated to other layers. The reason is systemic: **a human writing thousands of lines a day cannot keep the invariants of all pointers in his head**. This is not a question of qualification; it is a question of attention bandwidth. A security engineer knows this as "the human factor is the weakest link." A language must be designed so that *safe behavior is the path of least resistance*, and dangerous behavior requires an explicit, visible, auditable action (`unsafe` in Rust is exactly such a mechanism, see Chapter 16).

**Self-check exercises.**

1. For each of the four error classes, draw (or describe in words) a diagram: who writes/reads what and in what order.
2. Why is nulling a pointer after `free` (`p = NULL`) a necessary but insufficient measure? (Hint: this treats only the temporal class, and only if all places remember to null it.)
3. Heartbleed: formulate the invariant the compiler should have checked, and think about whether it can be expressed in the C language.

<details>
<summary><strong>Solutions</strong></summary>

**1. The "who-what-when" diagrams.**
- *Spatial*: writing `dst[i]` with `i ≥ cap(dst)` → physically lands in the bytes of a neighboring object. The key is the absence of a link "buffer ↔ its size."
- *Temporal*: reading `*p` after `free(p)`. The key is that the pointer outlives the object's lifetime; the "window" between deallocation and access.
- *Aliasing*: two differently typed pointers (`int*` and `float*`) to the same bytes; writing through one invalidates reading through the other. The key is that the compiler doesn't know about the overlap.
- *Data race*: two threads, an operation in one is a write, synchronization (happens-before) is absent. The key is that at the hardware level there is no global "order" without barriers.

**2. Why `p = NULL` is not enough.**
Nulling treats only the temporal class, and only for *that* pointer. If there are other copies of the pointer to the object, they will remain dangling. Moreover, it doesn't protect against spatial (out of bounds) or aliasing. And it requires discipline: "don't forget to null it everywhere" — exactly the kind of "human factor" that the chapter criticizes. In Rust, invalidating the owner is done by the compiler, and it cannot be forgotten.

**3. The Heartbleed invariant.**
The invariant: `received ≥ 1 + 2 + hb_len` (the buffer really has `hb_len` bytes of payload). In C it can only be expressed "manually" — with a comparison before `memcpy`. The C compiler won't check this, because `pl` and `hb_len` are independent values with no link. In Rust the analogue is expressed by the type: `&[u8]` carries the length, and `copy_from_slice` will truncate/panic on a mismatch — the error becomes impossible, rather than "forgotten."

</details>

---

## Chapter 3. Three Answers of the Industry to the Memory Problem — and Rust's Choice

The industry gave three main answers to the problem from Chapter 2. Let's examine each through the prism of "what the program pays" — in time, memory, and determinism.

### 3.1. The First Answer: The Garbage Collector (Java, Go, Python, C#)

**The idea:** automatically find objects unreachable from the roots (stack, registers, global variables) and free them. The programmer doesn't think about deallocation at all → use-after-free and double `free` disappear as a class.

**How it works on the hardware.** Algorithms: reference counting (a counter per object), tracing GC (traversing reachability from the roots; Cheney's algorithm, semispace), generational collection (young objects are collected often and cheaply — most die young).

**What the program pays:**

1. **Background work.** The collector consumes CPU time in parallel or in pauses (stop-the-world). In Java servers, GC pauses are a measurable quantity in the SLA; in Go the pauses are short, but throughput drops by 10–40% under collection load.
2. **Nondeterminism of deallocation.** You don't know *when* an object will be destroyed. For systems code this is critical: a file, a socket, a mutex, a device — resources with an explicit life cycle. "Sometime later" is a poor guarantee for closing a file before deleting it.
3. **Overhead per object.** The object header (reference counter, class, mark bits) is usually 8–16 bytes on top. For a struct of one `int` this is a doubling of memory → more cache misses.
4. **It doesn't guarantee the absence of races.** GC solves temporal problems, but not aliasing and not data races. In Java there is `synchronized`/`volatile`, in Go there are channels, but safety remains the programmer's discipline, just in different packaging.

**Verdict:** for web services with logic tolerant of latency — a reasonable compromise. For systems code — drivers, a protocol stack, embedded devices, crypto libraries — no: there you need determinism and predictable latency.

### 3.2. The Second Answer: Verifiable Environments and Capability Systems (the Java Security Model, seL4, Minix)

**The idea:** don't trust the program — isolate it. Hardware virtualization, sandboxes, permissions as capabilities.

**The strong side:** it really works and became the foundation of all modern infosec (containers, virtual machines, the browser sandbox).

**The weak side for our topic:** isolation protects *the system from the program*, not *the program from itself*. A program inside a sandbox can still corrupt its own data, read someone else's key from its own memory, and send it out through a legitimate channel. Heartbleed is an example: OpenSSL worked "correctly" from the OS's point of view, but handed out secret bytes. Runtime bounds checking (as in Java) is a special case of this approach: it catches out-of-bounds, but not use-after-free and not races.

### 3.3. The Third Answer: Ownership at the Compilation Stage (Rust)

**The idea:** encode the information about the lifetime of every memory cell *in the type and in the scope*, and then force the compiler to statically check that the program doesn't violate the rules:

1. Every value has exactly one **owner** (ownership).
2. When the owner goes out of scope — the value is **deterministically freed** (like RAII in C++, but guaranteed and without exceptions).
3. A value can be **borrowed**: for the duration of the borrow it can be neither freed nor modified (if the borrow is immutable); or the borrow is mutable — and then no one else has access to the value (Chapter 7).

**What the program pays:** *nothing at runtime*. This is not a slogan, but a consequence: the rules are checked by the compiler (like types in mathematics), and the generated code is the same code that an experienced C programmer would write by hand. No reference counters by default, no tracing collection, no checks on every instruction. The price is paid once: compilation time and the cognitive load while learning (the first week of "fighting the borrow checker" is normal; it's not you or the language that are bad, you're just seeing for the first time a class of errors that used to be hidden behind runtime segfaults).

**What comes out on the other end:**

| Property | C/C++ | GC languages | Rust |
|---|---|---|---|
| Use-after-free / double-free | possible | impossible | **impossible** |
| Buffer overflow | possible (UB) | panic at runtime | panic at runtime OR proven impossible |
| Data races | UB, a rare bug | possible (discipline required) | **won't compile** |
| Deterministic deallocation | yes (but by convention) | no | **yes (by force)** |
| Runtime overhead | 0 | 10–40% CPU / pauses | **0** |
| Binary size | small | large (runtime) | small (no runtime except the libc shim) |
| Suitability for kernel/driver/embedded | yes | no | **yes** |

### 3.4. What "Zero Overhead" Actually Means

A formulation worth remembering verbatim:

> [!IMPORTANT] Zero-cost abstraction
> **You don't pay for what you didn't use.** A Rust abstraction disappears after compilation: the ownership rules generate neither instructions nor memory; generics generate separate code for each type (monomorphization); iterators inline and fuse into a loop. If you need a runtime check (an index, `unwrap`), you pay — but only where you explicitly used it or where the compiler couldn't prove safety.

Comparison with electrical engineering: zero overhead is not "an ideal conductor," but "a wire of the right gauge": the current flows without extra losses because the gauge was chosen for the task, not because the wire is thick just in case.

### 3.5. Why It Was Rust That Won in This Niche

The market already had C++ (determinism without guarantees) and GC languages (guarantees without determinism). Rust was the first to achieve **both** properties at once, leaning on ideas that are decades old: linear types (linear logic, Girard, 1987), memory regions (the Cyclone language, 2004), borrows (experiments around C++ and the Rust community's RFCs). This is not an "invention from scratch," but an engineering synthesis of proven ideas with a rigorous test in practice — first at Mozilla, then in the Linux kernel (support since 6.1), in Windows, Android, AWS.

**Self-check exercises.**

1. Why doesn't a GC language solve the Heartbleed problem? (Hint: which of the four memory errors was it?)
2. Formulate what "ownership rules are checked by the compiler" means, in language understandable to a circuit designer: what familiar thing is this an analogue of? (Option: like checking timing diagrams at the synthesis stage, rather than debugging with a finished board.)
3. Give an example of a task where deterministic deallocation is critical and GC is unacceptable (a device driver? firmware? embedded?).

<details>
<summary><strong>Solutions</strong></summary>

**1. GC and Heartbleed.**
Heartbleed is a *spatial* error (the server copied more bytes than arrived in the buffer), not a temporal one. GC manages object lifetimes and doesn't track buffer bounds. A garbage collector wouldn't have prevented `memcpy` from reading neighboring memory: it is still "alive" from GC's point of view — it's just another object in the heap. Bounds are guarded by checks (which OpenSSL didn't have), not by automatic deallocation.

**2. The analogue of ownership for a circuit designer.**
The closest thing is **static timing analysis (timing/STA) at the synthesis stage**: the tool mathematically checks that all paths meet the clock (setup/hold), before fabrication. If the check fails, the circuit is not sent to production. Similarly, the borrow checker, before the binary is built, proves that the "paths" of pointer lifetimes don't violate the invariants. Rust compilation is your STA for memory.

**3. Where determinism is critical.**
For example, a device driver or an interrupt handler: a DMA buffer must be freed strictly before it is handed to the hardware; "sometime later" from GC is unacceptable — the hardware will read garbage. Or a crypto module: a key in memory must be wiped (`zeroize`) immediately after use, not "when the collector gets around to it." Or an RTOS/embedded: predictable response time matters more than average throughput.

</details>

---

## Part I Synthesis. Statement of the Problem: What Guarantees a Language Is Obliged to Give

Let's pause and gather what has already been established. We haven't written a single line of Rust yet — but we have already derived the **requirements** the language is obliged to satisfy. From here on this will turn into concrete rules.

**What we've learned.**

- **The machine checks almost nothing.** The processor is an automaton over bytes; the MMU protects processes from each other, but not a program from itself. Correctness of memory handling is entirely a matter of software.
- **There are exactly four classes of memory errors:** spatial (out of bounds), temporal (use-after-free), aliasing, and data races. Each is a source of vulnerabilities, not a "minor bug."
- **The C security model doesn't work at scale.** C/C++ leave correctness to the programmer's discipline; human attention is an exhaustible resource, and the share of memory-safety vulnerabilities isn't falling.
- **Every known answer has a price.** GC removes temporal errors, but not spatial/aliasing ones, and gives no determinism. Isolation protects the system from the program, but not the program from itself. Runtime checks treat one class and cost in the hot path.

**The principle that follows from this (axis 0 of the model).**

> [!IMPORTANT] Axis 0. The Language Must Guarantee Memory Correctness *Statically*
> Reliability must not depend on discipline (it can't be guaranteed) and must not cost at runtime (otherwise it can't be used in systems code). Therefore the check must happen **at the compilation stage** and cover **all four** classes of errors.

**What this principle forces on the language** — that is, what questions it must be able to express in types:

| The question that needs a static answer | The future Rust tool | Where it's covered |
|---|---|---|
| Who is responsible for the resource and frees it? | **ownership** | Part II, Chapter 6 |
| Who accesses the data and how (read/write)? | **borrowing** | Part II, Chapter 7 |
| How long is the access valid? | **lifetimes** | Part II, Chapter 7 |
| How not to lose the proof while generalizing over types? | **traits and generics** | Part III, Chapter 11 |
| How does all of this survive multithreading? | **`Send`/`Sync`** | Part IV, Chapter 14 |

**Updating the model.** Axis 0 has appeared — the *goal* (a static guarantee of all four classes). The five rules from the preface are the concrete ways to achieve it; we now fill them with content. For the moment the model looks like this: *"the language must prove safety before running; for this to become possible, it needs the notions of ownership, borrowing, lifetime, generalization, and thread divisibility."* What lies behind each of these words and why it is designed the way it is — the next two parts.

---

# Part II. The Core of the Language Through the Lens of Hardware

## Chapter 4. Variables and Types: How Data Is Represented in Memory

### 4.1. What a Type Really Is

In C, a type is the compiler's convention about **how many bytes the data occupies and how to interpret them**. Nothing more. In Rust, a type is also a **behavioral contract**: what you can do with a value, what happens on overflow, whether it can be copied bit for bit, whether it can be sent between threads.

The basic scalar types and their memory representation (you already know this from electronics — here it is merely formalized):

| Type | Size | Representation | Range / features |
|---|---|---|---|
| `i8` / `u8` | 1 byte | two's complement / unsigned | −128..127 / 0..255 |
| `i16`/`u16`, `i32`/`u32`, `i64`/`u64` | 2/4/8 bytes | the same | byte order depends on the platform (x86 is little-endian) |
| `isize`/`usize` | pointer size | address/index | on x86-64 = 64 bits |
| `f32`/`f64` | 4/8 bytes | IEEE 754 | sign + mantissa + exponent |
| `bool` | 1 byte | 0 or 1 | **not** "any nonzero": in safe code other values are unreachable; violating this (for example, through a raw pointer) is UB, and the compiler relies on the invariant |
| `char` | 4 bytes | Unicode scalar value | not an ASCII byte! |

> [!NOTE] Why `bool` is not an "integer 0/1" but a separate type
> In C, `_Bool`/`int` permits any nonzero value and implicitly converts it to `1`. In Rust, `bool` is strictly limited to two values. This opens up **niche optimization** (Chapter 9): if a type has a "hole" in its set of valid values, the compiler places an enum variant tag there for free. That is exactly why `Option<bool>` occupies 1 byte rather than 2.

### 4.2. Why Rust Has Two Kinds of Signed Integers and Why Unsigned Ones Are Needed

You know that integers are stored in two's complement: invert the bits, then add 1. An unsigned type is the same hardware, but interpreted "modulo 2ⁿ". The key fact that distinguishes Rust from C:

> [!IMPORTANT] Overflow is defined
> **Unsigned integer overflow in Rust is defined: it is arithmetic modulo 2ⁿ.** `255u8 + 1` yields `0`, and the compiler is *not* allowed to treat this as undefined behavior.

Why this matters specifically to you, as someone from infosec and mathematics:

1. **Cryptography lives in the ring ℤ/2ⁿ.** All hash functions, block ciphers, and ARX schemes (ChaCha20, BLAKE2) define addition modulo 2³²/2⁶⁴. In Rust, `u32 + u32` is exactly that ring, with no caveats about UB. In C, unsigned overflow is also modulo (the standard explicitly permits it), but *signed* overflow is UB, and compilers exploit this: if in C you write `if (x + 1 < x)` for a signed `x`, LLVM is allowed to decide that overflow is impossible and **throw out the entire check**. This is not theory: real optimizations that break code.
2. **In Rust, signed overflow is deterministic:** in a debug build it is a panic (immediately, with an exact location), in release it is wrapping modulo 2ⁿ (or a panic, if `overflow-checks` is explicitly enabled). Neither variant is UB: the compiler gets no license to "fantasize" about the unreachable.
3. **Explicit separation of intent.** `wrapping_add`, `checked_add`, `saturating_add`, `overflowing_add` are four different operations with four different semantics and different costs in hardware (ordinary addition is 1 cycle; `checked` is addition + carry flag + branch; `saturating` is several instructions). In C, all of this is emulated by hand and inconsistently.

> [!TIP] Practical rule
> By default, choose signed types (`i32`, `i64`); use unsigned only when the math really is modular (crypto, hashes, bit fields) or for indices (`usize`). Mixing signedness in Rust is forbidden by the compiler without an explicit cast — this is protection against the classic trap `if (i < size)`, where `i = -1` and `size` is unsigned: in C, `-1` turns into a huge number and the check passes.

### 4.3. Floating-Point Numbers: Why `==` Between Them Is a Mathematical Error

`f64` is not the real numbers but a finite subset of ℚ with IEEE 754 rounding. The consequences you need to absorb:

- `0.1 + 0.2 != 0.3` — because 0.1 and 0.2 are not exactly representable in binary at all (just as 1/3 is not representable in decimal). The addition produces a result rounded to the nearest `f64`, and it does not equal the nearest `f64` to 0.3.
- A comparison for equality must be a comparison with a tolerance: `(a - b).abs() < eps`.
- NaN is not even equal to itself: `NaN != NaN` — that is how the standard defines it. Any code of the form `if x == x` in Rust must be read as "a check that x is not NaN".

> [!CAUTION] Money is not stored in float types
> This is not style, it is correctness: sums of money must be exact. The idiomatic solution is an integer number of cents (for example, `i64`) or a fixed-point type. Rust has no built-in "money" type, but the discipline is trivial, and a rounding error in a financial system is already an incident.

### 4.4. `let` and Immutability by Default: Why This Is Not Didacticism

```rust
let x = 5;        // immutable binding
let mut y = 5;    // mutable
y = 6;            // ok
x = 6;            // compile error
```

At first glance this looks pedantic. There are three real reasons:

1. **Optimizations.** An immutable value can be kept in a register and not re-read from memory. As soon as a variable "might change somewhere else" (and the compiler does not always know where), it is forced to account for aliases and repeated loads — this hinders vectorization and instruction reordering. Immutability by default = permission for the optimizer to work at full strength.
2. **Locality of reasoning.** In a 200-line function with 30 mutable variables, maintaining invariants is a nightmare. An immutable binding is a local axiom: "this value will not change again, you may assume anything about it". Mathematically: a function with immutability parameters is closer to pure, and pure functions parallelize and test trivially.
3. **Safety in multithreading.** The types `Cell<T>`/`RefCell<T>` (Chapter 13) provide interior mutability where it is needed, but *explicitly*. Mutability by default + sharing between threads = races; Rust, however, makes "mutable" visible via the `mut` marker.

**Shadowing** — `let x = x + 1;` creates a new binding under the same name. This is not mutation: the old binding is dead, and the new one may have a *different type* (for example, `let s = "5"; let s: u32 = s.parse().unwrap();`). It is useful for checked conversions: the name stays clear, while the type changes to a stricter one.

> [!NOTE] Three shades of "change a value"
> Do not confuse: (1) `let mut x` — a mutable binding; (2) shadowing `let x = ...` — a new binding; (3) interior mutability through `Cell`/`RefCell`/`Mutex` — mutation through a cell that is immutable on the outside. These are three different mechanisms with different costs and different guarantees; the book will cover all three (Chapters 4, 13, 14).

### 4.5. Fixed-Size Arrays: Why `[T; N]` Is Not an "Object"

```rust
let a = [0u8; 32];        // an array of 32 zero bytes
let b: [i32; 4] = [1, 2, 3, 4];
```

`[T; N]` is **neither a heap allocation nor an object with a header**. It is N elements of T lying contiguously, as in C. The size `N` is known at compile time, so:

- the array can lie entirely on the stack (allocation = shifting the stack pointer);
- indexing `a[i]` is computing the address `base + i * size_of(T)` and checking `i < N`, where `N` is a constant, so the compiler often proves that no out-of-bounds access occurs and discards the check (see Chapter 12);
- no auxiliary fields, no allocators.

This is the type for data of *known size*: a cipher key, a vector for SIMD operations, a packet header. If the size is dynamic, you need `Vec<T>` (Chapter 8), which pays for dynamism with a `{ptr, len, cap}` header on the stack and a buffer on the heap.

### 4.6. Why Rust Has No "Implicit Type Coercion"

In C, `int` silently turns into `long`, signed into unsigned, and so on. Every such line is a potential data loss or a change of semantics (see 4.2 about `-1 < size`). In Rust, every conversion is an explicit `as` cast or a method (`try_into()` with error handling). The cost: a couple of extra characters of code. The benefit: **no conversion happens without your knowledge**, and the compiler will show you every place where you did not notice it yourself.

### Why This Way and Not Otherwise (Chapter Summary)

| Rust construct | The real reason |
|---|---|
| Two signed kinds + unsigned with defined overflow | crypto lives in ℤ/2ⁿ; UB overflow breaks LLVM optimizations |
| Immutability by default | optimizations + locality of reasoning + concurrency safety |
| No implicit coercions | every conversion is a visible engineering decision |
| `bool` strictly 0/1 | the compiler can rely on the invariant (niche optimizations, see Chapter 9) |
| `[T; N]` without a header | the size is known to the compiler → stack, constant bounds checking |

**Exercises.**

1. What will `200u8.wrapping_mul(2u8)` return? And `200u8 * 2` in a debug build? And in release without `overflow-checks`?
2. Is it true that `i32::MAX as f64 + 1.0 == i32::MAX as f64`? Answer and justify it. Then give a correct example where adding `1.0` to an `f64` **does not change** the value, and explain it in terms of the mantissa.
3. Write a function that doubles an account balance in cents (`u64`) and returns `Option<u64>` in case of overflow. Justify the choice of method (`checked_mul` vs `wrapping_mul`).

<details>
<summary><strong>Solutions</strong></summary>

**1. `u8` overflow.**
- `200u8.wrapping_mul(2u8)` = `400 mod 256` = `144`. `wrapping_*` always wraps modulo, deterministically.
- `200u8 * 2` in a **debug** build — panic `attempt to multiply with overflow` (`overflow-checks` are enabled).
- In **release** without `overflow-checks` — `144` (wrapping modulo 2⁸), like `wrapping_mul`.
The point: the same operator behaves differently in different profiles — but in both cases it is *defined*, it is not UB. That is exactly why "it panics in debug but not in release" is an expected, documented property, not a compiler bug.

**2. Loss of precision in `f64`.**
First let us check the premise: `i32::MAX` = 2,147,483,647 ≈ 2³¹, and `f64` stores 53 bits of mantissa, i.e. all integers up to 2⁵³ are representable **exactly**. Since 2³¹ + 1 ≪ 2⁵³, the value `i32::MAX as f64 + 1.0` differs from `i32::MAX as f64` — the statement in the problem is **false**. (This is precisely the point of the exercise: not every plausible claim about floating point is true — it must be verified.)

A correct example of "added one, but the value did not change" starts at the precision boundary — at 2⁵³:

```rust
assert_eq!(9_007_199_254_740_992.0_f64 + 1.0, 9_007_199_254_740_992.0_f64); // 2⁵³ + 1 -> rounds back down
```

The reason: in the neighborhood of 2⁵³ the `f64` grid step is 2 (adjacent representable numbers are 2 apart, because a 52-bit mantissa with an exponent of 2⁵³ gives a resolution of 2^(53−52) = 2). The number 2⁵³ + 1 lies exactly between two representable values and rounds to the even one — to 2⁵³. Conclusion: `f64` is not ℤ and not even "almost ℤ": as the magnitude grows, precision drops, and the danger zone begins long before overflow. This is exactly the class of errors that makes money and identifiers stored as integers.

**3. Doubling a balance with a check.**

```rust
fn double_balance(cents: u64) -> Option<u64> {
    cents.checked_mul(2)          // None on overflow, Some(2*cents) otherwise
}
```

Justification for the choice: a balance is *data*, not a modulo counter. A silent carry (as with `wrapping_mul`) here is a financial error leading to a "suddenly small" balance. `checked_mul` turns overflow into the value `Option::None`, which the caller is obliged to handle — the compiler will not let you forget. `saturating_mul` is also an option (saturating at `u64::MAX`), but it masks the error, whereas `None` explicitly signals that the operation is impossible.

</details>

---

## Chapter 5. Functions: Stack Frames, Calling Conventions, Zero Cost

### 5.1. What Happens on a Function Call at the Hardware Level

You know the architecture and will quickly reconstruct the picture. A function call (the System V AMD64 ABI, adopted on Linux/macOS):

1. Arguments are placed in registers: `rdi`, `rsi`, `rdx`, `rcx`, `r8`, `r9` (for integers/pointers); floating-point — in `xmm0..xmm7`. If there are more arguments, the remainder is placed on the stack.
2. The `call` instruction pushes the return address onto the stack and jumps to the function's label.
3. The function reserves a **stack frame**: shifting `rsp` by the size of the local variables + saved registers it wants to use (`push rbx`, etc.).
4. The body of the function executes.
5. The return value goes in `rax` (or a pair of registers for 128-bit values).
6. `ret` — popping the return address off the stack, jumping back.

All of this is **zero overhead relative to "hand-written" code**: the compiler adds no runtime wrappers, no reflection, no per-call metadata. A function call in Rust costs the same as in C: a few cycles + an instruction-cache miss if the function is large.

### 5.2. Syntax: Why a Function Body Is an Expression

```rust
fn square(x: i64) -> i64 {
    x * x          // no semicolon — this is the RETURN value
}

fn main() {
    let n = square(5);   // 25
}
```

The absence of `return` in the body and the semicolon as a "statement vs expression" separator is not a whim. The reason: **a function in Rust is a full-fledged expression, an algebraic object**. Consequences:

- blocks `{}` are also expressions: `let y = if cond { 1 } else { 2 };` — the branches return values;
- functions can be passed as values (`fn(i64) -> i64` is a function type), stored in structs, returned from functions;
- this lets the compiler see the whole program as a tree of expressions and inline everything it can (see 5.4).

Comparison with mathematics: `f(x) = x²` is an expression, not a sequence of commands. A Rust function is closer to this than to a "procedure with a side effect". In practice this means less boilerplate and more composition.

> [!WARNING] The `;` trap — the most common beginner mistake
> A semicolon *discards* the value and turns the expression into a statement returning `()`. The code `fn f() -> i32 { x + 1; }` will not compile: the type of the body is `()`, not `i32`. Remove the `;` — and everything works. The compiler will prompt you: `expected i32, found ()`.

### 5.3. Argument and Return Types: Why Everything Is Explicit

```rust
fn process(data: &str, limit: usize) -> Result<Vec<u8>, std::io::Error> { /* ... */ }
```

Every type is visible in the signature. This is not "strictness for strictness's sake":

1. **The signature = the contract.** The signature shows: whether the function takes data by value or by reference (this affects the cost of passing and ownership), whether it can fail (`Result`/`panic!`), and what it returns. In C, the signature `void process(char*)` says nothing about who owns the buffer and who frees it — a classic source of leaks and double `free`s.
2. **The compiler checks compatibility at compile time.** The error "expected `&str`, found `String`" shows the exact location and type. In C, incompatible pointers silently slip through until a segfault at runtime.
3. **The size of the return affects the ABI.** A function returning `Vec<u8>` (24 bytes: ptr+len+cap) cannot return it in a single register — the compiler passes a hidden pointer to the return buffer (the sret ABI, "struct return"). This is visible in the assembly and affects performance; the language makes this fact part of the types, not a surprise.

### 5.4. Inlining: Why a "Function Call" Often Disappears

For small functions, the compiler inserts the body directly at the call site (inline). The criteria: size, call frequency, the `#[inline]` attribute. What this gives:

- no prologue/epilogue of a stack frame;
- arguments stay in registers, constants are folded;
- the optimizer sees *the whole* context and can hoist common subexpressions, unroll loops, and vectorize.

That is exactly why in Rust "small functions + inlining" is the standard path to performance, rather than "one giant loop". In languages without inlining (or with an ABI prohibition on it), this is impossible. Note: inlining is a *right* of the compiler, not a guarantee of the language; the `#[inline]` flag is merely a hint that LLVM may ignore if it decides there is no gain.

### 5.5. `!` — the "Never" Type: Why Emptiness Is Also a Type

A function that always panics or exits the program (`fn abort() -> !`) has the return type `!` — the **bottom type** in type theory, the analogue of "false" in logic: anything follows from it. The practical meaning: **the compiler knows that the code after a call to a `!`-function is unreachable** and can discard it. This lets you write expressive code without "dead" branches:

```rust
fn parse(s: &str) -> i32 {
    match s.parse::<i32>() {
        Ok(n) => n,
        Err(_) => panic!("not a number"),   // this call has type !
    }
}
// match is an expression; the Err branch does not return i32,
// but its type ! is compatible with any type, so the whole match yields i32
```

### Why This Way and Not Otherwise (Chapter Summary)

| Construct | The real reason |
|---|---|
| Body = expression, `return` optional | the function as an algebraic object; inlining and composition |
| Explicit types in the signature | the ownership/cost contract is visible without reading the body |
| Inlining by default for small fns | the cost of a call → the cost of inserted code |
| `!` as a type | unreachable code is part of the types, not a guess by the optimizer |

**Exercises.**

1. Write a function `sum_to(n: u64) -> u64` that returns the sum 1..=n. Compare the recursive and iterative versions: where are the stack frames, and where is the risk of a stack overflow at n = 10⁶?
2. Why can a function taking `&[u8]` work with an array, a vector, and a string at the same time? (Hint: a slice is a "fat" ptr+len pointer, Chapter 7.)
3. What happens when you call a function with more than 6 register arguments? Reconstruct the order per the ABI.

<details>
<summary><strong>Solutions</strong></summary>

**1. Recursion vs iteration.**

```rust
// Iterative: O(1) memory, one frame
fn sum_to_iter(n: u64) -> u64 {
    (1..=n).sum()          // or a for loop
}

// Tail-recursive — Rust does NOT optimize it into a loop automatically
fn sum_to_rec(n: u64) -> u64 {
    if n == 0 { 0 } else { n + sum_to_rec(n - 1) }
}
```

Each recursive call creates a stack frame (~32–48 bytes: return address, argument, saved registers). At n = 10⁶ this is tens of megabytes — a **stack overflow** long before `n`. The iterative version keeps a single frame. An important conclusion: Rust does **not** do automatic tail-call optimization (TCO) for ordinary functions — you cannot rely on it, write a loop. This is a deliberate choice: guaranteed TCO complicates debugging and destructor handling.

**2. `&[u8]` as a common interface.**
A slice is a "fat" pointer `{ptr, len}`. An array `[u8; N]`, a `Vec<u8>`, and a `&str` (via `.as_bytes()`) can all "lend" their buffer as `&[u8]` (via `Deref`/`as_ref`). The function `fn f(data: &[u8])` neither knows nor wants to know who owns the memory — it only needs a contiguous chunk of bytes with a length. This is polymorphism "by data representation", not by type: zero allocations, zero copies.

**3. More than 6 integer arguments.**
The first six (integers/pointers) go into `rdi, rsi, rdx, rcx, r8, r9`; floating-point ones go into `xmm0..xmm7` (independently). All remaining arguments are placed on the stack in right-to-left order (for SysV — after evaluation), and the callee reads them from memory. Hence the practical conclusion: a function with a dozen scalar arguments loses some speed to stack accesses; passing a struct by reference is sometimes *faster* than "unpacking" fields into arguments.

</details>

---

## Chapter 6. Ownership: Deterministic Deallocation Without a Garbage Collector

This is the central chapter of the book. Here is born what distinguishes Rust from every other language.

### 6.1. The Ownership Model: Three Rules

1. Every value has exactly one **owner**.
2. The owner can transfer ownership to another value (**move**).
3. When the owner leaves its scope — the value is **deallocated automatically** (the `drop` destructor is called).

Example:

```rust
{
    let v = vec![1, 2, 3];   // v is the owner of the heap buffer
    println!("{:?}", v);      // use is allowed while v is alive
}                            // <-- scope ends here:
                             //     the buffer is deallocated DETERMINISTICALLY
// v no longer exists; any access is a compile error
```

Note: there is no "garbage collector" that will later delete `v` somehow. Deallocation happens **at the moment the block is exited**, to the line. This is the RAII (Resource Acquisition Is Initialization) property familiar from C++, but in Rust it is *mandatory*: you cannot forget to free, because freeing is not an action of the programmer but a consequence of scope.

### 6.2. Move Semantics: Why Assignment "Takes" Rather Than Copies

```rust
let s1 = String::from("hello");
let s2 = s1;              // MOVE: ownership has moved to s2
println!("{}", s1);       // COMPILE ERROR: s1 is no longer the owner
```

What happens at the memory level? `String` is a struct `{ptr: *mut u8, len: usize, cap: usize}` (Chapter 8). The assignment `s2 = s1` **copies these 24 bytes** (three words) into a new stack frame and *invalidates* the old binding. The heap buffer is NOT copied — no copy is needed, there is only one. This is not an "expensive operation": the cost is a few cycles to copy the header, as in C++ with a move constructor.

Why does the language forbid using `s1` after the move? Because otherwise you would get a **double owner**: two names, one of which could call `drop` too early while the other accesses freed memory. This is exactly the class of use-after-free / double-free from Chapter 2 that Rust closes *at compile time*, without a single runtime check.

Comparison with C++: there, move also exists, but is *not mandatory* — you can copy, you can use after move (if the type allows it), and correctness remains on the programmer's conscience. In Rust, move is the only default semantics for owned types, and "use after transfer" is statically impossible.

> [!NOTE] "Invalidates the binding" does not mean "wipes the memory"
> After a move, the bytes on the stack physically do not go anywhere — the compiler simply forbids accessing them by the old name. At the machine-code level there are often no operations at all: the same registers/cells are reused under the new name. The Rust compiler does not "zero out" the stack — it merely tracks ownership statically.

### 6.3. Copyable Types: When Move Is Not Needed

For types that are *simple values* (integers, floats, `bool`, `char`, tuples of copyable types, fixed-size arrays of copyable types), Rust automatically makes a bitwise copy on assignment — this is the `Copy` trait:

```rust
let x = 5;
let y = x;      // bitwise copy; x remains valid
println!("{}", x);  // ok
```

Why is move neither needed nor dangerous here? Because for `i32` there is no resource: there is nothing that needs to be "freed" — the value lies in a stack/register, and it can be copied as many times as you like. Introducing move semantics for scalars would only freeze the language. The `Copy` criterion: **a type owns nothing that needs to be deallocated** (no heap, no destructor). `String`, `Vec`, and smart pointers are not `Copy`; "copying" them would be double ownership.

The explicit separation of `Copy` vs non-`Copy` is not syntax but a **classification by cost and semantics**: copyable = values (as in mathematics), non-copyable = resources (as with files in an OS: a file has a descriptor, and a "copy" of a descriptor is either a duplicate of an open file or an invalid operation).

### 6.4. Functions and Ownership: Passing as a Contract

```rust
fn takes_ownership(s: String) { /* ... */ }  // takes ownership
fn borrows(s: &String)        { /* ... */ }  // only reads (Chapter 7)

let s = String::from("hi");
takes_ownership(s);
// s is dead here — ownership went into the function and was freed when it returned
```

A function signature now **documents the ownership contract**: if the parameter is `String`, the function takes the data for itself (and may keep it further); if it is `&String`, it only looks. In C, `void f(char*)` does not distinguish "I will take it and free it" from "I will look and give it back". This is one of the places where Rust eliminates an entire class of leaks and premature frees *structurally*, rather than by discipline.

### 6.5. Why Not Reference Counting by Default (Comparison with C++ `shared_ptr` / Java)

One could have made automatic refcounting: each assignment increments a counter, each destruction decrements it, and at zero it frees. This solves the ownership problem *at runtime*. Why Rust rejected this as default behavior:

1. **The cost of atomic operations.** Cross-thread refcounting requires an atomic increment/decrement: an instruction like `lock xadd` — it takes exclusive ownership of a cache line, costs 20–100+ cycles, and creates "ping-pong" between cores (the line with the counter alternates between caches). In a hot loop this is a disaster.
2. **Non-determinism of deallocation.** An object is freed when the counter reaches zero — and that might be "sometime", depending on where else a reference remains. For systems code (Chapter 3) this is unacceptable.
3. **Reference cycles.** `A -> B -> A` — the counters never reach zero, a leak. A separate mechanism is needed (weak references `Weak`), yet another complication.

Rust chooses **zero cost by default** and offers refcounting (`Rc<T>`, `Arc<T>`) as a *conscious choice* where it is needed (Chapter 13). This is the same philosophy as with iterators: the abstraction exists, but you pay only if you use it.

### 6.6. Scope as a Safety Tool

Note a subtlety: Rust uses **lexical scope**, not "when the last reference died" (as a GC does). This means deallocation is predictable from the code: read a function — you know when each resource will die. For an infosec engineer this is huge: **the lifetime of a secret (a key, a password) can be bounded by a block**, and the compiler guarantees that after the block the key is physically freed (and better yet — `zeroize`, wiping memory, Chapter 13). In languages with a GC, the lifetime of a secret is determined by the collector, which may keep a copy on the heap for seconds more.

### Why This Way and Not Otherwise (Chapter Summary)

| Rust decision | Alternative | Why this was chosen |
|---|---|---|
| Move by default | copying | copying = double ownership = double-free |
| Deallocation by scope | GC / refcount | determinism, zero cost, predictable lifetime of secrets |
| `Copy` for scalars | move for everything | scalars have no resource; move would only freeze the language |
| Refcount as an option | refcount by default | atomic operations are expensive; reference cycles; non-determinism |

**Exercises.**

1. What will the program print and why: `let v = vec![1,2,3]; let w = v; println!("{:?}", v);`? How would you rewrite it to print both?
2. Draw the stack frame and the heap for a `String` after `let s2 = s1;`. How many bytes were copied, and how many remained on the heap?
3. Why are `fn f(s: String)` and `fn g(s: &String)` not "two ways to pass a string" but two different contracts? Give an example where the choice breaks the program.

<details>
<summary><strong>Solutions</strong></summary>

**1. Move and printing.**
The program **will not compile**: after `let w = v;` ownership of the buffer has moved to `w`, and `v` is dead as far as the compiler is concerned. The error: `borrow of moved value: v`. To print both, there are three paths: (a) `let w = v.clone();` — make a real copy of the heap; (b) print before the move: `println!("{:?}", v); let w = v;`; (c) borrow: `let w = &v;` — then `w` is merely a reference and `v` is alive.

**2. Memory after the move.**

```
Stack:                          Heap:
s1 (dead)   ┌──────────┐
s2 ─────────│ ptr  ────┼──────▶ ┌───┬───┬───┬───┬───┬───┐
            │ len: 5   │        │ h │ e │ l │ l │ o │   │  ("hello")
            │ cap: 5   │        └───┴───┴───┴───┴───┴───┘
            └──────────┘
```

Copied during the move: **24 bytes of the header** (ptr+len+cap). On the heap **5 bytes** remained — the very same buffer, not copied. Total: O(1) instead of O(n) for transferring ownership.

**3. Two contracts.**
`fn f(s: String)` takes ownership: the caller loses access to the string, and the function may modify/keep/free it. `fn g(s: &String)` only borrows: the caller retains ownership and continues to use the string after the call. An example where the choice breaks the program: if `f` is called in a loop, each iteration moves the string — after the first call it cannot be used. Conversely: if `g` needs a long-lived copy (to store the string in a struct), `&String` will not do — you need to take ownership or clone. The right contract saves both allocations and bugs.

</details>

---

## Chapter 7. Borrowing: Alias Analysis at Compile Time

### 7.1. The Idea: A Reference as a "Window" with Rules

If ownership answers the question "who frees", then borrowing answers the question "who can read/write and when". The syntax:

```rust
let s = String::from("hello");
let r1 = &s;        // immutable reference (a read borrow)
let r2 = &s;        // another read one — allowed
// let r3 = &mut s; // ERROR: cannot have &mut while any & exists

fn count(s: &String) -> usize { s.len() }   // the function only reads
```

Two rules that must be accepted as axioms:

> [!IMPORTANT] The two borrowing rules
> **Rule 1.** At any point in time, either *one* mutable reference `&mut T`, or *any number* of immutable `&T`. Never both at once.
>
> **Rule 2.** A reference cannot outlive the value it refers to (the lifetime of the borrow ≤ the lifetime of the owner).

This is not "restrictions for restrictions' sake". It is a **precise reflection of what is needed for safety and optimizations**, decomposed into two invariants checkable by the compiler.

### 7.2. Why Rule 1 Is Not Paranoia but the Basis of Optimizations

The rule "one writer OR many readers" is exactly the condition under which the compiler can assume: *if I have `&mut T`, then no one else reads or writes this memory*. What this gives at the hardware level:

1. **Vectorization.** If the compiler is sure that a `&mut slice` does not alias other pointers, it can generate SIMD code (AVX2/AVX-512) processing 8–16 elements per iteration, without checks for "what if someone changed it in the middle". In C, this requires the `restrict` keyword — and even that is not always honored.
2. **No reloads.** A value in `&mut` can be kept in a register: no one will change it behind your back. In C, with aliases, the compiler is obliged to re-read memory after every possible change — extra loads from cache/RAM.
3. **No races at the single-thread level.** Even without threads, Rule 1 forbids "reading during a write" — which is already UB in C (see Chapter 2.4 on the store buffer and reordering).

In other words: the borrowing rule is **static alias analysis** — the very thing that in C has to be done heuristically (or through `restrict`), while in Rust it is *built into the semantics of types* and checked in an O(n) pass.

### 7.3. Why Rule 2 Cures Dangling Pointers for Free

```rust
let r = {
    let v = vec![1, 2, 3];
    &v[0]            // a reference to an element inside v
};                  // v is destroyed here — r "dangles" in the air
println!("{}", r);  // COMPILE ERROR: r cannot outlive v
```

In C, the analogous code would compile and return a pointer to freed memory — a classic use-after-free (Chapter 2.3). Rust, however, *statically* computes that the lifetime of `v` ends earlier than the use of `r` and refuses to compile. **No runtime check is needed**: the compiler knows the scopes lexically and can verify "the reference does not outlive the owner" in linear time. This is precisely the "theorem at compile time": if the code compiled, there are no dangling pointers in it.

### 7.4. The Slice: A "Fat" Pointer That Makes Indexing Safe

```rust
let v = vec![10, 20, 30, 40];
let s: &[i32] = &v[1..3];   // a slice: refers to elements [1,2]
println!("{:?}", s);         // [20, 30]
```

The slice `&[T]` is a **fat pointer**: a pointer to the start + a length. Unlike a C string (which is just a pointer to the first byte and relies on a null terminator), a slice carries the length *within itself*. What this gives:

1. **Indexing `s[i]` is checked against `len`** — and only once per operation, yet the compiler can prove the absence of out-of-bounds access in loops (Chapter 12) and discard the check.
2. **One type for many containers.** The function `fn first(slice: &[i32])` accepts an array `[i32; N]`, a vector `Vec<i32>`, a slice of a slice — everything is coerced to `&[i32]`. This is polymorphism over the container without template code.
3. **Safe pointer arithmetic.** In C, `ptr + i` is address arithmetic without checks; in Rust, going out of the slice = a panic (or it is proven impossible).

> [!NOTE] Where the word "fat" came from
> An ordinary pointer (`&T`, `*const T`) is one machine word. A slice (`&[T]`) and `&dyn Trait` are **two** words (a pointer to the data + metadata: the length or the vtable). Hence "fat pointer". This is exactly two registers when passing to a function — the cost of metadata that you pay for safety and polymorphism.

Strings work analogously: `&str` is a "fat" pointer to UTF-8 bytes plus a length. That is exactly why `&str` cannot be indexed as `s[0]` (a byte boundary may split a UTF-8 character) — Chapter 8 covers this.

### 7.5. The Borrow Checker ≈ a Proof, Not a Check

It is important to understand the nature of the error "cannot borrow `x` as mutable...". It is not a runtime exception and not a "code analyzer that is sometimes wrong". The borrow checker is a **feasibility check of a system of constraints on scopes and aliases**, analogous to type checking in mathematics: if all constraints are satisfiable — the program is safe; if not — the compiler shows a counterexample (the place where the rule is violated). Borrow-checker errors *always* point to a real violation of an invariant, not to a "compiler quirk". This fundamentally distinguishes Rust from languages where the analyzer is heuristic.

> [!TIP] How to read borrow-checker errors
> Almost always the message has two hints: *what* is already borrowed (`first borrow ... here`) and *why* the new borrow violates it. Read it not as "the compiler forbade it" but as "which invariant is violated": usually it is Rule 1 (a `&`/`&mut` conflict) or Rule 2 (a reference lives longer than the owner), and sometimes it is just a `&mut` scope that is too wide and can be narrowed.

### Why This Way and Not Otherwise (Chapter Summary)

| Rule | What it closes | Runtime cost |
|---|---|---|
| `&mut` XOR `&` | corruption through aliases, single-thread races, enables vectorization | 0 |
| Reference ≤ owner's lifetime | dangling pointers / use-after-free | 0 |
| Slice = ptr + len | out-of-bounds (a check or a proof) | 1 comparison per index, often eliminated |

**Exercises.**

1. Why is `let r = &mut s; let q = &s;` an error, while `let q = &s; let r = &mut s;` (after `q` is no longer used) is not? State it in terms of scopes.
2. Write a function `reverse(slice: &mut [i32])` that reverses the order in place. Why is the parameter exactly `&mut [i32]` and not `Vec<i32>` or `&[i32]`?
3. Explain how Rule 1 lets LLVM generate an AVX loop for the sum of elements of a `&mut [f32]`, while in C without `restrict` this cannot be guaranteed.

<details>
<summary><strong>Solutions</strong></summary>

**1. Order of borrows.**
The borrow checker analyzes the *lifetime intervals* of borrows (NLL — non-lexical lifetimes; since 2018 a borrow's lifetime can end before the end of the block if the reference is no longer used). In the first variant, `r` (mutable) is used later than `q` (shared), so their intervals overlap → a conflict. In the second variant, `q` is not used after the line that creates `r`, so its interval has ended → no conflict. The key point: what matters is the *last use* of a reference, not the end of the block.

**2. `reverse` in place.**

```rust
fn reverse(slice: &mut [i32]) {
    let n = slice.len();
    for i in 0..n / 2 {
        slice.swap(i, n - 1 - i);
    }
}
```

The parameter is `&mut [i32]` because: (a) we need to **modify** elements in place — so `&mut`, not `&`; (b) we work with **any contiguous buffer** (`Vec`, array, sub-slice), not only `Vec<i32>` — so a slice, not `Vec`. Passing `Vec<i32>` by value would take ownership (a bad contract for an "in place" operation); `&[i32]` would not allow modification. An exact expression of intent = the minimal rights needed, and this also gives zero cost.

**3. Vectorization and aliases.**
For `&mut [f32]` the compiler knows: while this reference is alive, there are no other references to the same buffer (Rule 1). So the loads and stores in the loop cannot "interfere" with each other, and LLVM freely generates SIMD. In C, the signature `void f(float *p, int n)` does not exclude the possibility that `p` overlaps other memory visible in the loop; without `restrict` the compiler is obliged to be conservative, and the scalar code stays scalar. `restrict` is a promise that C does not check: lie, and you get UB. In Rust, the same promise is verified by the types.

</details>

---

## Part II Synthesis. The Core of the Model: Ownership + Borrowing + Lifetimes

This is the most important stop of the book: here the model takes on flesh. We have examined three concepts — and now it is clear that together they form a **closed core** from which safety follows.

**Rules 1–3 in precise form.**

1. **Ownership.** An owned value has exactly one owner. The owner leaving the scope = a deterministic `drop`. Transferring ownership is a **move** (only "metadata" of a few words is carried over), not a copy; copying a resource is forbidden by default. It is allowed only for types without a resource — those are marked by the `Copy` trait.
2. **Borrowing.** Access is granted as a reference, and at any moment exactly one of two modes is in effect: **many readers `&T`** or **one writer `&mut T`**. Not both.
3. **Lifetime.** A reference `&T` does not exist longer than the value `T` it points to. The compiler computes this *lexically* and rejects offending programs.

**Why this is not dogma but a conclusion from Part I.** Each rule is a direct answer to a specific class of errors:

| Class of error (Chapter 1.4) | Rule of the model | Why the rule closes the class |
|---|---|---|
| temporal: use-after-free, double-free | **Ownership + lifetime** | two owners are impossible (cannot free twice); a reference does not outlive the owner (cannot access after `free`) |
| spatial: out-of-bounds | **Slices `&[T]` = ptr + len** | the length has become part of the value; a check `i < len` or a proof of no out-of-bounds |
| aliasing: corruption through aliases | **Borrowing: `&` XOR `&mut`** | two typed accesses to the same memory conflicting in mode are impossible |
| deterministic resources (file, socket, key) | **Drop by scope** | the resource's lifetime is set lexically, not "sometime" |

Note: the `&`/`&mut` rule is the only one that looks like a "restriction", but it is **simultaneously** a restriction and a permission: the guarantee of non-overlapping aliases lets the compiler keep values in registers and vectorize loops (Chapter 7.2). A restriction for the programmer is a lifting of a restriction for the optimizer. This is the meaning of the phrase "safety and speed are not a compromise but one and the same requirement".

**The key generalization of the part.** All three rules are about one thing: **ownership of a resource over time**. The owner defines *who* frees; borrowing defines *who* has access and *in which mode*; lifetime defines *how long*. The compiler checks them **not separately, but as a single system of constraints** (the borrow checker). Hence the decisive conclusion:

> [!IMPORTANT] The emerging safety theorem
> If a safe-Rust program **compiles**, then it has no use-after-free, no double-free, no dangling references, no corruption through aliases. This is not a runtime check and not analyzer heuristics — it is a consequence of the fact that the system of constraints on ownership/borrowing/lifetimes is **satisfiable**, and the compiler rejects its unsatisfiability.

**Updating the model.** Axes 1–3 are now unfolded and brought together into the core. The model now looks like this:

```mermaid
graph LR
    OW["Ownership:<br/>one owner,<br/>drop by scope"] --> CORE["Core of the model:<br/>a resource over time"]
    BR["Borrowing:<br/>read XOR write"] --> CORE
    LT["Lifetimes:<br/>borrow ≤ owner"] --> CORE
    CORE --> SAFE["Safety:<br/>no UAF / double-free /<br/>dangling / aliasing"]
    CORE --> FAST["Optimization:<br/>no extra reloads,<br/>vectorization possible"]
```

Note: the core has **two** outputs — safety *and* speed. They are not alternatives but two consequences of one and the same discipline of aliases. This core is what distinguishes Rust from every language from Part I.

**What is not yet closed.** We are working with *concrete* types: `String`, `Vec`, slices. But real programs generalize — they write functions "for any type". Will the proof break when a type becomes a parameter? And what if the data must be "either-or" (`Option`, `Result`)? That is what Part III is about: it shows that the model **generalizes without losing strength and without overhead**. That is exactly why Rust's abstractions are called "zero cost" — they do not weaken the core.

---

# Part III. Zero-Cost Abstractions

## Chapter 8. Vectors, Strings, and Slices: Working with the Allocator and the Cache

### 8.1. `Vec<T>`: A Structure of Three Words

`Vec<T>` is not a "magic list" but a data structure on the stack made of three fields:

```
Vec<T> = { ptr: *mut T,   // pointer to the buffer on the heap
           len: usize,    // how many elements are actually occupied
           cap: usize }   // how many elements fit in the buffer without reallocation
```

The size of `Vec` on the stack is fixed (24 bytes on x86-64); the elements themselves live contiguously on the heap. Contiguity is not an implementation detail but a **critical property**: it gives O(1) access by index (`address = ptr + i·size_of(T)`) and ideal cache locality (iterating in order = consecutive cache lines).

```mermaid
graph LR
    subgraph Стек["Stack (function frame)"]
        V["Vec&lt;T&gt;<br/>ptr • len • cap<br/>24 bytes"]
    end
    subgraph Куча["Heap (contiguous buffer)"]
        B["T₀ T₁ T₂ T₃ …<br/>cap × size_of(T) bytes"]
    end
    V -- "ptr →" --> B
```

Comparison with the alternatives you know from OS work:

- **Linked list**: each node is a separate heap allocation, the next element may be on any page → cache and TLB misses at every step; O(1) insertion in the middle, but O(n) access by index.
- **`Vec`**: one allocation, linear memory, O(1) index, but insertion in the middle is O(n) (shifting). For 95% of tasks this is the right choice: cache locality matters more than the asymptotics of insertion.

### 8.2. Why `cap` Exists: Amortized Complexity and the Cost of a syscall

The naive approach to a "dynamic array": allocate in blocks and call `realloc` when full. But every `realloc`/`malloc` is a call to the allocator, which may descend into the kernel (`brk`/`mmap`) — microseconds. If `push` allocated on every element, adding a million elements would cost millions of allocator calls.

Rust's solution (and that of every serious dynamic array) is **capacity doubling**:

```rust
let mut v = Vec::with_capacity(4);  // 4 slots on the heap up front
v.push(1); v.push(2); v.push(3); v.push(4);  // the buffer is full
v.push(5);  // cap doubles: 4 -> 8, elements are copied into a new buffer
```

The math (you know this as a geometric progression): the total number of elements copied over n insertions with doubling is

`1 + 2 + 4 + ... + n < 2n`, that is, **amortized O(1) per push**, even though an individual insertion sometimes costs O(n) (when the buffer doubles and is copied). This is the classic example of amortized analysis: bad in the worst case, excellent on average — and it is the average that interests us at 10⁹ operations.

`with_capacity(n)` is an engineer's tool: if you know in advance that there will be ~1000 elements, allocate up front and avoid `log₂(1000) ≈ 10` reallocations with copying. `reserve(n)` does the same for growing collections.

> [!TIP] Growth rule: why 2 and not 1.5
> A growth factor > 1 guarantees amortized O(1). A factor of two is a common choice (Rust, many C++ implementations) because it is simple and yields a progression that fits in the cache at small sizes. Some libraries pick 1.5 to reuse freed blocks (less fragmentation). What matters is precisely the *geometric* growth: linear growth (+ a fixed step) would give O(n²) in total.

### 8.3. Indexing: Bounds Checking and How to Eliminate It

```rust
let v = vec![10, 20, 30];
let x = v[1];        // 20; if the index >= len — a runtime panic
let y = v.get(1);    // Option<&i32>: None instead of a panic
```

Two access methods — two contracts:

- `v[i]` — "I know the index is valid" (or "let it panic"): the compiler emits a check `i < len`, but in loops with a provable bound the check is **eliminated** by the compiler (Chapter 12);
- `v.get(i)` — "it may be invalid": returns `Option`, and handling it is mandatory at the type level.

Why a panic and not silent UB? Because an out-of-bounds access in C is corruption of adjacent memory and a vulnerability (Chapter 2.1). A panic is a deterministic, localized termination: better to crash immediately with the exact location than to corrupt memory and keep running. And if you need fault tolerance, use `get`/`Result`, and then there will be no panic at all.

### 8.4. `String` vs `&str`: Why Two Types and Why UTF-8

```rust
let owned: String = String::from("привет");   // owning, on the heap, growable
let borrowed: &str = &owned;                   // a slice: ptr + len in bytes
```

`String` is a `Vec<u8>` with string semantics (a guarantee of valid UTF-8 on every operation). `&str` is a slice of those same bytes. Why two types and not one? It is the same ownership/borrowing pair from Chapters 6–7: `String` can be modified and freed, `&str` can only be read, and it lives as long as the owner.

Why UTF-8 and not a fixed width (like UCS-2/UCS-4 in Java/C#)?

1. **Memory and cache.** English text in UTF-8 takes 1 byte per character; in UCS-4 it takes 4. Four times as many cache misses on large texts.
2. **Compatibility with ASCII and the C world.** UTF-8 is a strict superset of ASCII; null-terminated C strings remain valid UTF-8.
3. **A single internet standard.** Almost all text in protocols is already UTF-8.

The cost: **you cannot index `&str` as `s[0]`** — a byte index may land inside a multi-byte character and split it. The idioms are: `.chars()` (an iterator over characters), `.bytes()` (over bytes), `.char_indices()`. This is not a "language inconvenience" but an honest reflection of a property of UTF-8: a character is not an atomic cell but a variable sequence of bytes. Indexing "by character position" in the general case requires an O(n) pass — it is physically impossible to make it O(1), and any language that pretends otherwise is lying to you (Java with its `char` = 16-bit code units is an intermediate compromise that breaks on emoji outside the BMP).

> [!NOTE] UTF-8 is designed so that this is recoverable
> In UTF-8 the high bits of a byte tell you how many bytes are in the character: `0xxxxxxx` — ASCII (1 byte), `110xxxxx` — the start of a 2-byte character, `1110xxxx` — a 3-byte one, `11110xxx` — a 4-byte one; `10xxxxxx` — a continuation. That is why reading "from any position" is uniquely recoverable and a forward scan is linear. It is precisely this self-synchronization that makes UTF-8 ideal for networks and streams: having lost a byte, the decoder finds the boundary of the next character.

### 8.5. Iterators over Containers: A Bridge to Chapter 12

```rust
let v = vec![1, 2, 3, 4, 5];
let sum: i32 = v.iter().filter(|x| *x % 2 == 0).map(|x| x * x).sum();
```

Every iterator method is an adapter wrapping the previous one. At compile time the whole chain is inlined and merged into a single loop (Chapter 12). What matters here is only that an iterator over a `Vec` traverses memory **linearly** — ideal for the cache, unlike traversing a hash table or a tree.

### Why This Way and Not Otherwise (Chapter Summary)

| Construct | The real reason |
|---|---|
| `Vec` = ptr+len+cap on the stack, data on the heap | O(1) index + linear memory for the cache |
| Doubling cap | amortized O(1) push; minimal allocator calls |
| `v[i]` panics, `get` → `Option` | UB is unacceptable; the choice of contract is the programmer's |
| UTF-8 in strings | memory/cache + compatibility; the cost is no O(1) indexing by character |

**Exercises.**

1. A vector of 10⁶ elements grows via `push`. How many reallocations will there be in total, and how many elements will be copied in total? (Answer via the sum of a geometric progression.)
2. Why is `Vec<Vec<u8>>` a bad idea for a "large binary file"? What is wrong with the locality? How do you fix it (a single `Vec<u8>` or a byte iterator)?
3. Implement a function that reads a string and returns the number of characters (not bytes). Why is `.len()` wrong here?

<details>
<summary><strong>Solutions</strong></summary>

**1. How many reallocations.**
With capacity doubling 1 → 2 → 4 → … → 2²⁰ (≈ 10⁶) there will be about **20 reallocations** (`log₂(10⁶)`). The total number of copied elements is `1 + 2 + 4 + … + 2¹⁹ < 2²⁰ ≈ 10⁶`, that is, less than twice the final size. Conclusion: on average each `push` accounts for ~1 element copy, not 20. If the size is known, `Vec::with_capacity(1_000_000)` removes all reallocations and copies.

**2. `Vec<Vec<u8>>` and locality.**
This is N separate allocations; the rows of data are scattered across the heap, with allocator headers and bookkeeping fields between them. Traversing such a "vector of vectors" jumps around memory (double indirection: first you read the pointer to a row, then follow it) — almost every access misses the cache, plus there are extra dereferences. For streaming a file the right approach is: one flat `Vec<u8>` (or `bytes::Bytes`), or a fixed-size buffer read by a `Read::read`/`BufReader` iterator. A flat buffer = one long cache line, and sequential access is ideal.

**3. The number of characters, not bytes.**

```rust
fn char_count(s: &str) -> usize {
    s.chars().count()          // O(n): walks over all code points
}
```

`.len()` returns the number of **bytes** (`String` is UTF-8). For `"привет"` that is 12 bytes (6 Russian letters at 2 bytes each), but 6 characters. `.len()` is correct only for ASCII. If what you need is the "visible column" on screen, then `chars().count()` is not enough either (combining characters, emoji, width) — you need `unicode-width`. This is yet another example: "the length of a string" is an ambiguous notion, and Rust does not hide it behind a single number.

</details>

---

## Chapter 9. Enums and Pattern Matching: Tagged Unions and Exhaustiveness as a Mathematical Property

### 9.1. An `enum` in Rust is not "constants" but a tagged union

```rust
enum Shape {
    Circle(f64),          // a variant with data
    Rect(f64, f64),
    Point,                // a variant without data
}
```

In memory `Shape` is a struct: a **discriminant** (a tag saying which variant is active) + the **field of the largest variant** (+ alignment). The size of the enum = the size of the largest variant + space for the tag. This is exactly what is done by hand in C via a `union` + a tag field, but Rust makes it safe and checkable.

Let us compute the size for the example (x86-64): `Circle(f64)` = 8 bytes; `Rect(f64, f64)` = 16; `Point` = 0. The largest variant is `Rect`, 16 bytes, and it has **no** internal padding: the two `f64` sit flush. So the tag needs one more byte, and the total size is rounded up to a multiple of the alignment (8): `size_of::<Shape>() == 24`.

There is, however, a subtler mechanism for saving space. If the type's payload has a **niche** — a bit pattern that cannot occur in a valid value (for example, a null pointer) — the compiler places the variant tag there without adding a single byte (more on this in 9.2). In addition, rustc can sometimes fit the tag into padding that the struct already has, but you cannot rely on that as a guarantee: without an explicit `#[repr(...)]`, the concrete layout of an enum is not specified by the language standard.

> [!WARNING] Don't confuse "roughly like this" with "guaranteed like this"
> The size and layout of an enum in Rust are an **implementation detail** of rustc, not a contract of the language. The statement "an `enum` will take so many bytes" is true only for a specific compiler version and platform. If the size matters (a protocol, FFI, shared memory), the layout is fixed explicitly: `#[repr(C)]`, `#[repr(u8)]`, `#[repr(C, u8)]`. In ordinary code the saving exists, but it cannot be elevated to a guarantee.

> [!NOTE] The discriminant is not always a separate byte
> The rustc compiler uses several layout strategies: (1) a separate tag field; (2) the tag in existing padding; (3) a **niche** — reusing invalid values of the payload. Which strategy applies, the language does not guarantee (except for `#[repr(C)]`, `#[repr(u8)]`, and the like), so you cannot rely on a specific enum size in protocols/FFI — there the repr is set explicitly. In ordinary code what matters more is that an enum is compact *insofar as that is possible*.

### 9.2. Niche Optimization: Why `Option<&T>` Weighs the Same as `&T`

The classic problem: how do you store "a value or nothing" without an extra field? The naive way is `{tag: bool, value: T}` (+ a byte and alignment). Rust uses a **niche**: the type `&T` has forbidden values — a null pointer is impossible in a valid reference. The compiler uses that zero as the "`None` tag":

```rust
assert_eq!(std::mem::size_of::<Option<&i32>>(), std::mem::size_of::<&i32>()); // equal!
assert_eq!(std::mem::size_of::<Option<Box<i32>>>(), std::mem::size_of::<Box<i32>>()); // too
```

That is, `Option<&T>` and `&T` are **the same size in memory**, with no runtime representation of "emptiness". This is possible only because the language statically guarantees that a valid `&T` is never null. There is no analog in C: either you fiddle with `NULL` by hand (and lose type safety), or you introduce wrappers.

> [!IMPORTANT] The honest boundary of niche optimization
> The niche does not work for all types. `i32` has no "forbidden" values, so `Option<i32>` takes 8 bytes: 4 bytes of data plus 1 byte of tag, aligned up to a multiple of 4. The principle: **null optimization is free when there is a "hole" in the value space of the type**, and Rust honestly tells you where it is. This shows once more: "zero cost" is not magic but a consequence of the structure of types.

| Type | `T` | `Option<T>` | Is there a niche? |
|---|---|---|---|
| `&T`, `Box<T>` | 8 B | 8 B | yes (null pointer) |
| `char` | 4 B | 4 B | yes (not all 32-bit values are valid) |
| `bool` | 1 B | 1 B | yes (only 0 and 1) |
| `i32`, `u32` | 4 B | 8 B | no (all values are taken) |
| `String` | 24 B | 24 B | yes (inside the `Vec` there is a pointer with a niche) |

### 9.3. `match` and Exhaustiveness: The Compiler as a Verifier of a Mathematical Proof

```rust
fn area(s: &Shape) -> f64 {
    match s {
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rect(w, h) => w * h,
        Shape::Point => 0.0,
    }
}
```

The key property: **the compiler requires exhaustive coverage of all variants**. If you add `Shape::Triangle` to the enum, the code compiles again only after you handle the new variant in *all* `match` expressions. This is not a "convenience" — it is the **mathematical exhaustiveness of case analysis**: the function is defined over the entire carrier of the type. In C a `switch` without `default` and without handling all `case`s is a silent logic error; Rust turns incompleteness into a compilation error.

A comparison with proof theory: when you prove a property by enumerating cases, you are obliged to cover all cases; an omission is a hole in the proof. A `match` in Rust is the same enumeration, but verified by a machine. Add a variant to the enum — and the compiler will find *all* the places where the proof "broke".

> [!TIP] `enum` + `match` as a refactoring tool
> This is the main practical consequence of exhaustiveness: a change to the data model (adding a variant) forces the compiler to find all the places that need updating. In languages with boolean flags (`is_circle: bool`, `is_rect: bool`), such an edit silently leaves half the code in an incorrect state. "Make illegal states unrepresentable" is a key Rust idiom.

### 9.4. Destructuring and Binding Variant Data

Note: `Shape::Circle(r)` does not merely tag the variant — it **extracts the data** from the tagged union into the bound variable `r`. The compiler knows the discriminant in this branch and can use it for optimizations (for example, discarding checks in the other branches). This is a bridge to Chapter 10: `Option<T>` and `Result<T, E>` are enums with two variants, and `match`/`if let` are ways of destructuring them.

### Why This Way and Not Otherwise (Chapter Summary)

| Property | The real reason |
|---|---|
| enum = tagged union with a padding tag | zero extra bytes; compact representation in the cache |
| a niche for `Option<&T>` | use the "holes" in the value space of types |
| mandatory exhaustiveness of `match` | exhaustive case analysis as in a proof; adding a variant doesn't break silently |

**Exercises.**

1. Compute `size_of` for `enum E { A(u8), B(u32), C }` by hand and verify it via `std::mem::size_of`. Where did the tag land?
2. Why doesn't `Option<Box<T>>` weigh more than `Box<T>`, and `Option<String>` doesn't either? (Hint: inside `Box`/`String` there is a pointer with a niche.)
3. Write the enum `Message { Text(String), Data(Vec<u8>), Quit }` and a handler function with an exhaustive `match`. What happens when you add the variant `Ping`?

<details>
<summary><strong>Solutions</strong></summary>

**1. The size of `enum E`.**
Variants: `A(u8)` = 1 B, `B(u32)` = 4 B, `C` = 0. The largest is 4 bytes, the enum's alignment = 4. The tag (discriminant) is 1 byte. `B(u32)` has no internal padding, but rustc usually places the tag as the first field, in which case `size = align_up(1 + 4, 4) = 8`. Check: `assert_eq!(size_of::<E>(), 8);` (in practice — 8; the concrete placement of the tag is a rustc detail, and you cannot rely on it without `repr`, but for a `u8` tag + `u32` this is the typical result).

**2. `Option<Box<T>>` and `Option<String>`.**
`Box<T>` is a pointer (8 B) with a niche (null is invalid), so `Option<Box<T>>` = 8 B: `None` is encoded as a null pointer. `String` contains a `Vec<u8>` = `{ptr, len, cap}`, whose `ptr` is a pointer with a niche; `None` is encoded as a null `ptr`. In total `Option<String>` = 24 B = `size_of::<String>()`. In neither case is a separate tag field added — the "hole" in the pointer is reused.

**3. The handler and adding a variant.**

```rust
enum Message { Text(String), Data(Vec<u8>), Quit }

fn handle(m: Message) {
    match m {
        Message::Text(s) => println!("текст: {}", s),
        Message::Data(d) => println!("данные: {} байт", d.len()),
        Message::Quit => println!("выход"),
    }
}
```

Adding `Message::Ping` will make the compiler **refuse to build** `handle`: the error `non-exhaustive patterns`. You need to add the branch `Message::Ping => ...` — and so in *all* the places where `Message` is destructured via `match`. This is exactly what you want when evolving a protocol: the compiler is your checklist.

</details>

---

## Chapter 10. `Option` and `Result`: The Death of the NULL Pointer and the Cost of Error Handling

### 10.1. NULL: The "Billion-Dollar Mistake"

Tony Hoare — a British scientist, author of the quicksort algorithm, creator of axiomatic semantics (Hoare logic) and the CSP model — called the introduction of NULL pointers his "billion-dollar mistake". NULL itself first appeared in the ALGOL W language (1965). Why this idea is problematic — from the machine's point of view:

1. **NULL is not "a value" but "the absence of a value", yet the type does not express this.** In C, `int* p = NULL;` and `int* p = &x;` are one type. The compiler cannot distinguish "there is a pointer" from "there isn't". Therefore every dereference requires a manual check `if (p != NULL)`, and it gets forgotten.
2. **Dereferencing NULL is a hardware trap, but not always.** On many systems address 0 is protected → segfault. But historically on some OSes the page at address 0 was mapped — and then reading NULL "worked", reading garbage. This is a security hole, not theory.
3. **NULL propagates through functions.** If a function can return NULL, that should be in the contract; in C the signature `T* f()` says nothing.

Rust removes NULL from the safe core of the language: there is no "dereference a pointer" operation in safe code; there is `Option<T>`, which **expresses the presence or absence of a value in the type system**.

### 10.2. `Option<T>`: Emptiness as a Type, Not as a Value

```rust
enum Option<T> { Some(T), None }   // this is what it looks like inside
```

`None` is not "the zero value of T" but **a separate enum variant**. The type `Option<i32>` and the type `i32` differ at compile time; you cannot accidentally pass an `Option<i32>` where an `i32` is expected. The compiler forces you to handle both cases through the exhaustiveness of `match` (Chapter 9):

```rust
fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 { None } else { Some(a / b) }
}

let r = divide(10.0, 0.0);
match r {
    Some(x) => println!("{}", x),
    None => println!("division by zero"),
}
// if let Some(x) = r { /* ... */ }  — the short form when only Some matters
```

The cost: as shown in Chapter 9, for `Option<&T>`/`Option<Box<T>>` it is **zero extra bytes** (a niche). For `Option<i32>` it is one alignment tag field. This is incomparably cheaper than the class of errors that NULL breeds.

### 10.3. `Result<T, E>`: Errors as First-Class Values

```rust
enum Result<T, E> { Ok(T), Err(E) }
```

Operations that can fail (reading a file, parsing, a network call) return a `Result`. These are **not exceptions** — see below. The `?` operator is syntactic sugar for early return on `Err`:

```rust
fn read_config(path: &str) -> Result<Config, std::io::Error> {
    let text = std::fs::read_to_string(path)?;   // if Err — return from the function
    let cfg: Config = serde_json::from_str(&text)?;
    Ok(cfg)
}
```

`?` compiles to `match { Ok(v) => v, Err(e) => return Err(e.into()) }` — that is, to ordinary branching code with no runtime stack unwinding. Zero hidden magic.

### 10.4. Why Not Exceptions (Comparison with C++/Java/Python)

Exceptions are a **hidden control flow**: a `throw` can jump across half the code, and the function signature does not show which exceptions are possible (Java has `throws`, but it is often silenced). The problems from the point of view of our topic:

1. **Cost and predictability.** In C++/Java exceptions are implemented via stack unwinding tables: the `throw` itself is cheap, but the presence of the tables bloats the binary, and the compiler optimizes worse around "possible jumps".
2. **Not visible from the signature (in most languages).** The function `int parse(const char*)` in C++ can throw anything — the contract is unclear.
3. **Control flow outside the type.** An exception "flies" through the layers, and it is easy to lose the error context.

Rust chooses: **errors that the program expects to handle are `Result` (a value in the type); bug-errors (a violated invariant, "this must not happen") are `panic!`**. The division is explicit and semantic:

- `Result` — an "expected failure" (no file, network timeout): it can and should be handled;
- `panic!` — "the program is broken, execution cannot continue" (`v[i]` out of bounds with an explicit index, `unwrap` on `None`).

> [!NOTE] The cost of `Result` is not in the branching but in its predictability
> A `match` on a `Result` is itself a `test`+`jcc`, just like checking a return code in C. The difference is that the compiler *sees* both branches in the type and can plan for them (for example, move the "cold" error path into a separate code section so as not to spoil branch prediction on the hot path). Plus there are no unwinding tables. That is why a `Result` in a hot loop is no more expensive than hand-written return-code handling.

### 10.5. Panic: What Happens on the Hardware and Why It Beats UB

By default a panic in Rust **unwinds the stack** (unwinding): the destructors of all live objects between the panic point and the thread boundary are called deterministically, resources are freed, and the thread terminates with an error code. The alternative is `abort` (immediate termination without unwinding): less code in the binary, but resources are not freed (acceptable for a process — the OS will reclaim everything; not acceptable for a library).

Why a panic is better than the silent UB of C:

- **Localizability:** the exact place and cause are in the report;
- **Determinism:** resources are freed, the state is not left "half-broken";
- **Safety:** a panic does not let an attacker control the flow of execution (unlike memory corruption).

For embedded/kernel work, where stack unwinding is undesirable, the `panic = "abort"` profile disables it (Chapter 18).

> [!WARNING] A panic is not for control flow
> Do not use `panic!`/`unwrap` as "exceptions of the poor" for expected situations. A panic is a signal that "an invariant is violated". If a failure is expected (user input, the network), its place is `Result`. Mixing the two turns recoverable errors into a crash.

### Why This Way and Not Otherwise (Chapter Summary)

| Construct | What it replaces | Benefit |
|---|---|---|
| `Option<T>` | NULL pointers | emptiness is a type; niche = 0 bytes for references |
| `Result<T, E>` + `?` | exceptions / return codes | the error is visible in the type; early return without unwind |
| `panic!` | silent UB / segfault | deterministic, localizable termination |

**Exercises.**

1. Write a function returning `Option<u32>` that parses a string into a number and returns `None` on error. Use `match`, then `if let`.
2. Why is `unwrap()` on `None` a bug in the program rather than a data error? When is `unwrap` acceptable?
3. Compare the cost: a function with `Result` versus a function with an exception thrown in 99% of calls (C++). Where are the unwinding tables, and why does this hinder the optimizer?

<details>
<summary><strong>Solutions</strong></summary>

**1. Parsing a string into a number.**

```rust
fn parse_u32(s: &str) -> Option<u32> {
    match s.trim().parse::<u32>() {
        Ok(n) => Some(n),
        Err(_) => None,
    }
}

// or shorter, via a combinator:
fn parse_u32_short(s: &str) -> Option<u32> {
    s.trim().parse().ok()      // Result -> Option, discarding the error
}

fn main() {
    let r = parse_u32("42");
    match r {
        Some(n) => println!("число: {}", n),
        None => println!("не число"),
    }
    if let Some(n) = parse_u32("bad") {
        println!("{}", n);
    } else {
        println!("не число (if let)");
    }
}
```

Note: `parse::<u32>()` returns `Result<u32, ParseIntError>`; the method `.ok()` turns it into `Option<u32>`, losing the specific error. If the error matters — keep the `Result`.

**2. When `unwrap` is a bug.**
`unwrap` on `None`/`Err` panics. If a value can be absent for a reason that depends on the data or the environment (file not found, the user typed nonsense), a panic is the transformation of an *expected* error into a *crash*: the program is "broken" where it could have reported the failure correctly. `unwrap`/`expect` are acceptable when a failure is impossible **by invariant**: parsing a hardcoded correct constant, a non-empty collection after an explicit check, `Mutex::lock()` in a single-threaded test. And even then `expect("why this is safe")` is better than a bare `unwrap`, because it documents the reason and improves the panic report.

**3. `Result` vs exceptions under frequent failure.**
In C++ the "zero cost" of exceptions is achieved through unwinding tables (`.eh_frame`): on the normal path it is almost free, but `throw` is expensive. If a function throws an exception in 99% of calls, you constantly pay the most expensive part — the unwinding — and, on top of that, the compiler cannot optimize the code as "almost always successful": the presence of a potential `throw` restricts code motion, inlining, and register allocation across `try` boundaries. With `Result`, a "frequent failure" is simply one of the two equal branches of a `match`, and the compiler schedules both equally well. Conclusion: for *expected* frequent failures, `Result` is structurally better; exceptions were invented for *rare* anomalies.

</details>

---
## Chapter 11. Traits and generics: monomorphization versus virtual tables

### 11.1. A trait = an algebraic signature of operations

A trait in Rust is a set of signatures of operations (methods) that a type can implement. The closest analogy from your experience is the **instruction set architecture (ISA)**: x86-64 defines the operations `add`, `sub`, `jmp`, …; any implementation (Intel, AMD) is obliged to provide them with that semantics. A trait is an ISA for types: "if you want to be an `Iterator`, you must be able to `next()`."

```rust
trait Summary {
    fn summarize(&self) -> String;
}

struct Article { title: String }

impl Summary for Article {
    fn summarize(&self) -> String { format!("article: {}", self.title) }
}
```

### 11.2. Static dispatch: monomorphization

When a generic is used with a static size (an ordinary generic parameter), the compiler **generates a separate copy of the code for each concrete type**:

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T { /* ... */ }

let a = largest(&[1, 2, 3]);        // copy for i32
let b = largest(&["x", "y"]);       // separate copy for &str
```

The output is two independent specialized fragments of code. What this gives you:

1. **Full inlining.** The compiler knows the concrete type `T`, so it can inline all methods, fold monomorphic calls, and vectorize for a specific `size_of(T)`.
2. **Zero dispatch cost.** There is no table, no indirect jump (`call [rax+16]`) — just a direct `call` or inlined code. An indirect jump costs several cycles + the risk of a branch-predictor miss + it blocks some optimizations.
3. **Type specialization.** For `T = u8` the compiler can generate SIMD over 32 elements; for `T = (String, String)` — a completely different body of code.

The cost: **the binary size grows** with the number of instantiations (code bloat). This is a deliberate trade-off: code time/memory ↔ execution speed. For embedded systems with a hard flash limit this is taken into account (sometimes dynamic dispatch is preferred).

### 11.3. Dynamic dispatch: `dyn Trait` and virtual tables

When you need polymorphism of the form "one piece of code, different types at runtime" (a list of heterogeneous objects, plugins), you use `dyn Trait`:

```rust
fn make_noise(item: &dyn Summary) { println!("{}", item.summarize()); }

let items: Vec<Box<dyn Summary>> = vec![
    Box::new(Article { title: "A".into() }),
    Box::new(Tweet { text: "B".into() }),
];
```

The implementation is a **virtual table (vtable)**: each type has a table of pointers to its methods; the "fat" pointer to the object stores the address of the data and the address of that table. A method call is indirect: load the address from the vtable, jump. The cost:

- +8 bytes per object (the pointer to the vtable) — when using `Box<dyn Trait>` or `&dyn Trait`;
- an indirect call instead of a direct one (several cycles, worse branch predictability);
- **you cannot inline** across the `dyn` boundary (the compiler does not know the concrete type).

But: one piece of code for all types, a small binary, and the ability to choose implementations at runtime (dependency injection, plugins).

### 11.4. When to use what — the engineer's rule

| Situation | Choice | Why |
|---|---|---|
| Hot loop, type known to the compiler | generic (static) | inlining, vectorization, 0 overhead |
| Heterogeneous collection, plugins | `dyn Trait` | one piece of code, small binary |
| Hard limit on code size | `dyn Trait` | no code bloat |
| Maximum speed + type known | generic + `#[inline]` | the best case |

This is the same choice you make when designing a storage system: "inline everything in the hot path" versus "a shared library with an indirect call." Rust does not impose a choice — it gives you both mechanisms and requires a deliberate decision through the syntax.

> [!TIP] How to choose in practice
> Start with **statics (generics)**: that is the default and the fastest option. Switch to `dyn Trait` only when: (a) the types in a single collection are genuinely different and are known only at runtime, (b) the binary size has become a problem (a measured one!), or (c) you need an ABI-stable interface between dynamic modules. Remember: `dyn` is not a "slow language" — it is a deliberate choice in favor of flexibility/size.

### 11.5. Key traits as type contracts

Some traits define *fundamental properties* that the compiler uses for optimizations:

- `Copy` — bitwise copying is permissible (Chapter 6): it affects move semantics;
- `Clone` — an explicit deep copy (sometimes expensive);
- `Drop` — there is a destructor (affects deterministic deallocation);
- `Sized` — the size is known at compile time (most generics require `T: Sized`; `?Sized` — for unsized types such as `[T]`, `dyn Trait`);
- `Send`/`Sync` — can be passed between threads / shared between threads (Chapter 14): these are **marker traits** that the compiler infers automatically, and it is precisely they that make concurrency safe.

### Why this way and not otherwise (chapter summary)

| Mechanism | Cost | When |
|---|---|---|
| Monomorphization (static) | code size; 0 runtime overhead | type known, speed matters |
| `dyn Trait` (vtable) | +8 bytes/pointer, indirect call | heterogeneity, plugins, small binary |

**Exercises.**

1. Implement the trait `Double { fn doubled(&self) -> Self; }` for `i32` and `f64` and call it through a generic function. Then try the same through `&dyn Double` and explain why the compiler will refuse (hint: the method returns `Self`). How would you rework the trait to make it suitable for `dyn`? Compare the generated code in Compiler Explorer (godbolt.org).
2. Why is `Vec<dyn Trait>` impossible without `Box`, while `Vec<T>` with a generic is possible? (Hint: size.)
3. When does code growth from monomorphization become a problem, and how do you smooth it out?

<details>
<summary><strong>Solutions</strong></summary>

**1. Statics versus `dyn` — and why a trait with `Self` is not object-safe.**

```rust
trait Double { fn doubled(&self) -> Self; }

impl Double for i32 { fn doubled(&self) -> i32 { self * 2 } }
impl Double for f64 { fn doubled(&self) -> f64 { self * 2.0 } }

// Statics: the compiler makes a copy for each type and inlines it
fn twice_static<T: Double>(x: T) -> T { x.doubled() }

// BUT THIS WILL NOT COMPILE (E0038, trait is not dyn compatible):
// fn twice_dyn(x: &dyn Double) -> Box<dyn Double> { Box::new(x.doubled()) }
```

The reason: the method `doubled(&self) -> Self` returns a concrete type that is unknown inside `dyn Double` (it could be `i32`, `f64`, or anything else). The compiler cannot build a stable vtable for a value of variable size, so a method that returns `Self` (or takes `Self` by value) makes the trait **object-incompatible** (not dyn-compatible). An analogy from electronics: you cannot build a "universal connector" if every device has its own plug size.

To make the trait suitable for `dyn`, return a fixed type:

```rust
trait Doubler {
    fn doubled(&self) -> f64;        // a fixed return type — dyn-compatible
}

impl Doubler for i32 { fn doubled(&self) -> f64 { *self as f64 * 2.0 } }
impl Doubler for f64 { fn doubled(&self) -> f64 { self * 2.0 } }

fn twice_dyn(x: &dyn Doubler) -> f64 { x.doubled() }   // now it compiles
```

For `twice_static(21i32)` the compiler will generate a direct left shift (`shl eax, 1`) — zero calls. For `twice_dyn(&21i32)` there will be a load of the method address from the vtable and an indirect `call`. **Conclusion:** object safety is not a "syntactic detail" but a direct consequence of the fact that `dyn` is backed by a table of calls with a fixed signature; methods that depend on `Self` do not fit into such a table.

**2. Why `Vec<dyn Trait>` is impossible.**
`dyn Trait` is an *unsized* type: it has no known size in bytes, because different implementations have different sizes. `Vec<T>` requires that all elements have **one** size (`size_of::<T>()`) in order to index through `ptr + i*size`. `Box<dyn Trait>` is a pointer (a known size, 8/16 bytes), so `Vec<Box<dyn Trait>>` is valid. `Vec<T>` with a generic is also valid: `T` is monomorphized into a concrete sized type.

**3. Code bloat and how to smooth it out.**
The growth becomes a problem on embedded (flash limit), with a huge number of instantiations, or when the instruction cache overflows (the code stops fitting — I-cache misses). Ways to smooth it out: (a) move the "expensive" shared part into a non-generic function that takes `&dyn Trait` (the classic trick — "type erasure" inside a generic); (b) limit the number of instantiations; (c) lower the `opt-level` for individual crates; (d) import the shared code as a function that different instantiations call. The principle: monomorphize only what is genuinely on the hot path.

</details>

---

## Chapter 12. Iterators and closures: why they are no slower than loops

### 12.1. The stereotype "iterators are slow" — and where it came from

In languages where an iterator is a virtual call per element (C++ without inlining, some dynamic languages), a chain of `.map().filter()` is indeed slower than a hand-written loop: for each element there is an indirect call through a vtable. Hence the folk wisdom "iterators are for pretty code, loops are for speed."

**In Rust this is not the case**, and here is why — at the compiler level.

### 12.2. Inlining and loop fusion

Rust iterators are **compile-time adapters**: each iterator method (`map`, `filter`, `fold`, …) is a generic function that wraps the previous iterator. Since everything is static (the monomorphization from Chapter 11), the compiler sees *the entire chain as a whole* and can:

1. **Inline** each adapter — the calls disappear;
2. **Fuse the loops (fusion)** — instead of "a `map` pass → buffer → a `filter` pass → buffer → sum" you get **one loop** whose body contains all the adapters;
3. **Eliminate bounds checks** — if the iterator guarantees that the index is within range (and it guarantees this by construction), LLVM throws out the `i < len` check.

The result: a chain of iterators compiles into the same machine code as the equivalent hand-written loop. This is not a promise — it is verifiable: open [godbolt.org](https://godbolt.org), write both versions, and compare the assembly (usually they match).

### 12.3. An example with provable bounds safety

```rust
let v = vec![1, 2, 3, 4, 5];
// Iterator: the bounds check is eliminated, because an iterator by construction does not go past len
let sum: i32 = v.iter().sum();

// A hand-written loop with an index: the check is needed if the compiler cannot prove the bound
let mut s = 0;
for i in 0..v.len() { s += v[i]; }  // here LLVM usually eliminates the check too
```

Both variants are the same code after optimization. But the iterator version is expressive: it says *what* (a sum), not *how* (index, comparison, increment), and it pays nothing for that.

### 12.4. Lazy evaluation = function composition (mathematics)

Rust iterators are **lazy**: `map`/`filter` compute nothing until a terminal method is called (`sum`, `collect`, `for_each`, …). Mathematically this is function composition: `iter().map(f).filter(g).sum()` is a fold over the sequence of applications of `g ∘ f`. Laziness gives two practical properties:

1. **No intermediate collections.** `v.iter().filter(..).map(..)` does not create temporary vectors — everything is fused into a single pass (fusion). In "eager" languages the chain would create two intermediate arrays = extra memory + cache misses.
2. **Short-circuiting.** `v.iter().find(|x| **x == 42)` will stop at the first match without traversing the whole vector. This is O(k) instead of O(n) — algorithmic optimality built into the semantics.

### 12.5. Closures: capture by reference or by value

```rust
let x = 5;
let add_x = |y: i32| y + x;          // captures x by reference (only reads it)
let mut counter = 0;
let mut inc = || { counter += 1; };  // captures by &mut
inc(); inc();
```

A closure is a struct that stores the captured variables plus the body's code. The key point: closures obey **the same borrowing rules** (Chapter 7): an `&mut` capture is unique, a capture by reference cannot outlive the owner. That is why a closure cannot "escape" with a reference to a local variable — the borrow checker will catch it. Closures are passed as values (the traits `Fn`, `FnMut`, `FnOnce` — three traits distinguished by how the captured state is used), and the compiler inlines their code wherever possible.

> [!NOTE] `Fn`, `FnMut`, `FnOnce` — a hierarchy by rights
> `FnOnce` — a closure that can be called at least once (it may consume what it captured). `FnMut` — can be called many times, mutating the captured state. `Fn` — can be called many times, only reading. The hierarchy by subtyping: `Fn: FnMut: FnOnce` (whatever implements `Fn` also implements the other two). The compiler itself picks the minimal trait needed based on the closure body — you usually don't need to specify it manually, but understanding this helps you read signatures like `impl Fn(i32) -> i32`.

### Why this way and not otherwise (chapter summary)

| Property | The real reason |
|---|---|
| Iterators = the same loops after optimization | monomorphization + inlining + fusion |
| Elimination of bounds checks | the iterator proves the range statically |
| Laziness | function composition; no intermediate collections; short-circuit |

**Exercises.**

1. On godbolt, compare the assembly of `v.iter().sum()` and a hand-written loop over `v[i]`. Do they match? And with `.filter(|x| *x > 2)`?
2. Why does `.take(3).map(...)` not create an intermediate vector of the first 3 elements?
3. Implement the sum of even squares through an iterator and through a loop; make sure the complexity is O(n) for both and the memory is O(1).

<details>
<summary><strong>Solutions</strong></summary>

**1. The assembly of `sum()` versus a loop.**
For `v.iter().sum::<i32>()` and `for i in 0..v.len() { s += v[i]; }` LLVM usually generates identical code: an unrolled loop with a SIMD sum (if autovectorization is enabled and the elements allow it). With `.filter(|x| *x > 2)` a comparison and conditional accumulation appear — exactly the same as in a hand-written loop with an `if`. The main point: there is not a single function call and not a single allocation. If the assembly differs, it is usually a matter of optimization settings, not of "the iterator being slow."

**2. Why `take(3)` does not create a vector.**
Laziness and fusion: `map`/`take` are just wrappers that return a new iterator (values of type `Take<Map<...>>`) that compute nothing. Everything is executed in the terminal method (`sum`/`collect`/`for_each`): it "pulls" the elements one by one, and `Take` simply returns `None` after the third one, ending the loop. There is no intermediate storage — there is a stack of iterator states.

**3. The sum of even squares.**

```rust
// Iterator
fn sum_even_squares_iter(v: &[i32]) -> i32 {
    v.iter().filter(|x| *x % 2 == 0).map(|x| x * x).sum()
}

// Loop
fn sum_even_squares_loop(v: &[i32]) -> i32 {
    let mut s = 0;
    for &x in v {
        if x % 2 == 0 { s += x * x; }
    }
    s
}
```

Both are O(n) in time (a single pass) and O(1) in additional memory (no collections). After optimization the code matches. Conclusion: expressiveness is not bought at the price of performance.

</details>

---

## Chapter 13. Smart pointers: when to pay overhead deliberately

By default Rust gives you zero-cost ownership (Chapter 6). But sometimes you need shared accessibility or data on the heap with an unknown size. For that there are smart pointers — and each carries an **explicit, measurable cost**. The task of this chapter is to understand when each one is justified.

### 13.1. `Box<T>`: heap allocation, sole ownership

```rust
let b = Box::new(42);   // the value is on the heap; b (on the stack) is the owner
```

When you need `Box`:

1. **Recursive types**, where the size is unknown to the compiler: a list, a tree. Without `Box` the type `enum List { Cons(i32, List), Nil }` would have an infinite size; with `Box<List>` the size is fixed (a pointer).
2. **Large data** that you don't want to move on the stack (the stack frame is limited, Chapter 1).
3. **Transferring ownership** across an API boundary without copying.

The cost: one heap allocation + a dereference (one load). This is the minimal price for "data outside the stack."

> [!NOTE] Why a recursive type without `Box` is "infinite"
> The compiler must know `size_of::<T>()` for each type. For `List = Cons(i32, List) | Nil` it needs to compute the size of `List`, which depends on the size of `List` — infinite recursion. `Box<List>` breaks it: the size of `Box` = the size of a pointer, known in advance. The same trick as "breaking" recursion through a reference in a data structure.

### 13.2. `Rc<T>` / `Arc<T>`: the reference counter — and its cost

```rust
use std::rc::Rc;
let a = Rc::new(5);
let b = Rc::clone(&a);   // reference count: 1 -> 2 (not a copy of the value!)
```

`Rc<T>` is "shared ownership" within a single thread: a structure `{strong: usize, weak: usize, ptr: *mut T}`. When the last `Rc` dies, the value is deallocated. **But** (Chapter 6.5): every `clone`/`drop` increments/decrements the counter; for the cross-thread `Arc<T>` these are **atomic** operations (`lock xadd`, 20–100 cycles, ping-pong between cores). Therefore:

> [!IMPORTANT] `Rc`/`Arc` is not an "improved Vec" but a deliberate payment
> Use them when a reference graph is genuinely needed (trees with parent links, observability structures — metrics, traces), and keep cycles under control (for back-references use `Weak`).

The rule: **first try ownership/borrowing (Chapters 6–7); if the data structure requires a DAG with shared nodes — then `Rc`/`Arc`**.

### 13.3. `Cell<T>` / `RefCell<T>`: interior mutability with runtime checking

Sometimes you need to modify a value through an immutable reference (for example, from a method with `&self` or under shared state). `RefCell<T>` stores a borrow counter and **checks the borrow rules at runtime**:

```rust
use std::cell::RefCell;
let cell = RefCell::new(vec![1, 2, 3]);
cell.borrow_mut().push(4);   // ok if there are no active & 
// let a = cell.borrow();
// let b = cell.borrow_mut();  // PANIC at runtime: there is already a shared borrow
```

The cost: a borrow counter + branches on every `borrow` (incomparably cheaper than atomics, but not zero). This is a **trade-off**: the compiler cannot check the rules (the state is dynamic), so the check has moved to runtime — but it *is there*, and a violation = a panic with an exact location, not UB. `Cell<T>` is even cheaper: it stores the value whole, copies it on `get`/`set`, without a counter; for `Copy` types.

> [!WARNING] `RefCell` ≠ "turn off the borrow checker"
> The rules have not gone anywhere — they have merely been moved to runtime. `RefCell` is useful when you *know* that the borrows will not overlap, but the compiler cannot prove it (dynamic structures, back-pointers). If you guessed right — everything works; if not — a panic at run time rather than silent memory corruption. This is still safer than C, but worse than a static check: the error will show up at runtime.

### 13.4. `Arc<Mutex<T>>`: shared mutable state between threads

```rust
use std::sync::{Arc, Mutex};
let counter = Arc::new(Mutex::new(0));
for _ in 0..10 {
    let c = Arc::clone(&counter);
    std::thread::spawn(move || { *c.lock().unwrap() += 1; });
}
```

Here there are two payments: `Arc` (an atomic ownership counter) + `Mutex` (a hardware lock: `lock cmpxchg` + a possible context switch under contention). This is the **most expensive** option, and it is justified only for genuine shared mutable state between threads. The alternative is channels (message passing, Chapter 14), which are often better: they eliminate data sharing altogether.

### 13.5. A summary table of costs

| Pointer | Cost | When |
|---|---|---|
| `&T` / `&mut T` | 0 (stack/loan) | always, by default |
| `Box<T>` | 1 allocation + dereference | heap, recursion, ownership |
| `Rc<T>` | non-atomic counter | shared access within one thread |
| `Arc<T>` | atomic counter (expensive) | shared access between threads |
| `RefCell<T>` | borrow counter + branches | interior mutability, runtime checking |
| `Mutex<T>` | hardware lock + context switch | shared mutation between threads |

The philosophy: **Rust does not forbid these mechanisms — it makes their cost visible and deliberate**. You don't pay by accident; you pay by choosing a specific tool for a specific task.

**Exercises.**

1. Implement a singly linked list with `Box` (the recursive variant) and explain why the size is infinite without `Box`.
2. Create a reference cycle through two `Rc`s and show the leak; fix it with `Weak`.
3. When is `RefCell` preferable to `Mutex`? (Hint: one thread vs many.)

<details>
<summary><strong>Solutions</strong></summary>

**1. A singly linked list.**

```rust
enum List {
    Cons(i32, Box<List>),   // Box breaks the size recursion
    Nil,
}

fn main() {
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
}
```

`Cons` contains `Box<List>` — a pointer of fixed size, so `size_of::<List>()` is computable. Without `Box` the definition `Cons(i32, List)` would require the size of `List` in order to compute the size of `List` — infinity. It is more idiomatic to use `Option<Box<Node>>` for "the tail or the end."

**2. A reference cycle and `Weak`.**

```rust
use std::rc::{Rc, Weak};
use std::cell::RefCell;

struct Node {
    next: RefCell<Option<Rc<Node>>>,   // strong reference forward
    prev: RefCell<Weak<Node>>,          // weak reference backward
}

fn main() {
    let a = Rc::new(Node { next: RefCell::new(None), prev: RefCell::new(Weak::new()) });
    let b = Rc::new(Node { next: RefCell::new(None), prev: RefCell::new(Rc::downgrade(&a)) });
    *a.next.borrow_mut() = Some(Rc::clone(&b));   // a <-> b: a cycle
    // If prev were also an Rc, the counters would never fall to zero -> a leak.
    // Weak does not increase the strong-count, the cycle is broken, the memory will be freed.
}
```

`Weak` does not own: it does not prevent deallocation. To use it — `Weak::upgrade()` → `Option<Rc<T>>` (it returns `None` if the object is already dead). This is precisely the correct implementation of a "doubly linked list"/tree with parents.

**3. `RefCell` vs `Mutex`.**
`RefCell` is for **a single thread**: borrow checking at runtime, zero atomics. `Mutex` is for **sharing between threads**: it provides mutual exclusion and memory synchronization. `RefCell` is not `Sync` (its counter is not atomic), so it cannot be shared between threads. The rule: one thread → `RefCell`/`Cell`; multiple threads → `Mutex`/`RwLock`/atomics.

</details>

---

## Part III synthesis. Generalizing the model: abstractions that preserve the proof

The core from Part II works for concrete types. Part III answered the question: **how to generalize without losing the proof and without paying at runtime**. It turned out that generalization in Rust comes in two kinds — and both fit the model.

**What was added and how it relates to the core.**

- **`enum` is an "either-or" in the type.** A tagged union stores one of several states together with a tag. `match` requires completeness — the compiler checks that the case analysis is exhaustive (the analogue of a complete case analysis in a proof).
- **`Option`/`Result` — emptiness and error as values.** They do not add new rules: they are ordinary `enum`s, which means the completeness of `match` forces you to handle absence/failure. There are no special values like `NULL` in the model — "nothing" is encoded as a variant of the type.
- **Traits and generics — rules for all types at once.** Borrowing and ownership are checked *once* for the parameter `T`, rather than being rewritten for each type. Generalization does not weaken the core: it merely abstracts what has already been proved.
- **Iterators — composition without overhead.** A chain of adapters is fused by the compiler into a single loop: expressiveness is not bought with performance.
- **Smart pointers — an explicit purchase of a different ownership model.** When a single owner is not enough (a graph with shared nodes) or you need interior mutability, you **deliberately** take `Rc`/`Arc` (shared ownership with a counter) or `Cell`/`RefCell` (borrow checking at runtime). The model is not cancelled — it changes shape, and its cost becomes visible.

**Axis 5 unfolds into two branches.** You can generalize statically or dynamically:

| | Statics: monomorphization | Dynamics: `dyn Trait` (vtable) |
|---|---|---|
| How it works | a separate copy of the code for each type | one copy + a table of calls |
| Runtime cost | 0 | +8 bytes/pointer, indirect call |
| Inlining / vectorization | yes | no (across the `dyn` boundary) |
| Binary size | grows with the number of types | one piece of code for all types |
| When | hot path, type known | heterogeneity, plugins, flash limit |

This is the same choice as "inlining in the hot path" versus "a shared library with an indirect call": Rust gives you both mechanisms and requires a deliberate decision.

**Updating the model.** The core (axes 1–3) has not changed — it has merely *generalized*. Two ideas were added:

```mermaid
graph TD
    CORE["Core of the model (ownership / borrowing /<br/>lifetime)"] --> ENUM["enum: state as a type<br/>+ match completeness"]
    CORE --> GEN["Generalization:"]
    GEN --> STAT["Statics: monomorphization<br/>(0 cost)"]
    GEN --> DYN["Dynamics: dyn Trait<br/>(+vtable)"]
    CORE --> SMART["Smart pointers:<br/>an explicit purchase of a different<br/>ownership/mutability model"]
    ENUM --> RULE["Rule: an abstraction does not cancel<br/>or make more expensive the proof"]
    STAT --> RULE
    DYN --> RULE
    SMART --> RULE
```

> [!IMPORTANT] The zero-cost principle (a refined statement)
> An abstraction in Rust either **disappears after compilation** (generics, iterators, `enum`), or its overhead is **explicitly recorded in the type** (`dyn Trait`, `Rc`/`Arc`, `RefCell`). There is no intermediate option of "it's unclear what this cost you": you always know whether you are paying or not.

**What is not yet closed.** The core and generalization answer the question "who, when, and how accesses memory" — but in a *single-threaded* world. A modern processor has many cores, and memory is shared between threads. Does the model collapse under concurrency, where data is visible to several executors at once? That is Part IV — and there it will turn out that the same algebra works over threads as well.

---
# Part IV. Concurrency and safety at the processor level

## Chapter 14. Threads, cache coherence, and "fearless concurrency"

### 14.1. What a thread is from the OS's point of view

You already know this, but let's formalize it in the context of the language: a thread is a unit of core scheduling — its own stack, its own set of registers (saved on context switch), its own state. Threads of the same process **share the address space** — that is, a common heap and global data. It is precisely this sharing of memory that creates the problem: two threads can access the same byte at the same time.

### 14.2. A data race is a hardware notion, not a "logic error"

In Chapter 2.4 we went through the physics: store buffer, cache coherence (MESI), reordering. Now let's add the language layer. In Rust a **data race** is defined strictly:

> [!IMPORTANT] Definition of a data race
> Two threads access the same memory cell at the same time, at least one of the accesses is a write, and there is no synchronization (no "happened-before" relation).

And here is the key property of Rust that distinguishes it from all other languages:

> [!IMPORTANT] A theorem, not a probability
> **In correct (safe) Rust code, data races are impossible.** This is not "unlikely" and not "caught by tests" — it is a theorem: if code compiles without `unsafe`, it has no data races.

### 14.3. The mechanism: the `Send` and `Sync` traits as a type-level theorem

How does the compiler guarantee this? Through two **marker traits** that it infers automatically for every type:

- `T: Send` — the value can be **safely transferred** to another thread (by value — move);
- `T: Sync` — a **reference to the value can be safely shared between threads** (`&T`).

These traits are "contagious" for composite parts: if a type contains a non-`Send` component, it is itself non-`Send`. For example, `Rc<T>` (a non-atomic counter) is not `Send`; `Cell<T>` is not `Sync`. The compiler infers this recursively from the component parts.

Then the borrowing rule from Chapter 7 comes into play: to send a value to a thread you must pass it by **move** (otherwise the source could use it concurrently). And to share data between threads you need a reference `&T` where `T: Sync`, or synchronized access (`Mutex`, atomics). The result:

```rust
use std::rc::Rc;
let data = Rc::new(5);
std::thread::spawn(move || println!("{}", data)); // COMPILATION ERROR:
// Rc<i32> is not Send — the compiler forbids it, and this is a theorem, not a heuristic
```

Compare with C++/Java: there the same code would compile and the race would manifest as a rare intermittent bug (or corruption of the counter on increment). Rust turns the hardware problem from Chapter 2.4 into a **static type check**.

```mermaid
graph TD
    A["We want to use a thread"] --> B{"Are we transferring<br/>ownership (move)?"}
    B -- yes --> C{"T: Send?"}
    B -- "no, we share a reference" --> D{"T: Sync?"}
    C -- no --> X["Compilation error"]
    C -- yes --> OK["Allowed"]
    D -- no --> X
    D -- yes --> OK
```

### 14.4. "Fearless concurrency" — what it honestly means

A marketing phrase, behind which stands a precise property:

> [!IMPORTANT] The boundary of honesty
> If Rust code compiles without `unsafe`, it is **free of data races and memory corruption**. Logic errors of multithreading (deadlock, a business-logic-level "check-then-act" race, lost updates under a mutex) remain possible — as in any language.

So Rust closes the *machine* class of errors (UB, data corruption), but not the *algorithmic* one (semantically incorrect synchronization). This is an honest boundary: the theorem concerns only what is expressible in the types.

### 14.5. Channels: the preferred approach instead of shared memory

Idiomatic Rust for concurrency is **message passing** (the CSP model, as in Go/Erlang): threads don't share data, they transfer ownership through a channel:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    for i in 0..4 {
        let tx = tx.clone();
        thread::spawn(move || { tx.send(i * i).unwrap(); });
    }
    for received in rx.iter().take(4) { println!("{}", received); }
}
```

Why this is better than shared memory with a mutex — from the point of view of our topic:

1. **Ownership is transferred together with the data** (move semantics, Chapter 6): the receiver becomes the sole owner; the sender physically cannot use the data after sending → no races by construction, without mutexes.
2. **No contention on the data.** A mutex serializes access to one cell (stalls, context switching under contention); a channel transfers whole messages — more parallelism.
3. **A clear data flow** = ease of reasoning and testing (the actor/CSP architectural pattern).

> [!TIP] Rule for choosing
> Channels first (ownership transfer); mutexes/atomics only when sharing data is genuinely necessary (a shared counter, cache, status register). This is verbatim the Rust community's motto: **"share memory by communicating, don't communicate by sharing memory"**.

### Why this way and not otherwise (chapter summary)

| Mechanism | What it closes | Cost |
|---|---|---|
| `Send`/`Sync` + move into `spawn` | data races at the type level | 0 (static) |
| `mpsc` channels | sharing of data at all | message serialization (usually cheap) |
| `Mutex<T>` | shared mutation | hardware locking + context switching under contention |

**Exercises.**

1. Why is `Rc<i32>` not `Send`, while `Arc<i32>` is `Send`? What exactly in the design of the types makes the distinction?
2. Implement a parallel sum of an array via channels (N threads, each processing its own slice) and compare with a version under `Mutex`. Where is the contention?
3. Formulate honestly the boundary of "fearless concurrency": which classes of errors does it NOT close?

<details>
<summary><strong>Solutions</strong></summary>

**1. `Rc` vs `Arc`.**
The difference is in the reference counter. In `Rc` it is an ordinary `usize`: incrementing from two threads is a race (`read-modify-write` without synchronization), so `Rc` is marked non-`Send`/non-`Sync`. In `Arc` the counter is an `AtomicUsize`: the increment/decrement is atomic, there is no race, so `Arc<T>` can be `Send`/`Sync` (provided that `T: Send + Sync`). This is exactly the cost that Chapter 6.5 talks about: thread-safe refcounting is paid for with atomic operations.

**2. Parallel sum.**

```rust
use std::sync::mpsc;
use std::thread;

fn par_sum(data: &[i64], n_threads: usize) -> i64 {
    let (tx, rx) = mpsc::channel();
    let chunk = data.len().div_ceil(n_threads);
    thread::scope(|scope| {
        for i in 0..n_threads {
            let tx = tx.clone();
            let start = i * chunk;
            let end = (start + chunk).min(data.len());
            let part = &data[start..end];      // slice: borrowing without copies
            scope.spawn(move || { tx.send(part.iter().sum::<i64>()).unwrap(); });
        }
    });
    drop(tx);                                  // close the sender
    rx.iter().sum()
}
```

Each thread processes *its own* slice — there is no contention at all (different data). With `Mutex` there would be a shared accumulator, and all threads would fight over a single lock on every iteration (or you'd have to accumulate locally and take the lock once — but then that's already almost channels). Conclusion: "sharing data" is the source of contention; message passing eliminates it. Note `thread::scope` (Rust 1.63+): it allows borrowing `data` without `Arc`, because it guarantees that the threads finish before the scope exits.

**3. The boundary of "fearless".**
Rust guarantees the absence of *data races* and memory corruption. It does **not** catch: deadlocks, livelocks, starvation, logic-level races (a condition check and the subsequent action are not atomic), lost updates under incorrect synchronization, or incorrect memory-ordering semantics with a manual `Relaxed`. All of these are "algorithmic" errors, and they remain the programmer's responsibility in any language.

</details>

---

## Chapter 15. Atomic operations and memory ordering: what the hardware promises

### 15.1. An atomic is a processor instruction, not "compiler magic"

`AtomicUsize`, `AtomicBool`, etc. in Rust are a thin wrapper over **hardware atomic instructions**:

- x86: `lock xadd`, `lock cmpxchg`, `lock bts` — the `lock` prefix locks the cache line for the duration of execution (in effect, taking exclusive ownership of it, which serializes access between cores);
- ARM: `LDXR/STXR` (load-linked/store-conditional) paired with a retry loop;
- all architectures: memory barriers (`mfence`, `dmb ish`) for ordering.

The cost: an atomic operation is 20–100+ cycles versus 1 cycle for an ordinary write, plus "ping-pong" of the cache line between cores (each core takes turns claiming the line for itself). That is why atomics are a tool for **rare** operations (an event counter, a flag), not for hot loops over shared data.

### 15.2. Memory ordering: why "just atomic" is not enough

Atomicity guarantees that an operation will not be torn. But it does **not guarantee ordering** relative to other operations. The reason is the same physics from 2.4: the store buffer and reordering. The classic example (relaxed atomic + ordinary write):

```
Thread 1:                     Thread 2:
data = 42;                    while !ready.load(Relaxed) {}
ready.store(true, Relaxed);   assert_eq!(data, 42);  // may see the OLD data!
```

Without a barrier, thread 2 may see `ready == true` but not yet see the write to `data` (the first thread's store buffer has not drained). This is not a compiler bug — it is the **memory architecture**.

### 15.3. Rust's memory models: what each ordering promises

Rust offers a choice of ordering (the `Ordering` type) — and it is an honest map of what the hardware provides:

| `Ordering` | What it guarantees | Cost on x86 | When it is needed |
|---|---|---|---|
| `Relaxed` | only the atomicity of the operation, without ordering | cheap (1 instruction) | counters where only the final result matters |
| `Acquire` (load) | subsequent operations will not be reordered *before* it | free on x86 (loads are not reordered anyway) | "entry" into a critical section without a lock |
| `Release` (store) | preceding operations will not be reordered *after* it | free on x86 (stores are already ordered) | publishing data after initialization |
| `AcqRel` | `Acquire` for reads + `Release` for writes | a combination | read-modify-write (e.g. `fetch_add`) |
| `SeqCst` | total consistency (a single global order of all operations) | a barrier, the most expensive | when global ordering is required |

An important practical fact: **x86-64 has a relatively strong memory model (TSO, Total Store Order):** stores become visible in program order, and so do loads; only the reordering of "load after store" (store-to-load) is permitted, which is why `Acquire`/`Release` are often free on x86 (only forbidding the compiler to reorder is needed — but not a hardware barrier). **ARM/RISC-V have a weak model** — there the barriers are real and expensive. Rust hides this difference behind a single API, but the *semantics* are what the hardware promises; code must be correct for the weak model, otherwise it will break on ARM (and you, knowing electronics, will appreciate this: it is like races in synchronous circuits without accounting for setup/hold).

> [!WARNING] A classic of errors: "it works on my x86"
> The weak ARM model reorders more aggressively than x86. Code with `Relaxed` and no barriers that "works for years" on an Intel laptop breaks on an ARM server or a phone. This is exactly why the rule below is to use `SeqCst` by default until you have precisely measured that you need a weaker ordering. This is not "being overly cautious" — it is portability.

### 15.4. A practical rule

> [!TIP] The default rule
> By default, use `SeqCst` (safe, predictable, and the cost is tolerable for rare operations). Downgrade to `Acquire`/`Release`/`Relaxed` only when (a) you have profiled and (b) you understand that you don't need the ordering. Optimizing memory ordering is surgery: a mistake here = an intermittent bug on ARM that "works" on x86.

For 95% of tasks, `Mutex` or channels suffice (Chapter 14); atomics are for counters/flags/spinlocks on hot paths with a measured need.

### Why this way and not otherwise (chapter summary)

| Property | The real reason |
|---|---|
| Atomics = hardware instructions | the alternatives (software locks) are more expensive and more complex |
| The choice of `Ordering` | an honest map of the hardware's promises; x86 and ARM differ |
| `SeqCst` by default | safety matters more than micro-optimization before measurement |

**Exercises.**

1. Explain why the `data`/`ready` example breaks on ARM but may "work" on x86. What is the store buffer in this context?
2. Implement an increment counter via `AtomicUsize` with `Relaxed` and compare the performance with `Mutex<u64>` under 8 threads. Where is the win, where is the loss?
3. When is `Acquire`/`Release` needed, and when does `SeqCst` suffice? Formulate the criterion.

<details>
<summary><strong>Solutions</strong></summary>

**1. `data`/`ready` on ARM and the store buffer.**
The store buffer is a write buffer in the core: the write `data = 42` may "get stuck" there while `ready.store(true)` has already become visible to another core. On x86 the order of stores is preserved (TSO), so `data` is usually visible before `ready` — the code "accidentally" works. On ARM the stores may become visible in a different order, and thread 2 will see `ready == true` with an old `data`. The fix is a barrier: `ready.store(true, Release)` in thread 1 and `ready.load(Acquire)` in thread 2 — they order the stores/loads around themselves.

**2. A `Relaxed` counter vs `Mutex`.**
`AtomicUsize::fetch_add(1, Relaxed)` is a single `lock xadd` instruction (on x86), there are no blocking waits, and it scales excellently under contention (although the cache line still "pings"). `Mutex<u64>` involves acquiring/releasing a lock; under contention threads park and wake up (a context switch — microseconds). The win of the atomic is severalfold to tens of times under load. The loss is in rare cases: if *several* consistent operations are needed between increments, a single atomic type is not enough (you need a `Mutex`/`RwLock` or more complex structures).

**3. When to use which.**
`SeqCst` — when a single global order is needed and you don't want to think about the particulars (the default). `Acquire`/`Release` — when there is an explicit scheme of "a producer publishes data, a consumer reads it": a `Release` store after initialization, an `Acquire` load before use. `Relaxed` — when only the final result matters (a counter) and intermediate orderings are not observable. The criterion: if you cannot draw a diagram of "which writes must be visible before which reads", use `SeqCst`.

</details>

---

## Chapter 16. `unsafe`: contracts, invariants, and FFI with C

### 16.1. What `unsafe` really means

The key misunderstanding that needs to be destroyed right away:

> [!IMPORTANT] `unsafe` is not "turning off the checks"
> `unsafe` does **not** mean "there may be an error here" and does **not** turn off checking entirely. `unsafe { ... }` means: "compiler, I take responsibility for upholding the invariants that you usually check — I guarantee that there will be no undefined behavior here".

Inside an `unsafe` block, operations are permitted that are forbidden in safe code:

- dereferencing a raw pointer (`*const T`, `*mut T`);
- calling functions marked `unsafe fn`;
- accessing the fields of a `union`;
- implementing non-`Send`/non-`Sync` traits;
- overriding the global allocators;
- accessing mutable `static` (`static mut`).

Everything else (types, borrows, arithmetic) **continues to be checked**. `unsafe` is a scalpel with a very narrow blade, not "turning off the language".

### 16.2. Why it is needed: encapsulating an untrusted core

The real-world pattern of using Rust in industry (the Linux kernel, drivers, crypto libraries): **a safe API on the outside + a minimal `unsafe` core inside**. An example — a wrapper over a buffer:

```rust
pub struct Buffer { ptr: *mut u8, len: usize }

impl Buffer {
    // SAFE API: the user cannot violate the invariants
    pub fn get(&self, i: usize) -> Option<u8> {
        if i < self.len {
            // SAFETY: i < len, and ptr is valid for len bytes (constructor invariant).
            //         Read-only, no aliases.
            unsafe { Some(*self.ptr.add(i)) }
        } else {
            None
        }
    }
}

// An explicit statement: we guarantee that transferring Buffer between threads is safe.
// SAFETY: ptr points to a buffer uniquely owned by us, there is no sharing.
unsafe impl Send for Buffer {}
```

Here `unsafe` is localized to a few lines with a clear invariant ("`ptr` is valid for `len` bytes, `i < len` is checked"). All the rest of the code is safe and checkable. This is **auditability of safety**: an auditor sees not 100,000 lines of "why there is no UB here", but a few compact `unsafe` blocks with documented invariants. Compare: in C all code is untrusted by default, and auditing is a search for needles in a haystack.

> [!TIP] The `// SAFETY:` comment
> The Rust community has adopted a style: before every `unsafe` block — a comment explaining **why** the necessary invariants hold. This is not a formality: `unsafe` code is a contract, and its justification matters as much as the code itself. Clippy can even require such comments (`clippy::undocumented_unsafe_blocks`).

### 16.3. FFI: why Rust calls C, but not the other way around

Rust is designed for integration with existing C code (and most of the world's code is written in C):

```rust
#[repr(C)]                       // guarantees a memory layout that C understands
#[derive(Debug)]
struct Point { x: i32, y: i32 }

extern "C" {                     // declaration of a C function
    fn abs(input: i32) -> i32;
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{:?}", p);
    unsafe { println!("{}", abs(-3)); }
}
```

- `#[repr(C)]` fixes the layout of the fields in memory (order, alignment) so that C code can read the struct. Without it, Rust may reorder the fields for optimizations — and the C code would read garbage.
- Calling a C function is `unsafe`, because Rust does not know the C code's invariants (can it return a valid pointer? will memory leak?).
- The reverse direction (C calling Rust) is possible, but requires care: a Rust panic must not cross the FFI boundary (that is UB), so at the boundary one usually installs `catch_unwind` or uses `extern "C"` functions that return a `Result`/error code instead of panicking.

> [!CAUTION] A panic across an `extern "C"` boundary
> If a panic "leaks" out into C code, the behavior is undefined (in recent Rust versions this is turned into an `abort` by default — see `-C panic=abort`/`extern "C"` boundaries, but you cannot rely on this). Always catch the panic at the boundary: `std::panic::catch_unwind` or, more cleanly, don't panic in FFI functions at all — return an error code.

This is a bridge to real practice: **most production Rust is either new services or an incremental replacement of C code via FFI**. The language is designed so that this replacement is possible without a "big bang".

### 16.4. A culture of safety: `unsafe` as a conscious debt

Rules accepted in industry:

1. `unsafe` is **technical debt** requiring a justifying comment ("why it is safe here").
2. Minimize the surface: one `unsafe` block per invariant, not smeared across the code.
3. Test the `unsafe` core with fuzzing and sanitizers (Miri — the Rust interpreter that catches UB in `unsafe` code).
4. The safe API must make violating the invariant *inexpressible* for the user (like `Buffer::get` above — the user cannot pass an out-of-bounds index).

### Why this way and not otherwise (chapter summary)

| Property | The real reason |
|---|---|
| `unsafe` = accepting invariants, not "turning off the checks" | narrow responsibility, auditability |
| Encapsulating the `unsafe` core in a safe API | safety for 99% of the code + hardware access for 1% |
| FFI via `#[repr(C)]` + `extern "C"` | integration with the existing C world without UB |

**Exercises.**

1. Implement a safe wrapper over a C array (allocate via `malloc`, provide `Drop` with `free`), localizing all `unsafe` in the constructor and destructor.
2. Why is a Rust panic crossing an FFI boundary into C UB? How can this be avoided?
3. What does Miri do, and why is it important for `unsafe` code?

<details>
<summary><strong>Solutions</strong></summary>

**1. A safe wrapper over `malloc`.**

```rust
use std::ffi::c_void;

extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
}

pub struct RawBuffer {
    ptr: *mut u8,
    len: usize,
}

impl RawBuffer {
    pub fn new(len: usize) -> Option<Self> {
        // SAFETY: malloc returns either a valid pointer or NULL.
        let raw = unsafe { malloc(len) as *mut u8 };
        if raw.is_null() { None } else { Some(RawBuffer { ptr: raw, len }) }
    }

    pub fn get(&self, i: usize) -> Option<u8> {
        if i < self.len {
            // SAFETY: i < len, ptr is valid for len bytes (see new).
            Some(unsafe { *self.ptr.add(i) })
        } else { None }
    }

    pub fn set(&mut self, i: usize, v: u8) -> bool {
        if i < self.len {
            // SAFETY: i < len, ptr is valid; &mut self guarantees uniqueness.
            unsafe { *self.ptr.add(i) = v; }
            true
        } else { false }
    }
}

impl Drop for RawBuffer {
    fn drop(&mut self) {
        // SAFETY: ptr was obtained from malloc in new and has not yet been freed (drop runs once).
        unsafe { free(self.ptr as *mut c_void); }
    }
}
```

All the `unsafe` is in `new`, `get`/`set` (provably bounded), and `Drop`. The user works with a fully safe interface and can neither go out of bounds nor free twice. Note: `RawBuffer` is itself not `Send`/`Sync` by default only if that is safe; here it could be `Send` if the buffer is unique.

**2. A panic across FFI — why UB.**
C does not know about Rust's unwinding mechanism and has no `unwind` tables for the Rust stack frames. If a panic starts unwinding the stack "through" a C frame, the destructors of C++ objects (or simply the expected stack consistency) will be violated, and the behavior becomes undefined. To avoid this: wrap the body of the FFI function in `std::panic::catch_unwind` and return an error code at the exit; or guarantee that the FFI function does not panic (use `Result` internally). Often at the boundary one installs `extern "C" fn` + `#[no_mangle]` + manual panic catching.

**3. What Miri is.**
Miri is an interpreter of MIR (Rust's intermediate representation) that executes the program "virtually" and checks *all* the rules, including those invisible to an ordinary compiler: out-of-bounds accesses to objects (even within a single page!), use of uninitialized memory, overflow in pointer arithmetic, violations of the aliasing model (`Stacked Borrows`/`Tree Borrows`). An ordinary runtime lets such errors pass silently — they become UB. Miri catches them deterministically. That is why `unsafe` code is necessarily run through Miri (`cargo +nightly miri test`) before release.

</details>

---

## Part IV synthesis. The model in a parallel world: the same algebra over threads

Concurrency is the case where a model either generalizes beautifully or falls apart. In Rust the former happened: the rules from Part II were **already** ready for threads, because they don't talk about "threads" but about **simultaneous access**. All that remained was to add the threading dimension.

**What was added.**

- **A data race is not a logic error but a hardware state.** It is defined formally: two threads, ≥1 access is a write, and the "happened-before" relation is absent. At the hardware level this is the store buffer, cache coherence (MESI), and reordering.
- **`Send`/`Sync` are the same ownership and borrowing, but with threads taken into account.** `T: Send` means "the value can be transferred to another thread" (the analogue of move between threads); `T: Sync` — "`&T` can be viewed from different threads" (the analogue of shared borrowing). The compiler infers these traits **from the composition of the type**: if there is a non-atomic counter inside (`Rc`) — the type is not `Send`.
- **Atomics and `Ordering` are a map of what the hardware *actually* promises.** Memory ordering is not "compiler magic" but concrete guarantees of the architecture (x86 is stronger, ARM is weaker). The model honestly hands this map to the programmer.
- **Channels are the preferred path.** Instead of shared memory — the transfer of ownership via messages, in which a race is impossible *by construction*.

**How this fits into the core.** Rule 4 does not introduce a new concept — it **extends** the borrowing rule to the threading dimension:

| Single-threaded (Part II) | Multi-threaded (Part IV) |
|---|---|
| move of a value | `T: Send` — transfer between threads |
| `&T` (many readers) | `T: Sync` — the reference is shared between threads |
| `&mut T` (one writer) | exclusivity + synchronization (`Mutex`, atomics) |
| corruption via aliases | data race |

Hence the famous result: **"fearless concurrency" is not a slogan but the same theorem.** If safe code with threads compiles, there are no data races in it. The compiler proved this with the same means as in the single-threaded case.

**The only loophole is `unsafe`.** When the compiler cannot prove an invariant (for example, when working with "raw" hardware or C code), you **explicitly** take responsibility upon yourself. The key point: `unsafe` does not turn off the model — it merely shifts the *proof* from the compiler to the programmer, leaving it local, visible, and auditable.

**The boundary of honesty.** The model catches *machine* errors (UB, races, memory corruption), but not *algorithmic* ones: deadlocks, "check-and-act" races (TOCTOU), lost updates. This is not a "hole in Rust" — it's simply not what the model talks about. It promises exactly what is expressible in the types.

**The model update.** Axis 4 is reduced to axes 1–3 plus the threading dimension; an explicit "escape hatch" is added:

```mermaid
graph TD
    TH["Threads"] --> S["Send: can be transferred (move between threads)"]
    TH --> Y["Sync: a reference can be shared between threads"]
    S --> SAFE["The same theorem:<br/>safe code without data races"]
    Y --> SAFE
    SAFE -. "compiler couldn't prove it?" .-> UN["unsafe:<br/>the programmer takes responsibility"]
    UN --> AUD["Local, visible, auditable"]
```

**What is not yet closed.** The model is built entirely — from the byte to threads. Part V shows how to use this model in engineering: how to express errors, how to check code with tools, and what a finished project looks like. And Chapter 20 will assemble everything into one short picture.

---

# Part V. Practice

## Chapter 17. The philosophy of errors: panic, `Result`, recovery

### 17.1. A two-component error model

Rust divides errors into two classes with different semantics (see Chapter 10.4):

| Class | Mechanism | Semantics | Example |
|---|---|---|---|
| **Expected failure** | `Result<T, E>` + `?` | "this can happen normally; handle it" | missing file, network timeout, invalid input |
| **Bug — invariant violation** | `panic!` | "the program is broken; it cannot continue" | `v[i]` out of bounds with an explicit index, `unwrap` on `None`, an unreachable branch |

Why this split is a strength rather than a complication: it forces the programmer to **consciously classify every error**. In C everything is lumped into "a return code or −1", and the programmer decides at runtime what to do. In Rust the `Result` type in the signature *documents* that failure is possible, while `panic!` documents that this is a bug. It is a contract visible to the compiler.

### 17.2. The `?` operator: composing errors without unwind

```rust
use std::fs;
use std::io;

fn read_and_parse(path: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let text = fs::read_to_string(path)?;      // io::Error -> Box<dyn Error>
    let n: i32 = text.trim().parse()?;         // ParseIntError -> Box<dyn Error>
    Ok(n)
}
```

`?` compiles into a `match` with an early `Err` return — it is ordinary code, with no stack-unwinding tables (unlike exceptions). Error-type conversion via `From`/`Into` lets you avoid writing a manual converter for every layer.

### 17.3. When `unwrap`/`expect` are acceptable

`unwrap()` on `Err`/`None` = a panic. This is a bug in the program, not a data error. But there are legitimate cases:

1. **Prototype / test** — "I know this is always valid here; if it isn't, I want to see the panic immediately".
2. **Initialization** — state that must be valid by construction (for example, parsing a hardcoded configuration at startup: if it fails, we don't start).
3. **`expect("reason")`** — the same, but with a message: better than a bare `unwrap`, because the panic report contains context.

Rule: **on the production data-handling path — `Result` and `?`; `unwrap` only where failure is impossible by invariant, and preferably via `expect`.**

### 17.4. Panics in threads and recovery

A panic in a child thread does not kill the process — it terminates only that thread (the handle returns `Err` on `join`). To "never crash at all" people use `catch_unwind`, but this is a rare pattern; usually it is better to design things so that no panic occurs (only `Result`). In libraries a panic is never allowed across an FFI boundary (UB, Chapter 16.3).

### 17.5. Custom error types

For libraries — the idiomatic crates:

- `thiserror` — for libraries: you declare an error enum with `#[from]` and get conversions automatically;
- `anyhow` — for applications: a dynamic error with context, convenient for rapid development.

The distinction matters: a library should provide typed errors (`thiserror`), an application — flexible handling (`anyhow`).

**Exercises.**

1. Write a function that reads a configuration with two error sources (IO + parsing) and combine them into a single type via `Box<dyn Error>` and via `thiserror`.
2. Where in this code is `unwrap` acceptable and where is it not: `config.parse()?`, `HashMap::new()`, `Regex::new(r"\d+")`?
3. What happens on a panic inside `thread::spawn` and how do you catch it at `join`?

<details>
<summary><strong>Solutions</strong></summary>

**1. Two error sources.**

```rust
// Option A: Box<dyn Error> (quick, for applications)
fn load_config(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?;   // io::Error
    let cfg: Config = toml::from_str(&text)?;     // parse error
    Ok(cfg)
}

// Option B: thiserror (typed, for libraries)
#[derive(Debug, thiserror::Error)]
enum ConfigError {
    #[error("failed to read file: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid configuration format: {0}")]
    Parse(#[from] toml::de::Error),
}

fn load_config_typed(path: &str) -> Result<Config, ConfigError> {
    let text = std::fs::read_to_string(path)?;   // automatically -> ConfigError::Io
    let cfg = toml::from_str(&text)?;             // automatically -> ConfigError::Parse
    Ok(cfg)
}
```

`thiserror` generates the `Display`, `Error`, and `From` implementations — hence the "free" `?`. Choose A for an application, B for a public library: the caller must be able to match on the error variants.

**2. Where `unwrap` is acceptable.**
- `config.parse()?` — **no**, this is an expected data error, handle it via `?`.
- `HashMap::new()` — **yes**, it does not return `Result` at all (there is nothing to unwrap).
- `Regex::new(r"\d+")` — usually **yes/almost**: the pattern is hardcoded and known to be correct, but it is more correct to use `expect("the regex constant must compile")` or the `once_cell`/`LazyLock` crate to compile it once. A bare `unwrap` hides the cause in the panic report.

**3. Panic in a thread.**
A panic in a spawned thread does not terminate the process; `JoinHandle::join()` returns `Err(Box<dyn Any>)`, which holds the panic payload. The other threads keep running. To get understandable handling:

```rust
let h = std::thread::spawn(|| panic!("trouble"));
match h.join() {
    Ok(_) => println!("the thread ran normally"),
    Err(_) => println!("the thread crashed with a panic"),
}
```

If you need full panic isolation — `std::panic::catch_unwind`, but remember: it does not save you from the `abort` profile and does not replace proper error handling.

</details>

---

## Chapter 18. Tooling and delivery security: cargo, clippy, dependency audit

### 18.1. Cargo: not a "package manager" but a build system with contracts

`Cargo.toml` is a manifest with exact versions and features. The key commands:

- `cargo build` / `cargo build --release` (optimizations, see 18.2);
- `cargo test` (built-in test runner — tests live next to the code in `#[cfg(test)]` modules);
- `cargo clippy` (linter: finds non-idiomatic code and suggests something better);
- `cargo fmt` (formatting — a single style, killing style debates);
- `cargo doc --open` (generating documentation from code);
- `cargo audit` (checking dependencies against known CVEs — a bridge to security).

### 18.2. Build profiles: what changes in the hardware

```toml
[profile.release]
opt-level = 3        # maximum optimization
lto = true           # link-time optimization: inlining across crates
codegen-units = 1    # one code unit = better optimization (slower compilation)
panic = "abort"      # no stack unwinding: smaller binary, for embedded/kernel
```

Each line is about performance or size:

- `lto` lets you inline across crate boundaries (the monomorphization from Chapter 11 works globally);
- `codegen-units = 1` gives the optimizer a holistic view of the program (at the cost of build parallelism);
- `panic = "abort"` removes the unwinding tables (Chapter 10.5) — a smaller binary, but a panic immediately terminates the process (for a server with a supervisor this is fine).

> [!NOTE] The `dev` profile is also worth configuring
> In the debug profile Rust keeps `overflow-checks = true` and `debug-assertions = true` — this catches overflows and errors early. For "almost-release" builds there is the `[profile.release] debug = true` profile or a custom `[profile.bench]`. Combine them: debugging with checks, release fast, but with an understanding of which checks have disappeared.

### 18.3. Delivery security: a security engineer's view

Rust closes the memory-safety class of vulnerabilities in *your* code, but **dependencies** are someone else's code. Here defence-in-depth applies:

1. `cargo audit` — checks `Cargo.lock` against the RUSTSEC database (known Rust vulnerabilities).
2. Version pinning (`Cargo.lock` in the repository for binaries) — reproducible builds, protection against supply-chain attacks (version substitution).
3. Minimizing dependencies: every crate is an attack surface. Before adding one, ask: "is it needed, or is there just 50 lines of code there?".
4. `cargo vendor` — vendoring dependencies into the repository for auditing and offline builds.

This is the same discipline as in any security practice: trust, but verify — except that Rust moves "verify" to the compilation stage for your code, and for someone else's code leaves you auditing tools.

> [!WARNING] Supply chain: the main modern vector
> Even a perfectly safe `unsafe` contract in your code will not save you if a crate dependency does something harmful in `build.rs` or contains a vulnerability. Hence the practices: `cargo audit`, `cargo deny` (licenses + vulnerabilities + duplicates), pinning versions in `Cargo.lock`, minimizing the dependency tree, reviewing `build.rs`.

### 18.4. Testing: built-in as an advantage

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() { assert_eq!(add(2, 3), 5); }
}
```

Tests are part of the same artifact as the code (not a separate project). `cargo test` runs them with panic-catching support (a test "fails" if there was a panic — this lets you test `#[should_panic]`). For property-based testing there is `proptest`/`quickcheck` — a bridge to mathematics: you state an invariant, and the fuzzer looks for a counterexample.

**Exercises.**

1. Configure a release profile with `lto` and `panic = "abort"`; measure the binary size and build time before/after.
2. Add a dependency and run `cargo audit`. What does it find?
3. Write a property test: "for any vector, the sum of the elements is ≥ 0 if all elements are ≥ 0".

<details>
<summary><strong>Solutions</strong></summary>

**1. Profile and size.**
Add a `[profile.release]` section to `Cargo.toml`, rebuild with `cargo build --release`, compare `ls -l target/release/<bin>` before/after, and measure `time cargo build --release`. Usually `lto = true` + `codegen-units = 1` shrink the binary by 10–30% and speed up execution by a few percent, but the build time grows severalfold. `panic = "abort"` additionally trims the unwinding tables.

**2. `cargo audit`.**
Installation: `cargo install cargo-audit`, then `cargo audit`. It checks `Cargo.lock` against the RUSTSEC database and prints advisory records: an identifier (RUSTSEC-XXXX-YYYY), affected versions, severity, and recommendations (update/replace the crate). In a clean project the output is empty — that is the "green" result in CI.

**3. Property test.**

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn sum_non_negative(v in prop::collection::vec(0u32..1000, 0..100)) {
        let s: u64 = v.iter().map(|&x| x as u64).sum();
        prop_assert!(/* the sum of elements ≥ 0 is trivial for unsigned */ true || s >= 0);
    }
}
```

The genuinely non-trivial property worth checking: "the sum matches a naive loop" or "`sort` is idempotent: sort(sort(v)) == sort(v)". The fuzzer will generate hundreds of vectors and find a counterexample if the invariant is violated. Important: property tests check *properties*, not concrete values — this is closer to a mathematical proof than to an example.

</details>

---

## Chapter 19. Capstone project: a mini key–value store

Let's put everything together in one project — `minikv`: an in-memory `String -> String` store with multi-threaded access, serialization to disk, and error handling. The project demonstrates every chapter of the book in practice.

### 19.1. Structure and ownership (Chapters 6–7)

```rust
use std::collections::HashMap;
use std::sync::Mutex;

pub struct Store {
    data: Mutex<HashMap<String, String>>,  // shared state under a mutex
    path: Option<std::path::PathBuf>,      // path to the persistence file (ownership)
}

impl Store {
    pub fn new() -> Self {
        Store { data: Mutex::new(HashMap::new()), path: None }
    }

    pub fn with_path(path: std::path::PathBuf) -> Self {
        Store { data: Mutex::new(HashMap::new()), path: Some(path) }
    }

    pub fn put(&self, key: String, value: String) -> Result<(), KvError> {
        let mut map = self.data.lock().map_err(|_| KvError::Poisoned)?;
        map.insert(key, value);
        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<String> {   // borrowing &str
        let map = self.data.lock().ok()?;
        map.get(key).cloned()                           // an owned copy handed out
    }
}
```

Solutions:

- `Mutex<HashMap>` — shared mutable state between threads (Chapter 14.5); the cost is acknowledged.
- `put` takes `String` by value (ownership moves into the map), `get` takes `&str` by borrowing (read-only, Chapter 7). These are the very ownership contracts from Chapter 6.4.
- `Option<String>` in `get` — a missing key as a type, not NULL (Chapter 10).

### 19.2. Errors and `?` (Chapter 17)

```rust
#[derive(Debug)]
pub enum KvError {
    Io(std::io::Error),
    Poisoned,
}

impl std::fmt::Display for KvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KvError::Io(e) => write!(f, "I/O error: {}", e),
            KvError::Poisoned => write!(f, "mutex poisoned (panic in another thread)"),
        }
    }
}

impl std::error::Error for KvError {}

// Converting io::Error -> KvError: without it the ? operator will not compile
impl From<std::io::Error> for KvError {
    fn from(e: std::io::Error) -> Self { KvError::Io(e) }
}

impl Store {
    pub fn save(&self) -> Result<(), KvError> {
        if let Some(path) = &self.path {
            let map = self.data.lock().map_err(|_| KvError::Poisoned)?;
            // serialization (simplified here: key<TAB>value per line)
            let mut out = String::new();
            for (k, v) in map.iter() {
                out.push_str(k);
                out.push('\t');
                out.push_str(v);
                out.push('\n');
            }
            std::fs::write(path, out)?;   // ? converts io::Error into KvError::Io
        }
        Ok(())
    }
}
```

`?` composes IO and poisoning errors without exceptions (Chapter 17.2). A typed error via an enum is the library style (Chapter 17.5; `thiserror` would make this shorter).

### 19.3. Multi-threading (Chapter 14)

```rust
use std::sync::Arc;
use std::thread;

pub fn concurrent_put(store: Arc<Store>, n: usize) {
    let mut handles = vec![];
    for i in 0..n {
        let s = Arc::clone(&store);          // sharing ownership via Arc
        handles.push(thread::spawn(move || {
            s.put(format!("key{}", i), format!("val{}", i)).unwrap();
        }));
    }
    for h in handles { h.join().unwrap(); }   // wait for all threads
}
```

`Arc<Store>` is an atomic ownership counter for sharing between threads (Chapter 13.4); `move` into the closure transfers ownership of the cloned `Arc` (Chapter 6.2). The compiler guarantees the absence of races via `Send`/`Sync` (Chapter 14.3) — with not a single runtime check.

### 19.4. Tests and audit (Chapter 18)

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_get_roundtrip() {
        let s = Store::new();
        s.put("a".into(), "1".into()).unwrap();
        assert_eq!(s.get("a"), Some("1".to_string()));
        assert_eq!(s.get("missing"), None);
    }
}
```

Run `cargo test`, `cargo clippy`, `cargo audit`. Make sure clippy does not complain about idiomatic style.

### 19.5. What the project demonstrates (chapter checklist)

| Chapter | Where it showed up |
|---|---|
| 6 (ownership) | `put` takes `String`, `get` borrows `&str` |
| 7 (borrowing) | `&self` methods, the `&str` parameter |
| 9 (enum) | `KvError` as a tagged union |
| 10 (Option/Result) | `get -> Option`, `put/save -> Result` |
| 13 (smart pointers) | `Arc`, `Mutex`, a deliberate choice of cost |
| 14 (concurrency) | `thread::spawn` + `Arc`, the `Send`/`Sync` theorem |
| 17 (errors) | `?`, typed errors |
| 18 (delivery) | tests, clippy, audit |

**Final exercises.**

1. Add serialization via `serde`/`bincode` and saving to a binary file; measure the size and speed.
2. Implement a background compactor thread (a periodic `save`) via an `mpsc` channel instead of a mutex on the write path.
3. Profile: where is the bottleneck — the mutex, the allocator, or the cache? Justify the optimization with measurements, not intuition.

<details>
<summary><strong>Solutions</strong></summary>

**1. `serde` + `bincode`.**

```rust
// Cargo.toml: serde = { version = "1", features = ["derive"] }, bincode = "1"
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize)]
struct Snapshot(HashMap<String, String>);

impl Store {
    pub fn save_bin(&self) -> Result<(), KvError> {
        let map = self.data.lock().map_err(|_| KvError::Poisoned)?;
        let bytes = bincode::serialize(&*map).map_err(|e| /* wrap */ KvError::Poisoned)?;
        if let Some(path) = &self.path { std::fs::write(path, bytes)?; }
        Ok(())
    }
}
```

The binary format is more compact than text and parses faster (no parsing of numbers/strings). For a comparison protocol, measure with a `criterion` benchmark: serializing 10⁵ records usually takes tens of milliseconds.

**2. A background compactor via a channel.**
The idea: the write path (`put`) only sends a "change event" to the channel, and a separate thread periodically calls `save`. Then there is no disk write on the hot path. Skeleton:

```rust
enum Event { Changed }

// compactor thread:
for ev in rx.recv() {                 // blocks until an event
    match ev { Event::Changed => { /* debounce + store.save()? */ } }
}
```

`mpsc::Receiver` is thread-safe; the data is not shared but transferred. This is exactly the principle "don't write on the hot path — publish an event".

**3. Profiling.**
Tools: `perf` (Linux), `cargo flamegraph`, `criterion` for microbenchmarks, `heaptrack`/`dhat` for allocations. A typical result for `minikv`: the bottleneck is not the mutex (under uniform load contention is low), but the `String` allocation for each key on insert and the cloning on read. The optimization is `Arc<str>`/string interning or fine-grained `RwLock` shards. The main thing is to justify changes with *measurements*: intuition about the "bottleneck" is almost always wrong.

</details>

---

## Part V synthesis. How the model turns into an engineering discipline

The model is built. Part V is about how to use it every day: how to express errors, how to verify code, and what a finished program looks like.

**What was added.**

- **Errors are divided by meaning, not by syntax.** An expected failure is a value of type `Result` (the caller is obliged to handle it). A bug — an invariant violation — is a `panic!`. These are not "two ways to report an error" but different roles: `Result` is data, `panic` is a signal that the model is broken.
- **Tools do not cancel the model, they work with it.** `cargo fmt`/`clippy` keep the code idiomatic; `cargo test` (including property tests) checks *behavior*; `cargo audit`/`cargo deny` cover **someone else's** code — dependencies, where your static guarantee no longer applies.
- **The `minikv` project brings it all together.** In it you can see how ownership (`put` takes `String`, `get` takes `&str`), generalization (`Option`/`Result`/`enum`), concurrency (`Arc`/`Mutex`, `Send`/`Sync`), and error handling form a single whole — with not a single runtime check for memory correctness.

**Key observation.** The model applies only to **your** code. Beyond its boundary (dependencies, C libraries, hardware) the guarantee ends — and ordinary security discipline begins: minimizing the surface, auditing, sandboxes. This is not a contradiction but an honest boundary: the language guarantees what it compiles.

---
# Part VI. The Full Picture

## Chapter 20. The Complete Map of the Language: A Concept Summary

Everything we examined piece by piece can now be assembled into one short picture. It is not new — it merely compresses the conclusions already drawn. Each thesis below is derived in one of the previous chapters; the references point to where.

### 20.1. One Question, Five Rules, Two Consequences

The entire construction of Rust is an answer to a single question: **"who, when, and how accesses memory?"** — expressed in types and checked by the compiler.

| Rule (axis) | Statement | Source |
|---|---|---|
| 1. Ownership | one owner; `drop` at the end of scope; move, not copy | ch. 6 |
| 2. Borrowing | `&T` XOR `&mut T` — many readers or one writer | ch. 7 |
| 3. Lifetime | a borrow does not outlive the owner | ch. 7 |
| 4. Concurrency | `Send` (transfer) / `Sync` (share) | ch. 14–15 |
| 5. Generalization | the rules hold for parametric types too | ch. 11 |

Two consequences, which are the whole point of the language:

> [!IMPORTANT] The Safety Theorem
> If a program in **safe** Rust compiles, then during its execution the following are impossible: use-after-free, double-free, dangling references, corruption through aliases, and data races. The compiler proves this statically as the satisfiability of a system of constraints on ownership, borrowing, and lifetimes. A program that violates the model **does not compile**.

> [!IMPORTANT] The Zero-Cost Theorem
> All model checks are performed at compile time and generate no machine code. At runtime, only what you explicitly asked for remains: bounds checks where they have not been eliminated, `unwrap`, atomic counters, mutexes, and `RefCell` runtime checks. Abstractions (generics, iterators, `enum`) compile "into nothing".

### 20.2. The Layered Architecture of the Language

The model is conveniently represented as layers — from hardware to engineering. Each layer rests on the previous one and does not cancel it.

| Layer | What it provides | Rust tools | Section |
|---|---|---|---|
| 0. Machine | checks only page access rights | MMU, pages | ch. 1 |
| 1. Values and types | bytes acquire meaning and size | scalars, `[T; N]`, `repr` | ch. 4 |
| 2. Resources and ownership | deterministic deallocation without GC | `move`, `Copy`, `Drop` | ch. 6 |
| 3. Aliases | safety and optimization of aliases | `&`/`&mut`, lifetimes, slices | ch. 7 |
| 4. Generalization | verified abstractions with no overhead | `enum`, `Option`/`Result`, traits, generics, iterators | ch. 8–13 |
| 5. Concurrency | the same discipline over threads | `Send`/`Sync`, atomics, channels | ch. 14–15 |
| — | emergency escape hatch | `unsafe` + FFI | ch. 16 |
| — | engineering scaffolding | `Result`/`panic`, cargo, clippy, audit | ch. 17–18 |

```mermaid
graph TD
    L0["0. Machine: bytes and pages"] --> L1["1. Types: values and representation"]
    L1 --> L2["2. Ownership: resource and its deallocation"]
    L2 --> L3["3. Aliases: borrowing and lifetimes"]
    L3 --> L4["4. Generalization: enum, traits, iterators"]
    L4 --> L5["5. Concurrency: Send / Sync"]
    L3 -. "when it cannot be proved" .-> UNS["unsafe: responsibility on the programmer"]
    L5 -. "when it cannot be proved" .-> UNS
```

### 20.3. Why This Is Not a Set of Disparate "Features" but One Solution

The subtlety for which it was worth building the model: **all five axes are about one relation — ownership of a resource over time.** Therefore they:

- **are orthogonal** — you can change one without breaking the others;
- **compose** — the proof for `&mut [T]` remains valid inside a generic and inside a thread;
- **have no hidden exceptions** — no construct of the safe language violates them "quietly".

Hence the practical rule for reading any Rust code: **ask four questions** — *who is the owner? who borrows? for how long? can this go into a thread?* The answers to them are "understanding" the program.

### 20.4. Three Honest Exits When the Proof Fails

The world does not always fit into static types. Rust does not pretend it can do everything, and it offers exactly three exits — all of them visible:

1. **Make the check runtime.** `RefCell`/`Cell` (single-threaded), `Mutex`/`RwLock`/atomics (multi-threaded), `Result`/`panic` for errors. The model is the same, but the check moves to execution; a violation = a panic, not UB.
2. **Take responsibility explicitly.** `unsafe` — a narrow, local, documented contract: "the invariant that the compiler normally checks, here I guarantee." This is the only place where you can get UB, and therefore the only thing that needs auditing.
3. **Leave it as is.** Often "not proved by the compiler" ≠ "unsafe" — you simply need a different data design that expresses the invariant in types (the technique of "making an invalid state unrepresentable").

### 20.5. Map: Construct → Model Rule

A summary of correspondences — what we arrived at chapter by chapter:

| Rust construct | Which model question it answers | Runtime cost |
|---|---|---|
| `let`, `mut`, shadowing | mutability as a property of the binding | 0 |
| `Copy` / move | a copyable value or a resource | 0 (copy of the header) |
| ownership + `Drop` | deterministic deallocation | 0 |
| `&T` / `&mut T` | access mode and aliases | 0 |
| lifetimes | how long the borrow is valid | 0 |
| `[T; N]` / `&[T]` | length as part of the value | 0 / 1 comparison (often eliminated) |
| `Vec<T>` | contiguity and amortized growth | ptr+len+cap |
| `enum` + `match` | "either-or" + exhaustiveness of the match | discriminant |
| `Option`/`Result` | emptiness and error as types | 0 (niche) / tag |
| traits + generics | generalization while preserving verification | 0 (monomorphization) |
| `dyn Trait` | dynamic generalization | vtable |
| iterators/closures | composition fused into a loop | 0 |
| `Box`/`Rc`/`Arc` | heap, shared ownership | explicit, visible |
| `Send`/`Sync` | shareability between threads | 0 (static) |
| atomics / `Ordering` | the hardware's memory promises | 20–100 cycles |
| `unsafe` | manual proof of an invariant | 0 (responsibility is yours) |

### 20.6. The Bottom Line in One Paragraph

**Rust is a language that turns memory safety from a programmer's discipline into a mathematical property of the type system.** It does this with five orthogonal rules (ownership, borrowing, lifetimes, thread shareability, generalization), checked by the compiler as a single system of constraints. The satisfiability of these constraints implies the absence of an entire class of vulnerabilities, and their static nature implies zero runtime cost. When a proof fails, the language does not "switch off" the check but forces you to choose explicitly: a runtime check or `unsafe` responsibility. Everything else — from `Vec` to channels — is merely a consequence of this single idea, unfolded for the practitioner's convenience.

> [!TIP] If you remember only one thing
> Keep the picture from 20.2 and the four questions from 20.3 in mind. Any "oddity" of Rust — a borrow error, the absence of implicit conversions, the ban on `Rc` in a thread — is all answers of the same model to these four questions.

Next come the appendices: a brief glossary (A), a "decoder" of typical compiler errors (B), a summary of costs (C), and a one-page cheat sheet of the model (D).

---

# Part VII. Practicum: Creative Assignments

Chapters give understanding, and the practicum gives skill. The assignments below are arranged so that each topic is viewed **from different angles**: measure, design, break, prove, defend. This is not "solve the equation" but small research projects. Ready-made solutions are in **Appendix F**, and working code is in the `solutions/` directory (see the Introduction).

> [!TIP] How to work
> Create a branch/sandbox and write your own code before peeking at the answer. For each assignment, first try to **predict** the outcome (a compiler error? a panic? a number?), then run it and compare. It is precisely the discrepancy between prediction and reality that constitutes learning.

## Practicum I. The Machine, the Cost of Memory, Safety

**E-I.1. Locality in practice.**
Take `examples/ch01_memory_model.rs`. Confirm the thesis about the cache **quantitatively**: build a table of "size N → time" for (a) traversing a `Vec`, (b) a linked list, (c) traversing a matrix "by rows" versus "by columns". Find at what N the gap becomes noticeable and explain it in terms of L1/L2/L3 sizes.

**E-I.2. A safe `copy_name`.**
Write a function `safe_copy(dst: &mut [u8], src: &[u8]) -> usize` that copies no more than fits and returns the number of bytes copied. Prove in three ways that overflow is impossible: (1) by the type (the length is part of the slice), (2) by running it with a deliberately long `src`, (3) on godbolt — show that the bounds check here is not superfluous but built into `copy_from_slice`.

**E-I.3. An overflow detector.**
Compare `wrapping_add`, `checked_add`, `saturating_add`, `overflowing_add` for the edge values of `u8`. Make a table. Then write **one** function that safely adds two `i64` from an untrusted source and returns not "a number or −1" but an explicit result. Explain why this signature is better than the C one.

**E-I.4. A security viewpoint.**
Take any real memory-safety CVE (for example, from the list in Chapter 2). For it: (a) determine which of the four classes of errors it was; (b) formulate the Rust model rule that would have prevented it; (c) at which **stage** — compilation or runtime — this would have happened. Write it up in 1 page.

## Practicum II. The Core of the Model

**E-II.1. One list — three ways.**
Implement a doubly linked list in three ways: (a) an **arena** — nodes in a `Vec`, references by `usize` indices; (b) `Rc<RefCell<Node>>`; (c) `unsafe` with raw pointers. Compare: amount of code, readability, operation cost, number of runtime checks. Formulate a selection criterion.

**E-II.2. Prove non-overlap.**
Implement an operation that mutates two **different** parts of a single slice (`split_at_mut`). Explain why the compiler allows this but does not allow two `&mut` to one element. Try to get the same functionality via `unsafe` — and find exactly what you will have to prove by hand.

**E-II.3. Parse-don't-validate.**
Design a type `NonEmptyPassword` that cannot be created invalid: the check of length/emptiness happens **once** in the constructor, and the functions downstream accept the already-validated type. Show that "forgetting to check" in client code is impossible. Give one more example of such typing (a phone number, a port range, base64).

**E-II.4. The niche as a puzzle.**
Prove that `Option<&T>` and `&T` are the same size, while `Option<i32>` is not. Find **three** of your own types with a "hole" in the value space (a niche) and explain which bit patterns are forbidden in them. Bonus: why is `Option<String>` = `String`?

## Practicum III. Abstractions

**E-III.1. Your own iterator.**
Implement `Iterator` for a sequence (Fibonacci numbers, primes, an infinite spiral). Collect the first N via `.take(N).collect()`. On godbolt, compare the code of your iterator with a manual loop and make sure the adapters compiled "into nothing".

**E-III.2. Static versus dynamic.**
Write two versions of one algorithm: a generic (monomorphization) and `&dyn Trait` (vtable). Compare (a) execution time at large N, (b) binary size (`ls -l target/release/...`). Explain why the gap is **larger** than "the cost of an indirect call" — what else does the compiler lose.

**E-III.3. An expression parser.**
Implement recursive descent for arithmetic (`+ - * /` and parentheses) on `enum Expr` with a full `match`. Then **add** a variant (for example, `Neg` for unary minus) and track how many places the compiler forced you to fix. Draw a conclusion about exhaustiveness of `match` as a refactoring tool.

**E-III.4. Object safety.**
Implement a trait with a method returning `Self` and make sure `dyn` does not compile for it. Rework the trait so that it becomes object-safe. Explain the connection to the structure of the vtable.

## Practicum IV. Concurrency

**E-IV.1. Three ways to sum.**
Sum a large array in parallel in three ways: channels, a `Mutex` (one lock per thread), and an atomic. Measure the time. Where does contention arise and why is there less of it where each thread accumulates locally? Suggest how to speed up the worst case.

**E-IV.2. Memory ordering.**
Implement a counter on `AtomicU64` and compare `Relaxed` / `AcqRel` / `SeqCst` by performance on your platform. Then implement correct data publication (a `Release` flag + an `Acquire` read) and show where `Relaxed` gives a race. Formulate your own selection rule.

**E-IV.3. FFI under Miri.**
Write a safe wrapper over a C function (for example, `strlen`), localizing all of the `unsafe`. Run it under `miri` and describe the invariant you guarantee. Try to deliberately violate the invariant (pass an invalid pointer) — will Miri catch it?

**E-IV.4. The race that won't happen.**
Describe in C (pseudocode) a data race of two threads on a shared counter. Then write the analogue in Rust and make sure it **does not compile** without synchronization. Explain which model rule worked and at which stage.

## Practicum V. Engineering and Delivery

**E-V.1. `minikv` with a log.**
Extend the `minikv` project with an append-only log (WAL): every `put`/`delete` is appended to disk, and on startup the log is replayed. Make sure the data survives a restart. Think through partial writes at the end of the log.

**E-V.2. CI as code.**
Set up continuous integration (`cargo fmt --check`, `clippy -D warnings`, `test`, `audit`). Describe which classes of defects each step protects against and why `clippy` with `-D warnings` is more useful than "warnings can be ignored".

**E-V.3. Optimization by measurement.**
Profile `minikv` under load. Find the bottleneck **by measurement** (profiler/benchmark), propose and apply an optimization, show "before/after". Separately check whether readability and safety have gotten worse.

> [!IMPORTANT] The point of the practicum
> Each assignment deliberately requires looking at the topic **from more than one angle**: measure (cost), design (types), break (boundaries), prove (invariants), defend (security). This is how knowledge turns from "I understood" into "I can do it". Solutions are in Appendix F; consult them **after** your own attempt.

---

# Appendices

## Appendix A. Glossary: Hardware Terms ↔ Rust Terms

| Hardware / OS / security term | Rust term | Connection |
|---|---|---|
| Register, flip-flop cell | Local variable in a stack frame | the value lives in a register/stack if the compiler decides so |
| Cache line (64 B) | Contiguous `Vec<T>` / `[T; N]` | linear memory = locality = cache hit |
| Virtual memory page | Heap region (`Vec`, `String`) | the allocator manages pages through the kernel |
| System call (syscall) | `std::fs`, `std::net` | wrappers over syscalls; buffering minimizes their number |
| Memory leak (C) | Impossible in safe code | ownership + deterministic `Drop` |
| Dangling pointer / use-after-free | Inexpressible in safe code | the borrow checker forbids it statically |
| Data race (MESI/store buffer) | Does not compile without sync | `Send`/`Sync` + borrowing rules |
| Buffer overflow | Panic or proved impossible | indices + bounds checks / bounds-check elimination |
| NULL dereference | `Option<T>` instead of NULL | emptiness as a type, niche = 0 bytes |
| Timing channel (Spectre) | (outside the scope of the language) | a hardware problem, not solved by the language |

## Appendix B. A Decoder of Rust Compiler Errors

The most frequent messages and what they actually mean:

1. **`cannot move out of ... because it is not Copy`** — you are trying to move a value that owns a resource out of a context where it is needed in full. Solution: borrow (`&`/`&mut`) or clone (`clone()`) if the semantics allow.
2. **`borrow of moved value`** — you used a value after transferring ownership (Chapter 6.2). Solution: pass by reference or recreate it.
3. **`cannot borrow as mutable because it is also borrowed as immutable`** — the rule "`&mut` XOR `&`" is violated (Chapter 7.1). Solution: separate the borrows into different scopes or use `RefCell`/`split_at_mut`.
4. **`value does not live long enough`** — a reference outlives its owner (Chapter 7.3). Solution: return the value from the block or change the order of creation.
5. **`the trait bound T: Send is not satisfied`** — the type cannot be sent into a thread (Chapter 14.3). Solution: use `Arc` instead of `Rc`, channels instead of shared memory.
6. **`mismatched types: expected X, found Y`** — an explicit type incompatibility (Chapter 4.6, there are no implicit conversions). Solution: an `as` cast or a conversion method (`try_into`).
7. **`non-exhaustive match`** — the `match` does not cover all variants of the enum (Chapter 9.3). Solution: add branches or a `_ =>` (deliberately).
8. **`E0308 / E0277` (the type does not implement the trait)** — you forgot to implement the needed trait (`Clone`, `Debug`, `PartialOrd`). Solution: `#[derive(...)]` or a manual implementation.

Every error is not "the compiler being capricious" but a **counterexample to a safety invariant**. Understanding these messages is 80% of the path in Rust.

## Appendix C. Summary Table: Construct → Runtime Cost → Why

| Construct | Runtime cost | Why it is needed (the real reason) |
|---|---|---|
| Ownership + move | 0 (copy of the header on assignment) | deterministic deallocation without GC; closing off double-free/use-after-free |
| Borrowing `&`/`&mut` | 0 | static alias analysis; enables vectorization; closing off dangling |
| `Option<T>` (for references) | 0 bytes (niche) | emptiness as a type instead of NULL |
| `Result` + `?` | 0 (an ordinary `match`) | errors in the type; early return without unwind |
| Generics (monomorphization) | 0 (but the binary grows) | inlining, vectorization for a specific type |
| `dyn Trait` | indirect call + 8 B/pointer | heterogeneity, a small binary |
| Iterators | 0 (fused into a loop) | expressiveness + bounds safety with no cost |
| `Vec` push with doubling | amortized O(1) | minimum calls to the allocator; linear memory for the cache |
| `Rc`/`Arc` | non-atomic/atomic counter | shared ownership when a DAG is needed |
| `Mutex` | hardware lock + context switch under contention | shared mutation between threads |
| Atomics with `Ordering` | 20–100 cycles + ping-pong | counters/flags without a mutex |
| `panic!` | stack unwinding or abort | deterministic termination instead of UB |
| `unsafe` | 0 (but responsibility is yours) | access to hardware/FFI with isolation of untrusted code |

---

## Appendix D. Rust in One Spread: A Cheat Sheet of the Model

A one-page summary of the whole book. If you have forgotten the details — start here and follow the references.

**Central question:** *who, when, and how accesses memory?*

**Five rules (axes):**

1. **Ownership** — one owner; `drop` on leaving the scope; transfer = move, not copy; `Copy` — only for types without a resource. → *who frees*
2. **Borrowing** — `&T` XOR `&mut T`: many readers **or** one writer. → *who looks and how*
3. **Lifetime** — a borrow does not outlive the owner. → *for how long*
4. **Concurrency** — `Send` (send into a thread) / `Sync` (share `&T`). → *can it go into a thread*
5. **Generalization** — the rules are checked for parametric types too. → *how to generalize*

**Two consequences:** *safety* (safe code without UAF/double-free/dangling/races) and *zero cost* (checks only in the compiler).

**Four questions when reading any code:** who is the owner? who borrows? for how long? will it go into a thread?

**Mnemonic rules:**

- By default — the **stack**, the heap — deliberately. *(heap = allocation + cache misses)*
- By default — **signed integers**; unsigned — for indices and modular arithmetic mod 2ⁿ.
- By default — **immutability** (`let`); `mut` is a visible decision.
- First **ownership/borrowing**, then `Rc`/`Arc`; first **channels**, then `Mutex`.
- First **static (generics)**, then `dyn Trait`; first `SeqCst`, then a weaker `Ordering`.
- Expected failure → `Result`; violated invariant → `panic!`; not proved by the compiler → `unsafe` (a **last** resort).

**Three exits when the proof fails:**

| Situation | Tool | Cost |
|---|---|---|
| internal mutability needed (1 thread) | `Cell`/`RefCell` | runtime check, panic on violation |
| need to share mutable state between threads | `Mutex`/`RwLock`/atomics | locking / atomic operations |
| access to hardware, FFI, an inexpressible invariant | `unsafe` | 0 at runtime, **all responsibility on you** |

**Common errors and what they mean:**

- `cannot borrow … as mutable` → rule 2 violated (`&`/`&mut`).
- `value does not live long enough` → rule 3 violated.
- `borrow of moved value` → used after a move (rule 1).
- `Rc` in `spawn` does not compile → rule 4: `Rc` is not `Send`, you need `Arc`.

**How the language is structured — in layers:** machine → types → ownership → aliases → generalization → concurrency, plus the `unsafe` exit and engineering scaffolding. See Chapter 20.2.

**The main idea:** Rust is not "a complex language with rules" but **one idea**, unfolded consistently: *make memory safety a property of types rather than a discipline, and do not pay for it at runtime*.

---

## Appendix E. An Overview of the Syntax and Key Language Features

This section is a map of the **surface of the language**: what is written how, what it means, and where the reason is explained. It does not replace the chapters (those contain the "why"); it serves as a guide and a reference. Each subsection ends with a reference to the chapter that examines the reasons.

> [!TIP] How to use it
> You have read a chapter — come back here to see its construct in the general syntax of the language. Or the other way around: you found an unfamiliar notation in someone else's code — find it here by keyword and go to the explanation.

### E.1. Program Structure: Crates, Modules, Visibility

A Rust program is a **crate** (the unit of compilation). A crate consists of **modules** (`mod`), forming a tree. Visibility is regulated by `pub`.

```rust
// crate.rs — the crate root
mod geometry {                 // a nested module
    pub struct Point {         // a public struct
        pub x: f64,            // a public field
        y: f64,                // a private field (by default)
    }

    impl Point {
        pub fn new(x: f64, y: f64) -> Self {   // Self = Point
            Point { x, y }                       // shorthand field notation
        }
    }
}

use geometry::Point;           // importing a path via ::
// path forms: crate::geometry::Point (from the crate root),
//               super::... (parent module), self::... (current)
// use super::sibling::Thing;  // example of importing from a sibling module

fn main() {
    let p = Point::new(1.0, 2.0);
    let _ = p.x;               // ok: the field is public
    // let _ = p.y;            // error: the field is private
}
```

- Paths: `crate`, `super`, `self`, `::` (the separator).
- Visibility: `pub`, `pub(crate)`, `pub(super)`, `pub(in path)`; by default — private to the module.
- Attributes: outer `#[...]` (on an item) and inner `#![...]` (on the whole module/crate).
- Doc comments: `///` (documents the following item) and `//!` (documents the containing module).

→ *The module system is outside the memory model; see Chapter 18 (build, crates).*

### E.2. Items

Everything declared at the top level is an **item**:

| Item | Purpose | Example |
|---|---|---|
| `fn` | function | `fn f(x: i32) -> i32 { x + 1 }` |
| `struct` | struct (record) | `struct S { a: u8 }` |
| `enum` | tagged union | `enum E { A, B(u32) }` |
| `union` | raw union (only for FFI) | `union U { i: u32, f: f32 }` |
| `trait` | interface/contract | `trait T { fn m(&self); }` |
| `impl` | implementation of methods/traits | `impl S { fn f(&self) {} }` |
| `const` / `static` | compile-time constant / global variable | `const N: usize = 8;` |
| `type` | type alias | `type Bytes = Vec<u8>;` |
| `mod` / `use` | module / import | `mod m; use m::T;` |
| `extern` | external block (FFI) | `extern "C" { fn abs(i: i32) -> i32; }` |

→ *`enum` — Chapter 9; `trait`/`impl` — Chapter 11; `union`/`extern` — Chapter 16.*

### E.3. Bindings, Mutability, Shadowing

```rust
let x = 5;              // an immutable binding
let mut y = 5;          // mutable
y += 1;
let x = x + 1;          // shadowing: a new binding under the same name
let s: u32 = "5".parse().unwrap();   // an explicit type annotation

// let ... else (Rust 1.65+): early exit if the pattern did not match
let Ok(n) = "42".parse::<i32>() else { return; };
```

- The type is inferred, but everything is **explicit** where it matters (signatures). There are no implicit conversions.
- `mut` is a visible "permission to change", not a property of the value.

→ *Why immutability by default — Chapter 4.4; shadowing — in the same place.*

### E.4. Expressions and Statements

Almost everything is an **expression** that has a value. A semicolon turns an expression into a statement (discarding the value).

```rust
let a = if cond { 1 } else { 2 };       // if — an expression (there is no ternary ?:)
let b = { let t = 3; t * t };           // a block — an expression

let mut n = 0;
loop { n += 1; if n == 3 { break n; } } // loop — an expression, break with a value
while n > 0 { n -= 1; }
for i in 0..10 { println!("{i}"); }     // 0..10 — a range (half-open)

match value {                            // match — an expression, a full match is required
    0 => "zero",
    1..=9 => "digit",
    _ => "other",
}
```

- There is no `++`/`--`, no ternary `?:`, no `switch` with fallthrough — only `match`.
- A statement without a `;` at the end of a block = the block's return value.

→ *A function as an expression — Chapter 5.2; exhaustiveness of `match` — Chapter 9.3.*

### E.5. Types

| Type | Example | Note |
|---|---|---|
| Scalars | `i32 u64 f64 bool char` | `char` — 4 bytes, Unicode (ch. 4.1) |
| Tuple | `(i32, f64, char)` | fixed length, different types |
| Array | `[u8; 32]` | fixed length, stack (ch. 4.5) |
| Slice | `&[u8]`, `&mut [u8]` | a "fat" pointer ptr+len (ch. 7.4) |
| Reference | `&T`, `&mut T` | borrowing (ch. 7) |
| Raw pointer | `*const T`, `*mut T` | only in `unsafe` (ch. 16) |
| Function pointer | `fn(i32) -> i32` | not a closure (ch. 12) |
| Dynamic | `&dyn Trait`, `Box<dyn Trait>` | vtable (ch. 11) |
| `impl Trait` | `impl Iterator<Item=u8>` | an anonymous concrete type |
| Bottom type | `!` | "never" (ch. 5.5) |
| Placeholder | `_` | "infer it yourself" |

```rust
let t: (i32, char) = (1, 'я');
let a: [u8; 3] = [1, 2, 3];
let s: &[u8] = &a[..];
let r: &i32 = &t.0;
let f: fn(i32) -> i32 = |x| x + 1;
```

→ *Representation of types in memory — Chapter 4.*

### E.6. Patterns

A pattern is a "shape" to which a value is matched. It is used in `let`, `match`, `if let`, function parameters, and `for`.

```rust
let (x, y) = (1, 2);                     // tuple destructuring
let Point { x, y } = p;                  // struct destructuring
match msg {
    Msg::Text(s) => println!("{s}"),     // binding the variant's data
    Msg::Pair(a, b) if a > b => { }      // guard: an additional condition
    Msg::Pair(..) => { }                 // .. ignores the rest
    1..=9 => { }                         // a range pattern
    _ => { }                             // wildcard: "anything"
}
let &v = &5;                             // dereferencing in a pattern
if let Some(n) = maybe { /* ... */ }     // a pattern in a condition
while let Some(top) = stack.pop() { }    // a loop over a pattern
```

Useful forms: `ref`/`ref mut` (take by borrowing), `@` (binding + check), `|` (alternative).

→ *Exhaustiveness and case analysis — Chapter 9.3.*

### E.7. Generics, Traits, Constraints

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T { /* ... */ }   // bound in <>
fn largest2<T>(list: &[T]) -> &T where T: PartialOrd { }    // bound in where

trait Summary {                          // trait
    fn summarize(&self) -> String;       // a required method
    fn short(&self) -> String { self.summarize() }   // a default method
    type Output;                         // an associated type
}

impl Summary for Article { /* ... */ }
impl<T: Summary> Summary for Vec<T> { /* ... */ }   // a generic implementation

fn make() -> impl Iterator<Item = u8> { (0..3).map(|x| x as u8) }  // impl in the return
let v: Vec<u8> = Vec::<u8>::new();       // turbofish ::< > when ambiguous
```

→ *Monomorphization versus vtable — Chapter 11.*

### E.8. Ownership and Lifetimes in the Syntax

```rust
fn f(s: &str) -> &str { s }              // borrowing
fn g(s: &mut String) { s.push('!'); }    // mutable borrowing

struct Ref<'a> { data: &'a [u8] }        // lifetimes in a struct
fn first<'a>(x: &'a [u8], y: &[u8]) -> &'a [u8] { x }  // an explicit link: the output lives as long as x
fn only(x: &str) -> &str { x }           // elision: one input → it goes to the output
// fn bad(x: &str, y: &str) -> &str { x }  // ERROR: two inputs — where does the lifetime come from?
```

**Lifetime elision rules:**
1. Each "omitted" reference in the arguments gets its own lifetime parameter.
2. If there is exactly one input lifetime — it is assigned to all outputs.
3. If there is a `&self`/`&mut self` — its lifetime is assigned to the outputs.

→ *Borrowing rules — Chapter 7; why this enables optimizations — 7.2.*

### E.9. Error Handling

```rust
fn read_n(path: &str) -> Result<i32, std::io::Error> {
    let text = std::fs::read_to_string(path)?;   // ? — early return of Err
    let n: i32 = text.trim().parse().map_err(|e| std::io::Error::new(
        std::io::ErrorKind::InvalidData, e))?;
    Ok(n)
}

if let Ok(n) = read_n("x") { println!("{n}"); }
let v = read_n("x").unwrap_or(0);            // a default value
```

- Expected failures → `Result`/`Option`; invariant bugs → `panic!`, `unwrap`, `expect` (ch. 17).

→ *The philosophy of errors — Chapters 10 and 17.*

### E.10. Closures and Iterators

```rust
let add = |a: i32, b: i32| a + b;        // a closure
let mut count = 0;
let mut inc = || count += 1;             // capture by &mut
let owned = move || println!("{}", count); // capture by value (move)

let sum: i32 = (1..=5).filter(|x| x % 2 == 1).map(|x| x * x).sum();
let v: Vec<i32> = (1..=5).collect();
```

Traits: `Fn` (reads), `FnMut` (changes), `FnOnce` (consumes what was captured).

→ *Why this is no slower than loops — Chapter 12.*

### E.11. Concurrency

```rust
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}};
use std::thread;

let counter = Arc::new(AtomicUsize::new(0));
let c = Arc::clone(&counter);
let h = thread::spawn(move || { c.fetch_add(1, Ordering::Relaxed); });
h.join().unwrap();

let data = Arc::new(Mutex::new(vec![]));   // shared mutable
data.lock().unwrap().push(1);

let (tx, rx) = std::sync::mpsc::channel(); // a channel (transfer of ownership)
tx.send(42).unwrap();
assert_eq!(rx.recv().unwrap(), 42);
```

→ *`Send`/`Sync`, races, and memory ordering — Chapters 14–15.*

### E.12. `unsafe` and FFI

```rust
#[repr(C)]                                // a layout compatible with C
struct Point { x: i32, y: i32 }

extern "C" { fn abs(i: i32) -> i32; }     // declaring a C function

let p = Point { x: 0, y: 0 };
let raw: *const i32 = &p.x;
let x = unsafe { *raw };                  // dereferencing a raw pointer — unsafe
let y = unsafe { abs(-3) };               // calling an unsafe function
```

→ *Contracts and invariants of `unsafe` — Chapter 16.*

### E.13. Macros

```rust
macro_rules! twice {                      // a declarative macro
    ($e:expr) => { { $e; $e; } };         // expands into a block expression
}

fn main() {
    twice!(println!("hello"));            // a macro is called as !(), ![], !{}
    println!("{}", 42);
}

#[derive(Debug, Clone, PartialEq)]        // a procedural derive macro
struct S { a: u8 }
```

- Macros expand **before** compilation; the call syntax is a name + `!` + one of three bracket types.

→ *Macros are mentioned in Chapter 12 (closures vs macros) and throughout the examples (`println!`, `vec!`, `format!`).*

### E.14. Attributes, Configurations, Tests

```rust
#[inline]                                 // a hint to the optimizer (ch. 5.4)
#[allow(dead_code)]                       // diagnostic level
#[cfg(test)]                              // conditional compilation
mod tests {
    use super::*;
    #[test]
    fn it_works() { assert_eq!(2 + 2, 4); }
}

#[cfg(feature = "serde")]
use serde::Serialize;
```

→ *Profiles, `cfg`, testing — Chapter 18.*

### E.15. Features That Surprise You After C/Java

These are "language features" in the purest sense: the things you will **not** find in Rust the way you are used to.

| Expectation from C/Java | In Rust | Why |
|---|---|---|
| implicit type conversions | only explicit ones (`as`, `try_into`) | visibility of every conversion (ch. 4.6) |
| ternary `?:` | `if` is an expression | everything is an expression (ch. 5.2) |
| `switch` with fallthrough | `match` without fallthrough, exhaustive | case analysis, exhaustiveness (ch. 9.3) |
| `++`/`--` | none; `+= 1` | no "hidden" side effects |
| `null` | `Option<T>` | emptiness as a type (ch. 10) |
| exceptions/`try` | `Result` + `?` | errors are values (ch. 10, 17) |
| classes and inheritance | traits + composition | no vtable hierarchies by default (ch. 11) |
| garbage collector | ownership + `Drop` | determinism, zero cost (ch. 6) |
| mutability by default | `mut` explicitly | optimizations + reasoning (ch. 4.4) |
| `a.b` for accessing a field and a method | `a.b` — a field, `a::b` — a path | the distinction between data and namespaces |
| a string is a pointer | `&str` vs `String` | borrowing vs ownership (ch. 8.4) |
| integer overflow — "whatever happens" | panic (debug) / wrapping (release) | determinism instead of UB (ch. 4.2) |
| `union` by default | `enum` by default, `union` only in `unsafe` | safety first (ch. 9, 16) |

### E.16. A Mini-Example: Everything Together

A program that contains almost every construct from this section:

```rust
use std::collections::HashMap;

#[derive(Debug, Clone)]                    // E.13, E.14
enum Event {
    Set(String, i32),
    Clear,
}

struct Store {                             // E.2
    data: HashMap<String, i32>,            // E.5
}

impl Store {                               // E.2
    fn new() -> Self { Store { data: HashMap::new() } }

    fn apply(&mut self, ev: &Event) -> Option<i32> {   // E.8, E.9
        match ev {                                     // E.4, E.6
            Event::Set(k, v) => self.data.insert(k.clone(), *v),
            Event::Clear => { self.data.clear(); None }
        }
    }
}

fn main() {
    let mut s = Store::new();
    let events = vec![                                  // E.13 (vec!)
        Event::Set("a".into(), 1),
        Event::Set("b".into(), 2),
        Event::Clear,
    ];
    for ev in &events {                                 // E.4, E.6
        let prev = s.apply(ev);                         // E.3
        if let Some(v) = prev {                         // E.6
            println!("overwritten: {v}");               // E.13 (println!)
        }
    }
    assert!(s.data.is_empty());
}
```

### E.17. An Index by Keyword

| Keyword / symbol | Meaning | Chapter |
|---|---|---|
| `let`, `mut`, `const`, `static` | bindings and constants | 4.4 |
| `fn`, `->`, `return` | functions | 5 |
| `struct`, `enum`, `union` | composite types | 9 |
| `impl`, `trait`, `dyn`, `where` | abstractions | 11 |
| `&`, `&mut`, `'a`, `'_` | borrowing and lifetimes | 7 |
| `match`, `if let`, `while let`, `_`, `..`, `@` | patterns | 9 |
| `?`, `Result`, `Option`, `panic!` | errors | 10, 17 |
| `Box`, `Rc`, `Arc`, `Cell`, `RefCell`, `Mutex` | smart pointers | 13 |
| `Send`, `Sync`, `Atomic*`, `Ordering` | concurrency | 14–15 |
| `unsafe`, `extern`, `repr`, `no_mangle` | FFI and the untrusted core | 16 |
| `macro_rules!`, `#[derive]`, `#[cfg]` | macros and attributes | 18 |
| `#[test]`, `assert*!`, `debug_assert*!` | tests | 18 |

> [!NOTE] Rust's syntax is a consequence of the model, not a separate set of rules
> Almost every "oddity" from E.15 is not a matter of taste but a direct consequence of the five rules from Chapter 20: ownership, borrowing, lifetimes, thread shareability, and generalization. Once you understand the model, you will *predict* the syntax rather than memorize it.

---

## Appendix F. Practicum: Answers and Solutions

Here are the solutions to the assignments of Part VII. They are **separated** from the prompts deliberately: try it yourself first, then check. The working code of the solutions is in `solutions/` (how to run it — see the Introduction). Each assignment has a corresponding answer file.

### Practicum I (`solutions/part1_machine.rs`)

**E-I.1.** The expected picture: traversing a `Vec` — consecutive addresses, one cache line per 8 `u64`s; with a list, each node is a separate allocation, so almost every step misses L1/L2 and often misses the TLB. The gap becomes noticeable already at tens of thousands of nodes and grows with N until it exceeds L3 (tens of MB). A matrix "by columns" with `R=C=2048` hits the cache on every access (a stride of `C·8` bytes), although the algorithmic complexity of both versions is the same — O(n). Conclusion: the cost is determined by **memory access**, not by the number of operations. A subtlety that the solution catches: a long list of `Box`es cannot be dropped recursively (it will overflow the stack) — free it iteratively.

**E-I.2.** The key: the length of `dst` is part of the type `&mut [u8]`, so going out of bounds is **inexpressible**; `dst[..n].copy_from_slice(&src[..n])` with `n = min(dst.len(), src.len())` makes the operation total. In C, the length is a convention that is easy to forget; here there is nothing to forget. When there is not enough space, the function simply copies less and reports how much it copied — without UB.

**E-I.3.** The table for `u8` (for example, `255 + 1`): `wrapping` → 0, `checked` → `None`, `saturating` → 255, `overflowing` → (0, true). All four are **defined** by the standard (unlike C, where signed overflow is UB). A safe function for untrusted input should return not a "magic −1" but a typed result (`Result`/`Option`) — then the compiler will force you to handle the overflow instead of forgetting about it.

**E-I.4.** Any memory-safety CVE is a violation of one of four rules: `spatial` (no bounds), `temporal` (a dangling pointer), `aliasing` (incompatible aliases), `data race` (no happens-before). The model rule (ownership / borrowing / lifetime / `Send`+`Sync`) closes off the class **at compile time** for safe code. The phrasing "which stage" matters: it is precisely the static nature that distinguishes Rust from runtime sanitizers.

### Practicum II (`solutions/part2_core.rs`)

**E-II.1.** An arena (`Vec` + indices) is the most idiomatic and fastest approach: a single owner of the buffer, "references" are just numbers, no `Rc`/`RefCell` and no runtime checks, perfect locality. `Rc<RefCell>` — when nodes must live "on their own" (graphs with shared vertices), at the cost of counters and a panic on a runtime violation of the borrowing rules. `unsafe` — maximum control and maximum responsibility; only when the first two do not fit, and always with justification. The criterion: **arena first, then shared ownership, `unsafe` — last**.

**E-II.2.** `split_at_mut` returns two `&mut` about which the compiler *knows* that they do not overlap (this is its contract). It will not let through two `&mut` to one element: otherwise the "one writer" rule is violated. By implementing the same thing via `unsafe`, you take on the proof: "the ranges do not overlap" — this is exactly the invariant that the compiler normally checks.

**E-II.3.** The idea of parse-don't-validate: validation happens **once**, at the input boundary, and its result is fixed in the type (`NonEmptyPassword`). Subsequent functions accept the already-valid value and do not re-check — "forgetting to check" is impossible, because you cannot create a `NonEmptyPassword` bypassing the constructor. Other examples: `NonEmptyVec<T>`, `Port(u16)` with the range 1..=65535, `Base64(String)`, `SortedSlice`.

**E-II.4.** For `&T`/`Box<T>` the niche is the null pointer (impossible in a valid borrow), so `None` is encoded as zero for free. For `i32` all 2³² patterns are valid — there is no niche, and the tag is added separately (8 bytes). `String` contains a `Vec` pointer inside — so it also has a niche. Your own examples: `bool` (only 0/1), `char` (not all 32-bit values are valid scalars), enums without data (`enum Color { R, G, B }` takes 1 byte, not 4).

### Practicum III (`solutions/part3_abstractions.rs`)

**E-III.1.** Implementing `Iterator` reduces to `next()`; all the other adapters (`map`, `filter`, `sum`, `take`) come for free from the trait. After monomorphization and inlining, `Fib::new(n).sum()` produces the same machine code as a manual loop: the "zero-cost" abstraction is such not because it is "smart" but because the compiler sees the concrete type and unrolls everything into a single loop.

**E-III.2.** The gap is **larger** than the cost of a single indirect call, because `dyn` blocks the chain of optimizations: no inlining → no reduction to a closed form, worse register reuse, no vectorization. In the solution you can see that the static version folds almost to nothing, while the dynamic one is executed honestly. The price of `dyn` is not "cycles per call" but the **loss of optimizations**.

**E-III.3.** Adding a variant to an `enum` forces the compiler to find **all** the `match`es that have become non-exhaustive — this is the practical value of exhaustiveness. In the solution code, the parser is on `enum Expr` + recursion; try removing a branch — the compiler will point to the exact location. This is "case analysis, machine-checked".

**E-III.4.** A method returning `Self` makes the trait not object-safe: a vtable is a table of calls with a **fixed** signature, and a `Self` of variable size does not fit into it. Replacing the return type with a concrete one (or switching to `&dyn`/`Box<dyn>`) restores object safety.

### Practicum IV (`solutions/part4_concurrency.rs`)

**E-IV.1.** Contention arises from **shared mutable** state. If each thread accumulates locally and touches the shared counter once (Mutex) or via an atomic, there is almost no contention. The worst case is taking a lock on every iteration: threads park and wake up. Channels are good because they transfer ownership: the receiver is the sole owner, so there are no races by construction.

**E-IV.2.** On x86 (TSO) the difference between `Relaxed` and `SeqCst` is small; on ARM it is noticeable. `Relaxed` is suitable for "pure" counters but not for **data publication**: without `Release`/`Acquire`, the consumer may see the flag before the data. The rule: by default `SeqCst`, and weaken only with understanding and after measurement.

**E-IV.3.** The safe wrapper accepts `&CStr`, guaranteeing null termination and pointer validity — all of the `unsafe` is in one function with a `// SAFETY:` comment. Miri catches violations invisible to an ordinary runtime (access outside an object, uninitialized memory, aliasing). You cannot deliberately pass an invalid pointer through the safe API — that is precisely the point of encapsulation.

**E-IV.4.** In C, two threads writing to one `int` is UB (no happens-before). In Rust the same code does not compile: to share mutable state you need `&mut` (which is not shared), `Mutex`/`RwLock`, or an atomic; to transfer ownership — `Send`. The compiler turns a hardware problem into a type error — this is "fearless concurrency".

### Practicum V (`solutions/part5_practice.rs`)

**E-V.1.** The WAL makes a write durable before the memory update (`write_all` + `fsync` if needed), and on startup the log is replayed — the state is restored. A partial write at the end (a power cut) is handled by validating the record: an incomplete "tail" is discarded. Thus determinism and reliability combine with the ownership model.

**E-V.2.** `fmt` — a single style; `clippy -D warnings` keeps idiomatic remarks from accumulating; `test` catches regressions; `audit` checks **someone else's** code (dependencies), where your static guarantee does not apply. `-D warnings` is important because without it warnings "blur" and stop being noticed.

**E-V.3.** A typical result for `minikv`: the bottleneck is not the mutex but the **allocations** of `String` on insert and cloning on read. Candidates: `Arc<str>`/string interning, sharding the `RwLock`, buffering writes to the log. The key rule: optimize by **measurement**, and after every edit — a new measurement; and make sure the gain is not bought at the cost of readability and safety.

> [!NOTE] About the solutions
> The solution code also contains "extra" lines (the comments `// SAFETY:`, the annotations `#[allow(...)]`) — they show what to think about, not just what to write. It is precisely these annotations that distinguish an engineer who understands the model from a mechanical user of the language.

---

## Afterword: How Not to Quit in the Second Week

For almost everyone, the first two weeks of learning Rust are accompanied by "war with borrows" — this is normal and temporary. For the first time you are seeing a class of errors (aliases, lifetimes) that used to be hidden behind runtime segfaults or behind discipline. The compiler is not the enemy — it is the first strict reviewer in your life, one who never gets tired and never lets anything slip.

A strategy for an engineer with your background:

1. **Do not memorize the rules — derive them.** For every "cannot borrow…", ask: which model invariant is violated? Usually the answer is found within a minute if you remember the core from Part II (ownership, borrowing, lifetime).
2. **Use the Compiler Explorer (godbolt.org)** — see what a construct compiles into. For you, who understand hardware, this is the fastest path to intuition.
3. **Read the source of the standard library** (`std`) — every technique from the book is there in action: how `Vec`, `Rc`, `Mutex` are built.
4. **Return to the map of the model.** The four questions from Chapter 20.3 and the cheat sheet in Appendix D cover 90% of the questions of the first month. If you feel that "everything is falling apart", it is almost always because you have lost track of which of the five axes is currently at work.

And most importantly: keep the **whole** in mind, not a list of rules. Rust is built from one idea — *memory safety as a property of types* — and every construct of the language is a consequence of it. As soon as you see this idea behind the details, the language stops seeming like a set of constraints and becomes what it is: a strict but consistent engineering system.

The hardware you know is your advantage. Rust is not "a complex language with unique rules"; it simply, for the first time, honestly spells out what systems programmers have known for decades: memory is finite, pointers are dangerous, and safety must be a property of the language, not an accident.

Have a good journey from transistors to safe code.

---

*End of the textbook.*
