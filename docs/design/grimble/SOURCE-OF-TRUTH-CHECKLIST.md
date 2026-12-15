# Grimble language: source-of-truth checklist

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

One purpose: list every place where a fact of the `.grmb` language is defined more than once or where two pages disagree, say which facts should be generated rather than written, and specify the check that keeps [LANGUAGE.md](LANGUAGE.md) and the code from drifting. Written 2026-12-15 against the primary tree (`experimental`) and `origin/dev-next`. Work list, not design: each row is closed by replacing a definition with a link to LANGUAGE.md, or by a decision.

Short names are those of LANGUAGE.md section 0. SR is `docs/design/shared/rules.md`.

## 1. Facts defined in more than one place

27 facts. "Keep" is where the definition stays; every other location becomes a link.

| # | Fact | Defined in | Keep |
|---|---|---|---|
| 1 | The keyword lists (reserved, item head, planning word) | `crates/grimble-model/src/keywords.rs`; grmb-lexical 2.6 table; language-audit 5.1 to 5.3 (one row per word, with meaning) | code, rendered into LANGUAGE.md 3 |
| 2 | Architecture item grammar | grmb-grammar-scoping 4.10 (EBNF); the field tables of grmb-entities 4.1 to 4.6 | grmb-grammar-scoping 4.10 for syntax, LANGUAGE.md 2 for the clause list |
| 3 | Boundary grammar | grmb-entities 4.6; grmb-grammar-scoping 4.10; boundaries 1; language-audit 3.1 (replaced); code-proofs 10 row 1 (replaced) | boundaries 1 until built, then grmb-grammar-scoping |
| 4 | Exception kinds and their required keys | grmb-selectors-exceptions 7.1 (two tables in one section); SR 10.1 and 10.2; capabilities 10; debt-forms 2 and 4.1; evidence-foundations 3 | LANGUAGE.md 4 |
| 5 | The debt key set (D160) | grmb-selectors-exceptions 7.1; grmb-planning-grammar 11.1 (`debt_key`); debt-forms 4.7; independent-approval 6.3 | LANGUAGE.md 2 |
| 6 | `verified_by` grammar and its `for` targets | grmb-entities 4 (common clauses); grmb-planning-grammar 11.1; evidence-strength 3; concurrency 3.1; step-properties (decisions) | LANGUAGE.md 5 |
| 7 | Grant grammar (`may`) | grmb-entities 4.1; capabilities 2 | capabilities 2 |
| 8 | Template `excuse` / `exempt` clause | grmb-grammar-scoping 4.7; debt-forms 4.1; keyword-renames 2 | grmb-grammar-scoping 4.7 |
| 9 | Fault policy grammar (`ambient` / `on_fault`) | grmb-planning-grammar 11.1; planning-ambient-faults 15.1 | grmb-planning-grammar 11.1 |
| 10 | Step keyword grammar (`step_fact`) | grmb-planning-grammar 11.1; step-properties 3; code-proofs 8; concurrency 3.1 | grmb-planning-grammar 11.1 once built |
| 11 | `link` grammar | evidence-foundations 4; links 4.1; reach-rules 4.2 (`reach explicit`, superseded) | links 4.1 |
| 12 | `double` item | evidence-foundations 6.2; step-properties "Decisions recorded" | evidence-foundations 6.2 |
| 13 | `sorry`: positions and consequences | planning-ambient-faults 15.3; evidence-foundations 3; vmodel-v2 3.4; debt-forms 2 and 4.2 | LANGUAGE.md 4 |
| 14 | Exits for an undecided verdict (the "one wording") | evidence-foundations decision 10; step-properties decisions; independent-approval 4; debt-forms 4.4; boundaries 7 | evidence-foundations decision 10 |
| 15 | Approval classes and tiers per debt form | independent-approval 4; debt-forms 6.1; links decision 3; link-staleness-opinion outcome; boundaries 10.3 | independent-approval 4 |
| 16 | Reach levels and what each is owed by | evidence-strength 4.1; reach-rules 2; step-properties 5; planning-binding-and-chains 13.3 | reach-rules 2 |
| 17 | The rename table | keyword-renames 2; debt-forms 5; `renamed_word` in `keywords.rs` (dev-next); language-audit 5.3 | code for built renames, LANGUAGE.md 9 for the rest |
| 18 | Litmus results per word | language-audit 5; code-proofs 12; debt-forms 4.5 (predictions) | LANGUAGE.md 3 (column), with the polls kept where they were run |
| 19 | SYS001 to SYS009 rule rows | binding-rules (table); binding-corpus-and-open (second table) | binding-rules |
| 20 | PLAN060 to PLAN063 rule rows | step-properties 6; code-proofs 8.4; concurrency 4.2; distributed-stacks 3.2 | step-properties 6 |
| 21 | VMOD rule rows | vmodel-v2 2.4 and 3.2 (two tables in one page); evidence-strength 7; step-properties 6 | one table, then generated |
| 22 | EXC rule rows | SR 10.6; debt-forms 5 | SR 10.6 (frob owns EXC) |
| 23 | CAP rule rows | capabilities 13; debt-forms 5; step-properties 6 (CAP008) | generated pages; capabilities 13 for planned ids |
| 24 | MDL008 and MDL013 conditions | grmb-rules 16.1; debt-forms 5; boundaries 1 and 13 | grmb-rules 16.1 |
| 25 | FLOW001 and FLOW002 conditions | generated pages; language-audit 1; boundaries 7 | generated pages |
| 26 | PLAN016 repeated set | grmb-rules 16.2; code-proofs 8; distributed-stacks 3.2; step-properties 6 | code-proofs 8 until built |
| 27 | The page index (concept to file) | README.md; the section map and Contents of grmb-spec.md; the grimble paragraph of `docs/design/README.md` | README.md |

