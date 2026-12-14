# SelfBook

**Self-education by writing your own textbooks with an AI agent — tailored to your own level of knowledge.**

> "The point is integrating knowledge, not hoarding a swamp of facts."

SelfBook is an idea and a method: instead of reading someone else's textbook, **write your own**, with an AI agent tuned to what you already know. The result is not a cookbook of recipes but a *model of the domain*: why things are the way they are, where the limits are, what you pay for them, where the stretches are, and what remains unsolved.

*Русская версия: [README.ru.md](README.ru.md).*

---

## Why

I'm learning Rust. I love the language — I can't stand the textbooks. Probably it's laziness: I hate being told to "just remember it." The point is integrating knowledge, not hoarding a swamp of facts.

So, with an agent's help, I wrote myself a textbook.

## What the approach is (key ideas)

- **It's for me.** It builds on what I already know (electronics, operating systems, security, mathematics) and explicitly assumes there are things I don't know at all.
- **Not a cookbook, but "why this way."** It targets the *reasons* behind decisions, not the recipes.
- **Understand → derive.** It lets you not memorize but, once you grasp the principle, **derive** facts from base knowledge.
- **Modeling the domain.** It is neither a narrative nor a list of disconnected facts, but a **single model** built up gradually — with intermediate stops, at each of which a coherent and functional map of the knowledge appears.
- **Honesty of the model.** Limits, incompleteness, stretches, and internal contradictions are stated explicitly, not hidden behind an upbeat tone.

## What's in this repository

| Path | What it is |
|---|---|
| [`books/rust/`](books/rust/) | The first book: **"Rust: From Transistors to Security"** — markdown, all code and solutions |
| [`books/rust/Rust_from_transistors_to_security.pdf`](books/rust/Rust_from_transistors_to_security.pdf) | The finished book (A4 book layout, ~135 pages) — **English** |
| [`books/rust/Rust_from_transistors_to_security.md`](books/rust/Rust_from_transistors_to_security.md) | The book source (markdown) — **English** |
| [`books/rust/Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.md`](books/rust/Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.md) | Russian original |
| [`.kilo/skills/investigative-textbook/SKILL.md`](.kilo/skills/investigative-textbook/SKILL.md) | **The method as an agent skill** — portable to any domain |
| [`books/rust/README.md`](books/rust/README.md) | How to run the code and rebuild the PDF |

### The method (in one minute)

Instead of a narrative — an **investigative textbook**: a central question → 3–7 orthogonal axes/principles → decisions derived from constraints → explicit cost and trade-offs → assumptions, boundaries, contradictions and open questions → progressive syntheses → a final summary. The full description and the agent workflow are in the [skill](.kilo/skills/investigative-textbook/SKILL.md).

> [!IMPORTANT] The core invariant
> The text is an **investigation**, not a story. No statement is presented as a postulate: it is either *derived* from the principles and constraints, or explicitly flagged as an assumption or an open question.

## Idea and plans

I absolutely loved this idea for complex domains: **rejecting narrative description in favor of detached modeling** — with an understanding of limits, incompleteness, and stretches. I plan to apply the approach to other areas that interest me, where laziness keeps me from finishing standard textbooks.

If the method is useful to you, use the skill and make your own books. The repo is meant to be a home for such "self-textbooks": `books/<domain>/`.

## How to use

- **Just read:** open the PDF in [`books/rust/`](books/rust/).
- **Build your own book:** take the [skill](.kilo/skills/investigative-textbook/SKILL.md) as a task statement for the agent — describe the domain, your level, and what you already know.
- **Run the book's code:** see [`books/rust/README.md`](books/rust/README.md).

## License

Code — MIT (see [`LICENSE`](LICENSE)). Book text — CC BY 4.0.
