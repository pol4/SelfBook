---
name: investigative-textbook
description: Author an "investigative textbook" for an arbitrary subject domain. Use when the user wants not a linear narrative/tutorial of the "how to do X" kind, but an investigation-style text that reconstructs the model of our knowledge about the domain — with a central question, orthogonal axes/principles, decisions derived from constraints, explicit costs and trade-offs, assumptions, boundaries of applicability, internal contradictions, open questions, progressive generalizations, and a final summary. Suits topics where the reader is a practitioner who wants to understand the reasons, limits, and price of decisions rather than memorize rules.
---

# Skill: The Investigative Textbook

## 0. What it is and how it differs from an ordinary textbook

**An ordinary textbook** is a narrative: "here is a concept → here is how to use it → here are examples." Knowledge is served as a ready-made set of rules; the reasons, the price, and the boundaries stay out of sight.

**An investigative textbook** is a reconstruction of the *model of knowledge* about the domain. The reader travels a path on which:

- first the **problem** that gave rise to the domain and the **central question** it answers are stated;
- then a **small number of orthogonal principles (axes)** is introduced, from which everything else is derived;
- every decision is accompanied by a **derivation from constraints** (physics, mathematics, economics, security, history) — "why this way and not otherwise";
- every decision carries a **cost and a trade-off**;
- the **assumptions**, **boundaries of applicability**, and **failure modes** are named explicitly;
- the **internal contradictions**, competing approaches, and **open questions** are shown;
- **progressive generalizations** are made as the text unfolds (the model grows with the exposition);
- in the end a **complete map of the domain** is given — a summary that is *derived* from the preceding text, with no new ideas.

The result is not "I know how to write code" but "I understand why the domain is the way it is, where it breaks, what it costs, and what remains unsolved."

> [!IMPORTANT] The core invariant
> The text is an **investigation**, not a story. No statement is presented as a postulate: it is either *derived* from the constraints/principles, or explicitly flagged as an assumption or an open question.

## 1. When to apply

Apply it when:

- the user asks for a "textbook/book/course" on a domain and the goal is **deep understanding**, not a quick start;
- the reader is a **practitioner from an adjacent field** (engineer, mathematician, security specialist, domain expert) who needs the reasons, the price, and the boundaries, not just syntax/API;
- it matters to surface **assumptions and contradictions** rather than smooth them over;
- the topic has a **layer of justification** (engineering, science, standards, security) to lean on.

Do not apply it when a short how-to, an API reference, or a marketing overview is needed — there a narrative is appropriate.

## 2. Invariants of the method (what must be present)

Numbered; each is checked in the checklist (§7).

1. **Problem before solution.** The opening is not definitions but the *tension/pain* that gave rise to the domain.
2. **One central question + 3–7 orthogonal axes.** The whole domain is derived from a small number of principles; every entity of the domain is a combination of the axes.
3. **Derivation, not postulate.** Every decision is justified by constraints: "why this way and not otherwise."
4. **Cost and trade-off.** Every decision has a price (time, memory, complexity, risk, cognitive load, money) and states what is gained in return.
5. **Explicit assumptions.** What the domain assumes about the world; under what conditions the conclusions hold.
6. **Boundaries of applicability and failure modes.** Where the model stops working; what it does *not* solve (an honest boundary).
7. **Contradictions and competition.** Tensions, schools, historical forks, unsolved problems — without smoothing them over.
8. **Progressive generalizations.** ≥3 intermediate "syntheses" that consolidate the model as the exposition proceeds.
9. **Final summary.** A complete map of the model that clearly follows from the text (every thesis has an anchor in a chapter).
10. **Verifiability.** Experiments/exercises/artifacts by which the reader checks the model; answers separated from the prompts.

## 3. Knowledge model (the schema the agent fills in BEFORE writing)

This is the core of the method. First the agent *extracts and structures* the knowledge, then *derives* the text from it. Fill in every field; an empty field is a signal of a gap in the investigation.

```yaml
domain:            # domain/subdomain (what exactly we are modeling)
reader_profile:    # who the reader is, what they already know
problem:           # what pain/need gave rise to the domain
central_question:  # the one question the domain answers
axes:              # 3-7 orthogonal principles; everything is derived from them
  - axis: ...
    statement: ...      # the formulation of the principle
    implies: [...]      # which entities/decisions follow from it
invariants:        # laws/theorems/invariants of the domain (precise statements)
assumptions:       # what the domain relies on (explicitly and implicitly)
constructions:     # entities/constructions of the domain, mapped onto the axes
  - name: ...
    axis: ...
    cost: ...           # the cost in the domain's own terms
    alternative: ...     # what it would be otherwise, why rejected
    limit: ...           # where it stops working
boundaries:        # hard boundaries of applicability (cannot be exceeded)
tensions:          # internal contradictions, trade-offs, competing schools
open_questions:    # what is unsolved / disputed
history:           # the key forks and why they were chosen
glossary:          # domain terms <-> everyday/adjacent concepts
practices:         # experiments/exercises to test the model
```

