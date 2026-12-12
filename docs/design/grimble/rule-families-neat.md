# Rule family: NEAT neatness

> **Status:** draft | **Owner:** grimble | **Decisions:** D59, D60, D118, D120, D121 | **Audience:** rule author | **Implementation:** partial

One purpose: the NEAT family (honesty, one abstraction level, caller-friendly signatures, thin hooks). Normative; implemented in grimble-lints.

Split from [rule-families.md](rule-families.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "rule-families.md N" names the section below. Other sections: see the [index in rule-families.md](rule-families.md#contents).

Implementation status: code exists for NEAT001-NEAT014, NEAT030, NEAT031 and NEAT037 (crates/grimble-lints/src/neat); the other ids this page names (NEAT018-NEAT020, NEAT026, NEAT027, NEAT029, NEAT032, NEAT033, NEAT041) have no id in any crate and are planned.

## 1. NEAT: neatness

### 1.1 Purpose

Four principles, each traceable to a source and each turned into rules
that are decidable on structure or that require a declaration:

1. Honesty (Smith, after Van Eerd): a function touches the outside world
   only through its signature. Pure is the special case with no
   mutation. Dishonesty is infectious upward, so honest functions live
   at the leaves and the dishonest shell sits at the roots (Bernhardt's
   functional core and imperative shell; Seemann's impureim sandwich).
2. One level of abstraction per function (Smith's golden rule; Martin's
   SRP; Parent's no raw loops; Van Eerd's separate producing data from
   acting on it). Section comments inside a body and dispatchers that
   grow logic are the structural smells.
3. Be nice to the caller: few positional parameters, no boolean flags,
   parameter objects, accept the weakest sufficient type, encode
   preconditions in types (newtypes, receipts, parse-don't-validate).
4. Thin hooks: framework entry points (`main`, `update`, handlers,
   dispatch tables) glue to right-side-up functions and hold no logic.

What is explicitly NOT lintable, and the family never pretends to:
whether an abstraction level is the right one, whether a name is good,
whether a responsibility is single, where to stop encoding invariants
in types, and idempotence without evidence (notes/research/neatness.md
section 9). The family also never fires on "too few" or "too small"
functions: Ousterhout's shallow-module objection stands, so NEAT has no
inverse of the extraction rules.

#### The ruff PR as the canonical example

astral-sh/ruff PR 29076: a scope check inside the AST dispatcher
(`checkers/ast/analyze/expression.rs`) grew from a one-line guard into a
condition with its own reasoning. The reviewer asked for it to move into
the rule function (`builtin_variable_shadowing`), and the merged diff
leaves the dispatcher as a plain `if rule enabled { call rule }` while
the rule owns the class-scope logic with a comment explaining it. That
is NEAT031 dispatch-site-owns-logic: a unit whose body is, by shape, a
sequence of guarded calls to peer units (a dispatcher) must not contain
a conditional or loop whose body does more than guard a call. The
remedy is always the same: move the logic to the callee or to a named
predicate.


### 1.2 Rules

#### Effects: the annotation vocabulary

Honesty is undecidable in general (Theorem 3 of the universal model),
so under section 4.6 the adapter reads it or requires it:

- Native markers map in where the language has them: Verse `<computes>`
  is `none`; D weak `pure`, Nim `func`, SPARK `Global => null` are
  `honest`; Haskell non-IO types are `none`; Rust `const fn` is `none`.
- Otherwise a directive on the unit: `grimble:effects <set>` where the set
  is `none`, `honest`, `io`, `any`, or a list of atoms `reads(X)`,
  `writes(Y)`, `clock`, `rng`, `env`, `fs`, `net`, `stdio`, `exit`,
  `panic`, `diverge`, optionally suffixed `total` (no panic, no
  divergence). `none` and `honest` are the sets that were once spelled
  as separate pure and honest verbs; there is one spelling per fact.
  Role markers: `grimble:core`, `grimble:shell`. Hooks are inferred from
  the framework vocabulary, an intentional dispatcher or an unverified
  claim the owner owns is an `accept` exception with a reason and
  expiry, and an idempotence claim is discharged by a bound `frob:tests`
  of kind `idempotent`; none of these has a dedicated marker (D120).
  The directives are in the `grimble:` namespace and evaluated here
  ([shared/code-model.md](../shared/code-model.md) section 4 has the table and the namespace rule).
- The atoms are the shared registry's ([binding.md](binding.md) section 7.5), which is
  hierarchical (`fs` covers `fs.read` and `fs.write`); there is one
  callee-vocabulary table per language and external symbols get effect
  sets from the `[neat.effects]` tables, which are views over it (clock,
  rng, env, fs, net, stdio, exit vocabularies, with defaults generated
  for Rust, Python, TypeScript, Go), so grimble's capability detectors
  and NEAT never disagree about what `std::fs::write` is.

The adapter's `effects(unit)` capability returns Bounds{lo, hi}: lo is
what the body provably does (direct calls to vocabulary symbols, reads
of mutable globals from the scope graph), hi is the closure over callees
with Unknown edges widening hi to `any`. A declared claim is then
VERIFIED (claim >= hi), CONTRADICTED (claim < lo, an Error) or
UNVERIFIED (between, reported Unresolved with the remedy to annotate the
callee or narrow the claim). An unverified claim is never clean; this is
the honesty boundary applied to honesty itself.

#### The catalogue (37 rules; the first ten ship first)

The first ten are ordered by evidence (lint-catalogue-2026-10-08: C is
the practitioner consensus factor, E_det the evidence a mechanical rule
can act on): NEAT004, NEAT003, NEAT012, NEAT031 and NEAT030 come before
NEAT006 and NEAT007, which have the weakest support. NEAT001, NEAT006 and
NEAT009 are contested or low-evidence: Advisory, and bound-tool only
where a tool exists.

Numbering: this table is authoritative. notes/research/neatness.md
section 6 used NEAT026 for must-use-missing and NEAT041 for
enum-glob-in-match; the design numbering keeps NEAT026 as exhaustive-match
(the merge request used the design numbering), and those two research
rules map to the language-level must-use row (NEAT032-037) and to the
bound clippy `enum_glob_use` under NEAT026; research ids are superseded.

Full table with predicates, knobs and per-language tool coverage in the
research note section 7. The Warn or Advisory defaults named in the table and
its "bound tool only, Advisory, off" cells are the pre-6.1.1 targets: every
NEAT rule is an Error when on and `off` where the table says off (shared/rules.md
6.1.1); every threshold is a materialized knob under `[neat]`.

Registry status (audit round 25): NEAT001-NEAT013, NEAT030 and NEAT031 are
implemented in the grimble-lints `neat` module as library scans (`neat::Rule`)
only. They are not yet `#[rule]` declarations and `grimble check` does not
call them (see the implementation status below), so they have no generated page
under docs/reference/rules; pages are generated from rule declarations and
arrive with the wiring. NEAT019 (command-query-separation) is specified and not
implemented.

| Id | Rule | Polarity | Needs | Evidence (catalogue C, E_det) | First ten |
|---|---|---|---|---|---|
| NEAT001 | function-too-long (lines or statements) | Pn | syntax | contested; K36 C 0.5, E_det 0.23 | bound tool only, Advisory, off |
| NEAT002 | parameter-count over `max_params` (default 5) | Pn | syntax | K35 C 1.77, E_det 0.48 | 1 |
| NEAT003 | boolean-flag-parameter (positional bool) | P+ | syntax, types where available | K35 C 1.77, E_det 0.48 | 3 |
| NEAT004 | nesting-depth over `max_depth` (default 3) | Pn | syntax | K04 C 1.78, E_det 2.8 (highest) | 2 |
| NEAT005 | cognitive-complexity (Sonar definition) | Pn | syntax | K04 C 1.78, bound | bound tool only |
| NEAT006 | raw-loop: a loop whose body exceeds `raw_loop_statements` and is not a named unit | Pn | syntax | contested (ADV007), weakest | 9, Advisory, bound only |
| NEAT007 | section-comment: comments that label phases inside one body | P+ | syntax | no source beyond one voice, weak | 10 |
| NEAT008 | parameter-object-candidate: the same N parameters repeated across units | Pn | syntax | unmeasured in the catalogue | later |
| NEAT009 | magic-value | P+ | syntax | K25 E_det 0.63, low | bound tool only, Advisory, off |
| NEAT010 | effect-ceiling-exceeded: a unit marked core or honest whose lo exceeds its claim | P+ | effects capability | unmeasured in the catalogue | 8 |
| NEAT011 | effects-undeclared: public unit without a claim where `[neat] require_effects` is on | P- | syntax | unmeasured in the catalogue | 8 |
| NEAT012 | hidden-state-read: read or write of a mutable global from a unit not marked shell | P+ | scope graph | K12 C 2.25 (consensus high, mined low), E_det 0.63 | 4 |
| NEAT013 | ambient-source-call: clock, rng, env, fs, net, stdio, exit called from a unit not marked shell | P+ | callee vocabulary | K13 C 1.23, E_det 0.2 | 7 |
| NEAT014-018 | shell-depth, core-calls-shell, io-in-leaf, injected-dependency-missing, materialize-instead-of-visit | mixed | effects, scope graph | unmeasured in the catalogue | later |
| NEAT019 | command-query-separation | P+ | effects | unmeasured in the catalogue | off by default |
| NEAT020-026 | type rules: weakest-type-parameter, newtype-candidate, precondition-in-type, receipt-type, strong-id, parse-dont-validate, exhaustive-match (NEAT026; bound clippy wildcard_enum_match_arm, ts-eslint switch-exhaustiveness-check, IDE0010/0072) | mixed | types capability | unmeasured in the catalogue | later |
| NEAT027-029 | boundary rules: ad-hoc-data-structure, incidental-structure, duplicate-shape | Pn | syntax, digests | unmeasured in the catalogue | later |
| NEAT030 | thin-hook: a unit marked hook (or matched by the framework vocabulary) with more than `hook_statements` statements of logic | Pn | syntax | consensus-led, ranked after NEAT031 | 6 |
| NEAT031 | dispatch-site-owns-logic (the ruff PR pattern) | P+ | syntax | consensus-led (ruff PR pattern) | 5 |
| NEAT032-037 | language-level: const-fn-candidate, must-use, nodiscard, unnecessary-mutation, global-init, effect-row-widening | mixed | per language | unmeasured in the catalogue | bound tools |

Where an existing linter implements a rule better per language (clippy
too_many_arguments and cognitive_complexity, ruff PLR0913 and C901,
eslint max-params and complexity, golangci gocognit and funlen), frob's
`[[check.tool]]` stage binds that tool's finding under the NEAT id
(parser owned by gob-check, id map by frob-check, `source_rule` kept on the
finding; docs/design/shared/rules.md section 4) rather than re-implementing it; the universal implementation is for languages
without such a tool. Rule pages say which applies.


### 1.3 Knobs

Every threshold is a materialized knob under `[neat]` in `grimble.toml`:
`max_params` (5), `max_depth` (3), `raw_loop_statements`,
`hook_statements`, `guard_weight` (2), `require_effects` (off) and the
`[neat.effects]` callee vocabularies, which are views over the one atom
registry (binding.md 7.5).


Implementation status (grimble-lints `neat` module, Rust only): NEAT010 and
NEAT031 ship first. `neat::scan` reads each function as a unit and takes
`frob:honest`, `frob:pure`, `frob:core`, `frob:effects ATOMS`, `frob:shell`,
`frob:trusted` and `frob:dispatcher` from the comments above it. The
`effects(unit)` capability answers `gob_ir::Answer<EffectSet>` from a callee
vocabulary (`neat::Options::vocabulary`, matching a call path or its trailing
segments) with local callees followed transitively: Exact when every callee
resolved, otherwise Bounds whose `hi` is open. A `lo` outside the ceiling is
Contradicted and fires NEAT010 (an Error: shared/rules.md 6.1.1 retired Warn
and Advisory); an open `hi` is Unverified, reported unresolved
and never clean. NEAT031 treats a function as a dispatcher when it is marked
or matches on one of its own parameters, and fires on a branch whose
condition weighs more than `guard_weight` (default 2): calls, plus 2 per
closure or nested branch group, plus the weight of any local feeding the
condition. The remaining syntax rules also ship for Rust: NEAT001 (`max_fn_lines`),
NEAT002 (`max_params`), NEAT003 (positional `bool` parameter), NEAT004
(`max_depth`), NEAT005 (`max_cognitive`, Sonar scoring), NEAT006
(`raw_loop_statements`), NEAT007 (two or more phase-label comments in one
body), NEAT008 (`param_object_params` repeated `(name, type)` pairs across
units), NEAT009 (`magic_values`), NEAT011 (`require_effects`), NEAT012 (a
`static mut` or interior-mutable static touched from a non-shell unit),
NEAT013 (a vocabulary call in a unit with no claim; claimed units are covered
by NEAT010) and NEAT030 (a `frob:hook` unit or one named with a
`hook_prefixes` prefix holding more than `hook_statements` statements). The
bound-tool-only rules NEAT001, 005, 006 and 009 are off by default (limit 0 or
flag false). `neat::Options::from_config` materializes the `[neat]` table from
its entries: the number, flag and list knobs above, `core_paths` (files whose
unclaimed units count as `frob:core`, applied by `neat::scan_at`) and
`effects.<path> = atom` vocabulary entries. Not yet done: Python and
TypeScript, NEAT031 `movable` wording, NEAT003 call-site part, NEAT012
captured reads, the bound-tool entries, `grimble check` wiring and the rule
declarations that give each NEAT id a reference page.


### 1.4 Decided

Decided (decision-log row D59, accepted 2026-10-04): grimble owns the
family (D4 of the 2026-10-04 consistency pass; README D63), the four
principles and the annotation vocabulary above; NEAT never penalizes small functions; CQS
off by default (Smith's `remove_if` is honest, Meyer's rule disagrees);


### 1.5 Open

Open for the owner:
1. Should `[neat] require_effects` default to on for the public surface
   of this repository from milestone 2 (dogfooding section 4.6), with
   the Rust adapter promoting precision by analysis so most units need
   no directive?
2. NEAT031's dispatcher-by-shape heuristic (a body that is mostly
   guarded calls) will have false positives on state machines; is
   an `accept` exception on NEAT031 acceptable as the opt-out (D120), or should the rule be
   Advisory until the heuristic is measured on this repository?