## 2. Contradictions

Ordered by how much is built on the wrong side. Each needs a decision or an edit; none was resolved here.

| # | Topic | Location A | Location B |
|---|---|---|---|
| 1 | **How many debt words** | grmb-selectors-exceptions 7.1 and SR 10: `accept`, `defer`, `hotfix`, `baseline`, plus `assumed`, `sorry`, `attests`, `excuse` (built) | language-audit R5 and evidence-foundations 3: three (`sorry`, `accept`, `assumed`); debt-forms 1 (owner ruling D): four, with `exempt` |
| 2 | **`accept` of an Unresolved finding** | SR 10.6 EXC016 and grmb-selectors-exceptions 7.1: never ("park it with `defer` or `baseline`") | evidence-foundations decision 10: allowed with `reason=CODE` and a live approval (built on dev-next); debt-forms 4.4 also requires `at=`; step-properties 4, distributed-stacks 3.5 and reach-rules 4.1 still write a bare `accept` |
| 3 | **The boundary item** | grmb-entities 4.6 and grmb-grammar-scoping 4.10: `when "..."` optional, `verified_by` on a boundary is MDL000, no doc sentence required | boundaries 1 (rulings A, B): `when` removed, `///` required, `verified_by` always written. Also code-proofs 8.4 PLAN070 and PLAN063 `boundary-bypassed` against boundaries 7 FLOW005 and FLOW004 |
| 4 | **The three renames, by branch and by poll** | primary tree: `keywords.rs`, grmb-lexical 2.6, grmb-planning-grammar 11.1 and planning-ambient-faults use `ambient`, `escalate`, `excuse`; keyword-renames header says "planned", decisions "none answered yet" | dev-next: `on_fault`, `propagate`, `exempt` are built and the same header says "implemented". language-audit 10 F asks to re-poll `escalate` (it passed both ways) before the migration that has already landed |
| 5 | **Rule ids that mean two things** | capabilities 13: CAP006 is "unresolved use", MDL020 to MDL022 are ceiling, CAP accept and horizon checks | generated pages and grmb-rules 16.1: CAP006 is `cap-grant-exceeds-ceiling`; MDL020 is include-outside, MDL021 no-root, MDL022 nonexhaustive |
| 6 | The step word `exclusive` | concurrency decision 1 (coordinator, under delegation): reuse `exclusive`; code-proofs 12: keep | language-audit 5.3, 8 and 9 task 7: failed blind, rename to `serial` or `isolated` |
| 7 | `clearance` default | grmb-entities 4.1: default `Secret` | boundaries 2 (ruling E): required, no default |
| 8 | The `link` object | evidence-foundations 4: mechanisms are grammar words, `until` required | links 4.1 and decisions: mechanisms are pack rows, `until` optional; grmb-selectors-exceptions 7.1 lists `until` as required for every `assumed` |
| 9 | "All rule tables are here and nowhere else" | grmb-rules 16 opening sentence; README.md row for grmb-rules | rule tables in binding-rules, capabilities 13, vmodel-v2, evidence-strength 7, step-properties 6, code-proofs 8.4, concurrency 4.2, distributed-stacks 3.2, boundaries 7, debt-forms 5, SR 10.6; FLOW, CLAIM and VMOD are not in grmb-rules at all |
| 10 | "The table is the single source" | grmb-lexical 2.6; `keywords.rs` module doc | `forbid`, `ceiling`, `forbids`, `uses`, `except` are grammar words in neither list (language-audit 7 row 14); 2.6 says `via` is reserved "only for capability grants" while boundaries adds a position |
| 11 | V-model surface | vmodel-v2 (D164, "nothing is removed"): `vmodel` block, `waive`, VMOD019, `exercises`, `planned:` | evidence-strength 3 and 8: `artifact` and `decision` replace the block, `waive` becomes `accept`, VMOD019 retired, no `exercises`; evidence-foundations decision 3 retires `planned:` |
| 12 | What makes an owner critical | evidence-strength 5: every boundary and every `never`/`noflow` claim is derived critical | code-proofs 9 (owner answer 4): critical follows need, never reach |
| 13 | Number and order of reach levels | evidence-strength 4.1: four | reach-rules 2: five (`unit` added); step-properties 5: another order |
| 14 | PLAN063 slug | step-properties 6: `plan-fact-refuted` | code-proofs 12: `plan-keyword-refuted` (proposed) |
| 15 | `always S uses A` | distributed-stacks 3.2: "reaches on some path" | language-audit 5.3: readers take it as "every path" |
| 16 | Derived or written | step-properties 3.3, 3.4: the author writes `timeout` and `S` in each arm | code-proofs 8.5: both are derived |
| 17 | Who approves an exception | capabilities 10: an attester at a TTY | independent-approval 4: a tier per class; any tier is satisfiable by an independent reviewer (may be an AI), never by the subject's author; a person only where a rule names one |
| 18 | `manual` | keyword-renames 3: "unchanged" | evidence-strength 3: `verified_by manual` deleted |
| 19 | Rule severity | grmb-rules 16.1 to 16.5: Warn and Advisory columns | SR 6.1.1: Error only (grmb-rules notes this itself) |
| 20 | What is frozen | README.md, Stability: the grammar and keyword table of major 2 are frozen at 0.533 | keyword-renames 1: pre-v1, words are renamed with no alias |
| 21 | Count of reserved words | language-audit 4: 75 | `keywords.rs` on `experimental`: 74 |
| 22 | EXC016 remedy | SR 10.6: "park it with `defer`" | debt-forms 5: `defer` is deleted |

