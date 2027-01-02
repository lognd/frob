# Units, dimensions and quantities for grimble, taken from lithos

> **Status:** draft | **Owner:** grimble | **Audience:** contributor | **Implementation:** planned

A design proposal, not adopted. Nothing here is built. New rule ids are reserved, not allocated.

Source studied: the public repository `lognd/lithos` (shallow clone of its default branch, read-only). Paths below are relative to that repository. `S43` means `docs/spec/lithos/04_regolith/4_3_units_dimensions_and_kinds.md`, `S34` is `docs/spec/lithos/03_syntax/3_4_quantities.md`, `S32` is `.../03_syntax/3_2_lexical_grammar.md`, `S42` is `.../04_regolith/4_2_number_model.md`, `S35` is `.../03_syntax/3_5_type_spine.md`, `S411` is `.../04_regolith/4_11_diagnostic_registry.md`, `UT` is `crates/regolith/regolith-units/data/units.toml`, `UL` is `crates/regolith/regolith-units/src/lib.rs`, `UB` is `.../src/table.rs`, `UTEST` is `.../tests/units.rs`. Grimble paths are relative to the frob repository.

Prior-art claims about F#, Rust `uom`, Pint and Frink in section 4 are from general knowledge, not from reading their sources in this task. They are marked as such.

## 1. How lithos models units

### 1.1 One table, one lexer, data not code

Lithos keeps one unit table for every front end and importer. S43 line 5: `regolith::units` is "the single unit table"; it is one TOML file loaded once per build, products contribute rows as fragments, and the merge refuses a duplicate symbol. A symbol not in the table is `R25313 unit_unknown` (S43 line 5; registry row S411 line 188 adds that the message prints up to three nearest symbols and that the code is not waivable). The loader is `UnitTable::load(core, fragments)` (UB line 116); `UTEST` has a test that a duplicate symbol is a build failure and one that fragments add rows (UTEST lines 352 to 372).

The TOML schema is documented in the table header (UT lines 3 to 11): `[[kind]]`, `[[unit]]` (a `base` or a `def` unit expression over earlier rows, an exact `scale`, an optional `pi` power, an optional `offset`, a `kind`, a `prefixes` family of `si`, `si,binary` or `none`) and `[[kind_op]]` rows. "Value in base units = magnitude * scale * pi^pi * def + offset" (UT line 10). A `def` may reference only rows above it, so the table is acyclic by construction.

### 1.2 Representation of a dimension

A dimension is a vector of rational exponents over a fixed list of bases (S43 line 7). In code, `Dim` holds `[(i32, i32); N_BASES]`, numerator and denominator in lowest terms (UL lines 76 to 90). The bases are seven SI bases, `rad`, and counting bases `Sa`, `count`, `cycles`, `levels`, `bit`, `op` (UL line 17; S43 lines 9 to 14). The vector is closed under the algebra:

- `mul` adds exponents, `div` subtracts them, `pow(p, q)` multiplies every exponent by `p/q`; each returns `None` on `i32` overflow (UL lines 137, 150), so an overflow is a refusal and never a wrap.
- Rational exponents are the reason `V/sqrt(Hz)` is a dimension (S43 line 11) and the reason `pow(x, 1/2)` has a static dimension `dim(x) * 1/2` (S43 line 45).
- Equality of dimensions is vector equality. There is no dimension name in the algebra; names are a property of kinds (below).

Counts are bases, not aliases of "1". `rad` is a base "never set to 1" (S43 line 12), so `Hz` has angle exponent 0 and `rad/s` has +1, and mixing them is its own error `R25314 angle_exponent_mismatch` (S43 line 12 and 50; UL `eq_but_angle` line 163, used by `convert` UB lines 386 to 388). `op` is a base too (UL line 17, UT line 42). This is the pattern grimble would copy for `req`, `msg`, `evt`, `op` (section 2).

### 1.3 Units, derived units, prefixes

A `Unit` is a symbol, a `Dim`, an exact `scale`, an optional `offset` and a `KindId` (UL lines 187 to 200). Derived units are written as unit expressions: `N = kg*m/s^2`, `Pa = N/m^2`, `J = N*m`, `W = J/s`, `V = W/A`, `ohm = V/A` (UT lines 60 to 90). Non-SI units are exact rational multiples of earlier rows: `in = 0.0254 m`, `ft = 12 in`, `lb = 0.45359237 kg`, `min = 60 s`, `d = 86400 s` (UT lines 44 to 52). Angle units carry an exact power of pi (`deg = pi/180 rad`, UT line 55).

Prefix resolution (UB `resolve`, lines 308 to 339): a whole table symbol wins first; then a binary prefix (`Ki Mi Gi Ti`) on a row flagged `binary`; then an SI prefix letter on a row flagged `si`. The prefix list is `y z a f p n u m k M G T P` plus the binary four (S43 line 52). There is no `c`, `d`, `da` or `h` prefix; `cm` is a whole symbol (S43 line 52). Prefixes are case sensitive, `m` is never a minute, and "a whole symbol shadows its prefix split (`min`, `cd`, `dB`, `mil`), so no symbol has two readings" (S43 lines 52 and 53; UTEST `m_is_metre_never_minute` line 49, `whole_symbol_shadows_prefix_split` line 105, `prefixes_are_case_sensitive` line 60, `no_centi_deci_deca_hecto` line 82). A `prefixes` field per row decides which family applies, so `B` takes SI and binary, `count` takes none (UT lines 38, 119).

