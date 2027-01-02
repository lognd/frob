# Grimble's type system aligned to quartzite: quantities as primitive types

> **Status:** draft | **Owner:** grimble | **Decisions:** Q1 to Q16 argued and decided here (section 9) | **Audience:** contributor | **Implementation:** planned (slices QZ1 to QZ10, section 10; ticket 01MBAEB9VSEAHMJ90SD19J3AR0)

This page amends [comptime.md](comptime.md) and supersedes parts of [units-from-lithos.md](units-from-lithos.md). It answers one owner request (2027-01-02, verbatim):

> "I want the type system to look like quartzite (from lognd/lithos on GitHub), especially regarding units as primitives, and I think we already have a bunch of units work."

The owner of lithos is also the owner of frob, and quartzite is their language, so this page prefers fidelity to quartzite unless there is a strong reason to differ. Each difference is listed with its reason (section 3).

**Sources.** Quartzite was read from a shallow clone of `github.com/lognd/lithos` at commit `481caf8f428d3f97aa2a1bcf0310830a1652b1da`. Its paths are relative to that repository and pinned to that commit. Abbreviations:

| Key | File (lithos @481caf8f) |
|---|---|
| QS7 | `docs/spec/quartzite/02_numerics_and_measurement/s07_quantities_and_units.md` |
| QL | `docs/spec/quartzite/01_core_language/s02_lexical_structure_grammar_discipline_names_vocab/04_2_3_literals_and_unit_position.md` |
| QS8 | `docs/spec/quartzite/02_numerics_and_measurement/s08_scaled_numbers.md` |
| Q31 | `docs/spec/quartzite/01_core_language/s03_basic_types_void_noreturn_integers/02_3_1_rules.md` |
| QE | `docs/spec/quartzite/06_diagnostics/s32_error_codes/00_intro_and_rules.md` |
| R43 | `docs/spec/lithos/04_regolith/4_3_units_dimensions_and_kinds.md` |
| R45 | `docs/spec/lithos/04_regolith/4_5_type_spine.md` |
| R412 | `docs/spec/lithos/04_regolith/4_12_std_control.md` |
| S34 | `docs/spec/lithos/03_syntax/3_4_quantities.md` |
| S35 | `docs/spec/lithos/03_syntax/3_5_type_spine.md` |
| EBNF | `docs/spec/lithos/03_syntax/grammar.ebnf.md` |
| CODES | `docs/spec/CODES.md` |
| UT | `crates/regolith/regolith-units/data/units.toml` |

Grimble paths are relative to this repository. CT is [comptime.md](comptime.md), UL is [units-from-lithos.md](units-from-lithos.md), and the polls of this page are in section 8.

## 0. The answer in one screen

- **Quantities are primitive types, and units are table rows.** The lithos developer (via the coordinator, 2027-01-02) pointed out that lithos does not make units grammar primitives: they are rows of one table (R43 line 7, "the single unit table"), and the lexer needs no table (QL line 5). The two readings agree once the levels are separated. A **quantity type** `[U]` is a built-in type former, like `int` and `list<T>`. Its argument is a unit expression that the one data table resolves to a dimension and a kind. So in grimble's type system a quantity is as primitive as `int`, and adding a unit never touches the grammar.
- **Literals follow quartzite.** A single unit is glued to its number (`30s`, `5MiB`), and a compound unit is bracketed (`100[req/s]`, `3[KiB/(req*s)]`). A spaced `30 s` is refused (new UNIT013), and `grimble fmt --fix` rewrites it. A bare compound `100req/s` is refused (UNIT005, amended). The precision written in a literal is kept exactly as written.
- **Nothing is implicit.** There are no default units. A bare number where a quantity is needed is an error (UNIT003). No unit converts to another dimension or kind. There is no representation and no rounding, because every value is an exact rational. Equality and order compare exact values, so `1000ms == 1s` is true, and comparing across dimensions or kinds is an error, never `false`.
- **Dimension algebra follows regolith.** Dimensions are vectors of rational exponents over bases. `*` and `/` compose dimensions, while `+`, `-` and comparisons require equal dimension and kind. Kinds separate equal dimensions (`baud` against `Hz`, a date against a duration). Affine values (instants, and absolute temperature in the SI pack) follow quartzite's absolute and delta rules. Log units are designed but reserved (UNIT015).
- **Grimble's table adopts regolith's schema** (UT lines 3 to 11), so a regolith fragment loads unchanged. The core table keeps grimble's software bases. An opt-in `std.units.si` pack is seeded from regolith's table.
- **Ranges use quartzite's operators.** `lo..=hi` is closed. `lo..hi` is half-open and is legal on integers only. `..=hi` has only an upper bound and `lo..` only a lower one. Each end carries its unit. The constraint stays a clause, `int in 0..=7`, rather than quartzite's `int<0..=7>`: head-to-head this won 3 of 3, and quartzite's form came second 3 of 3.
- **The errors keep grimble's ids** (UNIT001 to UNIT016). Each rule page names its lithos equivalent code. Sixteen codes are defined, nine of them new. The five samples the owner asked for, plus three more, were polled with blind Haiku readers over four rounds (section 7).

| # | Decision (argued in section 9) |
|---|---|
| Q1 | a quantity type `[U]` is a primitive type former; unit names are rows of one data table |
| Q2 | literals: glued single unit (`30s`), bracketed compound (`100[req/s]`); spaced is UNIT013, bare compound is UNIT005 |
| Q3 | a quantity type is always written in brackets, `[s]`; the bare head `s` and `quantity<s>` are near misses |
| Q4 | a quantity type takes no representation; `[s]<u32>` is UNIT016 |
| Q5 | a quantity type may take one kind word, `[K]<delta>`, as quartzite writes `K<delta>` |
| Q6 | ranges: `..=` closed, `..` half-open on integers only, `..=hi` and `lo..` one-sided, a unit on each end; the constraint is the clause `T in RANGE` |
| Q7 | regolith's table schema, exactly; the core table keeps software bases; `bit` is a base and `B = 8 bit` with SI and binary prefixes |
| Q8 | an opt-in `std.units.si` pack seeded from regolith's table: linear SI units and affine temperature; log units reserved (UNIT015); no `pi` rows |
| Q9 | equality and order are exact after scaling within one dimension and kind; across dimensions or kinds they are an error |
| Q10 | a written precision is kept as written and is not part of the type; no value is ever rounded |
| Q11 | explicit exits and entries are quartzite's methods: `x.value_in(ms)`, `ms.of(n)`, `x.to(ms)` |
| Q12 | no user type parameters, and so no dimension generics (CT D1 stands) |
| Q13 | a bare number is dimensionless; a dimensionless quantity is `[1]`; `%` is a dimensionless unit; a bare number never fills a quantity slot |
| Q14 | the kind of an affine literal comes from its position, as in quartzite; no unit token marks a difference |
| Q15 | keep grimble's UNITnnn ids, and add the lithos code to each rule page |
| Q16 | `where` claims and GRL compare quantities exactly; the f64 and printed-text comparison is removed |

## 1. Quartzite's type system, as read

### 1.1 The spine

Every value has a type on one spine: "representation x dimension x kind x domain x frame x band. No level converts implicitly; every conversion is a named call with its method written" (S35 line 7). The kernel side of the spine (the unit table, kinds, bands) is regolith's, and "every front end refuses the same programs with the same codes" (R45 line 7).

| Level | Quartzite spelling (S35 lines 11 to 16) | Grimble today |
|---|---|---|
| representation | `mV<u16>`, `degC<f32>`, `V<fixed<i15, frac: 12>>`, converted by `.to(T, .round \| .sat \| ...)` | none: every value is an exact rational (`units.rs` line 21, `Rational` over `i128`) |
| dimension | "by the unit literal"; "arithmetic composes; no cast" | a dimension vector (`units.rs` line 168) |
| kind | `torque<N*m>`, `V<f32, rms>`, `K<delta>`, `kPa<f32, delta>` | a kind per unit row and a `kind_op` table, with kinds `duration` and `instant` (`data/units.toml` lines 180 to 214) |
| domain | `signal<time, V>`, `tf<z, ts: 1ms>` | not applicable |
| frame | `vec<N, 3> in frame.base` | not applicable |
| band | `Band<Q>`, `.wc`, `.stat` | not applicable (UL section 3) |

### 1.2 Quantity types

- "Runtime types read `Hz<u32>`, `mV<i16>`, `degC<fixed<i16, frac: 4>>`, `rad<f32>`, `[rad/s]<f32>`: a unit head that is one table symbol may be written without brackets (`Hz<u32>` is `[Hz]<u32>`, the spelling regolith prints), and a compound unit is bracketed" (QS7 line 7).
- "A quantity type head always carries its representation: bare `Hz` in a type position is `R20102 kind_ambiguous_type` ... There is no default width: a width is a decision" (QS7 line 7).
- Compile-time constants may omit the representation and carry only a kind. The examples are `let d: K<delta> = 5K;` and `const dp_max: kPa<delta> = 360kPa;` (S34 line 27).
- Units appear as type arguments of std types, with unit arithmetic over the parameters: `type PidCfg<Q, U> = { kp: U/Q, ki: U/(Q*s), kd: U*s/Q, ... }` (R412 line 12). UL section 1.9 said lithos has no dimension polymorphism. That was true of functions, but R412 shows unit parameters in std types. This page corrects UL on that point.
- Integers are intervals: "A type is an interval: `int<lo..=hi>`. `uN`, `iN` for N in 1..=64 are aliases" (Q31 line 5). Generics: "A `fn` or `task` may declare type parameters after its name (`fn f<T>(x: T)`) ... checked per instantiation" (Q31 line 12).