Rule ids with a generated page and no hand-written design row (a definition that exists only in code): MDL035, CAP009, FLOW001 to FLOW003. Rule ids named as "taken" with no row found in the grimble design set: VMOD020, PM050, EXC018.

## 3. Generated and hand-written

| Fact | Today | Source it should be generated from | Generated into |
|---|---|---|---|
| Reserved words, item heads, planning words | hand-written in grmb-lexical 2.6, compared by `crates/grimble-model/tests/it/keywords.rs` | `KEYWORDS`, `PLANNING_ITEM_WORDS`, `PLANNING_BODY_WORDS` | the word lists of LANGUAGE.md 3, and the editor grammar (already generated) |
| Built renames | hand-written in keyword-renames 2 | `renamed_word` (dev-next) | LANGUAGE.md 9, rows marked adopted |
| Rule id, slug, severity, owning crate, short condition | generated per rule: `docs/reference/rules/ID.md` (`cargo dev gen rules`) | rule declarations (the `Rule` derive) | the adopted rows of LANGUAGE.md 8 |
| Contextual grammar words (`forbid`, `ceiling`, `forbids`, `uses`, `except`, `outside`, `lang`) | in no list | a fourth list in `keywords.rs` (language-audit 9 task 8) | LANGUAGE.md 3.3 |
| Debt forms: required, optional and refused keys | hand-written in five pages | the key table that `check.rs` validates against (`exception`, `assumed`, `excuse`), once it is one table | LANGUAGE.md 4 |
| Node kinds, trust and label lattices | grmb-entities 4.1 | the model enums | LANGUAGE.md 2 |
| Atom vocabulary and slots | capabilities 3 | the core-effects pack data | a pack reference page |
| CLI verbs and flags | generated (`docs/reference/cli/grimble.md`) | the command definitions | already generated |
| Directives | generated (`docs/reference/directives.md`) | the directive table | already generated |