A compound unit expression is parsed by a small precedence parser with `*`, `/`, `^` and rational exponents such as `Hz^(1/2)` (UB `parse_unit` line 360, doc comment lines 355 to 359). A compound unit has kind "none" ("kind-free") and no offset (UB lines 360 to 375).

### 1.4 Kinds: same dimension, different meaning

Dimension alone is not enough. S43 line 16 defines a kind as what "separates quantities of equal dimension that must never mix": torque vs energy (`N*m` vs `J`), absolute vs delta vs gauge pressure, `Hz` vs `rad/s`, `Vrms` vs `Vpk`, `VA` vs `W`, `Cv` vs `Kv`. Kinds are registered per kernel version and form a partial order (S43 line 16). A unit row names its kind (UT lines 27 to 125). The rule (S43 line 35): units whose dimension and kind both match compare and add after exact scaling (`V/ohm` against `mA`); unequal dimensions in a sum are `R25301 kind_mismatch` "printed with both exponent vectors".

Kind arithmetic is a lookup table, not a rule: `[[kind_op]] a, op, b, result` (UT lines 18 to 23; UB `kind_op` line 428; S43 line 5 and S43 "kinds compose by table only" echoed in the module inventory, `docs/spec/lithos/04_regolith/4_10_module_inventory.md` line 115). The fallback when no row exists (UB lines 428 to 444, doc comment 421 to 427): an absolute operand is refused (`R25303`), `+`/`-` of one kind keeps it, `*` and `/` yield kind-free, two different kinds in a sum is `R25301`. `UTEST kind_op_is_table_lookup` line 301 pins this.

### 1.5 Affine units (temperature) and absolute versus delta

`degC` has `offset = 273.15` and kind `temperature_absolute` (UT line 101). `convert` applies `base = mag * scale (+ offset)` then subtracts the target offset and divides by the target scale, all in exact rationals (UB lines 382 to 424). The kind rules (S43 line 21 and line 34):

- absolute - absolute = delta; absolute + delta = absolute (UT lines 18 to 23).
- "Absolutes do not scale": `2 * 80degC` and `80degC + 60degC` are `R25303 absolute_in_delta_position`; only `K` (offset 0) may sit in a multiplicative position (S43 line 34).
- A delta never converts to an absolute (UTEST `affine_temperature` lines 241 to 264).
- Gauge pressure to absolute only through a declared reference, never by a cast (S43 line 22; UTEST `kinds_of_equal_dimension_do_not_mix` lines 266 to 300).

How the delta kind is spelled is the most instructive design history in the spec. Early lithos had glued delta units (`ddegC`, `dPa`, `dbar`). They were retired because `kdPa` reads as kilo-deci-pascal, a 10x error, and `dbar` is also the decibar (S43 line 54; S34 line 25; retired-spelling table `docs/spec/lithos/03_syntax/3_a_retired_spellings.md` lines 18, 112, 161, 308). Now no unit token marks a difference. The kind is taken from the position: a slot, field or annotated binding whose type is a difference reads the literal as a delta (`dp: <= 360kPa`); an operand takes its kind from the other operand; absolute - absolute is a delta; where nothing fixes it the literal is absolute and a free-standing delta needs an annotation `let d: K<delta> = 5K;` (S34 line 25, five numbered rules). The justification is that "every plain scale unit has offset 0: the number is the same under either kind, and a wrong kind is a type error, never a wrong value" (S34 line 25). Note that the shipped table still contains the retired rows (`dPa`, `dbar`, `dpsi`, `ddegC`, `ddegF`, UT lines 64, 67, 70, 102, 103) while the spec retires them: spec is ahead of the implementation there.

### 1.6 Logs, ratios, percent

`%`, `ppm`, `ppb` are dimensionless units with exact scales `1/100`, `1e-6`, `1e-9` (UT lines 115 to 117). `dB` is a kind of dimensionless ratio, and a log unit is a view: "`dB` is dimensionless; `x.db(ref: 1V)` is a `dBV` view over a `V` quantity", and a `dB` view added to a linear ratio is `R25309 db_ratio_mixed`; two referenced dB terms in one sum is `R25206 db_in_sum` (S43 line 55 and line 27; S411 lines 167 and 184). The spec example for the refusal is `20dB + 2.5` (S35 line 40 area, row `R25309`). The implementation note says log views are not built yet (UL lines 1 to 5).

### 1.7 Number model and literals

