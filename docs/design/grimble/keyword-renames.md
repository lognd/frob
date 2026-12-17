# Keyword renames before v1

> **Status:** current | **Owner:** grimble | **Decisions:** the three words `on_fault`, `propagate`, `exempt` adopted (LANGUAGE.md lists them adopted); remaining open-decision items are alternatives only | **Audience:** contributor | **Implementation:** built (`on_fault`, `propagate`, `exempt`; renamed words are refused with a fix line, see `crates/grimble-model/src/keywords.rs`)

One purpose: rename the few `.grmb` words that a reader poll showed are guessed wrong, and say what is deliberately kept. Moved out of [evidence-strength.md](evidence-strength.md); the two pages are independent.

## 1. Rule

Symbols stay exactly as they are (`->`, `-!>`, `=>` and all base punctuation). A word is renamed only when readers guessed its meaning wrong, never for taste. We are before v1, so there are no aliases: the old word is MDL000 and the message names the new one. Rule ids and slugs do not change (the family stays `AMB`).

## 2. Renames

| Today | Proposed | Reason |
|---|---|---|
| `ambient POLICY` | `on_fault POLICY` | "ambient" says nothing; `on_fault restart max 3 within 60 s else propagate` reads as what it does |
| `escalate` | `propagate` | readers took it for raising severity or paging a person. It hands the fault to the enclosing policy; 12.4 already uses "propagate" for `fails with` |
| `excuse ATOM for SEL because=` | `exempt ATOM at SEL because=` | "excuse" reads as an apology for a finding; the clause says the atom does not apply. `waive` is avoided: v1's `waive` meant what `accept` means now |

Atom spellings renamed the same way (owner decision 2026-12-16, done): `atom="unknown-callee"` is `atom="unbounded-effect/<cause>"` with cause `bounded-candidates`, `opaque-value`, `unvouched-dependency` or `arbitrary-execution`. It is a string value, not a word, so the refusal is MDL013 on the `atom=` value with the `keywords::renamed_message` text ([unknown-callee.md](unknown-callee.md) section 0).

## 3. Kept, with a doc fix

| Word | Decision |
|---|---|
| `-!>` | kept. Add where it is defined (grmb-planning-grammar.md 11.1 notes, planning-semantics.md 12.3) and to MDL024's help: "`a -!> b`: continue to `b` when `a` is `ok`; every other outcome of `a` is collected for the scenario's `handle` or `fails with` (like Rust `?`)" |
| `realizes` / `satisfies` | both kept. There is no real ambiguity: `realizes` occurs only in a scenario header and `satisfies` only as a vmodel link, so neither parses in the other's place. Readers swap them because both mean "the lower thing meets the higher". Add one gloss line to 11.6 and 4.5 ("a scenario `realizes` a goal; a vmodel row `satisfies` a row") and make MDL000 on a swapped word suggest the right one |
| `idempotent`, `requires`, `verified_by`, `closed`, `open`, `never`, `noflow`, `manual`, `sorry`, `terminate` | unchanged; read correctly |

## 4. Migration slice

One PR, independent of every evidence-strength slice.

1. grimble-model: `keywords.rs`, `parse`, `fmt`, the MDL000 hint for the three old words and for a swapped `realizes`/`satisfies`; editor grammar regenerated.
2. One mechanical commit over the tracked `.grmb` files: `ambient` occurs in 46, `escalate` in 29, `excuse` in 6 (of 332: `design/usecases`, `design/caps`, the conformance corpus under `crates/grimble-model/tests/corpus`, `crates/grimble-model/resources/inline`, `notes/research/grmb-corpus`). Checked by `grimble fmt --check` and the corpus run.
3. Docs: `grmb-lexical.md` 2.6, `grmb-planning-grammar.md` 11.1, `planning-ambient-faults.md` 15, `grmb-grammar-scoping.md` (template), `conformance.md` 18.2, the `amb*.md` rule pages, and the worked examples of `evidence-strength.md` 9.1 (written in today's words).

Acceptance: the repository's own models and the corpus load with zero findings; each old word gives MDL000 naming the new one.

## 5. Open decisions for the user

1. The three words: `on_fault`, `propagate`, `exempt` (recommended). Alternatives: `supervise`, `hand_up`, `not_applicable`.
2. `realizes` and `satisfies` both kept (recommended), or one verb for both.