> [!TIP] Model-integrity test
> For every construction, `axis + cost + alternative + limit` must be filled in. If even one field is empty, the text will contain a "postulate" or "magic," which is forbidden.

## 4. Text structure (the skeleton of the book)

1. **Preface.** For whom; the central question; the list of axes; a legend of the notation/callouts.
2. **Introduction to the tooling.** How the reader will check the model (environment, tools, data, measurability).
3. **Parts I..N.** Clusters of axes/subdomains. Chapters inside follow the template in §6.1.
4. **"Part synthesis" after each part.** An intermediate generalization: what is established, which principles follow, what the model looks like now (with a diagram/table that evolves as you go).
5. **Final chapter "The complete map of the domain."** A summary: central question → axes → invariants → boundaries → contradictions; a table "entity → axis → cost → why"; a one-paragraph conclusion.
6. **Practicum.** Creative exercises (measure/design/break/prove/defend). **Answers in a separate section**, not next to the prompts.
7. **Appendices.** A mapping glossary; a "decoder" of typical errors/edge cases; a summary cost table; a one-spread cheat sheet of the model; (if needed) an overview of the domain's syntax/terminology.

## 5. The agent's workflow (step by step)

**Step 0. Frame.** Fix `domain`, `reader_profile`, language, delivery format (md/pdf), depth, available artifacts.

**Step 1. Extract the model.** Fill in the schema in §3. Mark explicitly where the knowledge is solid, where it is disputed, where there is a gap.

**Step 2. Reduce to axes.** Reduce the domain to 3–7 orthogonal axes. Check: (a) the axes are independent; (b) every construction = a combination of the axes; (c) nothing important is lost. If the axes overlap, reformulate them.

**Step 3. Maps.** Assemble a "cost map" (entity → price → why) and an "alternatives map" (decision → what instead → why rejected).

**Step 4. Honesty.** Write out `boundaries`, `tensions`, `open_questions`, `history`. This is exactly where the text stops being an advertisement for the domain.

**Step 5. Plan.** Break it into parts/chapters by the axes. Order: from problem to consequences; from foundation to practice; from simple to complex. Each chapter gets its own "step of the model."

**Step 6. Writing.** Write chapters using the template in §6.1. After each part — a "Part synthesis" (§6.3) that updates the model.

**Step 7. Summary.** Write the final chapter. Check the back-references: every thesis of the summary must have an anchor in a chapter; there must be no new ideas.

**Step 8. Practicum and appendices.** Exercises + separate answers; glossary; error decoder; cheat sheet.

**Step 9. Verification.** Run the checklist in §7; do fact-checking (numbers, dates, names, versions, units); if there is code, build and run the examples and solutions.

## 6. Templates

### 6.1. Chapter template

```
## Chapter K. <A title as a question or a thesis>
### K.1. The problem/tension (why this chapter)
### K.2. The construction/idea of the domain (what exactly)
### K.3. Why this way and not otherwise (derivation from constraints)
### K.4. Cost and trade-off
### K.5. Comparison with alternatives (A vs B vs C)
### K.6. Boundaries and failure modes (what it does NOT solve)
### Why this way and not otherwise (summary)   # table
### Exercises                                   # with worked solutions, collapsible
```

### 6.2. Callout template (typology)

- **NOTE** — a clarification / additional fact.
- **TIP** — a practical technique.
- **IMPORTANT** — a key thesis everything is derived from.
- **WARNING** — a common mistake/trap.
- **CAUTION** — a dangerous practice (risk/vulnerability/irreversibility).

### 6.3. "Part synthesis" template

```
## Part N synthesis. <what exactly is generalized>
- What is established (a list).
- Which principles/invariants follow from it.
- An update of the model (diagram/table).
- What is NOT yet closed (a bridge to the next part).
```

### 6.4. Final-summary template

```
1. One question.
2. N axes (table: axis -> statement -> where it comes from).
3. Invariants/theorems (precise statements).
4. Boundaries and failure modes.
5. Contradictions and open questions.
6. Map: entity -> axis -> cost -> why (table).
7. A one-paragraph conclusion.
```

### 6.5. "Knowledge card" template (filled in §3)

> `<entity>` answers the question `<axis>`, costs `<price>`; the alternative is `<what instead>`, rejected because `<reason>`; it stops working at `<boundary>`.