Every exact magnitude is `p/q * pi^k` with bigint `p, q` (S42 line 5). "Literals are exact. `3.3V`, `0.1`, `1e-9` parse to rationals. A decimal is never a binary float at any stage" (S42 line 17). Conversions are exact or refused: `convert` maps an inexact result to `unit_unknown` (UB lines 405 to 424). Mixed pi powers (`1rad + 1deg`) are not exact and in a proof position are `R25220 pi_powers_inexact` (S42 line 20; S411 line 174).

Quantity literal syntax (S32 lines 17 to 21):

- `dec unit` with no space, or `dec[unit_expr]` for a compound with `*`, `/`, `^` inside the brackets; "a compound written as a bare suffix is refused with the bracket form as the fix-it" (`R10104 unit_compound_suffix`).
- "A word is read as a unit only in unit position (a parser rule; the lexer emits one name token)": directly after a numeric literal, inside `[..]`, at the head of a quantity type, in a format spec, and on the right of a `unit` declaration. Elsewhere `s`, `m`, `V` are identifiers (S32 line 17).
- A sign tight against a literal is the literal's sign: `-40degC` is the point minus forty (S32 line 15).
- Time units are fixed: `ns us ms s min h d`, `d` exactly 86400 s, `1h + 30min` is exact const arithmetic (S32 line 19).
- Units do not inflect (`1cycles`, not `1counts`, S32 line 18; retired table 3_a line 88).
- A module may declare a unit alias, `unit dps = deg/s;`, which adds no dimension, kind or base unit; an alias colliding with a table symbol is `R25315 unit_alias_collision` (`docs/spec/lithos/03_syntax/3_3_declaration_grammar.md` line 15; S411 line 190).

A bare number where a quantity is expected is `R25201 dimensionless_literal`, with a message that names the slot by its kind word and a fix-it that prints the literal with the slot's base unit: "`<literal>` has no unit where `<quantity>` is expected" (S411 line 166; S35 line 5).

### 1.8 Conversion, entering and leaving the unit system

There is no implicit conversion between levels of the type spine: "No level converts implicitly; every conversion is a named call with its method written" (S35 line 5). The spine is representation x dimension x kind x domain x frame x band (S35 line 5, table at lines 7 to 13). Within one dimension and kind, scaling is automatic and exact (S43 line 35). Everything else is explicit: `.to(unit)`, `.to(kind, method)` (e.g. `.to(Vln, .balanced(3))`), `x.value_in(u)` to drop to a number "the explicit exit", and `u.of(r)` to enter (S43 line 58 and lines 20 to 25). Exact scale to a non-exact target needs a rounding word.

### 1.9 Inference and polymorphism

Lithos does little inference on units, by design. The dimension of a value comes "by the unit literal" and arithmetic composes dimensions with no cast (S35 line 10). Binary operators require equal dimension, kind, domain and frame on both sides; multiplication and division compose dimensions (S35 line 18). Kind inference exists in one place only: the temperature and pressure delta rules above (S34 line 25). The functions `pow`, `root`, `atan2` have explicit dimension rules in a table (S43 lines 38 to 49): `tan` takes an angle, `atan2` takes two values "of one dimension and one kind", `pow(x, p/q)` needs an exact rational exponent known at type check, and `pow(x, g)` with a run-time exponent is dimensionless only, with the fix-it `pow(x / 1V, g)`.

I searched the spec for generic-over-dimension functions and found none. The generics that exist are over domain and memory space (for example `Tf<D: Domain>`, `docs/spec/lithos/04_regolith/4_10_module_inventory.md` line 256; `&[]u8 at _` in quartzite s24). So dimension polymorphism is, as far as I can find, absent: library functions are written per dimension or through the `pow`/`root` rules. This matters for section 3.

### 1.10 Tolerances, intervals and bounds

Not units proper, but the same quantity machinery:

- `x +/- d` is a symmetric tolerance, `d` absolute, `%` or `ppm`; `x.tol(-5%, +10%)` is asymmetric; `10mm +/- H7` is an ISO class; `+/- auto` asks the compiler to compute it (S34 lines 17 to 20).
- Intervals use one spelling, `a..=b` closed, `a..b` half-open, "never `..40pF`"; a half-open interval on a quantity is `R25415 interval_half_open_quantity` at level `report`; brackets build vectors and never intervals, `[0V, 5V]` as an interval is `R10317 bracket_as_interval` (S34 lines 14 to 16).
- A toleranced value is a `Band`, an affine form over named sources, with two bounds: `.wc` (worst case, the only bound that can prove a claim) and `.stat(3sigma)` (graded `estimated`, never `proved`). `.nominal` is forbidden in a claim (`R25413 nominal_in_proof`) (S34 lines 46 to 71). A claim over an interval operand holds when it holds at every point (`x <= c` iff `x.wc.hi <= c`, S34 line 68; S42 line 22).
- A `+/-` wrongly used on the statistical side is refused by code: `R25410 stat_mixed_with_wc`, `R25407 rss_on_hard_limit`, `R25409 stat_without_distribution` (S34 lines 65 to 70).

### 1.11 Error messages