### 1.3 Literals

From QL lines 5 to 17:

```
quantity  := dec suffix              // 16MHz 3.3V 500ms 5% 30ppm 2KiB 0.1dps 1ulp
           | dec '[' unit_expr ']'   // 9.81[m/s^2] 3[V/K] 100[rad/s] 1e-3[V*s/rad]; compound units only: 3[V] is fmt'd to 3V
suffix    := unit_chars              // ... a '/' or '^' inside is a compound suffix and is R10104 unit_compound_suffix
unit_expr := term ('*' term | '/' term)* ;  term := [prefix] unit ['^' int] | '(' unit_expr ')'
```

- Unit position: "A unit name is read only in unit position: the suffix of a number, the inside of `[..]` after a number, the head of a quantity type, a format spec, and the right side of a `unit` declaration. Everywhere else `s`, `m`, `V`, `k` are identifiers. The lexer needs no unit table" (QL line 5).
- S32 row "Quantity literal": "`dec unit` with no space". I found no refusal code for a spaced `3 V`; it is probably a parse error, but this is **unverified**.
- Decimal literals are exact rationals. A store that is not exact needs a rounding word: "`0.1` into `f32` is `Q25008 literal_inexact_float_store`" (QL line 23).
- Percent carries its written scale: "`69%`, `69.0%` and `69.00%` are three types, and `lithos fmt` never adds or strips a zero" (QL line 24, decision N14-L759). This is for fixed-point storage (QS8 line 15 onwards, `pct<uN>`).
- Prefixes are case-sensitive, and a bare SI prefix (`100k`) is `R10103` (QL line 31). "A literal whose only difference from another literal or named constant in the same expression is prefix case is `R10105 literal_prefix_case_confusable`" (QL line 32).
- Time units are `ns us ms s min h d`, with `1min` and "never `1m`" (QL line 36; R43 line 55).
- An alias is written `unit dps = deg/s;` (QL line 39). It adds no dimension, kind or base (QS7 line 14), and a name that collides with a table symbol is `R25315 unit_alias_collision` (CODES line 1330).

### 1.4 Dimensions, kinds, arithmetic

- A dimension is "a vector of rational exponents over the bases": the seven SI bases, `rad` ("a base like any other, never set to 1"), the counts `Sa count cycles levels bit`, and bases that can be extended per kernel version (R43 lines 9 to 16).
- A kind "separates quantities of equal dimension that must never mix" (R43 line 18). Examples: torque and energy, absolute, delta and gauge pressure, `Hz` and `rad/s`, the voltage kinds. "`baud` is a kind of the dimension `Hz`, not a plain unit" (QS7 line 8).
- "Equal dimension and kind compare. Units whose dimension and kind match compare and add after exact scaling: `V/ohm` against `mA` ... Unequal dimensions in a sum or comparison are `R25301 kind_mismatch`, printed with both exponent vectors" (R43 line 37).
- Arithmetic in a body (decision N14-Q296, QS7 line 12): `+`, `-`, comparison, `min`, `max` and a store need one dimension and kind. `*` and `/` compose, so `V / V` is a ratio. `sin` and `cos` take an angle.
- A literal compared with a runtime quantity "converts at compile time into the variable's representation" (QS7 line 13).
- Affine values: "Absolutes cannot be added to each other or scaled; absolute minus absolute is a delta; absolute plus delta is an absolute. A literal in a delta slot is a delta" (QS7 line 10). Also "Absolutes do not scale, except on the ratio scale ... `2 * 80degC` and `80degC + 60degC` are errors (`R25303 absolute_in_delta_position`)" (R43 line 36). No unit token marks a difference (R43 line 56; S34 line 27).
- Log units are views: "`dB`-family units are views of linear quantities ... `dBm + dBm` is `R25206 db_in_sum` ... a `dB` view added to a linear ratio is `R25309 db_ratio_mixed`" (QS7 line 25).
- Angles: `rpm` against `rad/s` is `R25314`, and dropping the exponent is `R25304` with the fix `.tangential(r)` (QS7 line 9). Angle never mixes with a dimensionless value (R43 line 39).
- Exits and entries: "`x.value_in(u)` is the number of `u` in `x` ... and `u.of(r)` makes a quantity of `r` units of `u`; they are the explicit exits and entries of the unit system. `x.to(K)` is the explicit conversion, and `x.to(K, method)` where the kind family names a method" (QS7 line 8; R43 line 60).
- "Quartzite does not implement units ... it links the regolith kernel" (QS7 line 21). The one table is `units.toml`, with the schema at UT lines 3 to 11: `kind` rows (`name`, `dim`, `absolute`), `unit` rows (`symbol`, `base` or `def`, `scale`, `pi`, `offset`, `kind`, `prefixes`) and `kind_op` rows (`a`, `op` of add, sub, mul or div, `b`, `result`).

### 1.5 Ranges and refinement

- "`a..=b` closed, `a..b` half-open ... the one interval spelling ... `0pF..=40pF`, never `..40pF`; ... `a..b` on a non-integer quantity is `R25415 interval_half_open_quantity`" (S34 line 16; CODES line 1342, fixed `report` level, not waivable).
- Each end carries its own unit: `75degC..=80degC`, `0V..=3.3V` (QL line 20). An upper-only bound exists in calls: `clock: ..=12MHz` (QS7 line 66) and `bounce: ..=10ms`. I did not find a lower-only `lo..` on a quantity (**unverified**).
- The integer range is a type, `int<0..=1000>` (S34 line 17). A percent range is a type argument, `pct<u16, lo%..=hi%>` (QS8 line 22).

### 1.6 Errors

- "One code, one failure path: one predicate, one message, one fix, one stage. A code that would list several mechanisms ... under one number is split" (QE line 5).
- Codes are `<letter><stage><family><seq>` with a slug, "always written with its slug" (QE line 5).
- The unit codes are regolith's: `R25201 dimensionless_literal` (CODES line 1303), `R25301 kind_mismatch` (line 1316; "a dimension mismatch is a missing row of the kind operation table and prints this code with both exponent vectors", decision Q286), `R25303 absolute_in_delta_position` (line 1318), `R25313 unit_unknown` (line 1328), `R25315 unit_alias_collision` (line 1330), `R10104 unit_compound_suffix` (line 1268), `R20102 kind_ambiguous_type` (line 1291), `R25403 interval_as_number`, `R25415 interval_half_open_quantity`.
- Message style (S35 lines 34 to 45): "`kind mismatch: torque + energy; same dimension, different kind. Write 2.5[N*m].to(J) only if the arm rotates through 1rad`"; and `R25201`'s template: "`<literal>` has no unit where `<quantity>` is expected. Write the unit after the number" (CODES line 1303).

### 1.7 What the lithos developer said, checked against the files

The coordinator relayed notes from the lithos developer on 2027-01-02. Each note is checked here against the files, which win.

| Note | Checked |
|---|---|
| the authority is `docs/spec/quartzite/`, `docs/spec/lithos/04_regolith`, `DECISIONS.md`, `CODES.md`; a 1.0 reference is landing in `docs/spec/quartzite/1.0/`, and only pages marked "current \| checked" are authoritative | `docs/spec/quartzite/1.0/` **does not exist** at 481caf8f. The pages read here are marked `Status: current`. When 1.0 lands, this page must be re-read against it (section 11, open question 1) |
| "literals are number then bracketed unit, e.g. `0.8[V/A]`" | half right. The bracket is for compounds only. A single unit is a glued suffix, and "`3[V]` is fmt'd to `3V`" (QL line 13). This page follows the files |
| "R25301 unknown unit" | **wrong** per CODES: `R25301` is `kind_mismatch` (line 1316) and `R25313` is `unit_unknown` (line 1328) |
| precision is part of the literal; fmt never adds or strips trailing zeros | confirmed (QL line 24) |
| do not copy their mixed-precision handling; they now refuse it at the literal | consistent with QL line 24, where more written places than the target is `R25009` and no rounding is guessed. Grimble has no target scale, so the case cannot arise (Q10) |
| no implicit conversion across dimensions; scaled units convert exactly; affine and log units are distinct kinds | confirmed (R43 lines 36, 37, 57) |
| lithos `design/` is being migrated to current grimble syntax (ticket ~NRGQCM5) | not checked: the ticket is in the lithos ledger, not this one. At 481caf8f, lithos's `.grmb` files write one spaced quantity (`grep` over `design/*.grmb`), so migration cost there is near zero |

### 1.8 Drift inside lithos, noted

- In the spec, torque has dimension `kg*m^2*s^-2*rad^-1` (R43 line 22), but the shipped table defines `J` as `N*m` (UT line 73). Torque and energy are therefore equal dimensions in code and unequal in the spec.
- The spec makes `dBm` a view with a reference (QS7 line 25), but the table has `dBm` as `def = "1"` with kind `ratio_dbm` (UT line 110).
- The retired delta rows noted in UL section 1.5 are still present in the table.

Grimble copies the spec, not the drifted rows (Q8).

## 2. What grimble already has for units