## 7. Quality criteria (checklist)

Check item by item — if any item fails, go back to §5:

- [ ] There is a **central question** and **axes**; all key entities are derived from the axes.
- [ ] For every construction, **reason, cost, alternative, boundary** are filled in.
- [ ] **Assumptions** are listed explicitly.
- [ ] There is a section(s) on **boundaries of applicability** and **failure modes**.
- [ ] There is a section(s) on **contradictions, competing approaches, and open questions**.
- [ ] ≥3 **progressive syntheses** along the text.
- [ ] The **final summary** is derived from the text (no new ideas; anchors present).
- [ ] No "magic" and no "just remember it" — everything is either derived or flagged as an assumption.
- [ ] A terminological **mapping** (glossary) is present.
- [ ] **Verifiability**: examples/experiments are reproducible; **answers are separated** from the prompts.
- [ ] No narrative fluff ("imagine you are…", stories for stories' sake).

## 8. Anti-patterns (what to avoid)

- A linear "how to do X" narrative where the reasons and the price are not named.
- Postulates and "rules" without derivation.
- Hidden assumptions (the reader does not know when the model holds).
- Silence about boundaries, contradictions, and open questions (the text turns into an advertisement).
- Mixing exercises and answers.
- "Cost doesn't matter" — everything has a price; if it is not named, the reader pays blindly.
- Substituting investigation with a retelling of the documentation.

## 9. Parameters (for an arbitrary domain)

Set at the start of the work:

| Parameter | Example | Affects |
|---|---|---|
| `domain` | "the TCP protocol", "data compression", "cryptography", "the Rust language" | all the content |
| `reader_profile` | a practitioner from an adjacent field | the level of explanation, analogies |
| `language` | ru / en | the language of the text |
| `deliverable` | markdown (+ PDF) | format, layout |
| `depth` | overview / deep dive | number of chapters, detail |
| `artifacts` | code/data/experiments | presence of a practicum and verification |
| `axes_count` | 3–7 | the structure of the parts |
| `conventions` | the set of callouts, numbering, anchors | style |

## 10. A mini-example of application (another domain — data compression)

To show portability, fill in the schema in §3 briefly:

```yaml
domain: lossless data compression
problem: data redundancy costs more than storage and transmission
central_question: how to represent data with fewer bits while preserving exact recoverability?
axes:
  - axis: source model            # symbol probabilities/context
  - axis: entropy coding           # mapping probabilities to codes
  - axis: dictionary/structure     # repetitions, patterns
  - axis: metadata/overhead        # the cost of describing the model
invariants:
  - "you cannot compress below the entropy of the source (Shannon) — a hard boundary"
assumptions: the statistical source model reflects the real data
constructions:
  - name: RLE
    axis: dictionary/structure
    cost: near-zero CPU cost
    alternative: entropy coding
    limit: bloats data with no long runs
  - name: Huffman
    cost: O(n log n), a code table
    limit: whole bits per symbol — does not reach the entropy
  - name: LZ77/LZ78
    axis: dictionary/structure
    limit: weak on data without repetitions
  - name: arithmetic coding
    axis: entropy coding
    cost: higher CPU/complexity
    limit: requires an accurate model; accumulation errors
boundaries: random data is incompressible; an overly complex model hurts (overfitting)
tensions: compression ratio <-> speed; universality <-> optimality for the data
open_questions: how to choose/adapt the model online
```

The structure of the future book is already visible from this schema: axes → chapters, the invariant → the "honest boundary," the "entity/alternative/boundary" triples → the "why this way" tables, `tensions` → a separate section on trade-offs. The method does not depend on the subject.

## 11. How to use this skill

- **As a Kilo skill.** The file lives at `.kilo/skills/investigative-textbook/SKILL.md`; it is picked up automatically and loaded when a task matches the `description`.
- **As a task statement (prompt).** Copy §2–§8 into your request and add the filled-in model from §3 for your domain. The agent will first extract the model (§3), then build the text along the skeleton in §4.
- **Minimal invocation.**
  > "Build an investigative textbook on the domain `<DOMAIN>` for the reader `<PROFILE>`. First fill in the knowledge model using the schema, then write the book along the skeleton; axes, costs, assumptions, boundaries, contradictions, progressive syntheses, and a final summary are mandatory; a practicum with separate answers."

> [!IMPORTANT] The essence in one sentence
> An investigative textbook is **not a story about how a domain is structured, but a reconstruction of the model of our knowledge about it**: with a question, axes, derivation from constraints, price, assumptions, boundaries, and contradictions — where the reader ends up seeing a coherent picture that honestly follows from everything before it.