The registry gives each refusal a code, a slug, a message template and a fix-it (`S411` lines 54, 96, 166 to 190; S32 line 36 says every refusal "is a code registered in the regolith diagnostic registry"). The unit family is `R252xx` and `R253xx` and its general fix-it is "write the quantity with its unit and kind as `<expected>`" (S411 line 54). Concrete messages worth quoting (S35 lines 30 to 42):

- `kind mismatch: torque + energy; same dimension, different kind. Write 2.5[N*m].to(J) only if the arm rotates through 1rad`
- `25degC is absolute in a delta position; write 25K`
- `angle exponent +1 lost: rpm * m is not a speed. Write omega.tangential(r)`
- `dB view + dimensionless ratio; write 20dB + 2.5.db() or 20dB.linear() * 2.5`

Every message states the offending pair, the reason in one clause, and a fix that is a literal piece of source. `unit_unknown` prints three nearest symbols. A mismatch prints both exponent vectors (S43 line 35).

## 2. What grimble should take, ranked

### 2.0 Where grimble stands today

Quantities already appear in these places:

- Lexical: `quantity = number [WS] unit`, a closed table, attached or separated by blanks; table is `time ns us ms s min h d`, `size B KiB MiB GiB TiB`, `count req msg evt op`, `ratio %`, `rate <count or size or ratio>/<time>`; "Comparison and arithmetic across dimensions is MDL009"; "Values are normalized only by the printer's choice of spelling, never converted (`1000 ms` stays `1000 ms`); the U `lit(kind=quantity)` carries the lexeme and the kernel converts to base units when it reads it" (`docs/design/grimble/grmb-lexical.md` lines 30 and 74 to 92).
- Implementation: a five-variant enum `Dim { Time, Size, Count, Ratio, Rate }` and hard-coded token arrays, `dim_of(unit)` with a `split_once('/')` for rates (`crates/grimble-model/src/check.rs` lines 161 to 187); a `quantity()` check that raises MDL009 for a bare number, an unknown unit or a wrong dimension (lines 889 to 905); the metric to dimension map `age|latency -> Time`, `rate -> Rate`, `size -> Size` (line ~2234). The AST keeps `number` and `unit` as strings (`crates/grimble-model/src/ast.rs` lines 96 to 104).
- Clauses: `rate Q; age Q; size Q;` on a flow (`grmb-items.md` line 105), `bound METRIC TARGET <= Q;` (`grmb-items.md` line 148; LANGUAGE.md line 122, "every `bound` is Unresolved today"), `retry [e] max N [within T]` and step `within` (`grmb-planning-grammar.md` lines 65, 87; `planning-semantics.md` lines 137 to 140, where `within` "is checked for its type (MDL009) and carried to renderings and `bound` claims, not evaluated"), `attr period = 1 s;` (`grmb-planning-grammar.md` lines 183, 191), `offers rpo = 5 min;` (`distributed-stacks.md` line 22), and the planned PLAN062 that compares a `bound latency` with the sum of `within` along a path (`distributed-stacks.md` line 28; `code-proofs.md` lines 216, 269). `budget` is a `bound` claim (`grmb-rules.md` line 140: PLAN024 and PLAN025 retired by D158); FLOW008 `budget` slack waits for slice L11 (LANGUAGE.md line 370; language-v2.md line 348).

So grimble already has the idea (closed table, dimension per token, MDL009) and a hand-rolled version of the lithos dimension check. What it lacks is a real algebra, exact conversion, kinds, and distinct diagnostics. The ranking below is by value per unit of cost.

### Rank 1. Replace the `Dim` enum by a dimension vector and a data table

Steal: `Dim` as rational exponent vector over bases, units as rows with `def`, `scale`, `prefixes` (section 1.1 to 1.3).

Grimble bases: `s`, `B` (bytes, the size base), and one base per named count: `req`, `msg`, `evt`, `op`. `%` is a dimensionless scale (`def = "1"`, `scale = "1/100"`, as UT line 115). Derived rows: `ns us ms` by SI prefix on `s` (prefixes `si`), `min = 60 s`, `h = 3600 s`, `d = 86400 s`; `KiB MiB GiB TiB` via `prefixes = "binary"` on `B`; `rate` is no longer a dimension but the result of `count/time` or `B/time`.

Consequences, all falling out of the algebra:

- `req/s`, `KiB/s` and `%/d` stay valid because they are compound units, not special syntax. `KiB/req` (a payload size per request) becomes legal and `rate * KiB/req` is `KiB/s` with no extra rule. Today the `dim_of` rate rule admits only `count|size|% / time` (`check.rs` lines 173 to 187) and rejects `KiB/req`.
- `rate * age` is a count (`100 req/s * 30 s = 3000 req`), which is exactly the queue-depth arithmetic the budget slice (L11) will want (`language-v2.md` line 348).
- A rule can state "this metric has dimension `time`" as one `Dim` vector, replacing the hard-coded map at `check.rs` ~2234.
- The prefix families keep grimble's current restriction ("binary prefixes only", `grmb-lexical.md` line 83 area) by marking `B` as `binary` and `s` as `si`; `kB` would be refused as unknown. `d` stays a whole symbol so `d` is the day and never a prefix.