Stays hand-written: one-line meanings, the litmus column, `planned` and `open` entries (no code exists to generate them from), the decided and open lists, and every rationale.

Shape of the twin: generated blocks inside LANGUAGE.md between markers, or a generated page beside it (`docs/reference/grimble/language.md`) that LANGUAGE.md links. The second matches how rule pages work and keeps a generated file free of hand edits; the ticket picks one.

## 4. Drift check (slice for ticket ~444GXNY)

**What it compares.**

| Check | Left | Right | Passes when |
|---|---|---|---|
| K1 keywords | every word in the Word column of LANGUAGE.md 3.1 and 3.2 whose status starts `adopted` | the three lists of `keywords.rs` | the sets are equal, and no word is listed twice |
| K2 planned words | every word in LANGUAGE.md 3.4 and every row marked `planned`, `open` or `removed` without "(still parsed)" | the same lists | none of them is in the code |
| K3 renames | rows of LANGUAGE.md 9 marked `adopted` whose old side is one word | `renamed_word` | the pairs are equal |
| R1 built rules | ids in LANGUAGE.md 8 rows marked `adopted`, for the families MDL, PLAN, SYS, AMB, FLOW, CLAIM, CAP, VMOD | registered rule declarations of the grimble crates | the sets are equal |
| R2 planned rules | ids in rows marked `planned`, `open`, `retired`, `reserved` | the same registry | none is registered |
| D1 one definition | each rule id that opens a table row in a hand-written page under `docs/design/grimble/` | the owning page LANGUAGE.md 8 names for it | it opens a row in at most that one page (pages with status `historical` or `superseded-by` are skipped) |
| D2 keyword table | a table row in any design page other than LANGUAGE.md whose first cell is a keyword class (`reserved`, `item head`, `planning word`) | - | there is none once grmb-lexical 2.6 links here |

K1 replaces the three tests in `crates/grimble-model/tests/it/keywords.rs`, which read grmb-lexical 2.6 today.

**Where it runs.** K1 to K3 as tests in `grimble-model` (they need only the crate and one file, so they run in `cargo test -p grimble-model` and fail in the edit loop). R1, R2, D1 and D2 beside the check of generated artifacts (`cargo dev gen rules`; `docs/design/shared/build-test-ci.md`), so local runs and CI report them together; if the twin is a generated page, the same job fails on a stale twin.

**Failure messages.** Each names the fact, both locations and the one fix.

```
language drift (K1): `exempt` is in KEYWORDS (crates/grimble-model/src/keywords.rs) and is not an adopted word in docs/design/grimble/LANGUAGE.md section 3.1
  fix: add the row to LANGUAGE.md, or remove the word from keywords.rs

language drift (K2): `atomic` is marked planned in LANGUAGE.md section 3.4 and is in PLANNING_BODY_WORDS
  fix: mark the row adopted and move it to section 3.2

language drift (R1): CAP009 is a registered rule (crates/grimble-bind) and has no adopted row in LANGUAGE.md section 8
  fix: add the row with its owning page

language drift (D1): PLAN063 is defined in docs/design/grimble/code-proofs.md:296 and its owning page is step-properties.md
  fix: replace the row with a link to LANGUAGE.md section 8, or move ownership there
```

**Acceptance.** Removing one word from `keywords.rs`, adding one, registering a planned id, and copying a rule row into a second page each fail with the message above and nothing else; the tree as it stands passes after the cleanup of part 1 rows 1 and 19 to 26, or with an allowlist of the remaining rows that only shrinks.

**Not in this slice.** Checking meanings, litmus results or grammar productions; generating the debt-form table (it needs the one key table first).

## 5. Status headers

Every page under `docs/design/grimble/` was checked against the parser (`crates/gob-symbols/src/docstatus.rs`): the status value is one of `current`, `draft`, `historical`, `generated`, `superseded-by <document>`, and every segment of the header line is a bold `Key:` pair. All 48 pages pass; no header needed a change. `link-staleness-opinion.md` is the one `superseded-by` page and its target exists.

One header outside the parser's vocabulary is stale and was left as it is: keyword-renames in the primary tree says "Decisions: none answered yet" and "Implementation: planned", while the dev-next copy says "implemented" (contradiction 4).