| Piece | State | Where |
|---|---|---|
| dimension vector of rational exponents; exact `i128` rationals with checked arithmetic; `Exact::compare` | **built** | `crates/grimble-model/src/units.rs` lines 21, 168, 249, 288; slice tickets 01MA302DSKXRE1B3664Y611T7C, 01MA302FRPP5933YJJK8P6DJ1F (done) |
| the TOML table: prefix families, base and `def` rows, scale, `kind`, `[[metric]]`, `[[attr]]`, `[[kind]]`, `[[kind_op]]` | **built** | `crates/grimble-model/data/units.toml` (214 lines) |
| bases `s B req msg evt op`; `min h d` derived; `%` is dimensionless with scale 1/100; `B` takes binary prefixes only | **built** | `data/units.toml` lines 66 to 115 |
| UNIT001 to UNIT004 (unknown, dimension mismatch, bare number, inexact or overflow) | **built** | `grmb-rules.md` lines 40 to 43; `quantity_check.rs`; ticket 01MA302EQBJCY8G5PFD76E91MQ (done) |
| UNIT005 bare compound beyond one `/`, with the bracket form `[...]` | **built** | `unit_expr.rs` lines 1 to 25; ticket 01MA302JQ19H270KM894ZBTHW0 (done) |
| UNIT006 date against duration, the `instant` and `duration` kinds, the `kind_op` table | **built** | `grmb-rules.md` line 45; ticket 01MA302HQCVSXD6GHY40646PX3 (done) |
| UNIT007 unregistered `bound` metric; metric rows; `attr delay` and `attr period` dimension slots | **built** | `data/units.toml` lines 123 to 171; `check.rs` lines 2616 to 2630; ticket 01MA302GTR90HTBSVJ6A70Q0VR (done) |
| UNIT008 model-file unit aliases, scaled (`unit krps = 1000 req/s;`), built to a fixpoint | **built** (the owner approved scaled aliases on 2026-12-17, UL open question 7) | `unit_alias.rs` lines 1 to 5; ticket 01MA302KSVSXQW35E2VKP4QY4Q (done) |
| `within` and `retry within` checked through the table | **built** | `plan_check/within.rs`; ticket 01MA3A28P460EHFAKXK4X6FNTQ (done) |
| goal `bound` with a typed quantity | **built** | `plan_check/goal_bound.rs`; ticket 01MA301K2VX5ZK84SRBEC77FYZ (done) |
| EXC age arithmetic through `kind_op` | designed, open | ticket 01MA3SDV5X7X0FQTZ81G6RDCM1 (todo) |
| pack-added unit aliases through table fragments | designed, open | ticket 01MA3SDVR2X7SAX1Z7WPJXA2E1 (todo) |
| the units epic | open | ticket 01MA301RE6MYFGGYAH7Q7Z90ZA (todo) |
| the quantity type `[s]` in `declare attr`, `key<T>`, `list<T>` | designed only | CT lines 67, 71, 208 to 212, 266 to 285; ticket 01MBACM33QG0VES6135RPP9RAB (todo) |
| the spaced literal `30 s`, printed by fmt with one space | **built**, changed here | `grmb-lexical.md` lines 74 to 77; 75 spaced uses in the tracked `.grmb` files of this repository |
| `where` comparisons of attrs | **built, and wrong for quantities** | `where_claim.rs` lines 90 to 95 carry an `f64`; lines 170 to 176 parse only `Value::Number`, so a quantity attr under `<` or `<=` is "where-not-number" (line 183); lines 267 to 276 compare `==` on the printed text, so `1000 ms == 1 s` is false |
| GRL quantities | **missing** | GRL's `unit` is a code unit kind (`grl-spec.md` lines 350, 366, 371), and GRL has no quantity literal |
| log units, affine temperature, angles, SI physical units | missing | none in `data/units.toml` |
| intervals on quantities (`UNIT009 interval-as-number`) | reserved only | UL rank 8 |

In short, the dimension algebra, the exact arithmetic, the table and eight rules are built. What this page changes in the built code is the literal form, the table schema, the `where` comparison, UNIT005 and UNIT006. What it adds is the type former, kinds in types, ranges, conversions and seven new rules. Section 10 gives the order.

## 3. Side by side: quartzite construct to grimble construct

| Quartzite construct (source) | Grimble | Verdict | Reason |
|---|---|---|---|
| one unit table as data, shared, fragments add rows and never rules (R43 line 7; QS7 line 14) | one table (`data/units.toml`), pack fragments | **adopt** (built) | already the design |
| table schema `kind`, `unit` (`base`, `def`, `scale`, `pi`, `offset`, `kind`, `prefixes`), `kind_op` (UT lines 3 to 11) | same schema; `pi` must be 0 | **adopt**, `pi` refused | a regolith fragment then loads unchanged. Grimble has no angles, so a `pi` row would be dead weight in exact `i128` arithmetic (Q7, Q8) |
| dimension as a rational exponent vector; counts are bases, never 1 (R43 lines 9 to 16) | same; bases `s bit req msg evt op` | **adopt** (built) | already the design |
| glued literal `30s` (QL lines 7 to 14) | `30s` | **adopt** (changed from `30 s`) | Q2 |
| compound in brackets `9.81[m/s^2]`; bare compound is R10104 (QL line 13) | `100[req/s]`; bare `100req/s` is UNIT005 | **adopt** (changed from one bare `/`) | Q2 |
| `3[V]` formatted to `3V` (QL line 13) | `30[s]` formatted to `30s` | **adopt** | one canonical spelling |
| unit position: a unit word is read only after a number, in `[..]`, in a type head, in a `unit` declaration (QL line 5) | same, plus the argument of `.value_in`, `.of`, `.to` | **adopt** | `s` stays an identifier elsewhere |
| quantity type head `Hz<u32>` = `[Hz]<u32>` (QS7 line 7) | `[Hz]` only | **adapt** | grimble has no representation slot, and the bare head `s` was the worst-ranked and most misread form, 3 of 3 (Q3) |
| representation `<u32>`, `<f32>`, `fixed<..>`, required (QS7 line 7; S35 line 11) | none; `[s]<u32>` is UNIT016 | **refuse** | every grimble value is an exact rational that is loaded, never stored (Q4) |
| kind word in a type, `K<delta>`, `kPa<delta>` (S34 line 27) | `[K]<delta>` | **adopt** | Q5 |
| bare kind-ambiguous type `Hz` is R20102 (QS7 line 7) | the bare head is not grimble syntax at all; writing one is the near miss MDL000 (Q3) | **adapt** | same outcome, loud, with a fix line |
| no default unit; bare number in a quantity slot is R25201 (QS7 line 8; S35 line 7) | UNIT003 | **adopt** (built) | |
| no implicit conversion across levels (S35 line 7) | same | **adopt** | |
| equal dimension and kind compare and add after exact scaling (R43 line 37) | same; `1000ms == 1s` | **adopt** | Q9 |
| `*` and `/` compose dimensions; `V / V` is a ratio (QS7 line 12) | same, in load-time expressions | **adopt** | |
| kinds separate equal dimensions; kind-op table (R43 lines 18 to 32) | same; a new UNIT011 for a kind mismatch | **adopt** | Q15 gives the split from UNIT002 |
| dimension mismatch folded into R25301 kind_mismatch (decision Q286; CODES line 1316) | UNIT002 (dimension), UNIT010 (count base only), UNIT011 (kind) | **adapt** | the three need different fixes, and QE line 5 says such a code "is split" (Q15) |
| absolute and delta, kind from the position, no delta token (QS7 line 10; R43 lines 36 and 56) | same for `instant`, and for temperature in the SI pack | **adopt** | Q14 |
| log units as views, R25206, R25309 (QS7 line 25) | reserved; a log unit is UNIT015 | **adopt the rules, defer the build** | no grimble model uses dB. The rules are recorded so the build is a table edit plus one check (Q8) |
| angle base `rad`, `pi` magnitudes, R25304, R25314 (QS7 line 9) | refused | **refuse** | grimble has no angles (UL section 3 stands). A `pi` row is refused at table load |
| `%` as a dimensionless unit of scale 1/100; `ppm` (QL line 37) | `%` (built); `ppm` added | **adopt** | |
| `%` literal carries its written scale as its type (QL line 24) | the written precision is kept as the lexeme and printed back; it is not a type | **adapt** | grimble has no storage scale, so there is no place to lose precision. The developer's warning against guessing is met by never rounding (Q10) |
| `x.value_in(u)`, `u.of(r)`, `x.to(u)` (QS7 line 8) | same three methods, only in load-time expressions | **adopt** | poll 3 of 3 (Q11) |
| `x.to(K, method)` for kind families (R43 table) | refused | **refuse** | no grimble kind family has a method. A kind change is UNIT011 with a fix that names the declaration |
| `unit dps = deg/s;` alias (QL line 39) | `unit rps = [req/s];`, and the scaled `unit krps = 1000[req/s];` | **adopt, plus a scale** | owner-approved scaled aliases (UL open question 7) |
| `a..=b`, `a..b`, R25415 (S34 line 16) | same; a half-open range on a quantity is UNIT014 (an error, not a report) | **adopt** | grimble has no warnings level (CT 6.2 "Refused: warnings") |
| `int<0..=1000>` (S34 line 17; Q31 line 5) | `int in 0..=1000` | **adapt** | poll 3 of 3 for the clause; the `in` clause already reads as the predicate in CT's error text (Q6) |
| `fn f<T>`, `PidCfg<Q, U>` unit parameters (Q31 line 12; R412 line 12) | none | **refuse for now** | CT D1. No grimble `fn` computes with gains (Q12) |
| R10105 prefix-case confusable (QL line 32) | UNIT012, the ambiguous literal | **adopt** | |
| `ulp`, tolerances `+/-`, `Band`, `.wc`, `.stat` (S34 lines 19 to 70) | none | **refuse** | grimble has no tolerance stacks (UL section 3). UNIT009 stays reserved for intervals of measured evidence |
| `R`-prefixed stage-numbered codes (QE line 5) | UNITnnn, with the lithos code on each page | **adapt** | Q15 |
| message style: offending pair, reason, literal fix (S35 lines 34 to 45) | CT 6.3 labelled lines | **adopt** (equivalent) | |