Hook: `grimble-model` `check.rs` `quantity()` and `dim_of()`; the AST `Quantity { number, unit }` keeps its lexemes (no change) and gains a resolved form computed in check. The table lives in a TOML file under `crates/grimble-model/data/units.toml` with the same schema as lithos UT lines 3 to 11, and packs add rows by fragment, with duplicate symbols a build failure (UB lines 116 to 134). This fits the existing rule "a pack may add an alias for an existing unit but not a dimension" (`grmb-lexical.md` line 78): in lithos terms, a fragment may add a `def` row, never a `base` row (a base row needs a language bump).

New rule ids reserved: `UNIT001 unit-unknown` (replaces the unknown-unit arm of MDL009; message prints three nearest symbols as `S411` line 188), `UNIT002 unit-dimension-mismatch` (replaces the wrong-dimension arm; message prints both exponent vectors), `UNIT003 unit-bare-number` (bare number where a quantity is needed; fix-it prints the slot's base unit as `S411` line 166 does). MDL009 stays for the non-unit arms it covers today (wrong lattice pair, bad date, path with `..`, `grmb-rules.md` line 37).

### Rank 2. Exact rational magnitudes and exact conversion

Steal: literals are exact rationals; scaling is exact; a conversion that is not exact is refused, never rounded silently (section 1.7).

Grimble: `grmb-lexical.md` line 91 says the kernel converts "when it reads it" but leaves values unconverted in the tree. That is fine for printing, but PLAN062 must compare `bound latency x <= 2 s` with the sum of `within 300 ms` steps and with `retry max 5 within 15 s` (`code-proofs.md` line 269), and `1500 ms` against `2 s` must be exact, not float. Resolve every quantity to a pair (rational in base units, `Dim`) with `i128` numerator/denominator and checked arithmetic. On overflow the result is Unknown and the claim stays Unresolved (grimble's closed-world rule for undecided inputs, matching lithos returning `None` on exponent overflow, UL line 137). No pi and no bigint are needed (see section 3).

Syntax change: none. `30 s`, `30s`, `1000 ms` all stay. `grimble fmt` still prints one space (`grmb-lexical.md` line 77) and never rewrites `1000 ms` to `1 s` (that stays true). Comparison `1000 ms <= 1 s` becomes decidable.

Hook: a `Quantity::to_base(&UnitTable) -> Result<(Rational, Dim), UnitError>`; `bound` limits and `within` quantities call it. PLAN062 sums use it.

Reserved: `UNIT004 unit-inexact-or-overflow` (a quantity that does not fit exact arithmetic).

### Rank 3. A diagnostic family with fix-its, not one MDL009

Steal: one code per failure mode, each with slug, offending pair, reason and a fix-it that is literal source (section 1.11).

Concrete grimble messages, to be used as templates:

- `UNIT002 unit-dimension-mismatch`: `bound latency web_app.checkout <= 2 req/s: latency is time (s^1), 2 req/s is rate (req^1 s^-1). Write a duration such as 2 s`.
- `UNIT003 unit-bare-number`: `age needs a quantity, found bare 5. Write 5 s`.
- `UNIT001 unit-unknown`: `mins is not a unit in the closed table. Nearest: min, ms, us`.
- `UNIT005 unit-compound-bare`: see rank 6.

Hook: `check.rs` `quantity()` lines 889 to 905 already builds three message shapes; each becomes one rule with its own id, so `accept UNIT002 on ITEM` is expressible and the debt ledger (`debt-forms.md`) can park a single failure mode rather than all of MDL009. The guard rules list (`check.rs` GUARD_RULES) should not include them.

### Rank 4. Kinds (same dimension, different meaning), with a table-driven `kind_op`

Steal: kind per unit row and a `[[kind_op]]` table (sections 1.4, 1.5).

Where grimble has same-dimension quantities that must not mix:

- Time durations versus calendar instants. `until=DATE` is an ISO date (`grmb-lexical.md` line 24, 66 to 70). A date is an absolute, a duration is a delta, exactly the temperature pattern. Table rows `date - date = duration`, `date + duration = date`, `date + date` refused. This makes `PM`/`EXC` age arithmetic ("defer older than the age budget", `debt-forms.md` line 27 and EXC010) type-checkable rather than ad hoc. It mirrors `R25216 epoch_mismatch` (instants of two epochs, S411 line 171). Reserved: `UNIT006 unit-instant-in-duration-position` (an absolute where a delta is expected, the `R25303` pattern).
- Named counts of equal dimension but different meaning. If every named count is its own base (rank 1) then `req` and `msg` already differ by dimension and `bound rate f <= 100 req/s` rejects `100 msg/s` as `UNIT002`. This matches lithos making `count`, `cycles`, `levels`, `bit`, `op` separate bases (S43 line 13).
- Metric kind inside time: `latency` (a duration of an operation) versus `age` (staleness) versus `timeout`. These are all `time` today. Do not split them in v1; as in lithos, add a kind only when a real mixing bug is named. Record as an open question.

Spelling: no delta unit token, as lithos learned (section 1.5). The kind of a date or duration literal comes from the position: `until=` takes a date; `age`, `within`, `max_age` take a duration. No `d`-prefixed units.

Hook: `UnitTable::kind_op` with the exact lookup-then-fallback semantics of UB lines 428 to 444; packs add rows, never rules (inventory line 115).

### Rank 5. Position tells the dimension (and the kind), as `want` already does

Steal: the slot fixes the expected dimension and kind; the literal supplies the number and unit (S34 line 25 rules 1 and 2; S411 line 166 "names the slot by its kind word").

Grimble already has `want: Dim` passed to `quantity()` (`check.rs` line 889). Extend the slot table beyond `age|latency|rate|size`: `within` is time, `retry ... within` is time, `attr period` is time when the attr key is registered as a timer period, `bound fan_out/writers/units_used` is a dimensionless count (language-v2.md line 348). Each metric becomes a row `metric NAME: DIM_EXPR [kind]` in a metrics table (same TOML), so a pack can add a metric without touching Rust:

```toml
[[metric]]
name = "latency"
dim  = "s"
[[metric]]
name = "rate"
dim  = "1/s"       # any count or byte base over time: checked as 'x/s with x a count or B'
[[metric]]
name = "fan_out"
dim  = "1"
```

Open: whether `rate` should be `count/time` or any `X/time`. Lithos answers the analogous question by registering a kind per quantity family; the simplest grimble equivalent is a small list of accepted dimensions per metric (`rate` accepts `req/s`, `msg/s`, `evt/s`, `op/s`, `B/s`, `%/s`). Reserved: `UNIT007 unit-metric-unregistered` (a `bound METRIC` whose metric has no row; today that arm is the `_ => None` fallthrough).

### Rank 6. Compound unit literal syntax: bracket form for anything beyond one `/`

> **Planned, not built** ([comptime.md](comptime.md) D17, 3.2; [types-quartzite.md](types-quartzite.md) Q2 to Q5; tickets 01MBACM33QG0VES6135RPP9RAB and 01MBAEB9VSEAHMJ90SD19J3AR0): the quantity *type* form `[s]` (unit in brackets, dimension and kind only, no scale, so `[s]` and `[ms]` are one type), with at most one kind word (`[K]<delta>`). The literal spelling changes too: glued `5ms`, and a bracketed compound `100[req/s]`. This page's "one space before the unit" below is superseded there.

Steal: `dec[unit_expr]` for compound units, with bare compound suffix refused (S32 line 17, `R10104 unit_compound_suffix`).

Grimble today writes `5 req/s` bare. A single `/` of two table symbols is unambiguous in grimble's lexer, and writers already use it (`distributed-stacks.md` line 23). Keep it. Add the bracket form `5 [req/s]` and require it for any expression with `*`, `^` or more than one `/`, e.g. `3 [KiB/req/s]` is refused bare and written `3 [KiB/(req*s)]`. Reasoning: lithos's rule stops precedence surprises (`5 kg*m/s^2`). Grimble gets the same benefit at no cost.

`grimble fmt` canonical: one space before the unit, `%` attached (as today, `grmb-lexical.md` line 77), brackets printed with no inner spaces. Note the lexer difference: lithos requires no space between number and unit (S32 line 17) while grimble allows blanks; since grimble already allows `30 s`, keep it, the unit position rule (lithos: "a word is read as a unit only in unit position") is already how grimble's `quantity` token works.

Reserved: `UNIT005 unit-compound-bare` (bare compound with `*`, `^` or two `/`).

### Rank 7. Unit aliases with a collision rule

Steal: `unit NAME = EXPR;` adds no dimension; collisions with table symbols are an error (`R25315 unit_alias_collision`, `3_3_declaration_grammar.md` line 15; S411 line 190).

Grimble already allows pack aliases (`grmb-lexical.md` line 78). Make the alias a model-file item so a team can write `unit rps = req/s;` and `unit sprint = 14 d;` (lithos right side is "a table symbol or a product and quotient of table symbols"; a scaled alias such as `14 d` needs an extension, and the owner approved it, section 6 q7). Built as slice 7: `unit NAME = [NUMBER] UNIT;`, the number an exact positive decimal, the name ASCII letters that are not a table symbol or a prefixed one; aliases may name each other in any order and the table is built to a fixpoint, so a cycle or a repeated name is an error. `UNIT008 unit-alias-collision` covers collision, repeat, cycle and a zero scale; it is a guard rule (an `accept` for it is refused, as lithos does not allow a waiver). A right side the table cannot read is UNIT001 and an overflowing scale UNIT004. An alias of one duration symbol keeps its kind; any other alias is kind-free.

### Rank 8. Tolerances and intervals for measured evidence (later)

Steal narrowly: the discipline, not the engine.

- One interval spelling `a..=b` (S34 line 14). Grimble has no interval literal today. Where measured evidence (a drill, a p99 reading) meets a `bound`, an interval `1.2 s..=1.9 s` of the measured range compared with `<= 2 s` should hold iff its upper end does (S34 line 68). Reserved only: `UNIT009 unit-interval-as-number` (an interval where one number is required).
- Evidence about a statistical quantity is graded below proof. Lithos grades `at rss(3sigma)` claims `estimated` and never `proved` (S34 line 67), and refuses mixing the two bounds (`R25410`). Grimble's evidence strength model (`evidence-strength.md`, `evidence-foundations.md`) already separates proven from measured; units adds nothing there except that a quantity with a `~` distribution should never be an input to a `proven` verdict. Do not build now.
- `.nominal` in a proof refused (`R25413`): the grimble equivalent is "a bound claim reads the upper end of a measured interval, never its mean". Record it as a rule when intervals exist.

### Rank 9. Explicit exits and entries

Steal the idea only: no implicit unit-system exit (`value_in`, `of`, S43 line 58). Grimble has no arithmetic language, so the only exits are rendering (print in the unit the author wrote) and the kernel reading base units. Keep "never converted by the printer" (`grmb-lexical.md` line 91). No syntax needed now.

## 3. What does not transfer, and why

| Lithos feature | Why not for grimble |
|---|---|
| `Band` affine arithmetic, `.wc`, `.stat`, correlation groups, sources (S34 46 to 75, `4_4_affine_engine_and_two_bounds.md`) | Grimble models architecture claims about code, not physical tolerance stacks. It does not model time (`planning-semantics.md` line 139) and computes no sums of toleranced reals. The only derived quantities are exact sums of declared limits. |
| `pi` carried symbolically, `Exact = p/q*pi^k`, bigint (S42 line 5, lines 20, 22) | Grimble has no angles. `i128` rationals with checked ops are enough; overflow is Unknown. |
| `rad` base and `.tangential(r)`, `R25304` and `R25314` | No angles. But copy the principle: a count base is never "1". |
| Physical kinds: gauge/absolute pressure, voltage kinds, impedance bands, `Cv` vs `Kv`, `dB` views, `Sa`, `levels`, fixed-point `sq<m,n>` (S43 lines 18 to 30; S34 line 13) | Domain specific. Grimble can use a kind table but needs none of these rows. |
| Representation in the type (`mV<u16>`, `degC<f32>`, S34 line 12) | Grimble values are lexemes in a model, not stored in a machine type. |
| `+/-` as an operator in expressions and `~ norm(3sigma)` distributions (S34 lines 17 to 21) | No expression language to host them. Section 2 rank 8 keeps only the interval idea. |
| `.to(kind, method)`, `.value_in`, `u.of(r)` calls (S43 lines 20 to 25, 58) | Grimble has no calls inside quantity positions. |
| Dimension polymorphism | Lithos has none to copy (section 1.9). Grimble has no functions over quantities, so there is nothing to generalise. If PLAN062 later needs "sum of `within`" over an arbitrary path that is a fold over durations, not a generic function. |
| Unit tokens glued to the number with no space, as the only form (S32 line 17) | Grimble already accepts a blank and `grimble fmt` prints one; keep. |
| A closed set of 5 count bases as builtin (S43 line 13) | Grimble needs its own: `req msg evt op`. Which are bases is a grimble decision (open question 3). |

## 4. Comparison with other prior art

Claims in this section are from general knowledge, not from sources read in this task.

| System | Dimension representation | Units | Affine / delta | Conversion | Error style |
|---|---|---|---|---|---|
| lithos (read) | rational exponent vector over a fixed base list, plus a kind lattice | TOML table with exact rational scale, prefix families, compound `def` | `offset` plus absolute/delta kinds and a `kind_op` table, kind from position | exact rational; explicit `.to`, `.value_in` | coded diagnostics with fix-its, three nearest symbols, both exponent vectors |
| F# units of measure | integer exponents, erased at runtime, inferred; generic over units (`'u`) | user-declared `[<Measure>]` types, no built-in conversion table | none built in | user-written factors | type errors, no unit-specific fix-it |
| Rust `uom` | type-level integer exponents (typenum), a quantity type per dimension | system chosen by a marker; many named units | no offset units for temperature by default (delta only) | compile-time scale factors | type errors on mismatched generics, often hard to read |
| Pint (Python) | runtime dimensionality dict with rational exponents | big registry file with aliases and prefixes | offset units supported, but multiplying them raises an error unless the user opts in | float based, `.to()` | runtime exceptions naming both units |
| Frink | runtime dimension map | very large unit file, rich derived definitions | temperature handled with explicit conversions | exact rationals and intervals available | runtime messages |

Observations: lithos is the only one of the group that makes kind (not just dimension) first class and that makes conversion exact by construction; F# is the only one with dimension polymorphism, which lithos lacks and grimble does not need; Pint's registry-as-file is the closest to lithos `units.toml` and to the pack fragment idea.

## 5. Migration sketch for existing grimble spellings

Principle: every spelling that parses today still parses and means the same; checks get stricter only where they were silently loose. Pre-v1, renames are cheap, but nothing here needs one.

| Existing spelling | Source | Under this proposal |
|---|---|---|
| `30s`, `30 s`, `1000 ms` | `grmb-lexical.md` lines 74 to 92 | unchanged; resolved to exact base units internally; `grimble fmt` unchanged |
| `5 req/s`, `4KiB`, `%/d` | same | unchanged; `req/s` is now the compound `req * s^-1`, not a special form |
| `KiB/req`, `req/KiB` | not valid today (`check.rs` `dim_of`) | newly valid as compound units; `UNIT002` still checks the slot |
| `rate 100 req/s;` `age 5 min;` `size 4 KiB;` | `grmb-items.md` line 105 | unchanged |
| `bound latency X <= 2 s;` | `grmb-items.md` line 148 | unchanged; the limit is compared exactly with the sum of `within` steps in PLAN062 |
| `bound rate f <= 100 req/s;` | `distributed-stacks.md` line 23 | unchanged; `100 msg/s` is now `UNIT002` because `msg` is a distinct base |
| `bound fan_out api <= 1;` (bare number) | `design-guarantees.md` line 31 | allowed when the metric's registered dimension is dimensionless; `UNIT003` for a bare number only where a dimension is required |
| `retry max 5 within 15 s` | `grmb-planning-grammar.md` lines 65, 87 | unchanged |
| `attr period = 1 s;` | `grmb-planning-grammar.md` line 183 | unchanged; period attr gets a registered dimension `time` so a wrong-dimension period is `UNIT002` |
| `until=2026-12-31` | `grmb-lexical.md` line 24 | unchanged; date literal gets kind `instant`; `date - date` is a duration if arithmetic ever appears |
| MDL009 for every unit failure | `grmb-rules.md` line 37, `check.rs` lines 889 to 905 and ~2234 | split into `UNIT001` to `UNIT003`. `accept MDL009` entries for a unit failure need a one-time rewrite to the specific id; ticket-based `defer` entries too. A baseline migration pass should map MDL009 plus a message prefix to the new id and leave MDL009 on the non-unit arms |
| A pack that adds an alias for a unit | `grmb-lexical.md` line 78 | becomes a TOML fragment row with `def`; collision is a build failure and `UNIT008` |

Staging, each step green on its own: (1) table and `Dim` vector replacing the enum, behaviour identical, MDL009 unchanged; (2) split MDL009 into `UNIT001 to UNIT003` with the baseline rewrite; (3) exact rational resolution and PLAN062 using it; (4) metric table and `UNIT007`; (5) kinds and the date kind; (6) bracket compound syntax and aliases; (7) intervals, only when measured evidence needs them.

## 6. Open questions for the owner

1. Named counts as bases. Should `req`, `msg`, `evt`, `op` be distinct bases (so `req/s` is not `msg/s`), or all alias a single `count`? Lithos chooses separate bases for its counts. Separate bases are stricter and match how people reason about quotas, but a flow carrying "requests that become messages" then needs an explicit conversion, and the grammar for one does not exist.
2. Should `bound rate` accept any `X/time` or only a registered list? Section 2 rank 5.
3. Is `%` a dimensionless scale (`def = 1, scale = 1/100`) or a separate ratio kind? Lithos has both: `%` is dimensionless (UT line 115) and `dB` is a kind (UT line 108). Grimble's `%/d` makes percent a unit in a rate.
4. Should a pack be allowed to add a base dimension, or only `def` rows? Today: "a pack may add an alias for an existing unit but not a dimension" (`grmb-lexical.md` line 78). Lithos allows extensible bases per kernel version (S43 line 14), which bumps the language. Recommendation: keep packs to `def` rows.
5. `latency`, `age`, `timeout`: separate kinds of time, or one `time`? Splitting prevents summing an age into a latency budget but costs an extra table row per use. No bug motivates it yet.
6. Dates: is a date literal in `until=` a kind-carrying instant (rank 4), or stays a plain validated date with no arithmetic? The first helps ledger age rules, the second is cheaper.
7. Do scaled aliases (`unit sprint = 14 d;`) belong in v1? Lithos aliases are a product of table symbols with no scale factor (`3_3_declaration_grammar.md` line 15). Owner decision 2026-12-17: yes, approved; an alias may carry an exact scale (a pack-defined `krps = 1000 req/s` too), built in slice 7.
8. Rule-id family name. `UNIT0xx` is reserved here; no existing grimble family uses it. Owner may prefer `QTY`.
9. Should the check run in `grimble-model` (static, per file, like MDL009 now) or in the bind stage with the kernel (needs cross-file unit tables from packs)? Rank 1 assumes the former with the table loaded at startup; pack fragments argue for the latter.
10. Spec versus implementation drift: lithos retired `ddegC`, `dPa`, `dbar` in the spec but the shipped table still has them (UT lines 64, 67, 70, 102, 103). For grimble: land the table and the rule text together, with a conformance fixture per rule, so spec and code cannot split.