## 4. The type system

### 4.1 Types

This replaces the `type` production of CT 2.4 (the `range` production changes too):

```
type       = "bool" | "int" | "number" | "str" | "date" | "flag"
           | "[" UNIT_EXPR "]" [ "<" KIND ">" ]       (* a quantity: dimension and kind of the unit; KIND is a kind word, Q5 *)
           | "list" "<" type ">" | "key" "<" type ">"
           | "node" | "contract" | "flow" | "claim"
           | STRING { "|" STRING } ;
constraint = type [ "in" range ] ;
range      = bound "..=" bound                       (* closed *)
           | bound ".." bound                        (* half-open, integers only; on a quantity UNIT014 *)
           | "..=" bound                             (* at most *)
           | bound ".."                              (* at least *)
bound      = INT | NUMBER | QUANTITY | DATE ;          (* a quantity bound carries its own unit: 0ms..=500ms *)
```

- `[U]` accepts a quantity whose dimension and kind equal those of `U`. The unit inside the brackets fixes **only** the dimension and kind, never a scale, because there is no representation (Q4). So `[s]` and `[ms]` are the same type. `grimble fmt` prints the unit as written, and the canonical unit in a std declaration is the base (`[s]`, `[B]`, `[req/s]`).
- A type carries at most one kind word, and only when the kind is not already fixed by the unit. `[K]<delta>` is a temperature difference and `[K]` is an absolute temperature (both from the SI pack, Q8). `[d]` is a duration, and an instant is the type `date`. A kind word the table does not know is UNIT001, with the nearest kind words listed.
- `int`, `number` and `[1]` are three types. `int` is a whole number and `number` an exact rational, and neither has a unit. `[1]` is a dimensionless quantity, the type of `50%` and of `5[1]` (Q13). A bare `0.5` does not fill `[1]`: that is UNIT003, because a declared quantity type asks for a written unit.
- There is no inference into declarations. Inside an expression a literal's type is read off its unit. `*` and `/` compose, and `+`, `-`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `min` and `max` need one dimension and kind (QS7 line 12). A `fn` declares every parameter and result type (CT 3.2, "Inference").

### 4.2 Literals

- `NUMBER UNIT`, glued: `30s`, `5MiB`, `99.9%`, `2min`. A single unit is a table symbol, a prefixed symbol, or an alias.
- `NUMBER "[" UNIT_EXPR "]"`, glued: `100[req/s]`, `3[KiB/(req*s)]`, `5[1]`. Inside the brackets, `*` and `/` read left to right, `^` takes an integer power, and parentheses group (built, `unit_expr.rs` lines 1 to 5). `30[s]` is formatted to `30s`.
- `30 s` is UNIT013, and `grimble fmt --fix` glues it (Q2). `100req/s` is UNIT005 (Q2).
- `m` is never a minute (built, UL section 1.3). `1m` is UNIT001 with `min` first among the nearest symbols.
- A sign glued to the number belongs to the literal (`-5s`). Whether a negative quantity is legal depends on the slot's range, never on the literal.
- The written precision is the lexeme. `99.9%` and `99.90%` are the same value, each is printed back exactly as written, and `grimble fmt` never adds or strips a zero (QL line 24; Q10).

### 4.3 Dimension algebra

| Operation | Rule | Refused with |
|---|---|---|
| `a + b`, `a - b` | equal dimension and kind, or a `kind_op` row (instant - instant = duration; instant + duration = instant) | UNIT002, UNIT010, UNIT011, UNIT006 (affine) |
| `a * b`, `a / b` | exponents add and subtract; the kind is dropped unless a `kind_op` row names one; an absolute operand is refused except an absolute in an offset-0 unit (`K`) in the SI pack (R43 line 36) | UNIT006 for an absolute in `*` or `/` |
| `a == b`, `a != b`, `<`, `<=`, `>`, `>=` | equal dimension and kind; compared exactly after scaling (Q9) | UNIT002, UNIT010, UNIT011; never `false` |
| `n * a`, with `n` an `int` or `number` | scales `a`; a bare number in a product is a scale factor, never a unit | UNIT006 when `a` is absolute |
| `a + n`, `a < n`, with `n` a bare number and `a` a quantity | refused | UNIT003 (the fix writes `n` with `a`'s unit) |
| `x.value_in(u)` | `x` and `u` of one dimension and kind; result `number`, exact | UNIT002, UNIT010, UNIT011 |
| `u.of(n)` | `n` an `int` or `number`; result `[u]` | UNIT003 if `n` already has a unit |
| `x.to(u)` | the same value, printed in `u`; one dimension and kind | UNIT002, UNIT010, UNIT011 |
| overflow of `i128` in any step | the value is Unknown and the claim is not checked, never a wrong verdict | UNIT004 (built) |

A quotient of equal dimensions is dimensionless (`d / 1ms` is a `number`, as in quartzite's `V / V`). Which `kind_op` rows exist is data: a pack adds rows, never rules (R45 line 21).

### 4.4 Units in declarations, where-claims and GRL

- **`declare attr`.** `declare attr delay: [s] in 0ms..=30s;` and interface members `attr period: [s];`. The std pack's declarations replace the `[[attr]]` rows of `data/units.toml` (lines 165 to 171): `declare attr delay: [s];` and `declare attr period: [s];`. After CT1 only a declaration gives an attr a type, so the table keeps units, kinds and metrics, and attr typing moves to the language.
- **Clauses.** `age 5min;`, `rate 100[req/s];`, `size 4KiB;`, `within 300ms`, `bound latency api <= 2s;` and `offers retention = 30d;` keep their meaning and change only their spelling (Q2). The `[[metric]]` rows stay the slot table for `bound METRIC`. UNIT007 is unchanged.
- **`where` claims (CC) and load-time expressions.** The values compared are quantities with exact magnitudes. `attr delay of A <= attr delay of B` compares exactly across units (`1000ms <= 1s` holds and `1000ms == 1s` is true). A pair whose two values have different dimensions is a load error (UNIT002, UNIT010 or UNIT011) at the value that disagrees with the key's declaration, never a silent non-member. With CT D4 every key is declared, so a quantity key has one type and the check is against the declaration (CT R2).
- **GRL.** GRL gains the same literal forms and the same comparison. `model.attrs` carries a typed value (a quantity with an exact magnitude, a dimension and a kind), not a string, and the parity tests of CT 10.1 cover quantity comparisons. GRL's existing `unit` (a code unit, `grl-spec.md` line 350) is a different word. Where the two could be confused, GRL error text says "code unit" and grimble text says "unit of measure" (section 11, open question 3).

### 4.5 How the existing unit work maps

| Existing | Becomes |
|---|---|
| `Rational`, `Dimension`, `Exact`, `to_base`, `kind_op` (`units.rs`) | kept; `Exact` becomes the value of every quantity in expressions and `where` claims |
| `data/units.toml` schema | regolith's schema: `pi` (must be 0), `offset`, `absolute` and `dim` on `[[kind]]`, `kind_op` ops spelled `add sub mul div` (grimble's `+ -` accepted and rewritten once) |
| base `B`, binary prefixes only | base `bit`; `B = 8 bit` with prefixes `si,binary` (UT line 119), so `kB` (1000 B) and `KiB` (1024 B) are both exact and both legal. This is a change (`kB` was UNIT001) |
| `[[attr]]` rows (`delay`, `period`) | std-pack `declare attr` lines |
| scaled aliases, `unit krps = 1000 req/s;` (UNIT008) | `unit krps = 1000[req/s];`, same semantics; `unit rps = req/s;` stays legal, because the right side of `unit` is unit position |
| UNIT005, "at most one bare `/`" | "no bare compound" |
| UNIT006, instant and duration in slots | also covers an absolute in arithmetic (`date + date`, `2 * date`), the R25303 case |
| `where_claim.rs` `f64` and printed-text `==` | `Exact::compare` with a dimension and kind check |
| `grmb-lexical.md` "attached or separated by blanks" | "glued" |
| UL rank 6 ("keep one bare `/`") and the section 3 row "keep spaced" | superseded by Q2 |
| ticket 01MA3SDV5X7X0FQTZ81G6RDCM1 (EXC age arithmetic through `kind_op`) | unchanged; it is the UNIT006 arithmetic case of slice QZ7 |
| ticket 01MA3SDVR2X7SAX1Z7WPJXA2E1 (pack aliases through fragments) | unchanged; fragments use the new schema (slice QZ2) |

## 5. Units made first-class: the remaining rules

- **Scaled units.** Every non-base row is an exact rational multiple of its `def` (built). Prefixes are case-sensitive: SI `n u m k M G` (grimble adds regolith's `y z a f p T P` with QZ2) and binary `Ki Mi Gi Ti`. A whole symbol shadows its prefix split, so `min` is never milli-inch and `d` is always the day (R43 line 54; built).
- **Affine units.** A kind marked `absolute = true` is a position, not an amount. Grimble has two: `instant` (the date literal, built) and, with the SI pack, `temperature_absolute` (`degC` carries `offset = 273.15`). The rules are QS7 line 10 exactly. Absolute minus absolute is a delta, and absolute plus delta is an absolute. Two absolutes never add, and an absolute never scales. A literal in a delta position is a delta (Q14). A free-standing delta is written with its kind, `declare attr rise: [K]<delta>;`. A conversion between absolute units applies the offsets exactly (UT schema, "value in base units = magnitude * scale * pi^pi * def + offset").
- **Logarithmic units.** These are designed and reserved. When a model needs them, the rows are regolith's and the rules are QS7 line 25: a log unit is a view of a linear quantity; a sum may keep at most one referenced term (`dBm + dBm` refused); a log view plus a linear ratio is refused. Until then a log symbol (`dB`, `dBm`, `dBV`) is **UNIT015**, refused by name, never read as a plain dimensionless unit.
- **Dimensionless values.** A bare number is dimensionless. `%` (1/100) and `ppm` (1e-6) are dimensionless units. Count bases are never 1, so `req` is not dimensionless (built). `[1]` is the dimensionless quantity type. A metric whose registered dimension is `1` (`fan_out`, `writers`) takes a bare `int` as its limit (built, UNIT007 row); that is the one place a bare number fills a numeric slot, and it is typed `int`, not `[1]`.
- **Conversion rules.** Within one dimension and kind, values compare and combine after exact scaling. No value is converted and none loses information, because scaling an exact rational is exact (Q9). Across dimensions or kinds nothing converts. A conversion the model needs is written as a factor with its own unit (`attr msgs_per_req = 3[msg/req];`), and the product `100[req/s] * 3[msg/req]` is `300[msg/s]` by the algebra alone. So grimble needs no `.to(K, method)`.

## 6. Changes to comptime.md decisions

| Decision | Change | New text |
|---|---|---|
| D13 | the range spelling only | "A top-level declaration is `declare attr K: T [in RANGE];`, and an interface member is `attr K: T [in RANGE];`. RANGE uses `..=` for a closed range (types-quartzite.md Q6)." Every `int in 0..8` in CT becomes `int in 0..=7` where 0 to 7 was meant, or `int in 0..=8` where CT's inclusive reading was meant (CT lines 40, 41, 46, 91, 192, 281) |
| D17 | quantity literals and kinds; the poll CT asked for is done | "Type syntax follows GRL: `list<T>`, `key<T>`. A quantity type is a unit in brackets, `[s]`, with at most one kind word, `[K]<delta>`. It takes no representation. A quantity literal is glued (`5ms`), and a compound is bracketed (`100[req/s]`) (types-quartzite.md Q2 to Q5)." |
| CT 2.4 `range` | replaced | the `range` production of section 4.1 |
| CT 3.2 row `[s], [B], [req/s]` | wording | "a quantity whose dimension and kind equal the bracketed unit's; the unit fixes no scale (`[s]` and `[ms]` are one type)" |
| CT 3.2 row `... in LO..HI` | replaced | "`... in LO..=HI`: a value in the closed range; `LO..HI` is half-open and legal only on `int`; `..=HI` and `LO..` are one-sided; each quantity end carries its unit" |
| CT 3.2 "Units" bullet | examples | `5ms`, `2min`, `5MiB` |
| CT 6.4 M3 | sample text | M3 becomes sample E1 of section 7 (`5MiB`; the fix distinguishes the two intents) |
| CT 13 open question 2 | answered | polled here (section 8): `[s]` kept and `list<T>` unchanged (this page polled `[s]` against `s`, `quantity<s>` and `duration`; it did not re-poll `list<T>`) |
| CT 13 open question 4 (`key<ord>`) | unchanged | a `key<ord>` accepts any type with an order, quantities included; a dimension parameter is refused (Q12) |
| CT 13 open question 8 (range inclusivity) | answered | `..=` closed and `..` half-open, in grimble and in GRL (Q6) |
| D1, D4, D9, D15, D16, D18 | unchanged | |

## 7. Errors

### 7.1 The codes

All are errors. None is waivable by `accept`, because a unit error is a fact about the written source, never a debt (as UNIT008 already is; `grmb-rules.md` line 47). Each rule page gets a line `lithos: <code> <slug>` (Q15).

| Code | Slug | Meaning | Lithos equivalent | State |
|---|---|---|---|---|
| UNIT001 | `unit-unknown` | a unit or kind word not in the table; three nearest | `R25313 unit_unknown` | built |
| UNIT002 | `unit-dimension-mismatch` | the SI-like dimensions differ (`s` against `B`) | `R25301 kind_mismatch` (dimension arm) | built; message revised |
| UNIT003 | `unit-bare-number` | a bare number where a quantity is needed | `R25201 dimensionless_literal` | built |
| UNIT004 | `unit-inexact-or-overflow` | a value outside exact `i128` arithmetic | none (regolith uses bigints) | built |
| UNIT005 | `unit-compound-bare` | a compound unit written bare (`100req/s`) | `R10104 unit_compound_suffix` | built; rule widened |
| UNIT006 | `unit-absolute-in-delta-position` (renamed from `unit-instant-in-duration-position`) | an absolute where a delta is needed: a date as a duration, `date + date`, `2 * date`, `degC` in a product; and the reverse | `R25303 absolute_in_delta_position` | built for slots; arithmetic new |
| UNIT007 | `unit-metric-unregistered` | a `bound` metric with no row | none | built |
| UNIT008 | `unit-alias-collision` | an alias that collides, repeats, cycles or scales by zero | `R25315 unit_alias_collision` | built |
| UNIT009 | `unit-interval-as-number` | an interval where one value is needed | `R25403 interval_as_number` | reserved (UL) |
| UNIT010 | `unit-conversion-missing` | the dimensions differ only in a count base (`req` against `msg`); no factor is declared | `R25301 kind_mismatch` (count arm) | new |
| UNIT011 | `unit-kind-mismatch` | equal dimension, different kind (`Hz` against `baud`) | `R25301 kind_mismatch` (kind arm) | new |
| UNIT012 | `unit-prefix-case-confusable` | two units in one range or expression that differ only in prefix case (`ms` and `Ms`) | `R10105 literal_prefix_case_confusable` | new |
| UNIT013 | `unit-detached` | a space between a number and its unit | none found (**unverified**) | new |
| UNIT014 | `unit-interval-half-open` | `a..b` on a quantity | `R25415 interval_half_open_quantity` (a report there, an error here) | new |
| UNIT015 | `unit-log-not-built` | a log unit (`dB`, `dBm`, ...) before log views are built | none | new |
| UNIT016 | `unit-representation` | a representation on a quantity type (`[s]<u32>`) | none (quartzite requires one) | new |

The near misses are MDL000, each with a fix line (CT 10.3): `declare attr delay: s;` gives `[s]`; `quantity<s>` gives `[s]`; `duration` gives `[s]`; `value_in(d, ms)` gives `d.value_in(ms)`; `int<0..=7>` gives `int in 0..=7`.

### 7.2 Samples

These are in the CT 6.3 format. E1 to E8 are the polled text as finally revised, and section 8.3 has the scores. The five kinds the owner named are **E1** (dimension mismatch), **E2** (missing conversion), **E3** (unit mismatch, which here is a kind mismatch), **E4** (ambiguous literal) and **E5** (affine misuse). E6 to E8 are the missing unit and the two literal-form errors.

**E1. Dimension mismatch** (UNIT002)

```
UNIT002 error design/flows.grmb:44:14: attr `delay` of flow `cli_on_io` is a data size, but its declared type is a duration
  here    attr delay = 5MiB;
                       ^^^^
  wants   a duration, because grimble's built-in std pack declares `declare attr delay: [s];`
  got     5MiB, a data size (dimension B), not a duration (dimension s)
  why     a size and a time never compare, and no unit converts one into the other
  fix     if the delay is 5 milliseconds: `attr delay = 5ms;`
  or      if 5MiB is the size of the payload, it is not a delay: write `size 5MiB;` on the flow instead
  see     frob explain UNIT002
```

**E2. Missing conversion** (UNIT010)

```
UNIT010 error design/queue.grmb:12:25: the bound counts messages, but flow `orders_in` carries requests, and nothing converts one into the other
  here    bound rate orders_in <= 200[msg/s];
                                  ^^^^^^^^^^
  wants   requests per second (req/s), because flow `orders_in` declares `rate 50[req/s];` at design/queue.grmb:7:5
  got     200[msg/s], messages per second
  why     req (requests) and msg (messages) are different base units, and grimble never assumes one request is one message
  fix     if the limit is on the requests that `orders_in` carries: `bound rate orders_in <= 200[req/s];`
  or      if the limit is on messages, it belongs on a flow whose rate is in msg/s; this model has one, `orders_out` (design/queue.grmb:9:1): `bound rate orders_out <= 200[msg/s];`
  see     frob explain UNIT010
```

The `or` line names a real flow of the same dimension when the model has one. When it has none, the line reads "declare the messages as a flow with `rate ...[msg/s];` and bound that flow".

**E3. Unit mismatch: same dimension, different kind** (UNIT011; `baud` and `Hz` from the SI pack)

```
UNIT011 error design/serial.grmb:30:18: attr `line_rate` of node `uart0` is a frequency (Hz), but its declared type is a symbol rate (baud)
  here    attr line_rate = 115200Hz;
                           ^^^^^^^^
  wants   a value in baud, declared at design/units.grmb:4:1: `declare attr line_rate: [baud];`
  got     115200Hz, a frequency
  why     baud counts symbols per second and Hz counts cycles per second; how one relates to the other depends on the line's encoding, which grimble does not know, so it never converts between them
  fix     if 115200 is the symbol rate of the line: `attr line_rate = 115200baud;`
  or      if 115200Hz is a clock frequency, it is not the line rate: give it its own attr, declared `[Hz]`
  see     frob explain UNIT011
```

**E4. Ambiguous literal** (UNIT012)

```
UNIT012 error design/api.grmb:9:28: the units of the two ends of `1ms..=5Ms` differ only in the case of the prefix: 1ms is one millisecond, 5Ms is 5 megaseconds (about 58 days)
  here    declare attr delay: [s] in 1ms..=5Ms;
                                     ^^^   ^^^
  got     1ms = 0.001s and 5Ms = 5000000s
  why     prefixes are case-sensitive (m is milli, M is mega); two units in one range that differ only by that case are refused, because only you know which you meant
  fix     if you meant 5 milliseconds: `1ms..=5ms`
  or      if you meant 5 seconds: `1ms..=5s`
  or      if you really meant 5 megaseconds: `1ms..=5000000s`
  see     frob explain UNIT012
```

**E5. Affine misuse** (UNIT006)

```
UNIT006 error design/review.grmb:21:40: `attr ends of A + attr starts of A` adds two dates; a date is a point in time, and two points do not add
  here    fail "review window over 30 days" when attr ends of A + attr starts of A > 30d;
                                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  got     attr ends of A = 2027-03-01 (a date) + attr starts of A = 2027-01-15 (a date), where A = payments
  wants   date - date is a duration; date + duration is a date; date + date has no meaning
  fix     fail "review window over 30 days" when attr ends of A - attr starts of A > 30d;
  see     frob explain UNIT006
```

**E6. Missing unit** (UNIT003). There is no default unit, and the fix writes the unit from the slot's base (R25201 does the same; CODES line 1303).

```
UNIT003 error design/flows.grmb:8:20: `15` has no unit, and `within` takes a duration
  here    retry max 3 within 15;
                             ^^
  wants   a duration such as 15s or 15ms; grimble has no default unit
  fix     retry max 3 within 15s;
  see     frob explain UNIT003
```

**E7. Detached unit** (UNIT013)

```
UNIT013 error design/flows.grmb:5:5: `30 s` has a space between the number and its unit
  here    age 30 s;
              ^^^^
  why     a unit is read only when it is glued to its number (30s) or in brackets right after it (30[s]); with a space, `s` would be a separate name
  fix     age 30s;
  or      run `grimble fmt --fix design/flows.grmb`, which glues every spaced quantity in that file (and changes nothing else)
  see     frob explain UNIT013
```

**E8. Bare compound** (UNIT005, widened)

```
UNIT005 error design/flows.grmb:11:6: `100req/s` is a compound unit written without brackets
  here    rate 100req/s;
               ^^^^^^^^
  why     a unit glued to a number is one symbol; a unit built with `/`, `*` or `^` goes in brackets
  fix     rate 100[req/s];
  see     frob explain UNIT005
```

UNIT014, UNIT015 and UNIT016 follow the same shape and get goldens in their slices (section 10). Their fix lines are `0ms..=500ms`, "log units are not built; state the linear value (`2[1]`) or ask for slice QZ-log", and `[s]`.

## 8. Polls

All readers were Claude Haiku agents started fresh on 2027-01-02, with no repository context and no language documentation. The syntax readers used no tools; the error readers of rounds 2 to 4 used one Read of the message file. No reader saw another reader's answers. The method is CT's (comptime-polls.md section 1).

### 8.1 Forward (3 readers, one candidate per concept each)

| Snippet | Reader 0 | Reader 1 | Reader 2 |
|---|---|---|---|
| `age 30s` / `30 s` / `30[s]` | 30 seconds; `s` a unit (2) | same (2) | same (2) |
| `rate 100[req/s]` / `100 req/s` / `100req/s` | 100 requests/s (3) | same (4) | same (4) |
| `declare attr delay:` `[s]` / `s` / `quantity<s>`; is `2min` allowed, is `5MiB`? | yes, no (3, 4) | yes, no (3, 4) | yes, no (3, 4) |
| `int in 0..=7` / `int<0..=7>` / `int in 0..8`: is 8 allowed? | no (4) | no (4) | **`0..8` read as excluding 8** (2) |
| `[s] in 0ms..=500ms` / `[s]<0ms..=500ms>` / `[s] in ..=500ms`: is `1s` allowed? | no (3) | no (3) | no; `0ms` yes (3) |
| `value_in(d, ms)` / `d.value_in(ms)` / `d / 1ms` on `2s` | 2000 (3) | 2000 (4) | 2000 (3) |
| `int in 0..8` / `int in 0..=8`: is 8 allowed? | **no** (3) | yes (2) | **no** (3) |
| `1000ms == 1s`? | true (3) | true (3) | true (3) |

Findings: 3 of 3 readers took `0..8` as excluding 8. So CT's inclusive `0..8` would be misread, and Q6 follows. 3 of 3 took `1000ms == 1s` to be true, which supports Q9. Every quantity-type form was read correctly.

### 8.2 Head-to-head (3 readers, all candidates, order rotated)

| Concept | Reader 1 | Reader 2 | Reader 3 | Chosen |
|---|---|---|---|---|
| C1 duration literal | `30s` > `30[s]` > `30 s` (misread: `30 s` as 30 times `s`) | `30 s` > `30s` > `30[s]` (misread: `30[s]` as an index) | `30s` > `30[s]` > `30 s` (misread: `30 s` as a product) | **`30s`**, first 2/3; spaced misread 2/3 |
| C2 rate literal | `100[req/s]` > `100 req/s` > `100req/s` | `100 req/s` > `100[req/s]` > `100req/s` | `100 req/s` > `100[req/s]` > `100req/s` | **`100[req/s]`** (see Q2); bare glued worst 3/3 |
| C3 quantity type | `quantity<s>` > `[s]` > `duration` > `s` | `duration` > `quantity<s>` > `[s]` > `s` | `quantity<s>` > `duration` > `[s]` > `s` | **`[s]`** (see Q3); bare `s` worst 3/3 |
| C4 integer range | `int in 0..=7` > `int<0..=7>` > ... | `int in 0..=7` > `int<0..=7>` > ... | `int in 0..=7` > `int<0..=7>` > ... | **`int in 0..=7`**, 3/3 |
| C5 quantity range | `[s] in 0ms..=500ms` first | same | same | **`[s] in 0ms..=500ms`**, 3/3; `<..>` read once as comparison operators |
| C6 exit | `d.value_in(ms)` first | same | same | **`d.value_in(ms)`**, 3/3 |
| C7 alias word | `unit` first | `alias` first | `unit` first | **`unit`**, 2/3 (built, and quartzite's word) |

### 8.3 Error messages (four rounds, 3 new readers each)

Scores are clarity from 1 to 5, as the mean of three readers.

| Sample | Round 1 | Round 2 (revised) | Round 3 | Round 4 | What changed |
|---|---|---|---|---|---|
| E1 UNIT002 | 4.0 | **4.67** | | | the fix split into two intents (R9); "std pack" glossed |
| E2 UNIT010 | 3.33 | 4.0 | 3.67 | **4.0** | R9 split; the second fix names a real msg/s flow |
| E3 UNIT011 | 3.33 | 4.0 | **4.33** | | why "kind" matters stated in words; a second fix for "it was a clock" |
| E4 UNIT012 | 3.67 | 3.67 | 4.33 | **4.33** | the contradiction "does not guess" against a single chosen fix removed (three intents); caret and column corrected; both units underlined |
| E5 UNIT006 | **4.67** | | | | |
| E6 UNIT003 | **5.0** | | | | |
| E7 UNIT013 | 4.33 | **5.0** | | | the `fmt --fix` scope stated |
| E8 UNIT005 | **4.67** | | | | |

E2, E3 and E4 end under CT R11's 4.5 bar. R11 lets a message land below the bar only when the confusion the readers report is a fact only the author knows (R9), and the poll record has to say so. It says so here, as follows.

- **E2.** All three round-4 readers wrote that the message "doesn't say which of the two you probably want". Whether a limit is on requests or on messages is exactly such a fact.
- **E3.** The remaining notes were "the fix assumes 115200 is a symbol rate" and "names no new attr". The first is the R9 fact. For the second, the attr name is the author's to choose.
- **E4.** The remaining notes were "no recommendation among the three". Round 3's caret complaint was a real defect and was fixed in round 4.

In every pair across all rounds the reader proposed an edit that removes the error, and every reader named the right cause of every message (54 of 54 reader-message pairs). The header columns of E1, E5, E7 and E8 were corrected after polling; no reader had flagged them.

## 9. Decisions

Advocates for and against fidelity each argued all ten open questions independently, in parallel. Neither saw the other's answer. Each decision below gives the strongest point of each side, then the decision and the losing side's best point.

### Q1. Units as primitives
- For: the owner's words.
- Against (the lithos developer's note): "units are NOT primitives in the type grammar but entries in one table".

**Decision: both, at different levels.** `[U]` is a primitive type former. Unit names are table rows, and the lexer reads `NUMBER UNIT` with no table (QL line 5), so a new unit never touches the grammar. **Losing point, recorded:** calling a table row a "primitive" is loose. This page therefore says "quantity types are primitive", never "units are keywords".

### Q2. Literal form
- For: a spaced `30 s` becomes ambiguous the day CT4 adds expressions with identifiers (`d * 30 s`). The glued form is one lexer fact. `%` is already glued. 2 of 3 head-to-head readers misread `30 s` as a product.
- Against: 75 spaced uses in this repository, and `100 req/s` reads like prose (2 of 3 ranked it first for C2).

**Decision: glued, and every compound bracketed.** The against side conceded the compound rule ("I have none strong enough") and conceded the printed form. The migration is one `grimble fmt --fix` run (slice QZ1), and lithos's models carry one spaced use. **Losing point, recorded:** readers preferred `100 req/s` to `100[req/s]`, 2 of 3. It stays a near miss with a fix line (UNIT013). It is not accepted, because in expression position it would read as `100 * req / s`.

### Q3. Quantity type spelling
- For the head form `s`: it is quartzite's canonical print.
- Against: brackets always mean "a unit" in grimble, and the head form is tied to quartzite's representation slot.

**Poll:** the bare `s` ranked worst 3 of 3 and was misread as "a type named `s`" 3 of 3. `quantity<s>` ranked first 2 of 3, but no sibling language uses it. `[s]` is quartzite-valid: "`Hz<u32>` is `[Hz]<u32>`" (QS7 line 7), and R20102's own fix writes the bracket form (R43 line 38).

**Decision: `[s]` always.** **Losing point, recorded:** `quantity<s>` polled best head-to-head. It is a near miss that names `[s]`.

### Q4. Representation
Both sides agreed: grimble has nothing stored.

**Decision: no representation. `[s]<u32>` is UNIT016.** **Against, recorded:** quartzite readers will type one. The error says why and gives the fix.

### Q5. Kind in a type
This follows from Q8 and Q14, and there was no real opposition.

**Decision: at most one kind word, `[K]<delta>`, as quartzite writes `K<delta>` (S34 line 27).**

### Q6. Ranges
- For fidelity: `int<0..=7>`; CT's `0..8` read as inclusive is a silent off-by-one between two languages one owner maintains.
- Against: keep the clause `int in ...` because it reads as the predicate in error text.

**Poll:** `int in 0..=7` ranked first 3 of 3, `int<0..=7>` second 3 of 3, and 3 of 3 forward readers read `0..8` as excluding 8.

**Decision: quartzite's operators inside grimble's `in` clause.** A half-open range on a quantity is an error (UNIT014), not a report, because grimble has no warning level. **Losing point, recorded:** `int<0..=7>` is quartzite's exact form. It is a near miss that names the clause.

### Q7. Table schema
The against side conceded the schema ("fidelity is nearly free").

**Decision: regolith's schema exactly.** `bit` becomes a base and `B` is `8 bit`, with prefixes `si,binary` (UT line 119). **Against, recorded:** `kB` and `KiB` differ by 2.4%. Both are exact and both print as written, so nothing is guessed.

### Q8. Physical units
- For: a firmware architecture model (lithos) cannot write `1kHz` or a baud rate.
- Against: degC and dB need position typing and views that grimble lacks, and shipping rows the language cannot check is a fail-open pretence.

**Decision: an opt-in `std.units.si` pack.** It carries the linear SI units and affine temperature, because the position rule already exists for `instant` (UNIT006) and `degC` is one `offset` row more. Log units are refused by name (UNIT015), and `pi` rows are refused at load. The pack is seeded from the spec, not from the drifted table rows (section 1.8). **Losing point, recorded:** YAGNI. The pack costs nothing until it is loaded.

### Q9. Equality
The against side conceded: the current `compare()` is a bug by grimble's own exact-rational rule (`where_claim.rs` lines 267 to 276), and 3 of 3 forward readers expect `1000ms == 1s`.

**Decision: exact after scaling within one dimension and kind; an error across dimensions or kinds.** This is not coercion, because no value changes and no kind changes. **Against, recorded:** "compare as written" hides nothing. It also makes `fmt` able to flip a verdict.

### Q10. Precision
- For: take the lithos lesson and make the written scale part of the type.
- Against: quartzite ties scale to `pct<uN>` storage (QS8 line 15), grimble has no storage, and quartzite itself reads `x%` in ratio positions "as an exact rational of any decimals" (QL line 24).

**Decision: keep the lexeme, and let the value be exact.** No value is rounded and no scale is inferred, so the mixed-precision case the developer warned about cannot arise. If a declared step is ever added (a `[%]` slot stated in 0.01% steps), an off-step literal will be refused at the literal, never rounded. **Losing point, recorded:** `99.9%` and `99.90%` may be different claims about measurement resolution. A model that means resolution should state it as its own attr.

### Q11. Exits and entries
- For: quartzite's spelling.
- Against: grimble has no method syntax.

**Poll:** `d.value_in(ms)` ranked first 3 of 3.

**Decision: `.value_in(u)`, `.of(n)` and `.to(u)` as three postfix forms, not general method syntax.** **Against, recorded:** it is new grammar. It is three words, and `value_in(d, ms)` becomes a near miss.

### Q12. Generics
- For: `PidCfg<Q, U>` shows checked unit parameters, and CT open question 4 wants one `below` over `layer` and `delay`.
- Against: CT D1. Grimble has no `fn` computing with gains, and inference is new.

**Decision: no user type parameters in v1.** `key<ord>` (CT open question 4) covers the one known need without a dimension variable. **Losing point, recorded:** when a model needs a generic, quartzite's form is the one to copy (section 11, open question 2).

### Q13. Dimensionless values
This is fidelity with no opposition (QL line 37; R43 line 39).

**Decision: as in section 5.**

### Q14. Kind from position
This is fidelity (QS7 line 10; R43 line 56), and grimble already does it for dates (`data/units.toml` lines 173 to 178).

**Decision: adopt.**

### Q15. Error ids
- For renumbering: one code across both languages, and the retired-code machinery in CODES lines 1592 to 1616 already exists.
- Against: UNIT ids are operands of `accept`, `defer` and `explain` in the FAMILYnnn house scheme, and the meanings differ. `R25301` merges three failures that need three fixes, which quartzite's own rule (QE line 5) says to split.

**Decision: keep UNITnnn, and add `lithos: <code> <slug>` to every rule page.** **Losing point, recorded:** an agent who knows `R25301` has to look one page further.

### Q16. where and GRL
This follows from Q9, with the CT parity rule (CT 10.1).

**Decision: exact, typed, in both languages.**

## 10. Build slices

Each slice lands with its tests, its goldens, its rule pages and its doc rows. Each slice is useful alone. "Golden" means the full text of the message, byte for byte, in the CT0 harness (`tests/corpus/load_time/`).

| # | Slice | Changes to existing built code | Acceptance |
|---|---|---|---|
| QZ1 | **Glued literals. Built (ticket 01MBAJ4NDGAH2G26F48E8951J9): `30s` and `100[req/s]` lex; a spaced unit is UNIT013 (the literal still lexes, so the rest of the file is judged) and every bare compound is UNIT005, both in here/wants/got/fix/see form; `grimble fmt` prints glued (there is no separate `--fix`: fmt rewrites by default); the tracked `.grmb` corpus and test sources are migrated. `[1]` dimensionless brackets are not lexed yet.** The lexer reads `NUMBER UNIT` glued and `NUMBER[EXPR]`. A space is UNIT013. UNIT005 is widened to every bare compound. `grimble fmt` prints glued, and `fmt --fix` rewrites. The tracked `.grmb` files and the corpus are migrated in the same commit | `lex.rs`, `parse.rs`, `fmt.rs`, `unit_expr.rs` (`is_bare_compound`: any operator), `grmb-lexical.md` lines 74 to 92, rule pages UNIT005 and UNIT013 | goldens E7 and E8; `fmt --fix` turns `30 s` into `30s` and `5 req/s` into `5[req/s]` and changes nothing else (a byte test over the corpus); the repository's models load with no UNIT error after migration |
| QZ2 | **Regolith schema. Built (ticket 01MBAMHKNS34XDWD3WJMPPR6E8): a unit row with `pi` other than 0 is refused at load with its line in here/wants/got/fix/see form; `offset` is read as an exact rational and kept per row; a `[[kind]]` may carry `dim`, checked against every unit of that kind; `kind_op` takes `add sub mul div` and `+ - * /`; `bit` is the size base and `B = 8 bit` with `si,binary` (so `1kB == 1000B`, `1KiB == 1024B`); the prefixes `y z a f p T P` and the `ppm` row exist; the unit tests cover prefix case, whole-symbol shadowing and the absent `c d da h`. `absolute` on a unit and the `degC` row wait for the SI pack.** `pi` (must be 0), `offset`, `absolute`, `dim` on kinds, `kind_op` ops `add sub mul div`; `bit` base, `B = 8 bit`, `si,binary`; the regolith prefixes `y z a f p T P`; `ppm` (1e-6, UT line 116); the regolith unit tests mirrored (`m` never minute, case-sensitive, whole symbol shadows, no `c d da h`) | `data/units.toml`, `units.rs` loader | a regolith fragment with only linear rows loads unchanged; a `pi = 1` row is refused at load with its line; `1kB == 1000B` and `1KiB == 1024B` |
| QZ3 | **Exact `where`. Built (ticket 01MBAHJBT9E1GMDQBPF38TYPB6): quantities and numbers compare exactly after scaling within one dimension and kind; a dimension or kind clash leaves the member undecided (CLAIM003) in here/wants/got/fix/see form, and the UNIT002, UNIT010 and UNIT011 codes at the value wait for QZ6 and QZ7.** `Carrier` carries `Exact`; `==` and the orders compare exactly; a pair of unequal dimension or kind is UNIT002, UNIT010 or UNIT011 at the value, never a dropped member | `where_claim.rs` lines 90 to 95, 170 to 176, 267 to 276 | the pair (`1000ms`, `1s`) is a member of an `==` claim; a `<=` over quantity attrs no longer gives "where-not-number"; a `5MiB` against a `[s]` key is UNIT002; the CC equivalence property still holds |
| QZ4 | **Ranges. Built (ticket 01MBAVT30616ZRD5Y13CF0NG4X): the range forms parsed with CT1; a half-open range on a quantity parses and is UNIT014 with the `..=` fix, a bare number at a quantity end is UNIT003 naming the unit to write, and two ends whose units differ only in prefix case are UNIT012 with three readings, all in here/wants/got/fix/see form. UNIT012 over expressions and `where` waits for QZ7.** `..=`, `..` on integers only, the one-sided forms, a unit on each end; UNIT014; UNIT012 over ranges. Lands with CT1 | the CT1 `decl.rs`, `parse.rs` | golden E4; `int in 0..8` admits 7 and refuses 8; `[s] in 0ms..500ms` is UNIT014; `[s] in 0..=500ms` is UNIT003 at `0` |
| QZ5 | **Quantity types in declarations. Built (ticket 01MBAZMRBQSVVDSN8Y082BGMNS): `[U]` and `[U]<KIND>` parse (one kind word, checked against the unit table as DECL001; a second is MDL000); a representation after the unit is UNIT016 with the unit alone as the fix, in here/wants/got/fix/see form; a unit written without brackets is MDL000 naming `[s]`; the std pack declares `delay` and `period` in `check/decl.rs` and the `[[attr]]` rows and their loader are deleted. Whether a quantity agrees with the declared kind waits for QZ6 (UNIT011).** `[U]`, `[U]<KIND>`, UNIT016; the std pack declares `delay` and `period`, and the `[[attr]]` rows are deleted. Lands with CT1 | `data/units.toml` lines 165 to 171, `check.rs` lines 2616 to 2630, CT1's `decl.rs` | golden E1; `[s]` and `[ms]` are one type; `[s]<u32>` is UNIT016 with the fix `[s]`; `declare attr d: s;` is MDL000 naming `[s]` |
| QZ6 | **UNIT010 and UNIT011. Built (ticket 01MBB1R48WJMPXHWKA3TKQC9J0): a quantity whose dimension differs from the declared one (or a metric slot's) only in count bases, the base rows marked `count = true` (`req`, `msg`, `evt`, `op`), is UNIT010 in here/wants/got/fix/or/see form, and the `or` line names the first flow of the model whose `rate` has the value's dimension, or says to declare one; any other dimension clash stays UNIT002. A quantity of the declared dimension whose unit has another kind than the declared `[U]<KIND>` is UNIT011 (a kind-free unit fits any kind; an unknown kind word is only DECL001). Range ends and date literals are not yet judged for count bases or kinds.** A dimension mismatch whose vectors differ only in count bases becomes UNIT010, with the same-dimension flow found in the model for the `or` line | `quantity_check.rs`, the UNIT002 page | golden E2; `200[msg/s]` against `[req/s]` is UNIT010, not UNIT002; `5MiB` against `[s]` stays UNIT002 |
| QZ7 | **Kinds and affine arithmetic. Built (ticket 01MBB4N4VCXQ86QY72GREHKBSY): `where` conditions take `+ - * /` over numbers, quantities and dates (the lexer has `+ - /`; `*` and `/` bind tighter than `+ -`, left to right); the type check reads the kind of each side and the result kind from `kind_op` (a bare number scales a quantity and keeps its kind); a date is an instant in seconds, so `date - date` is a duration, `date + duration` is a date, and members are decided exactly; UNIT006 (slug now `unit-absolute-in-delta-position`) fires for `date + date`, `2 * date` and `date / 2` with the subtraction as the fix; a sum of unequal dimensions is UNIT002 or UNIT010, two kinds in a sum UNIT011, a bare number in a sum UNIT003 with the unit written. Unary minus, `>` and `>=`, and arithmetic outside `where` are not built; the EXC age arithmetic ticket 01MA3SDV5X7X0FQTZ81G6RDCM1 has no expression to ride on yet.** UNIT011; UNIT006 renamed and extended to `+`, `-`, `*`, `/` with an absolute operand; the `kind_op` lookup in expressions. After CT4. Takes ticket 01MA3SDV5X7X0FQTZ81G6RDCM1 | `units.rs` `kind_op`, CT4's `expr.rs` | goldens E3 and E5; `date - date` is a duration; `date + date` and `2 * date` are UNIT006 |
| QZ8 | **`std.units.si` pack. First half built (ticket 01MBBCHND9ZSG5HWNHEYZXQ6KF): a model loads the pack with `pack si { version "1.0.0"; ref "std.units.si"; }` (the id is built in, so it needs no `packs/` file and is not MDL004); the pack is `data/units-si.toml`, a fragment that may add base rows (`m`, `g`, `A`, `K`, `mol`, `cd`; the mass base is `g`, so `kg` is the `k` prefix) and holds the SI rows (`N Pa J W C V F ohm S Wb T H L`), `Hz` (kind `frequency`), `baud` (kind `symbol_rate`), `K` and `degC` (`offset = 273.15`, kind `temperature`, absolute) and the kind `delta`, with the `kind_op` rows `temperature - temperature = delta`, `temperature + delta = temperature`, `delta + temperature = temperature` and `temperature - delta = temperature`; without the pack `Hz` stays UNIT001; a dimension vector compares with missing trailing exponents as zero, so a core dimension equals itself in both tables; a quantity in `degC` reads its offset exactly (`80degC == 353.15K`); a declared `[baud]` (no `<KIND>` word) takes the kind of its unit, so `115200Hz` is UNIT011 and `20K` in a `[K]<delta>` slot is a delta; a log symbol (`dB dBm dBW dBV dBu dBi dBc dBFS Np`) is UNIT015 in here/wants/got/fix/see form, with or without the pack. Not built, and owed by the parallel where/fn/eval work (CT8), which still reads the core table: `80degC - 60degC` and `80degC + 60degC` (UNIT006) inside a `where` or expression, so the last two goldens below wait; a `degC` literal in a delta slot is read through its offset, so its range is not yet judged as a delta; a compound over `degC` ignores the offset; the parse-time hint that a bare unit word is a unit (MDL000) does not know the pack symbols; the pack id has no version or digest pin.** Linear SI rows from the regolith spec, `Hz`, `baud`, `degC` with its offset, `K` with the position rule; log symbols refused by name (UNIT015) | a new pack under the std packs; `unit_alias.rs` is unchanged | `80degC - 60degC` is `20[K]<delta>`; `80degC + 60degC` is UNIT006; `3dB` is UNIT015; not loading the pack leaves `Hz` as UNIT001 |
| QZ9 | **Exits and entries.** `.value_in(u)`, `.of(n)` and `.to(u)`, after CT6; `value_in(d, ms)` is a near miss | CT6's `expr.rs`, `keywords.rs` | `2s.value_in(ms) == 2000`; `2s.value_in(B)` is UNIT002; `ms.of(5) == 5ms`; definition checking holds (the body is checked once) |
| QZ10 | **GRL parity and docs.** Quantity literals and typed `model.attrs` in GRL; parity tests over quantity comparisons; rule pages with `lithos:` lines; LANGUAGE.md rows; the near misses of 7.1; golden E6 re-run through the new lexer | `gob-plan` catalog, `frob-check/tests/it/parity_*.rs`, `docs/` | a GRL rule and its grimble twin agree on random models that contain quantities in mixed units; every near miss prints its fix line (snapshot) |

**Order.** QZ1 and QZ2 come first: they are independent and change only built code. QZ3 follows, because it fixes today's wrong answer. QZ4 and QZ5 land inside CT1. QZ6 can land at any time. QZ7 comes after CT4, QZ9 after CT6, and QZ8 after QZ2 and QZ7. QZ10 closes.

**Tracking.** Ticket 01MBAEB9VSEAHMJ90SD19J3AR0 carries the acceptance criteria, in given/when/then form. It is linked to the units epic 01MA301RE6MYFGGYAH7Q7Z90ZA and to ticket 01MBACM33QG0VES6135RPP9RAB.

## 11. Open questions

1. **The quartzite 1.0 reference.** `docs/spec/quartzite/1.0/` does not exist at 481caf8f. When it lands, re-read sections 1.2 to 1.6 against its "current | checked" pages, and record any change of code or spelling here.
2. **Dimension generics.** These wait until a model needs one (Q12). Quartzite's `PidCfg<Q, U>` form is the candidate.
3. **The word "unit".** It means a code unit in GRL and a unit of measure in grimble. If agents confuse the two, GRL could rename its kind (grl-spec.md's business).
4. **Log units.** UNIT015 is to be lifted by a slice that copies QS7 line 25 and R43 line 57 once a model writes a dB value.
5. **The spaced-literal code in lithos.** No lithos code was found for `3 V`. If the lithos developer names one, add it to UNIT013's `lithos:` line.

## 12. Edits owed to other pages

| Page | Edit |
|---|---|
| [comptime.md](comptime.md) | the section 6 table (the pointer is added with this page; the text edits of D13, D17, 2.4 and 3.2 land with CT1) |
| [units-from-lithos.md](units-from-lithos.md) | mark rank 6 and the section 3 row "glued ... keep" as superseded by this page's Q2; correct section 1.9 (R412 has unit parameters) |
| [grmb-lexical.md](grmb-lexical.md) | the quantity paragraph (lines 74 to 92), in QZ1 |
| [grmb-rules.md](grmb-rules.md) | UNIT005 and UNIT006 rows revised; UNIT010 to UNIT016 added, each in its slice |
| [../shared/grl-spec.md](../shared/grl-spec.md) | quantity literals, typed `model.attrs`, and `..=` (QZ10) |
| [LANGUAGE.md](LANGUAGE.md) | rows for `[U]`, `[U]<KIND>`, `.value_in`, `.of`, `.to`, the range forms and the near misses (QZ10) |
