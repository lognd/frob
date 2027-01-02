# Load-time evaluation: Zig-style comptime, declared attr types and interfaces for grimble

> **Status:** draft | **Owner:** grimble | **Decisions:** D1 to D18 argued and decided here (section 9); section 13 is open | **Audience:** contributor | **Implementation:** partial (CT0 to CT5 built; CT6 to CT10 planned; section 11)

One purpose: answer the owner's four questions about [claim-compaction.md](claim-compaction.md), each with evidence:

1. Can grimble have the expressive power of Zig's `comptime`?
2. Should attrs carry Python-style type hints, and what should the words be?
3. How do modern languages keep errors from generic or compile-time code readable, and what are grimble's rules for that?
4. Added by the owner: can a node be required to define `layer`, like a Rust trait? What happens today when it does not?

This page edits no other page; section 14 lists the edits owed. Abbreviations:

- CC: [claim-compaction.md](claim-compaction.md)
- LV2: [language-v2.md](language-v2.md)
- GRL: [grl-spec.md](../shared/grl-spec.md)
- UL: [units-from-lithos.md](units-from-lithos.md)
- CP: [comptime-polls.md](comptime-polls.md), the raw poll tables and the bibliography with every URL

## 0. The answers, and every decision in one line

**Q1, comptime.** Yes, in the part of Zig's power that a declarative model language can use. Grimble models never run: they are loaded. So "compile time" is the only time there is, and a `comptime` keyword would mark nothing (section 2.1). What grimble adopts is a small **total** expression language. It evaluates when the model loads, always finishes, cannot read anything outside the model, and yields the same result on every machine, so the result can be cached by digest. It adds four things:

- **Predicates in `where`**: `and`, `or`, `not`, constants, several keys, and calls to named `fn`s. The one-comparison `where` of CC is kept as a special case.
- **Quantified claims over an interface**, with one or two variables: `never A: regolith_crate depends on B: product_crate;` and `never A: kernel_crate uses fs.write where A != lithos.io;`.
- **Author-written load-time errors**: `fail "..." when ...;`.
- **Pure, non-recursive `fn`s**, whose parameters may be attr *keys* (`k: key<int>`). This is grimble's form of Zig's "comptime parameters are generics".

It refuses the rest of Zig, and section 2 gives the reason for each refusal:

- types as values
- user-defined generic types
- `inline for` that stamps model items
- `@embedFile`
- unbounded loops
- lazy (unchecked) analysis

**Q2, type hints.** Yes, but grimble does not use the words "type hint", and the types are **required and enforced**. In the poll, readers took "type hint" to mean "optional advice the checker ignores" (5 of 5). That is also what the Python glossary says a hint is: "not enforced". The term that won is **declared type**, 5 of 5.

- At the top level a declaration is written `declare attr layer: int in 0..=8;`.
- Inside an interface it is written `attr layer: int in 0..=8;`.
- Every key must be declared. Every value is checked against its declaration when the model loads, and the check runs before any claim is evaluated.

**Q3, errors.** The common cause of C++'s template errors is well documented. The body of a generic is checked only at instantiation, against whatever type arrives, so the error surfaces deep inside code the user did not write. Swift, Rust, Go, C++20 concepts and Carbon fix it the same way: they **check the body once, against a declared signature, before any use**, and then report each use against that signature at the call site. Grimble does the same. Section 6 states grimble's eleven rules (R1 to R11) and gives 19 sample messages. Poll readers named the right cause for all 95 reader-message pairs. The mean clarity was 4.81 of 5. Every message that scored under 4.5 was rewritten, and the rewrites scored 4.3 to 5.0.

**Q4, interfaces.** Yes. `interface crate_node { attr layer: int in 0..=8; ... }` declares the attrs, and each node opts in explicitly with `implements crate_node;`.

- A node that opts in and lacks a member fails to load, with an error that names the node, the missing attrs and the interface.
- A node that sets an interface's key without opting in also fails.

Today a node without `attr layer` **silently leaves** a `where` claim (section 1.2, with the code cited), and the GRL twin drops some values silently too. With interfaces no node can be silently outside a claim, because a claim's variables are bound to an interface (`A: crate_node`) and membership is declared.

| # | Decision (section 9 argues both sides) |
|---|---|
| D1 | a small total expression language, not Zig's whole comptime |
| D2 | load-time code reads only declared, node-local facts (names, kinds, attrs, interface membership), never flows or code facts |
| D3 | computed results appear only where they can add obligations, never in a permission position (`may`, `owns`, `surface`, flow heads, trust, `clearance`, debt forms, `boundary`, `link`, `only`) |
| D4 | every attr key is declared, and an undeclared key is an error |
| D5 | interfaces are nominal: a node writes `implements I;`; a key an interface declares may be set only by its implementers |
| D6 | interfaces have no defaults; a member that may be absent is `optional attr ...` and is read only under a `has` guard |
| D7 | no parametric claims in v1: a `fn` returns a value, and claims stay literal |
| D8 | a node lists every interface it implements, supers included |
| D9 | two new rule families: DECL (found before evaluation, against declarations) and EVAL (found during evaluation) |
| D10 | the author's error is `fail "message" when CONDITION;` |
| D11 | the function keyword is `fn` |
| D12 | a deterministic step budget (1,000,000 steps per load by default, `[grimble] eval_steps`); running out is EVAL001 |
| D13 | a top-level declaration is `declare attr K: T;`; an interface member is `attr K: T;` |
| D14 | the words are `interface` and `implements` (not `trait` and `impl`) |
| D15 | errors and docs say "declared type", never "type hint" |
| D16 | a quantified claim's variables are bound to an interface (`A: crate_node`); the unbound `where` form of CC is refused with a fix line |
| D17 | type syntax follows GRL: `list<T>`, `key<T>`; a quantity type is written by a unit in brackets (`[s]`) |
| D18 | a DECL or EVAL error blocks only the items that depend on the broken one, and each blocked item is reported once as "not checked"; there are no cascades and no silent passes |

**Amended by [types-quartzite.md](types-quartzite.md)** (2027-01-02): D13 keeps its words but ranges are written `..=` (closed) and `..` (half-open, integers only), so the old `int in 0..8` (inclusive) is now `int in 0..=8`; D17 keeps `[s]` and adds glued quantity literals (`5ms`, `100[req/s]`) and one kind word (`[K]<delta>`); open questions 2 and 8 are answered there (its section 6 lists every changed line).

The chosen words, with poll evidence (CP 3 and 4):

| Concept | Chosen | Evidence |
|---|---|---|
| declared type of a key | `declare attr layer: int;` | head-to-head best 4/5 (Borda 19); the bare `attr layer: int;` was misread 4/5 "as assigning the value `int`". Forward: all 15 readers were right for every form |
| a load-time function | `fn` | backward first choice 5/5; head-to-head best (Borda 16 against 12 for `def`); `derive` was misread 4/5 as "a stored derived value" |
| a parameter that takes an attr name | `k: key<int>` | head-to-head best (18); `k: attr` was misread 5/5 as "receives the value" |
| the author's error | `fail "m" when C;` | head-to-head best (17, against 10 for `assert`); backward 5/5 proposed `assert`, so `assert` is a refused near miss whose fix line shows the rewrite |
| required attrs, and adopting them | `interface` / `implements` | head-to-head best (18), 0 misreads; `class` / `is` was misread 5/5 as inheritance; backward preferred `contract` / `provides`, but both words are taken (section 9, D14) |
| the noun in errors | "declared type" | head-to-head best 5/5; "type hint" was misread 5/5 as advisory; backward proposed "attribute type" 4/5 |

The message format (section 6.3), shown for the commonest mistake:

```
DECL003 error design/model.grmb:118:18: attr `layer` of node `lithos.io` is a string, but its declared type is int
  here    attr layer = "3";
                       ^^^
  wants   int in 0..=8, declared at design/model.grmb:12:3 (interface crate_node)
  got     "3" (a string)
  fix     attr layer = 3;
  see     frob explain DECL003
```

## 1. What exists, and the silent cases it leaves

### 1.1 Built and designed

- **CC, built S1 to S5.** `claim crate_fence { never A depends on B where attr layer of A <= attr layer of B; }` lowers to one ordinary member claim per ordered pair of distinct nodes that carry `attr layer` and satisfy the comparison. Members are named `crate_fence[X, Y]`. A `where` is exactly one comparison, of one key, between the two variables (CC 4.1). Members depend on attributes only, never on flows, so no flow edit renames a member (CC 3). A member removal needs review (CC Q6).
- **CC D5** refused a macro, `for_each` or template facility: "each flow is an approved permission, and a reviewer approves a fact, not a loop."
- **GRL twin.** The side relations `model.attrs(node, key, value)` give values as text; the others are `model.flow_paths(from, to)` and `model.attr_paths(key, from, to, from_number, to_number)` (`crates/gob-plan/src/catalog/words.rs`, the `SideRelation` table). GRL itself is non-recursive first-order logic with counting. It has non-recursive `def NAME(params) = cond` and typed knobs `knob NAME: int = 3`, with types `int float string bool glob regex list<T>` (GRL 5, 7.0.8).
- **Units.** Quantities with exact rational dimensions exist (`crates/grimble-model/src/units.rs`). So do UNIT001 to UNIT008: for example, UNIT002 is a wrong dimension for the clause or metric.

### 1.2 What happens today when `layer` is undefined (read from the code)

| # | Situation | What happens | Where |
|---|---|---|---|
| U1 | a node has no `attr layer` | **silently outside the claim**: `carrier` returns `None` and `domain_of` drops the node. No finding; the claim simply says nothing about it | `crates/grimble-model/src/where_claim.rs:136-141` (`carrier`), `:199-209` (`domain_of`) |
| U2 | `attr layer;` (a marker with no value) under `=` or `!=` | compared as the empty string, silently; under `<` or `<=` it is MDL009 `where-not-number` and its members are undecided | `where_claim.rs:157-158`, `:267-276` |
| U3 | `attr adapter = web` (an identifier) on one node and `attr adapter = "web"` (a string) on another, under `!=` | the printed forms are `web` and `"web"`, so the two compare **unequal**, silently, and a member is created for a pair the author meant to be the same adapter | `crates/grimble-model/src/text.rs:48-51` (`value_text` quotes strings, not identifiers), `where_claim.rs:273-274` |
| U4 | `attr stage = "7"` (lithos `design/toolchain.grmb` line 38 writes stages as strings, including `"0-2"` and `"3-6"`) | the native check raises MDL009 `where-not-number`. **The GRL twin silently drops the row**: `attr_paths` keeps only values that parse as a whole number, and the text of a string keeps its quotes | `crates/gob-plan/src/examples/paths.rs:43-66` ("a value that is not a whole number gives no row, never a zero") |
| U5 | `attr layer = 3.5` | native: a number, compared; GRL: not a whole number, **no row**. The two checks disagree silently | `where_claim.rs:173` (`parse::<f64>`), `paths.rs:46-50` |
| U6 | `attr lyaer = 3` (a typo) | just another key. No rule knows which keys exist, so the node is silently outside every claim over `layer` (U1) | no declaration exists anywhere |
| U7 | the same key set twice | with different values: MDL008; with the same value: accepted | `crates/grimble-model/src/check.rs:2377-2394` |
| U8 | no node carries the key | MDL009 `where-vacuous`, but only when no other problem was raised | `where_claim.rs:255-257` |

lithos shows U1 and U6 in the wild. Its header says "layer_lint reads only nodes with `attr crate`" (lithos `design/model.grmb` line 26), so the Python lint has the same silent domain. CC's open question 1, unranked neighbours, exists for the same reason.

**How this page removes each case:**

- **U1.** A claim's variables are bound to an interface, and an implementer must set every member (DECL010). A node that sets the key without implementing is DECL013. So every node that sets the key is in the domain, and every node in the domain has the key.
- **U2, U3, U4, U5.** The value is checked against its declared type at load: an int is an int, a `str` is quoted, and a bare identifier is a reference. DECL003 reports the offending value where it is written, and the GRL side relation then carries typed values (section 10).
- **U6.** DECL002 reports every undeclared key, with the closest declared key shown.
- **U7.** Unchanged: a repeated identical value is harmless.
- **U8.** `where-vacuous` is raised whenever a claim has no members, whatever else was raised, because an interface with no implementers makes every claim over it say nothing (a vacuous claim is always a mistake).

### 1.3 What lithos still writes outside the model

CC reduced lithos's `design/model.grmb` from 2672 lines to 761. Four of the spec's fence rules are still judged by Python lints outside the model (lithos `docs/spec/lithos/14_implementation_plan/14_2_dependency_dag_and_layers.md`, lines 109 to 113):

| Rule | Text | Expressible with CC's `where`? |
|---|---|---|
| R-b | "No product crate depends on another product's crates" | only if every product crate carries a product attr, and then the domain is silent (U1) |
| R-c | "`lithos-io` is the one implementation of every file write" | no: it is a `uses` claim, and CC's `where` exists only on `depends on` and `flows to` |
| R-d | "Regolith crates never depend on a product crate, on `lithos-io` or on `magnetite`" | no: the subject is chosen by one fact and the object by another, and a `where` compares one key between the two variables |
| R-e | "`lithos-sim` and `feldspar-*` never link a compiler or the CLI" | no, for the same reason as R-d |

All four become claims in the model (section 8).

## 2. Q1: what Zig's comptime gives, and what a declarative model can use

### 2.1 Zig's comptime, as its reference states it

Facts from the Zig language reference (https://ziglang.org/documentation/master/, fetched 2027-01-01; creator attribution to Andrew Kelley is *unverified* on a fetched page, CP 6.6):

- "Compile-time parameters is how Zig implements generics. It is compile-time duck typing."
- `type` is "the type of types". A generic data structure is a function returning a type (`List(comptime T: type) type`).
- `inline for` and `inline while` unroll at compile time.
- `@compileError`, `@compileLog`, `@typeInfo` ("Provides type reflection"), `@hasField` and `@field` are builtins.
- `@setEvalBranchQuota` raises "the maximum number of backwards branches that compile-time code execution can use". The default is 1000.
- "All code with runtime side effects or depending on runtime values emits a compile error." `@embedFile` reads a file at compile time.
- Functions called at compile time are memoized.
- Analysis is lazy: a declaration is analysed only if a reference to it is analysed. Code nobody references is never checked.

Zig needs the word `comptime` because a Zig program also runs. A grimble model never runs: the checker loads it, decides its claims and stops. Everything in a model is already "compile time". The design question is therefore not "which code runs early" but **how much computation a model may contain, and of what kind**. The word `comptime` is not adopted (it would mark nothing), and it is refused with a fix line (section 10.3). In the forward poll, readers guessed that every one of the five function keywords, including `comptime fn`, is computed "during checking". None of them was confident that such a function cannot read files or the network: their confidences were 3 of 5, and all were inferred (CP 2.2). So no keyword can carry the hermeticity rule. The rule has to be enforced, and it has to be explained by the error message (M7).

### 2.2 Each Zig feature against grimble's constraints

The constraints are the owner's: programs always terminate; they are deterministic and hermetic (no IO, time, network or environment); they are fast, cacheable by digest and explainable; fail-closed rules do not weaken; and permissions stay reviewable facts (CC D5).

| Zig feature | What it buys Zig | For a model language | Decision |
|---|---|---|---|
| comptime parameters = generics | one function for many types | grimble has one kind of thing to be generic over, the attr keys of nodes. `fn below(a: crate_node, b: crate_node, k: key<int>)` is generic over keys, and interface-bound variables make a claim generic over nodes | **adopt, narrowed** to `key<T>` parameters and interface-bound variables (D1, D7) |
| types as first-class values, functions returning types | user generic data structures | a model declares facts; it builds no data structures. Types as values are what make C++ and Zig errors land inside library code (section 5) | **refuse** (D1) |
| `inline for` / `inline while` that stamp declarations | generated code | stamping model items is the macro facility CC D5 refused: a flow is a permission, and a loop that makes permissions hides them from review | **refuse** (D1, D3) |
| comptime reflection (`@typeInfo`, `@hasField`, `@field`) | code that adapts to a type's shape | the model's shape is facts a predicate may need: `name of n`, `namespace of n`, `kind of n`, `n is I`, `has attr K of n` | **adopt, read-only**, over declared node-local facts (D2) |
| `@compileError` | a library author's own error | model authors write invariants that lithos today keeps in Python lints | **adopt** as `fail "..." when ...;` (D10) |
| `@compileLog` | debugging | `grimble explain eval` prints each `fn`'s values and costs on demand; the model itself stays free of print statements | **replace** with an explain page |
| `@embedFile`, D's `import("file")` | read data at compile time | hermeticity. A model already includes files with `use`, and packs are pinned by digest | **refuse** (D1) |
| eval branch quota (1000 backward branches) | termination in practice | grimble has no loops to count; but total is not cheap (Gonzalez on Dhall, 2.3) | **adopt a budget** that counts every step, not only branches (D12) |
| memoization | speed | results are a pure function of the loaded text | **adopt**: cache by digest (section 7.4) |
| lazy analysis | compile speed, and unused code may be ill-formed | "never silently clean" (GRL principle 2): an unchecked `fn` is an unknown passing as a pass | **refuse**: every declaration is checked, used or not (D1) |

Other compile-time systems say the same (the sources are in CP 6.1):

- **D.** CTFE has no step budget, and D bug 14419 was a build hung by an infinite loop typo. The recursion limit error is "CTFE recursion limit exceeded ... called from here".
- **C++.** `constexpr` is bounded by Clang `-fconstexpr-steps` (default 1048576) and GCC `-fconstexpr-ops-limit` (2^25). A Clang commit notes that its counter ticks only on jumps and "does not prevent 'hangs' when a function is just very long".
- **Rust.** Rust replaced its hard const-eval limit with the deny-by-default lint `long_running_const_eval` (PR 103877, Rust 1.72).
- **Nim.** The VM limit is `maxLoopIterationsVM` (10,000,000), and the error names its flag: "compile with --maxLoopIterationsVM:number (current value: $1)".
- **Carbon.** Carbon makes checked generics the default and templates opt-in. Its reasons: "C++ compilers must defer full type checking of templates until they are instantiated", and "template error messages" are a cost.
- **Mojo.** Mojo declares constraints on the signature, and a failure reports "constraint declared here evaluated to False".

### 2.3 Total evaluation: the options compared

| Option | How it terminates | What it costs | Fit for grimble |
|---|---|---|---|
| Structural recursion with a checker (Lean 4 `termination_by`, Idris `total`, Agda) | a checker proves each recursive call shrinks; `partial` or a pragma opts out | a termination checker, proof obligations, and errors such as "failed to prove termination" or "possibly not terminating due to recursive path" | too much machinery for "is this crate below layer 5" |
| Bounded loops with fuel (Zig quota, Nim, Clang, GCC) | a step budget | the language is general; only the budget stops it; a budget error is the only termination signal | the budget is kept as a cost bound, not as the termination argument |
| No recursion and no general loops (Dhall: "Dhall does not provide language support for recursion"; Starlark: "The language does not allow recursion or unbounded loops", and values are frozen after a module loads) | by construction | expressiveness limited to finite folds; Gonzalez (Dhall's author) warns that totality "per se does not provide many safety guarantees", since an Ackermann function still takes longer than the age of the universe | **the termination argument adopted** |
| Unification over a lattice (CUE) | evaluation order does not matter; constraints are values (`int & >=0 & <=8`) | a new evaluation model; required (`foo!`) and closed definitions are separate opt-ins | the constraint style (`int in 0..=8`) and the required/closed discipline are borrowed (section 3) |
| Contracts with blame (Nickel `:` static vs `|` contract) | not total (Nickel has recursion) | runtime-checked contracts | the blame idea is kept: an error names both the value and the declaration |
| Datalog / GRL | finite Herbrand base: no function symbols, so evaluation "always terminates" (Datalog, secondary source) | no arithmetic or string building unless bounded | grimble's expressions are GRL's conditions (section 10), plus `++` on strings and `+ - *` on numbers, all bounded by the budget |

**Adopted.** There is no recursion: the call graph of `fn`s must be acyclic, or DECL007. There is no `while`. The only iteration is a quantifier (`some`, `no`, `count`) over the implementers of an interface, a finite set of declared nodes. Values are immutable. Evaluation therefore terminates by construction. Its cost is polynomial in the model size for a fixed program, and the D12 budget bounds it. Among the total options this is the cheapest termination argument, the simplest to explain, and the one GRL already makes (GRL 7.0.8).

### 2.4 The language, in full

```
item      += "declare" "attr" KEY ":" type [ "in" range ] ";"
           | "interface" NAME [ ":" NAME { "," NAME } ] "{" { member } "}"
           | "fn" NAME "(" [ param { "," param } ] ")" "->" type "=" expr ";"
           | "fail" STRING "when" expr ";"
member     = [ "optional" ] "attr" KEY ":" type [ "in" range ] ";" ;
clause    += "implements" NAME ";"                         (* in a node or an `extend node` *)
param      = NAME ":" ( type | NAME ) ;                    (* NAME: an interface, i.e. a node implementing it *)
type       = "bool" | "int" | "number" | "str" | "date" | "flag"
           | "[" UNIT "]" [ "<" KIND ">" ]                   (* a quantity of that unit's dimension and kind; KIND is a kind word (types-quartzite.md Q5) *)
           | "list" "<" type ">" | "key" "<" type ">"      (* key<T>: the name of an attr declared with type T; parameters only *)
           | "node" | "contract" | "flow" | "claim"        (* a reference, resolved at load *)
           | STRING { "|" STRING } ;                       (* a closed set of strings *)
range      = bound "..=" bound                             (* closed *)
           | bound ".." bound                              (* half-open, integers only; on a quantity UNIT014 *)
           | "..=" bound                                   (* at most *)
           | bound ".."                                    (* at least; `1..` has no upper end *)
bound      = INT | NUMBER | QUANTITY | DATE ;              (* a quantity bound carries its own unit: 0ms..=500ms *)

what      += "never" binder rel ( binder | REF ) [ "where" expr ] ";"
           | "never" binder "uses" ATOM [ "where" expr ] ";"
binder     = VAR ":" NAME ;                                 (* A: crate_node *)

expr       = GRL `cond` and `term` (GRL 5), restricted to the forms below
           | "attr" KEY "of" term | "has" "attr" KEY "of" term
           | "name" "of" term | "namespace" "of" term | "kind" "of" term | term "is" NAME
           | ( "some" | "no" ) VAR ":" NAME "where" expr | "count" "(" VAR ":" NAME "where" expr ")"
           | term "in" "[" term { "," term } "]" | term "in" range
           | term "++" term | term ( "+" | "-" | "*" | "/" ) term
           | NAME "(" [ expr { "," expr } ] ")" ;           (* a fn call *)
```

There are no other builtins. A call to anything not declared as a `fn` is DECL001 (unknown name). The clock, environment, filesystem and network words that authors try (`today`, `now`, `env`, `read`, `file`, `random`, `http`) each get DECL008 with the reason. So the hermeticity rule is a closed vocabulary, not a runtime check, and no sandbox has to be trusted.

### 2.5 What this adds over CC's `where`, members and the GRL twin

| Need | CC `where` and members (built) | GRL twin | This page |
|---|---|---|---|
| which nodes a quantified claim covers | the nodes that carry the key; the others are silently outside (U1) | `model.attr_paths` drops non-integers silently (U4, U5) | the implementers of an interface, declared; DECL010 and DECL013 close both directions |
| the condition | one comparison, one key, the two variables | any GRL condition | any total expression: `and`, `or`, `not`, constants, several keys, reflection, `fn` calls |
| a one-variable family (`never A uses fs.write`), a fixed end (`never A depends on lithos.io`) | no | a GRL rule can, but GRL rules are pack checks, not model facts | `never A: I uses ATOM`, `never A: I depends on REF`; members `C[X]` |
| value types | per claim: MDL009 `where-not-number`, `where-list-value` | text | declared once per key, checked at load (DECL003, DECL004) |
| the author's own invariants | outside the model (lithos's Python lints) | pack-level rules | `fail` rules in the model (EVAL003) |
| named, reusable conditions | no | `def` | `fn`, with typed parameters checked at definition (D11) |
| typos and missing attrs | silent (U1, U6) | silent | DECL002, DECL010 |

**What is not new.** The lowering target, the member machinery, the equivalence with hand-written twins (CC 4.3, Q1 to Q6), the fold of member findings (CC 4.5), member `accept` keys (CC 4.4) and review of member removal (CC Q6) are unchanged. A quantified claim of this page still lowers to ordinary member claims. The one new member shape is `C[X]`, for one variable. Members still depend only on attrs, interface membership and names, never on flows, so CC's stability theorem still holds: adding or removing a flow never adds or removes a member.

## 3. Q2: declared attr types

### 3.1 The design

```
declare attr delay: [s];                      // std pack: any node, flow or step may set it
declare attr owner_task: str;                 // a key any entity may carry

interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
  attr task: str;
  optional attr ships: str;
  optional attr ic: list<str>;
}
```

- **Where a key is declared.** Once in the whole loaded model (packs included): either top-level, or as a member of exactly one interface (D13). A second declaration of the key is DECL014, even with the same type. So `attr stage of X` has one meaning everywhere. This mirrors Rust's coherence goal, where "a trait cannot be implemented multiple times" (E0119).
- **Presence is not type.** A top-level declaration says what the value must be *if* an entity sets the key; it never says that the key is present. Presence is guaranteed only by an interface member. Reading a top-level key, or an `optional` member, therefore needs a `has attr K of n` guard in the same condition, or DECL017. This is CUE's required/optional split (`foo!`, `foo?`) made static. A reader of `expect attr layer: int;` in the forward poll took it to mean "every node must have `layer`" (2 of 3, CP 2.2). That is exactly the confusion this rule prevents, and the reason `expect` lost.
- **When values are checked.** At load, after names resolve and before any claim, `fn` or `fail` is evaluated (section 7.1). An error is reported at the value, as written in the source, with the declaration as the second location (R3).
- **Required, not gradual (D4).** Python's hints are optional and unenforced: the glossary says type hints "are not enforced by Python", and mypy's `--strict` or pyright's `strict` exist to opt into more. grimble has no legacy untyped code to be gradual about. Its own principle is "every name is checked" (GRL 1.2), and U6 shows what gradual costs. The migration is one declaration line per key (lithos: 12 keys), which `grimble explain attrs suggest` prints from the values it sees. It prints them as a suggestion to paste; nothing is inferred into the model.

### 3.2 The types

| Type | Accepts | Refuses, with |
|---|---|---|
| `bool` | `true`, `false` | anything else: DECL003 |
| `int` | a whole number | `"3"` (DECL003: "write the number without quotes"), `3.5` (DECL003) |
| `number` | an exact decimal (`0.25`), kept as an exact rational like the unit table (`units.rs` `Rational`) | a string |
| `str` | a quoted string | a bare identifier `web` (DECL003: "quote it, or declare a reference type"). This closes U3 |
| `date` | a date lexeme | a duration (UNIT006, unchanged) |
| `flag` | the marker form `attr idempotency_key;` with no value | a value (DECL003). A non-flag key written without a value is DECL003 too, which closes U2 |
| `[s]`, `[B]`, `[req/s]` | a quantity whose dimension and kind equal the bracketed unit's; the unit fixes no scale (`[s]` and `[ms]` are one type) | a wrong dimension: UNIT002, with the declaration added as the second location |
| `list<T>` | a bracketed list whose every element is a `T` | an element of the wrong type: DECL003, naming the element's index |
| `node`, `contract`, `flow`, `claim` | a name that resolves to one | an unknown name: MDL006, unchanged |
| an interface name `I` | a node that implements `I` | a node that does not: DECL013 |
| `"a" \| "b"` | one of the listed strings | any other: DECL004, listing the allowed values |
| `... in LO..=HI` | a value in the closed range; `LO..HI` is half-open and legal only on `int`; `..=HI` and `LO..` are one-sided; each quantity end carries its unit | DECL004 with the range and the value |

- **Generic types.** `list<T>` and `key<T>` are the only ones, and both are built in. There are no user-defined types, aliases or type parameters (D1). `map` is refused: an attr is already one entry of the entity's map, so a map-valued attr would be a second way to say the same thing. Pkl's `typealias` and Nickel's record contracts show where the next step leads. It is left open (section 13) until a model needs it.
- **Units.** A quantity type is written with the same bracket form a quantity literal already uses (`3[KiB/(req*s)]`, UNIT005). The unit table decides dimension and kind (UL 1.4). So `declare attr delay: [s];` accepts `5ms` and `2min`, and refuses `5MiB` (UNIT002, M3) and `2026-12-31` (UNIT006, an instant, not a duration).
- **Inference.** The values of a model are never used to infer a declaration. Inside an expression the types are checked, not inferred: every `fn` declares its parameter and result types, so its body is checked once, against its signature, before any call (D1; Swift's "separately type checked" and Carbon's definition checking, section 5). Literal types are read off the literal.

### 3.3 Interpreted and inert attrs

The owner's phrase "interpreted attrs" names a real split. Some keys are **interpreted**: something reads them. The std checker reads `attr delay` for `bound latency` (grmb-items 4.4), a `where` claim reads `layer`, and a `fn` reads whatever it names. The other keys are **inert** data, for example lithos's `attr task`. Under D4 both kinds are declared, and the rule for who declares is:

- The one who interprets a key declares it. The std pack declares the keys the std checker reads, a model declares its own keys, and a pack declares the keys its rules read.
- A key's declaration is found by `grimble explain attrs`, which lists every key with its declared type, its declaring place, the interface it belongs to and the entities that set it.

## 4. Q4: interfaces

### 4.1 The design

```
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
  attr task: str;
  optional attr ships: str;
}
interface regolith_crate : crate_node {}        // an interface with no members of its own marks a group

namespace regolith {
  node carry : trusted {
    implements crate_node;
    implements regolith_crate;
    owns "crates/regolith/regolith-carry/**";
    attr crate = "regolith-carry";
    attr layer = 3;
    attr task = "T05";
  }
}

claim crate_fence { never A: crate_node depends on B: crate_node where attr layer of A <= attr layer of B; }
```

Each rule below fails loudly. None of them has a default, and no node is silently skipped.

| Rule | Violation |
|---|---|
| I1 a node that writes `implements I;` sets every non-optional member of `I`, with a value of the declared type | DECL010, listing every missing member, not only the first (Go's "missing method" names one; the trait research recommends listing all, CP 6.4) |
| I2 a key declared in `I` is set only by nodes that implement `I` | DECL013. This is what turns "I forgot `implements`" from a silent domain loss into an error, the strongest argument against D5's option B |
| I3 `implements I;` appears at most once per node; `I` resolves to an interface | DECL018 for a duplicate; MDL006 for an unknown name |
| I4 a node that implements `I` also writes `implements J;` for every super `J` of `I` | DECL016 (D8) |
| I5 a key has one declaration (section 3.1); two interfaces cannot both declare `layer` | DECL014; a shared key belongs to a common super interface |
| I6 interface supers form no cycle | DECL007 (the same rule as `fn` cycles) |
| I7 `implements` is written only by the model that owns the node, in the node or in an `extend node` of the same model; a pack declares interfaces but never makes a node implement one | MDL031-style scoping error (DECL019) |

**Coherence.** Rust needs an orphan rule because separately compiled crates add impls. A grimble model is loaded whole, and I7 keeps a pack from adopting a user's nodes. What remains of coherence is I3 (one impl per pair) and I5 (one declaration per key): no two declarations can disagree, and no resolution order exists to reason about.

**Interface-conditional claims.** "For every node implementing `T`" is a quantified claim whose variable is bound to `T`. Claims are not written inside interfaces, because that would be a second spelling of `never A: T ...`. An interface holds attrs only (D6). A "required flow" is a claim too: positive quantified claims are open question 1.

**Associated values versus attrs.** Rust's associated consts (`const LAYER: u32;`) are what attrs already are: one value per implementer, named by the interface. There is nothing to add.

**Relation to `owns`, groups and `kind`:**

- `owns`, `surface`, `may`, trust and `clearance` are untouched (D3). An interface cannot supply or compute them, so `implements` never grants anything.
- A group node, such as lithos's single `quartzite` node for nine member crates, implements `crate_node` like any other node.
- `kind` stays the closed core vocabulary that rules interpret. A pack kind "with typed attrs" (grmb-items 4, the kind row) becomes a pack interface.

### 4.2 Why explicit

The research table (CP 6.4) shows three families:

- **Nominal impls, with the missing member a definition-site error.** Rust E0046 "not all trait items implemented, missing: `foo`", Swift "type 'Adopter' does not conform to protocol 'Protocol1'", Java, C# CS0535, and TypeScript with `implements` ("Property 'ping' is missing in type 'Ball' but required in type 'Pingable'").
- **Structural satisfaction, with errors only at a use.** Go's FAQ: a type "automatically satisfies any interface that specifies a subset of its methods"; users add `var _ I = (*T)(nil)` to get a declaration-site check back. Zig's `anytype` draws complaints that errors land "possible deep down the hierarchy" (issue 1268, closed "not planned"). C++20 concepts work the same way, and Stroustrup argued for "automatic match in almost all cases" (Overload 92).
- **Warn-only.** GHC's `-Wmissing-methods` and `-Wmissing-fields` are warnings, and "the missing fields are initialised with bottoms".

Scala 3 replaced implicits because they were easily overused and misused (Scala 3 reference; Odersky: they force "the programmer to think in terms of mechanism instead of intent").

The owner's principle picks the first family. Stroustrup's argument is about retrofitting concepts onto existing third-party types, and a grimble model has no third-party nodes, so the argument does not apply here. What structural matching would buy grimble is one saved line per node. What it costs is U1, silent non-membership. Section 9, D5, argues both sides.

## 5. Q3: how modern languages report errors from generic and compile-time code

All messages below are verbatim from the fetched pages of CP 6.5, except where the source was a docs comment rather than compiler output, which is noted.

| Language | The mechanism | A real message |
|---|---|---|
| C++ before concepts | the template body is checked at instantiation, and the failure is reported inside the library (P0800R0, Di Bella) | `no match for 'operator-' (operand types are 'std::_List_iterator<int>' and 'std::_List_iterator<int>')` |
| C++20 concepts | constraints are checked at the call, "early in the template instantiation process, which leads to easy to follow error messages" (cppreference); GCC `-ftemplate-backtrace-limit` default 10, `-fconcepts-diagnostics-depth` default 1 | Clang: `constraints not satisfied for alias template 'A' [with T = int]` / `because 'sizeof(int) == 1' (4 == 1) evaluated to false` |
| Rust | bodies are checked once against bounds ("Rust only looks at the signature of the called function", E0277); `#[diagnostic::on_unimplemented]` (RFC 3368, stable 1.78.0) lets a library author word it; post-monomorphization const errors carry a chain | `error[E0277]: the trait bound `i32: Foo` is not satisfied` ... `note: required by a bound in `some_func``; and `note: the above error was encountered while instantiating `fn assert_zst::<u32>`` |
| Swift | "separately type checked, so there is no such thing as an instantiation-time error" (Doug Gregor) | `error: global function 'getCost(value:)' requires that 'Int' conform to 'Quantifiable'` |
| Go | "generic code can only use operations that its type arguments are known to implement" (Taylor, Griesemer); the authors rejected C++-style checking because such errors "can be lengthy, as there may be several layers of generic function calls"; later fixes used the spec's word "satisfies" (issue 57564), a have/want pair (issue 41125), and stopped printing internal names like `T₈` (issue 46442) | `does not satisfy Iterator[T]: wrong method signature` / `found func (*mapIt[T, U, I]).Next() (U, bool)` / `want  func (Iterator[T any]).Next() (string, bool)` |
| Zig | comptime duck typing; an error carries the comptime call stack, with repeats folded and a count of hidden references | `error: overflow of integer type 'u32' with value '-1'` / `note: called at comptime here (7 times)`; `2 reference(s) hidden; use '-freference-trace=6' to see all references`; `note: parameter declared comptime here` |
| D, Nim | the instantiation chain, with the failure at one end | D: `Error: template instance `fail278.F!()` error instantiating` / `instantiated from here: `Bar!(Foo)``; Nim: `template/generic instantiation of `peg` from here` |
| GHC | typed holes with ranked fits (`-fmax-valid-hole-fits` 6); stable codes `GHC-xxxxx` since 9.6 with an index; `TypeError` for library wording | `Found hole `_' with type: a` ... `Valid hole fits include x :: a` |
| Elm (Evan Czaplicki, "Compiler Errors for Humans", 2015) | "The error shows the code exactly as you wrote it"; "Every message has a useful hint"; no cascading errors (0.16); the specific messages cost "no noticeable performance cost. I just added an extra bit of info to each type constraint" | (the post's samples are images; none quoted) |
| TypeScript | an elaboration chain where each line "answers a 'why?' question about the line above it"; flattened in 3.7 because people "read error messages by reading the first and then last line"; an instantiation limit of 5,000,000 (PR 32079) | `Type '{ m: string[]; }' is not assignable to type '{ m: number[]; }'.` / `Types of property 'm' are incompatible.` |
| Lean 4 | fixed slots: term, its type, the expected type | `type mismatch` ... `has type` ... `but is expected to have type` |
| Pkl | the constraint, the value, then a caret | `Type constraint isBetween(0, 65535) violated.` / `Value: -1` |
| Clang "Expressive Diagnostics" | the exact column, the user's own spelling with `aka`, fix-it hints, a template type diff (`[float != double]`) | `no known conversion from 'vector<map<[...], float>>' to 'vector<map<[...], double>>'` |

The rustc-dev-guide's diagnostic rules are quoted for two of grimble's:

- "The error or warning portion should *not* suggest how to fix the problem, only the 'help' sub-diagnostic should." Grimble's `fix` line is the help line.
- "Suggestions should not be a question"; avoid "did you mean". This is why M17 says `closest`, not "did you mean".

Research on messages points the same way, though with little numerical evidence:

- Becker et al. (ITiCSE 2019 working group) found that messages "present substantial difficulty ... particularly for novices".
- Marceau, Fisler and Krishnamurthi (Onward! 2011) found that messages "significantly fail to convey information accurately to students".
- Barik et al. 2018 (reported secondhand, *unverified*) found that developers prefer a message that argues its case and offers a resolution.

**What works, in one list:**

1. Check a generic body once, against its declared signature, before any use (Swift, Rust, Go, Carbon).
2. Report a use against the signature, at the use, and name the declaration (Rust's "required by a bound in", Zig's "parameter declared comptime here").
3. Name the failed requirement with the concrete values (Clang's `(4 == 1) evaluated to false`); never print an internal (C++'s `operator-`, Go's `T₈`).
4. When a failure only shows during evaluation, print a chain, bounded, with repeats folded and a count of what is hidden (Zig, Rust, GCC's limit of 10).
5. Keep what from how: a fix line separate from the statement of the problem (rustc-dev-guide).
6. Give every message a stable code with an explanation page (Rust `--explain`, GHC's index), and keep a catalog of messages as regression tests (Elm's error-message-catalog, Roc issue 4314).
7. Suppress cascades (Elm 0.16).

## 6. Grimble's error rules, format and samples

### 6.1 The rules

| # | Rule |
|---|---|
| R1 | **A stable code.** Every load-time error has a code of DECL (static, against declarations, before evaluation) or EVAL (during evaluation), or reuses an existing code when the meaning is the same (UNIT002 for a wrong dimension, MDL006 for an unknown reference). Every code has a `frob explain CODE` page with a failing and a fixed example, generated from the rule declaration like every other rule page |
| R2 | **The user's site first.** The headline location is where the user wrote the thing that is wrong: the value, the call or the claim. The declaration is the second location (`wants ... declared at`) |
| R3 | **Definition checking.** A `fn` body is type-checked once, against its signature, when the model loads, whether or not anything calls it. A call is checked against the signature only. So a wrong argument is reported at the call, against the declared parameter (M13), and never inside the body. This is the rule that removes "template errors from hell": a DECL error never shows a frame from another person's `fn` |
| R4 | **Bounded chains.** An EVAL error that happens inside a `fn` shows at most 3 frames by default: the user's call site, the `fn` where it failed, and the frames between, folded as "(N frames; --verbose shows all)". Repeated frames fold with a count |
| R5 | **Concrete values.** The values that caused the failure are printed with their source lines (`values`, `got`, `where`): the offending attr, the bound quantifier witness, the arithmetic |
| R6 | **One root cause.** A DECL or EVAL error blocks only the items that depend on the broken one (D18). Each blocked claim is listed once, under the error, as `blocks claim crate_fence (not checked)`; it is never reported as an error of its own and never passes |
| R7 | **Against the signature, not the body.** A violated parameter type, `key<T>` bound or interface bound is reported against the declared signature (M11, M13). A contract a `fn` body breaks is DECL at the body, found before evaluation |
| R8 | **Budget errors name the construct and the arithmetic.** EVAL001 names the `fn` or claim, the quantifiers and their sizes, the cost per call, the total, what one step is, one rewrite, and the knob with its current value (Nim's style, improved by the poll, M4) |
| R9 | **One fix per answer.** When the fix depends on a fact only the author knows, the message says which fact decides it and gives one fix for each answer ("if repo_support is a crate ... / if it is not ..."). This came from the poll: M14 and M18 rose when split this way |
| R10 | **The user's words.** The message quotes the source as written, uses the language's words ("declared type", "implements", "interface"), and never prints an internal form (a lowered member list, an AST, an evaluator state). "Type hint" is never printed (D15) |
| R11 | **A golden corpus.** Every DECL and EVAL code has at least one golden test of its full text output. The 19 samples of 6.4 are the seed corpus. A change to a message's wording re-runs the newcomer poll of CP 5 on that message before it lands. A message whose mean score is under 4.5 does not land, unless the confusion the readers report is a fact only the model's author can know (R9), and the poll record says so (M18 is the one such case today) |

The codes this page reserves (allocated by CT0 in `grimble-model/src/load_time/codes.rs`, which a test keeps equal to this table; DECL and EVAL are free families, while TYPE belongs to crunk. A rule struct and its `explain` page are declared by the slice whose check first raises the code):

| Code | Slug | Meaning |
|---|---|---|
| DECL001 | `name-unknown` | a call or name that resolves to nothing declared (including every builtin that does not exist) |
| DECL002 | `attr-undeclared` | an attr key with no declaration; `closest` names the nearest declared key |
| DECL003 | `attr-type` | a value that is not of its key's declared type |
| DECL004 | `attr-constraint` | a value outside its declared range or string set |
| DECL005 | `fn-arity` | a call with the wrong number of arguments |
| DECL006 | `expr-type` | an expression of the wrong type where a type is required: a `where` that is not a bool, `<` on an unordered type, a claim with no proposition |
| DECL007 | `cycle` | `fn`s that call each other, or interfaces that extend each other |
| DECL008 | `not-hermetic` | a word that would read the clock, files, the network, the environment or randomness |
| DECL009 | `bound-unsatisfied` | an argument that does not meet its parameter's declared type or `key<T>` bound |
| DECL010 | `member-missing` | a node that implements an interface and lacks some of its members (all are listed) |
| DECL011 | `name-ambiguous` | a short name that resolves to two entities |
| DECL012 | `name-shadows` | a parameter or variable with the name of a node |
| DECL013 | `attr-outside-interface` | a node that sets a key an interface declares without implementing that interface |
| DECL014 | `attr-declared-twice` | a second declaration of a key, or of an interface name |
| DECL015 | `variable-unbound` | a quantified claim variable not bound to an interface |
| DECL016 | `super-unlisted` | a node that implements an interface but not one of its supers |
| DECL017 | `optional-unguarded` | a read of an optional or top-level key with no `has` guard |
| DECL018 | `implements-twice` | a second `implements I;` on one node |
| DECL019 | `implements-foreign` | `implements` written outside the model that owns the node (for example by a pack) |
| DECL020 | `computed-permission` | an expression in a permission position (D3) |
| EVAL001 | `budget` | evaluation needed more than `[grimble] eval_steps` steps |
| EVAL002 | `arithmetic` | a division by zero or an overflow, with the values |
| EVAL003 | `fail` | an author's `fail` rule whose condition holds |

### 6.2 Do's and don'ts taken from the survey

| Taken | From |
|---|---|
| check definitions against signatures, report calls against signatures | Swift, Rust, Go, Carbon, C++20 |
| print a `because`/`why` line with the rule the error protects | Rust notes, Elm hints |
| show the arithmetic that failed (`32 x 32 x 32 = 32,768 calls`) | Clang's evaluated-values note |
| fold repeats, count the hidden frames, give the flag | Zig, GCC |
| a have/want pair (`wants`, `got`) | Go 1.18+ |
| a `closest` line instead of "did you mean" | rustc-dev-guide |
| an author-written message marked as the author's | Rust `on_unimplemented`, GHC `TypeError` (and the poll, M8) |

| Refused | Why |
|---|---|
| printing the lowered members, the expanded model or evaluator state | C++'s `_List_iterator` and Go's `T₈` leak internals (R10) |
| reporting inside a `fn` body for a bad argument | the C++ and Zig failure mode (R3) |
| a chain longer than 3 frames by default | TypeScript's deep elaboration; people "read the first and then last line" |
| warnings for these errors | GHC's warn-only missing methods become runtime bottoms; here every one is an error (the warnings-to-errors burn-down already says so) |

### 6.3 The format

This is the house format of grimble findings (the CC 4.5 fold blocks, `crates/gob-product/src/claim_fold.rs`). One headline is `CODE severity file:line:col: statement`, followed by labelled lines with the label padded to 8 columns:

| Label | Holds |
|---|---|
| `here` | the source line as written, with a caret under the offending span |
| `wants` / `got` | the declared requirement and its location; the actual value |
| `missing` / `has` | for an interface: what is absent and what is present |
| `where`, `values` | the concrete bindings and values (R5) |
| `in`, `via` | the evaluation chain, at most 3 frames (R4) |
| `cost`, `step` | the arithmetic of a budget error (R8) |
| `why` | the rule the error protects, one sentence |
| `closest` | the nearest declared name |
| `fix`, `or` | one edit per line; the first is the recommended one (R9) |
| `blocks` | the items not checked because of this error (R6) |
| `see` | `frob explain CODE` |

`--json` carries the same fields as keys, plus `code`, `file`, `line`, `column` and `anchor`, as every finding does today.

### 6.4 Nineteen samples, as revised after the polls

The E1 score is from 5 readers, and E2 from 3 new readers after a revision (CP 5). Every sample's code is the allocated one (CT0).

**M1. Wrong type** (DECL003). E1 5.0.

```
DECL003 error design/model.grmb:118:18: attr `layer` of node `lithos.io` is a string, but its declared type is int
  here    attr layer = "3";
                       ^^^
  wants   int in 0..=8, declared at design/model.grmb:12:3 (interface crate_node)
  got     "3" (a string)
  fix     attr layer = 3;
  see     frob explain DECL003
```

**M2. A node claims an interface it does not fulfil** (DECL010). E1 5.0.

```
DECL010 error design/model.grmb:198:3: node `regolith.hash` implements crate_node but is missing 2 of its 5 attrs
  here    implements crate_node;
  missing attr crate: str; attr layer: int in 0..=8   (interface crate_node, design/model.grmb:11)
  has     attr task, attr ships, attr ic
  note    nothing is assumed for a missing attr: it is never read as 0, "" or skipped
  fix     add to regolith.hash:  attr crate = "...";  attr layer = N;
  blocks  claim crate_fence (not checked for regolith.hash)
  see     frob explain DECL010
```

**M3. Unit mismatch** (UNIT002, reused, with the declaration added). E1 5.0.

```
UNIT002 error design/flows.grmb:44:16: attr `delay` of flow `cli_on_io` is a data size, but its declared type is a duration
  here    attr delay = 5MiB;
                       ^^^^
  wants   a duration, declared by the std pack: `declare attr delay: [s];`
  got     5MiB, a quantity of data (dimension B), not of time (dimension s)
  fix     write a time, e.g. `attr delay = 5ms;`
  see     frob explain UNIT002
```

**M4. Budget exhausted** (EVAL001). E1 4.2, E2 **5.0**.

```
EVAL001 error design/rules.grmb:30:5: fn `deep_gap` needs more than the 1,000,000 load-time steps allowed
  here    count(c: crate_node where some d: crate_node where some e: crate_node where gap(c, d, e))
  cost    3 nested quantifiers over crate_node (32 nodes each) call fn gap 32 x 32 x 32 = 32,768 times; one call of gap costs 41 steps, so about 1,343,000 steps
  step    one step is one attr read, one operator or one call
  via     design/model.grmb:2101:9: claim crate_fence calls deep_gap(A)
  fix     quantify over the pair you compare (c, d) and compute the third part once: 32 x 32 = 1,024 calls
  or      if the cost is intended, raise `[grimble] eval_steps` in frob.toml (now 1000000)
  see     frob explain EVAL001
```

**M5. Ambiguous name** (DECL011). E1 5.0.

```
DECL011 error design/rules.grmb:8:51: `io` names two nodes: `lithos.io` and `toolchain.io`
  here    fail "io is too high" when attr layer of io > 2;
                                                   ^^
  fix     write the full name: `lithos.io` or `toolchain.io`
  see     frob explain DECL011
```

**M6. Cycle** (DECL007). E1 4.0, E2 **5.0**.

```
DECL007 error design/rules.grmb:14:1: fn `is_core` and fn `is_leaf` call each other; a load-time fn may not call itself, directly or through others
  here    fn is_core(n: crate_node) -> bool = attr layer of n <= 2 or is_leaf(n);
                                                                    ^^^^^^^^^^
  and     fn is_leaf(n: crate_node) -> bool = attr layer of n = 0 and not is_core(n);   (rules.grmb:15:1)
                                                                          ^^^^^^^^^^
  why     a fn that calls itself could run forever, and every load-time fn must finish
  fix     remove one of the two marked calls: write the needed condition out in full instead of calling back
  see     frob explain DECL007
```

**M7. Nondeterministic call** (DECL008). E1 4.2, E2 **5.0**.

```
DECL008 error design/rules.grmb:20:41: `today()` reads the clock; load-time code may not read the clock, files, the network or the environment
  here    fail "release is late" when today() > attr due of lithos.cli;
                                      ^^^^^^^
  why     a model must give the same result on every machine and every day, so its results can be cached
  fix     there is no "today" at load time: delete this rule. To make something lapse on a date, write the date in the model
          as `until=2027-03-01` on an `accept` (a dated exception); frob itself reports an `accept` whose date has passed
  see     frob explain DECL008
```

**M8. The author's own error** (EVAL003). E1 4.8, E2 **5.0**. After E2 the headline quotes the author's message and names its rule, because one reader noted that the old headline "reads like grimble's". That last change was not re-polled.

```
EVAL003 error design/rules.grmb:22:1: fail rule says: "regolith crates must sit below layer 5: regolith.solve has layer 6"
  here    fail "regolith crates must sit below layer 5: {n} has layer {attr layer of n}" when some n: regolith_crate where attr layer of n >= 5;
  where   n = regolith.solve (design/model.grmb:912: attr layer = 6;)
  note    the quoted message is the model author's own (a `fail` rule), not grimble's
  fix     lower the layer of regolith.solve (model.grmb:912), or, if the limit of 5 is wrong, edit the `fail` rule (rules.grmb:22)
  see     frob explain EVAL003
```

**M9. Constraint not satisfied** (DECL004). E1 5.0.

```
DECL004 error design/model.grmb:305:18: attr `layer` of node `cuprite.cuprite` is 9, outside its declared range 0..=8
  here    attr layer = 9;
                       ^
  wants   int in 0..=8 (interface crate_node, design/model.grmb:12:3)
  got     9
  fix     use a value from 0 to 8, or widen the range at design/model.grmb:12:3
  see     frob explain DECL004
```

**M10. Shadowing** (DECL012). E1 5.0.

```
DECL012 error design/rules.grmb:9:8: parameter `io` has the same name as node `lithos.io`, so `attr layer of io` is ambiguous
  here    fn low(io: crate_node) -> bool = attr layer of io <= 1;
                 ^^
  fix     rename the parameter: `fn low(n: crate_node) -> bool = attr layer of n <= 1;`
  see     frob explain DECL012
```

**M11. Wrong arity** (DECL005, against the signature). E1 5.0.

```
DECL005 error design/model.grmb:2101:72: fn `below` takes 3 arguments, but 2 were given
  here    claim crate_fence { never A: crate_node depends on B: crate_node where below(A, B); }
                                                                                 ^^^^^^^^^^^
  wants   below(a: crate_node, b: crate_node, k: key<int>)   (design/rules.grmb:5:1)
  missing k: the name of an int attr, e.g. `layer`
  fix     below(A, B, layer)
  see     frob explain DECL005
```

**M12. Result is not a claim** (DECL006). E1 4.6, E2 4.7.

```
DECL006 error design/model.grmb:40:1: claim `kernel_net` has no proposition: fn `kernel` returns a bool, and a claim must state something the checker verifies against the code
  here    claim kernel_net = kernel(lithos.io);
  why     a proposition is a sentence such as `never A uses net` or `A depends on B`; a fn can only choose which nodes it is about
  fix     claim kernel_net { never A: crate_node uses net where kernel(A); }
  see     frob explain DECL006
```

**M13. Bound not satisfied** (DECL009, against the signature, with no frame from the body). E1 5.0.

```
DECL009 error design/model.grmb:2101:84: argument 3 of `below` must name an int attr, but `crate` is declared str
  here    ... where below(A, B, crate); }
                                ^^^^^
  wants   k: key<int>   (fn below, design/rules.grmb:5:30)
  got     crate, declared `attr crate: str;` (interface crate_node, design/model.grmb:13:3)
  fix     pass an int attr of crate_node, such as `layer`
  see     frob explain DECL009
```

**M14. An interface key on a non-implementer** (DECL013). E1 4.6, E2 **5.0**.

```
DECL013 error design/model.grmb:2400:5: node `sim.repo_support` sets `attr layer`, but only nodes that implement crate_node may
  here    attr layer = 0;
  why     attr layer is declared in interface crate_node (design/model.grmb:12:3); a node outside it would silently fall outside every claim over crate_node
  fix     if repo_support is a crate: add `implements crate_node;` and also set attr crate and attr task (the rest of crate_node)
  or      if it is not a crate: delete `attr layer = 0;`
  see     frob explain DECL013
```

**M15. Conflicting declarations** (DECL014). E1 4.8.

```
DECL014 error design/toolchain.grmb:30:3: attr `stage` is declared twice with different types: int in interface pipeline_stage, str in interface build_step
  here    attr stage: str;
  first   design/toolchain.grmb:12:3: attr stage: int;   (interface pipeline_stage)
  why     one key has one declared type in the whole model, so `attr stage of X` always means the same thing
  fix     rename one key (e.g. `build_stage`), or move the key to one interface that both extend
  see     frob explain DECL014
```

**M16. A claim variable not bound to an interface** (DECL015, the migration error for CC's built form). E1 5.0.

```
DECL015 error design/model.grmb:2101:27: `A` can be any node, but `attr layer` exists only on nodes that implement crate_node
  here    claim crate_fence { never A depends on B where attr layer of A <= attr layer of B; }
  why     without an interface, nodes with no layer would silently drop out of the claim
  fix     claim crate_fence { never A: crate_node depends on B: crate_node where attr layer of A <= attr layer of B; }
  see     frob explain DECL015
```

**M17. Undeclared key, a typo** (DECL002). E1 5.0. The line `hint did you mean` was changed to `closest` after the survey (rustc-dev-guide). The change is in wording only and was not re-polled.

```
DECL002 error design/model.grmb:118:10: attr `lyaer` is not declared
  here    attr lyaer = 3;
               ^^^^^
  closest `layer` (declared in interface crate_node)
  fix     attr layer = 3;   or, for a new key, declare it: `declare attr lyaer: int;`
  see     frob explain DECL002
```

**M18. A failure deep in a call chain** (EVAL002). E1 4.0, E2 4.3. What still confused the readers is inherent: whether a count of 0 is real is a fact of the model that only the author knows (R9).

```
EVAL002 error design/model.grmb:2110:50: claim `tested_core`: fn `ratio` divides by zero for A = regolith.hash
  here    claim tested_core { never A: crate_node uses net where well_tested(A); }
  values  attr tests of regolith.hash = 12, attr units of regolith.hash = 0   (design/model.grmb:203)
  in      fn ratio, design/rules.grmb:7:45: attr tests of n / attr units of n
  via     fn well_tested, design/rules.grmb:9:30   (1 frame; --verbose shows all)
  fix     if units can never be 0, declare it so: `attr units: int in 1..;` (1 or more, no upper limit); then the 0 at model.grmb:203 is reported where it is written
  or      if 0 is a real value, guard the division in ratio: `attr units of n > 0 and attr tests of n / attr units of n >= 2`
  see     frob explain EVAL002
```

**M19. A super interface not listed** (DECL016). E1 5.0.

```
DECL016 error design/model.grmb:201:3: node `regolith.hash` implements regolith_crate, which extends crate_node, but does not say `implements crate_node;`
  here    implements regolith_crate;
  why     every interface a node implements is written on the node, so searching for `implements crate_node` finds all of them
  fix     add `implements crate_node;` to regolith.hash
  see     frob explain DECL016
```

**Score summary:**

- Round E1 (19 messages): every reader named the right cause for every message (95 of 95), and the mean clarity was 4.81.
- Revised (7 messages, 3 new readers): M4, M6, M7, M8 and M14 reached 5.0, M12 reached 4.7 and M18 reached 4.3.
- The poll put the weakest point in one place: a fix line that is vague, or that needs a fact the message does not give. R8 and R9 come from that.

## 7. Semantics

### 7.1 Phases

| Phase | Does | Errors it can raise |
|---|---|---|
| P1 parse | as today; the new items and clauses | MDL000 near misses (10.3), syntax |
| P2 resolve | names of nodes, interfaces, keys, `fn`s, parameters | MDL006, DECL001, DECL011, DECL012 |
| P3 declare | declarations, interface conformance and supers, every value against its declared type, every `fn` body against its signature, every call and `where` against the signatures | DECL002 to DECL019, UNIT002, UNIT006 |
| P4 evaluate | constraints that need evaluation, `where` predicates (the member sets), `fail` rules; in sorted order of full names; under the budget | EVAL001 to EVAL003 |
| P5 check | the existing pipeline (bind, claims, members, evidence) on the evaluated model | the existing rules |

P3 never evaluates anything, so every DECL error is found without running a `fn`. P4 only evaluates what P3 accepted, so an EVAL error is always about values (a division by zero, a budget, a `fail`), never about shape.

### 7.2 Determinism and hermeticity

- **No non-determinism exists to control.** The only inputs are the loaded model text, the packs pinned by digest and the evaluator version. There is no builtin that reads anything else (2.4), and DECL008 refuses the words people try.
- **Iteration order is defined.** A quantifier walks implementers in sorted full-name order, and `count` is order-free. A `fail` message that names a witness names the first in that order, so the message is stable under file reordering. CT8 tests this by shuffling file order.
- **Numbers are exact.** `number` and quantities are exact rationals, as in the unit table. An overflow is EVAL002 `overflow`, never a wrapped or rounded value (UL rank 2, UNIT004's rule).

### 7.3 The budget

- **The definition.** One step is one attr read, one operator application, one `fn` call, or one quantifier binding visited. It is defined on the source language, not on the evaluator's instructions, so the count is a property of the model and stable across evaluator refactors. This answers option B's best point for D12.
- **The default.** 1,000,000 steps per model load (Clang's `-fconstexpr-steps` is 1,048,576). The knob is `[grimble] eval_steps` in `frob.toml`.
- **Running out.** EVAL001, which is an error and never Unresolved. A model that cannot be evaluated has no verdicts to be unsure about, and its claims are reported as blocked (R6).
- **Reading the counts.** `grimble explain eval` prints the steps each `fn`, claim and `fail` rule used, so the budget is never a guess.

### 7.4 Caching

P3 and P4 are a pure function of (the digests of the loaded `.grmb` files, the digests of the packs, the evaluator version). Their result, the evaluated model with its member sets, is cached by that key in `gob-cache`, in the same way other digest-keyed verdicts are cached (recent commit: "cache the HIST001-004 verdicts by digest and anchor"). Dhall does the same for imports: it must cache an import protected by a hash, and the hash is over the normal form, so a comment does not change it. Whether grimble's key should be over a normal form rather than the text is an optimisation left to CT8.

### 7.5 What a blocked item looks like

D18 and R6: an item that depends on a broken one is reported once, as a line under the error (`blocks claim crate_fence (not checked for regolith.hash)`). In `--json` it is a finding with `status: "blocked"` and `blocked_by: "DECL010@design/model.grmb:198:3"`. The model's overall status is error. A blocked claim is never counted as passing and never counted as a separate failure. DECL and EVAL errors cannot be parked by an `accept`: a model that does not load has nothing to accept. This is the rule parse errors already follow.

## 8. Worked example: lithos

These are the changes on top of CC's rewrite (761 lines). All the lithos facts come from lithos's `design/model.grmb`, `design/toolchain.grmb` and its spec 14.2.

```
/// The crate records of 14.2.2.
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;              // 14.2.1: the longest-path rank
  attr task: str;
  optional attr ships: str;             // 29 of 32 crate nodes
  optional attr ic: list<str>;          // 27 of 32
}
interface regolith_crate : crate_node {}
interface product_crate : crate_node {}  // the product groups of 14.2.2 (which groups: lithos's data, not settled here)
interface sim_crate : crate_node {}      // lithos-sim and feldspar-*
interface kernel_crate : crate_node {}   // R-c: crates whose src may not write files

namespace regolith {
  node carry : trusted {
    implements crate_node;
    implements regolith_crate;
    implements kernel_crate;
    clearance Internal;
    owns "crates/regolith/regolith-carry/**";
    surface attr(vis = "pub");
    attr crate = "regolith-carry";
    attr layer = 3;
    attr ships = "0.1";
    attr task = "T05";
  }
  ...
}

/// R-a: a crate never depends on a crate of the same or a higher layer.
claim crate_fence { never A: crate_node depends on B: crate_node where attr layer of A <= attr layer of B; }
/// R-b: no product crate depends on another product's crates.
claim products_apart { never A: product_crate depends on B: product_crate where namespace of A != namespace of B; }
/// R-d: regolith crates never depend on a product crate, on lithos-io or on magnetite.
claim regolith_below_products { never A: regolith_crate depends on B: product_crate; }
claim regolith_below_io { never A: regolith_crate depends on B: crate_node where B = lithos.io or B = lithos.magnetite; }
/// R-e: lithos-sim and feldspar-* never link a compiler or the CLI.
claim sim_no_compiler { never A: sim_crate depends on B: crate_node where B is product_crate or B = lithos.cli; }
/// R-c: lithos-io is the one writer of files.
claim one_writer { never A: kernel_crate uses fs.write where A != lithos.io; }

/// lithos's cargo package names follow namespace-name, except for four crates named on purpose.
fail "attr crate of {n} is {attr crate of n}, but its namespace and name give {namespace of n ++ "-" ++ name of n}"
  when some n: crate_node
       where attr crate of n != namespace of n ++ "-" ++ name of n
         and not n in [cuprite.cuprite, lithos.magnetite, quartzite.quartzite, sim.sim];
```

| | After CC | After this page |
|---|---|---|
| fence rules in the model | R-a | R-a, R-b, R-c, R-d, R-e (the Python lints can become the rules' `verified_by`, or retire) |
| nodes silently outside a claim | any node without `attr layer` (U1); layer_lint skips any node without `attr crate` | none: DECL010 and DECL013 |
| `attr stage = "7"` in toolchain | MDL009 per node at lowering, and no row in GRL | `declare attr stage: str;` (the real values include `"0-2"`), and then a `<=` over it is DECL006 at the claim, before evaluation: "`<=` compares ordered values; attr stage is declared str" |
| the crate-name convention | unchecked | one `fail` rule (28 of 32 follow it; the four exceptions are named) |
| lines added | | about 12 declaration lines, one `implements` per interface per node (about 60), 6 claims, 1 rule |

Notes:

- The `products_apart` claim compares namespaces, so it needs no product attr.
- In `sim_no_compiler`, "a compiler" is read as a product crate. That is an assumption about lithos's vocabulary, for lithos to confirm.
- `one_writer` follows the existing semantics of `never N uses A` (CAP 8.2). If test-profile code under `crates/*/tests/**` counts under that rule, the test fixtures' writes (33 `may fs.write at ".../tests/**"` grants) need the profile rule (CAP 11) and not a new exception. This is checked in CT10, and nothing here changes it.
- The 33 per-crate test grants stay literal. Each grant has its own `because=` text, so there is nothing to generate, and they are permissions anyway (D3).

## 9. Decisions

D1 to D12 were argued by two separate Sonnet subagents, one for each option, both given the same context brief (a summary of sections 1 to 5, the polls and the twelve options; the brief was not kept). D13 to D18 are argued here. Each verdict is this page's own and names the losing side's best point.

### D1. How much of Zig?

- **(A) A small total expression language.**
  - Only a total language keeps "nothing runs" true, with no hang or lazy-analysis hole. Zig's lazy analysis leaves unreferenced code unchecked, which is the silent skip the owner forbids.
  - Stamping items is CC D5's refused facility under a new name.
  - A maps onto GRL, which keeps parity possible.
- **(B) Zig-level comptime.** One facility removes the request queue: every future need is a library function, not a keyword. lithos shows the pressure: 29 of 33 `owns` paths and 28 of 32 `attr crate` values are derivable, and 33 test grants repeat. Digest-pinned reads stay hermetic.

**Decision: A.** Every example B gives is a permission (`owns`, `may`), and D3 keeps permissions literal. lithos's test grants also differ by their `because=` text, so stamping them would lose information. B's genericity is reached with `key<T>` and interface-bound variables, without types as values. Those are what produce errors inside library code (section 5).

**B's best point, recorded:** each new need now costs a design round. The answer is that this page's language is general enough for predicates, and every form beyond predicates is a reviewable language change, as CC D5 wants.

### D2. What may load-time code read?

- **(A) Declared, node-local facts.** Members stay flow-independent (CC's stability theorem), evaluation precedes graph resolution, and an approval fingerprint changes only with reviewed attr facts.
- **(B) The whole model.** R-b to R-e need reachability, and B would pull them into the model.

**Decision: A.** B's example is answered inside A: the rules need reachability in the *claim*, not in the predicate. `never A: regolith_crate depends on B: product_crate` puts the graph in the claim and the choice of nodes in the interface (section 8).

**B's best point, recorded:** a predicate cannot say "this node has no flows". That stays a GRL or claim matter (CC open question 1).

### D3. Where may computed results appear?

- **(A) Obligation positions only.** A computed `may` or `clearance` is a permission nobody reads as text. A fingerprint proves the output did not change, not that it is right. A computation bug in an obligation position makes a check stricter; in a permission position it is a privilege escalation.
- **(B) Anywhere.** The approval fingerprint covers the evaluated output, so a computed permission is still approved as facts, and A forces hand-written literals that can drift.

**Decision: A.** This is a security rule, and the brief says security rules do not weaken. The positions are listed in D3 of section 0. An expression in one of them is DECL020 `computed-permission`.

**B's best point, recorded:** a literal `owns` can drift from a computed `attr crate`. A `fail` rule can check that they agree, which keeps the check and the literal both visible.

### D4. Must every key be declared?

- **(A) Required.** An inert misspelt key is silent under B (U6). "Nothing implicit" applies to the schema too. CUE's closed definitions reject unknown fields ("field not allowed").
- **(B) Gradual.** A key nothing reads cannot change a verdict, and requiring declarations is ceremony. B also catches the typo wherever it matters: a node implementing `crate_node` that misspells `layer` gets DECL010 anyway.

**Decision: A.** B's argument is strong. With interfaces (D5), a misspelling on an implementer is already loud. What decides it is discoverability and the owner's principle. Under B an agent cannot list the keys a model uses, and an inert key silently changes meaning the day someone starts reading it. The cost is about 12 lines for lithos, printed by `explain attrs suggest`.

**B's best point, recorded:** a key nothing reads cannot change a verdict. If the declaration burden proves real, the remedy is a better `suggest`, not gradual typing.

### D5. Nominal or structural interfaces?

- **(A) Nominal, `implements I;`.** A missing member is a definition-site error naming the member (E0046). Go users re-create that check by hand. Scala 3 moved away from implicitness. The poll ranked interface/implements first.
- **(B) Structural.** One line per node is saved, and membership by attrs matches what a `where` reads. B's strongest point is that the nominal form has its own silent failure: forgetting `implements` drops the node from the domain.

**Decision: A.** B's strongest point is removed by rule I2 (DECL013): a node that sets an interface's key without implementing it is an error. So forgetting `implements` is loud, and the only nodes outside a domain are those that set none of its keys, which is a fact, not an accident.

**B's best point, recorded:** lithos pays about 60 `implements` lines. Those lines are what `grep "implements crate_node"` finds.

### D6. Defaults in interfaces?

- **(A) None.** A default is written once, far from the node, and is invisible where the node is read. A forgotten real value passes with a plausible default. `optional` with a `has` guard makes absence a decision at each read.
- **(B) Author-written defaults.** They are explicit by the owner's own words, and they remove guards and repetition.

**Decision: A.** The owner's "no defaults unless the author writes them explicitly" is met by both options. The question is which author and where. A default in an interface is written by the interface's author, and the node's author never sees it. That is the case the principle exists for.

**B's best point, recorded:** a default is still explicit text. It is open question 5, to be decided if repetition proves painful. If it is ever added, `explain node` must print the value with "(default from interface crate_node)".

### D7. Parametric claims?

- **(A) Refuse in v1.**
  - A claim defined in one place and instantiated in another is the indirection that makes template errors: the error has two sites.
  - `key<T>` and interfaces already give the genericity.
  - Pre-v1, adding later costs nothing, while removing a shipped form does.
- **(B) Adopt `claim fence(k: key<int>)`.**
  - Fences recur across keys (layer, stage, tier), and pasted bodies drift.
  - `key<T>` makes the instantiation checkable.
  - Every form was understood in the forward poll.

**Decision: A.** A fence is one line, whether written out or instantiated, so B saves nothing in length. The poll shows no winning spelling: `template` is taken, `claim fence(k: key)` was named "easiest to misread" by 2 of 5 ("an already-enforced concrete claim"), and `claim fence for k` was misread as a loop. A shared *predicate* is already a `fn`.

**B's best point, recorded:** two fence bodies can drift. If several models need the same fence, the answer is a std-pack `fn` (`below(A, B, layer)`), which gives the same single source without a second claim site.

### D8. Supers implied or listed?

- **(A) Listed.** The node's interface set is readable at a glance, and dropping an `extends` cannot silently move 20 nodes.
- **(B) Implied.** Restating is redundant.

B's example failure, "a node that forgets `base_node` silently leaves its claims", does not occur under A. A missing super is DECL016, a load error.

**Decision: A.**

**B's best point, recorded:** redundancy is noise. The fix line writes the missing line.

### D9. New families or MDL?

- **(A) DECL and EVAL.** The phase tells the author whether a value or a shape is wrong. Tooling can gate on it, and a `frob explain` page per code stays short.
- **(B) MDL with slugs.** The existing family, baselines and docs keep working.

**Decision: A.** The slug alternative hides the phase in a string. TYPE is taken (crunk's typography rules, `docs/reference/rules/TYPE001.md`), so the names are DECL and EVAL.

**B's best point, recorded:** one family is one index. `frob explain --family` lists both.

### D10. `fail ... when` or `assert ... else`?

- **(A) `fail "m" when C;`.** It won head-to-head (17 against 10). It states the bad state, so a `some` quantifier binds the witness the message names (`{n}`). `assert` was read as "a debug check that gets stripped".
- **(B) `assert C else "m";`.** The backward poll named it first 5 of 5, and it is the word an agent will try first.

**Decision: A.** Comprehension and error wording favour A. B's discoverability point is answered with a near miss: `assert`, `static_assert`, `require` and `ensure` are MDL000, and the fix line shows the rewrite, negating the condition (`assert C else "m"` becomes `fail "m" when not C`).

**B's best point, recorded:** `assert` is the recalled word. The near miss makes that recall land on the right page.

### D11. `fn` or `def`?

- **(A) `fn`.** The polls (backward 5/5, head-to-head 16 against 12). GRL's `def` is a boolean condition, while a grimble `fn` returns any declared type, so the two are different things.
- **(B) `def`.** One word across grimble and GRL, and a check ports by copying.

**Decision: A.** A grimble `fn` that returns `bool` lowers to a GRL `def` (section 10), so parity is kept by lowering, not by spelling.

**B's best point, recorded:** two words for related ideas. Open question 3 asks GRL whether to accept `fn`.

### D12. A budget?

- **(A) A budget.** Total is not cheap: three nested quantifiers over 557 members are cubic. D's lack of a budget hung builds. Every mature system has one. A deterministic count is reproducible.
- **(B) None.** It is dead code if totality holds, and a default number is an implicit default. Its strongest point is that a step count must stay exact across evaluator refactors.

**Decision: A, with B's point adopted.** Steps are defined on the source language (7.3), so the count cannot drift with the evaluator.

**B's best point, recorded:** for lithos-sized models the budget never fires. It exists for the model that does.

### D13. `declare attr K: T;` or `attr K: T;` at the top level?

- For `declare`: head-to-head best 4/5. The bare form was misread 4/5 as an assignment (`attr layer: int;` next to `attr layer = 3;` differs by one character).
- For the bare form: backward 3/5, and it mirrors the member form inside an interface.

**Decision: `declare` at the top level, the bare form inside an interface.** In an interface block the block itself says "declaration", and the forward readers of all five sheets read the member form correctly (CP 2.2). At the top level one character separates a declaration from an assignment, and the head-to-head readers misread that.

**Losing side's best point, recorded:** two spellings for one kind of line. The printer accepts only the one right for the position, so they cannot be mixed.

### D14. `interface`/`implements` or the owner's `trait`/`impl`?

- For `trait`: the owner's word, Rust's concept, no misreads.
- For `interface`: head-to-head best (18 against 9 for trait), 0 misreads, and the backward poll's second choice 4/5.
- The backward first choice was `contract`/`provides` (4/5). `contract` is a grimble item (a data shape, grmb-items 4.3), and `provides` was the capability word renamed to `offers` (LANGUAGE.md 3.1), so both would mean two things.

**Decision: `interface` and `implements`.**

**Losing side's best point, recorded:** `trait` is shorter and Rust-familiar. It is a near miss (`trait`, `impl` become MDL000 naming `interface`, `implements`).

### D15. The error noun

**Decision: "declared type"** (head-to-head 5/5). "Type hint" was misread 5/5 as advisory, which is also its Python meaning, so grimble does not use it.

**Against, recorded:** "type hint" is the owner's word and Python's. The docs say once, in the `declare` page, that "this is what Python calls a type hint, except that grimble enforces it".

### D16. Must a quantified variable be bound to an interface?

- For: U1 exists because a `where` claim's domain is "whoever carries the key". Binding makes the domain a declaration.
- Against: CC is built, lithos and this repository have unbound claims, and for a key declared top-level the binding would force an interface on models that do not otherwise need one.

**Decision: bind always.** The unbound form is DECL015 with the rewritten claim as its fix line (M16). The migration is one line per claim. A model that wants "every node carrying a top-level key" writes `A: node where has attr K of A`, where `node` is the built-in interface that every node implements with no members. That is explicit, and it reads as what it means.

### D17. Type syntax

- For `list<T>`: GRL's type grammar (`knob NAME: list<type>`), so the two languages share a type syntax.
- For Python's `list[T]` (PEP 585): the owner asked for Python style, and brackets already mean a list literal in grimble.

**Decision: `list<T>`.** `[ ]` already means a list literal and a unit in grimble (`[s]`), and a third meaning would be one too many.

Type syntax follows GRL: `list<T>`, `key<T>`. A quantity type is a unit in brackets, `[s]`, with at most one kind word, `[K]<delta>`. It takes no representation. A quantity literal is glued (`5ms`), and a compound is bracketed (`100[req/s]`) (types-quartzite.md Q2 to Q5).

**Polled.** types-quartzite.md section 8 polled `[s]` against `s`, `quantity<s>` and `duration`, and kept `[s]`. It did not re-poll `list<T>`.

### D18. Cascades

- For blocking dependants: Elm's "no more cascading errors", one root cause (R6).
- Against: an author fixing many errors wants to see them all.

**Decision: block dependants, report them once each, and keep checking everything independent.** Every independent error is still reported in the same run, so blocking only removes the echoes of an error already shown.

## 10. GRL parity, and discoverability

### 10.1 Parity

The obligation is that every std check is also expressible in GRL, with a parity test (the owner's rule). This page adds no std check: DECL and EVAL are load errors of the model language, like parse errors, and `fail` rules are the model author's own checks. Still, GRL rules must see the same facts as the load-time language, so CT9 adds the following:

- **`model.implements(node, interface)`**, and **`model.attr_decls(key, type, interface, optional)`**, as side relations. Each comes with a parity test: the rows equal the model's `implements` clauses and declarations.
- **Typed `model.attrs`.** Values are emitted in their declared type, so `attr_paths` can never silently drop a value. U4 and U5 become DECL errors before GRL reads anything. The parity test: for random models, `attr_paths` rows equal the native member sets of every interface-bound `where` claim.
- **Lowering.** A `where` expression lowers to a GRL `cond`, with each `fn` returning `bool` as a GRL `def` and other `fn`s inlined as terms. The parity test is CC's Q1 to Q5 property test, extended to the new forms: GRL rows equal the members.
- **std packs ship no `fail` rules.** A std check stays a GRL or native rule with its twin, so parity is never owed by a model-level construct.

### 10.2 Discoverability for an agent told "adopt frob"

| Breadcrumb | Content |
|---|---|
| `grimble explain load-time` (aliases `explain comptime`, `explain fn`) | this page's section 2.4 grammar, the hermetic vocabulary, the budget, and a worked example; "next: `grimble explain interface`" |
| `grimble explain declare`, `grimble explain attrs [suggest]` | the declaration forms; every key with its declared type, declaring place and users; `suggest` prints declarations for undeclared keys from the values seen, as text to paste |
| `grimble explain interface [NAME]` | the members, the implementers, and any node that sets a member key without implementing it |
| `grimble explain claim C` | as today (CC 4.7), with the domain now "implementers of I" |
| `grimble explain eval` | steps per `fn`, claim and rule; the budget |
| `frob explain DECL001` ... `EVAL003` | one generated page per code: meaning, a failing and a fixed example, the rule the error protects |
| `grimble tutorial` | a new step "declare your attrs and interfaces" after the first model step, ending in a deliberate DECL010 and its fix |
| `grimble next` | after DECL002 findings: "run `grimble explain attrs suggest`"; after DECL015: "bind the claim's variables: `frob explain DECL015`" |
| `grimble check --help` | names `[grimble] eval_steps` |

### 10.3 Near misses (MDL000, each with a fix line)

| Written | Fix line |
|---|---|
| `comptime`, `comptime fn`, `const fn`, `def` | "a load-time function is `fn NAME(p: T) -> T = EXPR;`; everything in a model is evaluated at load (`grimble explain load-time`)" |
| `assert C else "m"`, `static_assert`, `require`, `ensure` | `fail "m" when not C;` |
| `trait`, `impl`, `class`, `protocol`, `role` | `interface NAME { attr K: T; }`, and `implements NAME;` in the node |
| top-level `attr layer: int;` | `declare attr layer: int;` |
| `k: attr`, `comptime k: key`, `static k: key` | `k: key<int>` |
| `template fence(...)`, `claim fence(k: key) { ... }`, `claim x = fence(layer);` | "parametric claims are not in the language (comptime.md D7): write the claim, and share the condition as a `fn`" |
| `list[str]` | `list<str>` |
| `attr ships: str = "0.1";` in an interface | "interfaces have no defaults (D6): `optional attr ships: str;` and a `has` guard where it is read" |
| `type hint`, `: Optional[str]`, `str \| None` | `optional attr K: str;` |

## 11. Build slices

Each slice lands with its tests, its golden messages and its doc rows, and is useful alone. No parsed word lands without its meaning (LV2 A13).

| # | Slice | Files (expected) | Acceptance |
|---|---|---|---|
| CT0 | **Renderer and golden harness.** (**built**, ticket 01MBAGMJFXEEH3M4B271Y49SF0) The labelled-line format of 6.3, `blocks` folding (R6), chain limit 3 with `--verbose` (R4), JSON fields; a golden runner over `tests/corpus/load_time/*.error` (with `X.grmb` as the quoted source) with expected text | `grimble-model/src/load_time.rs` and `load_time/{codes,render,json}.rs`, `grimble-model/tests/it/load_time.rs` and `load_time_golden.rs` | the harness renders one fixture error byte-for-byte; a change in spacing fails the test |
| CT1 | **Declarations.** (**built**, ticket 01MBAH824487KEMWJR9PFTD2RV) `declare attr`, the types of 3.2, ranges and string sets; every value checked (DECL002, DECL003, DECL004, DECL014, UNIT002 with the declaration); the std pack declares every key the std checker reads; `explain attrs [suggest]`; this repository's tracked `.grmb` files migrated in the same commit | `parse.rs`, `ast.rs`, `fmt.rs`, `keywords.rs`, a new `decl.rs`, `check.rs`, the std pack | goldens M1, M3, M9, M15, M17; U2, U3, U4, U5, U6 each have a test that now fails loudly; `grimble fmt --check` round-trips; the repository's own models load with no DECL error |
| CT2 | **Interfaces.** (**built**, ticket 01MBAK7H2PZJG9H7VS5H9TF1R7) `interface`, supers, `optional`, `implements` in nodes and `extend node`; I1 to I7 (DECL010, DECL013, DECL016, DECL018, DECL019); `explain interface` | `parse.rs`, `decl.rs`, `check.rs`, `explain_view.rs` | goldens M2, M14, M19; a node that implements and lacks a member fails with every missing member listed; U1 has a test that fails loudly |
| CT3 | **Interface-bound claims.** `never A: I rel B: J where <CC's one comparison>`; domain = implementers; DECL015 for the unbound form; CC's property test (Q1 to Q6) re-run with interfaces; this repository's and lithos's claims migrated | `where_claim.rs`, `fold.rs` | golden M16; the CC equivalence property holds with domain = implementers; lithos's member count stays 557 |
| CT4 | **Expressions in `where`.** (**built**, ticket 01MBASPG0AG43JNHT831WKPCW3) `and`, `or`, `not`, constants, `in`, several keys, reflection, `has` (DECL006, DECL017) | a new `expr.rs`, `where_claim.rs` | golden M12; property test: members equal the pairs for which a reference evaluator of the expression holds, over random models |
| CT5 (**built**, ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8, 11.5) | **One-variable and fixed-end families.** `never A: I uses ATOM [where]`, `never A: I depends on REF`; members `C[X]`; `accept ... on C[X]` | `where_claim.rs`, `claim_fold.rs`, `grimble-bind` (names only) | each member equals its hand-written `never X uses ATOM` twin (the Q1 to Q5 analogue); the fold groups `C[X]` members |
| CT6 (**first half built**, ticket 01MBB1R5XYCW3NFXEGQC49F4QC, 11.6) | **`fn`.** Signatures, `key<T>`, definition checking of bodies, calls against signatures (DECL001, DECL005, DECL007, DECL008, DECL009, DECL011, DECL012), EVAL002 with chains | `expr.rs`, `decl.rs` | goldens M5, M6, M7, M10, M11, M13, M18; a body type error is reported once at the body even with zero callers; a bad argument is reported at the call with no body frame |
| CT7 | **`fail` rules.** (**built as CT7a**, 11.7, ticket 01MBB6TY2956KY7W8NCEE8MA3W) Interpolation of bound names and values; EVAL003 | `expr.rs`, `check.rs` | golden M8; the witness named is the first in sorted order; a passing `fail` rule prints nothing |
| CT8 (**first half built as CT8a**, 11.8, ticket 01MBBB3WF18BFXKP3RH66E1038: `>`, `>=`, unary minus, DECL012 for a quantifier variable, and the file-order witness test; the budget, EVAL001, `explain eval` and the cache remain) | **Budget and cache.** The step definition of 7.3, EVAL001, `[grimble] eval_steps`, `explain eval`, the digest cache | `expr.rs`, `gob-config`, `gob-cache` | golden M4; the same model with files in shuffled order gives identical output and the same cache key; a counted fixture costs exactly its documented steps |
| CT9 | **GRL side relations and parity.** `model.implements`, `model.attr_decls`, typed `model.attrs`; the extended property test | `gob-plan/src/catalog/words.rs`, `gob-plan/src/examples/side.rs`, `frob-check/tests/it/parity_*.rs` | the parity tests of 10.1 pass on random models; a string value can no longer vanish from `attr_paths` (U4 fixture) |
| CT10 | **Docs and lithos.** LANGUAGE.md rows, `frob explain` pages, the tutorial step, the near misses of 10.3; lithos migrated (section 8) in the lithos repository, including the check of `one_writer` against test-profile code | `docs/`, `keywords.rs`, the lithos repository | the LANGUAGE.md drift check passes; every near miss of 10.3 prints its fix line (snapshot); lithos loads with the six claims and the rule, and the Python lints' findings equal the claims' on today's graph |

Order: CT0 first, then CT1 and CT2 (each alone catches real silent cases). Then CT3 (needs CT2) and CT4, CT5, CT6, CT7 in that order; CT8 can land any time after CT4. CT9 follows CT3. CT10 closes.

**Tracking.** Ticket 01MBACM33QG0VES6135RPP9RAB carries the acceptance criteria.

### 11.1 CT0 as built, and the choices it made

- **Where the code lives.** A new `load_time` module in `grimble-model`, not `text.rs` (which holds canonical spellings) and not `gob-product` (nothing in the product produces a DECL or EVAL error yet, and `grimble-model` is upstream of it, so the product can call the renderer when CT1 raises the first error). For: one place, no dependency cycle. Against: the product's existing fold block (`claim_fold.rs`) stays a separate renderer until a later slice moves it; it is a different shape (a fold of member rows), so sharing now would be a guess.
- **Allocation without rule structs.** The 23 codes are a table (`CODES`), equal to 6.1 by a test. No `#[rule]` struct, family-owner row or `explain` page exists yet. For declaring them now: the ids are reserved in the rule registry. Against, and chosen: a rule page needs a failing example that fires, none can fire before CT1, a rule that can never fire is a parsed word without its meaning (LV2 A13), and the family-owner test refuses a family that declares nothing. `gen` for the rule pages is owed when CT1 raises DECL002 to DECL004 and DECL014.
- **Label order is fixed by the renderer.** `here`, `and`, `first`, `wants`, `got`, `missing`, `has`, `where`, `values`, `cost`, `step`, `in`, `via`, `note`, `closest`, `why`, `fix`, `or`, `blocks`, then `see`. The 19 samples all follow it. For author order: a message could read better in its own order. Against, and chosen: one order is what the newcomer poll scored, and a check cannot misorder. `see frob explain CODE` is added by the renderer, so no message lacks it.
- **The chain.** The first frame prints as `in`, the rest as `via`. Up to 3 frames print whole; more print the first, one line `(N frames between; --verbose shows all)` and the last, so the failing `fn` and the user's outermost call both stay visible. Equal adjacent frames fold first, as `text (x N)`. This fixes the sample M18's loose `(1 frame; ...)` wording: the fold line is its own `via` line.
- **Blocked items** print sorted and once, at most 5, then `... and N more (T in all; --json lists all)`. The JSON keeps all of them, sorted and once.
- **JSON** has `code`, `severity` (always `error`), `file`, `line`, `column`, `anchor` (`file:line:col`), `message`, one key per label used (`fix`, `or`, `and` and `blocks` are arrays, the rest strings), `frames` (every `in` and `via`, innermost first, never folded) and `see`. The `status: "blocked"` finding rows of 7.5 belong to the slice that blocks items (CT2).
- **Fixtures.** `X.error` describes the error (`key: value` lines), `X.grmb` is the source the `here` and `and` lines quote (line, column, length; length 0 prints no caret), and `X.expected`, `X.verbose` (optional) and `X.json` are the goldens. `GRMB_BLESS=1` rewrites them. Seeds: M1, M2, M6, M18 and two fold cases; the other samples are added by the slice that raises their code.


### 11.2 CT1 as built, and the choices it made

- **What is built.** `declare attr KEY: TYPE [in RANGE];` (top level or inside a system), the types of 3.2 except `key<T>` (CT6; refused with a message naming CT6), ranges and string sets, DECL002, DECL003, DECL004, DECL014, UNIT002 rendered with its declaration, and `explain attrs [suggest]`. Every error goes through the CT0 renderer. The code is `grimble-model/src/check/decl.rs`, `parse/declare.rs`, and the rule structs `rules/decl002.rs` to `decl014.rs`.
- **The std set is a code table, not a pack file.** It is built from the unit table's metric keys (`latency` is the key `delay`, `age` is `period`) plus the flags `stateful` and `infer`. For: the std checker and the declaration can not drift, since both read the same table. Against: a pack cannot yet add keys. Chosen: the table, and pack-declared keys wait for CT2 with interfaces. `layer` is not std-declared, because lithos's interface owns it (CT2) and a std row would give DECL014.
- **UNIT002 on an attr is owned by the declared pass.** For: the error then names the declaration, as M3 shows. Against: two paths raise UNIT rules. Chosen: the old path keeps UNIT001, 003, 004, 005 and 006 (units that do not resolve are not about declarations), and skips UNIT002 for `attr` only.
- **`declare` is a contextual word.** For: no existing model that uses `declare` as a name breaks. Against: a reserved word reads better in the keyword list. Chosen: contextual, recognised only as the first token of a statement followed by `attr`.
- **Lexing `[s]`.** A quantity unit in brackets lexes as a unit only after `:` or `<` in a `declare` statement, so list syntax elsewhere is unchanged.
- **Range checks at parse time.** A half-open `..` is int only, an int range takes whole numbers, an empty range is refused, a quantity bound needs a unit. For: the mistake is reported at the declaration, not at the first use. Against: the parser grows a few semantic checks. Chosen: parse time, since each is a property of the text alone.
- **Reference types check shape only.** `node`, `contract`, `flow` and `claim` values must be an identifier in CT1. Resolution needs the bound model (CT2 and later). A value's date for a std time key is left to UNIT006.
- **Samples differ slightly from section 6.** M1, M9 and M17 say `declared at FILE:L:C` where the doc says `(interface crate_node)`, because interfaces are CT2, and M17 has separate `fix` and `or` lines. The format is the same.
- **Migration.** The corpus `.grmb` files and tests that wrote undeclared attrs gained `declare attr` lines. `stateful` is now a flag, so `attr stateful = false;` is DECL003.
- **Not verified here.** `gen` (rule pages, embedded docs, README) is owed and was not run; no repository-wide `grimble check` was run for lack of memory.

### 11.3 CT2 as built, and the choices it made

- **What is built.** `interface NAME [: SUPER, ...] { [optional] attr KEY: TYPE [in RANGE]; }` (top level or inside a system), `implements I;` in a node and in `extend node` (a node's lines and attrs are the union across its parts), I1 to I7, and `explain interface [NAME]`. DECL007 (cycle), DECL010, DECL013, DECL016, DECL018 and DECL019 go through the CT0 renderer; an unknown interface is MDL006 (reused, with the closest interface). The code is `grimble-model/src/check/interface.rs` and `parse/interface.rs`; the rule structs are `rules/decl007.rs`, `decl010.rs`, `decl013.rs`, `decl016.rs`, `decl018.rs` and `decl019.rs`. Goldens: M2 (from CT0), M14 (`m14_non_implementer`) and M19 (`m19_super_unlisted`), each also asserted against the checker's own text in `tests/it/interface.rs`. U1 is `u1_an_implementer_with_no_members_fails_loudly`.
- **Contextual words.** `interface`, `implements` and `optional` are contextual, like `declare`. For: no model that uses them as names breaks. Against: reserved words read better. Chosen: contextual; each has a row in LANGUAGE.md and the drift test checks it.
- **Interface keys are declarations.** A member becomes a declared key whose origin is the interface, so the CT1 judgement (type, range, DECL002 closest key, `explain attrs`) applies unchanged and a key in two interfaces, or in an interface and a `declare attr`, is DECL014 (I5). A duplicate interface name is DECL014 too. For: one code for one meaning, "a name declared twice". Against: a new code for a name clash would be findable by its own page. Chosen: reuse, and the 6.1 row says so.
- **No defaults.** `attr K: T = V;` in an interface is a parse error citing D6. For: a default makes a missing member read as a value, which is the silent case this slice removes. Against: a default saves a line per node. Chosen: refuse; `optional` plus a `has` guard is the honest form.
- **`blocks` is deferred to CT3.** The M2 sample ends with `blocks  claim crate_fence (not checked for regolith.hash)`. No claim can be bound to an interface until CT3 (D18), so there is nothing to name. For: printing nothing is true; a guess at a claim would not be. Against: the sample shows the line. Chosen: CT3 adds it (built: DECL010 names each `where` claim that reads a missing key over an interface the node implements); the renderer already folds the label.
- **DECL019 is a pack file.** Packs carry atoms only today, so the one foreign writer is a file under `packs/`. Such a line is refused and still counted as implemented, so it does not also produce a DECL010 cascade. For: a pack cannot move nodes into a claim. Against: when packs carry items, the test widens to the owning model. Chosen: the path test now, revisited with pack items.
- **DECL013 and DECL016 do not overlap.** A node that lists J but sets a key of J's super I gets DECL016 (list I), not DECL013 too; DECL013 applies when no listed interface has the key's interface as an ancestor. Non-node items (flows, plan items) that set an interface key are DECL013 as well.
- **DECL010 judges the listed interface's own members.** The members of its supers are judged when the node lists the super (DECL016 forces it), so each missing member is reported once, under the interface that declares it.
- **Owed.** `gen` for the six new rule pages, the embedded docs and the rules README. No repository-wide `frob check` was run for this slice.

### 11.4 CT4 as built, and the choices it made

- **What is built.** The condition of a `where` claim is an expression: `or`, `and`, `not` (loosest to tightest), comparisons `<`, `<=`, `=`, `!=`, `T in [a, b]`, parentheses, and the terms `attr K of V`, `has attr K of V`, `V is I`, `name of V`, `namespace of V`, `kind of V`, a variable, a node path, and str, number, quantity, date and `true`/`false` constants. The members are the ordered pairs of distinct implementers for which the condition holds. `and` and `or` decide from the left, so a guarded read is never evaluated for a node that lacks the key. The AST is in `ast.rs` (`WhereExpr`), the parser in `parse/expr.rs`, the evaluator and the canonical spelling in `expr.rs`, the static checks in `check/where_expr.rs`.
- **One comparison of one key keeps its shape.** `attr K of A op attr K of B` parses to the CT3 fields, so every CT3 model, fold, formatter output and `explain where` page is unchanged. Any other condition is the expression form. For: no migration. Against: two shapes in the AST. Chosen: keep both; a comparison of two different keys, which CT3 refused with MDL009, is now an expression, and the old `and`/`or` refusal is gone.
- **DECL006.** Fires for a `where` that is not a bool, `and`, `or` or `not` over a non-bool, `<` or `<=` over a term that is not an int, number or quantity, and `=`, `!=` or `in` over types that cannot be compared (an int and a number may be). Each carries here, wants, got, fix and see. The check runs before lowering, so a typed-wrong condition yields no members and no cascade.
- **DECL017.** A read `attr K of V` is sound when `V`'s bound interface, or one of its supers, declares `K` as a required member, or when a `has attr K of V` is known at the read. Known facts flow left to right: `and` hands the left side's true facts to the right, `or` hands it the left side's false facts, and `not` swaps the two. An unbound variable guarantees nothing. The fix line is the guarded form. An undeclared key is DECL002 (the CT1 message), an unresolved node path is MDL006, and a variable the head does not bind is MDL009 `where-shape`.
- **Undecided stays undecided.** A read of a missing key that a guard did not exclude makes the member undecided rather than dropping it, as in CT3. With the static checks passing, this arises only for a node that is not checked against its interface.
- **The M12 golden differs from the sample.** The doc's M12 needs `fn` (CT6). The golden built here is the same error for a `where` that is not a bool, with exact text in `tests/it/where_expr.rs`, beside one for DECL017. The `fn`-typed M12 waits for CT6.
- **Deferred.** `in range` (only `in [list]` is built), `some`, `no` and `count` over nodes, arithmetic and `++`, and `fn` calls (CT6) are refused at parse with a message saying so. `>` and `>=` keep their near-miss message. Only `and`, `or`, `not`, `in`, `is` and `has` are new words, all contextual, so no LANGUAGE.md row is owed for them beyond the claim-form row.
- **Not verified here.** `gen` is owed for the two new rule pages (DECL006, DECL017), so the embedded pages are stand-ins until it runs. No repository-wide `grimble check` was run for this slice.

### 11.5 CT5 as built, and the choices it made

- **What is built.** `never A: I uses ATOM [where EXPR];` and `never A: I depends on REF [where EXPR];` lower to one member per implementer of `I` for which the condition holds, named `C[X]` (full node name). The AST has `ClaimWhat::Family { var, iface, end, expr }` with `FamilyEnd::Uses(atom)` or `FamilyEnd::Depends(ref)`; parsing is in `parse/expr.rs` and `parse.rs`, lowering in `family.rs`, the checks in `check/family.rs`, and the binding's synthetic members in `grimble-bind/src/model.rs` (`family_entities`). A member equals its hand-written `never X uses ATOM` or `never X depends on REF` twin: the binding judges it as an entity of its own (CLAIM004 for `uses`, CLAIM003 for `depends on`), and the model check judges a `depends on` member from the flow graph as the twin is.
- **Where the one-variable form stops and the two-variable form starts.** `never A: I depends on X` is a family when `A` is bound, and `X` is neither a single capital letter nor written `X: J`. Any other spelling is the CT3 form, unchanged. For: no new word and no change to any existing model. Against: a node named with one capital letter cannot be a fixed end without a longer path. Chosen: the rule, since node names are lower-case by convention.
- **The condition reads one variable.** The condition is checked by the CT4 checks (DECL006, DECL017, DECL002) with the second variable unbound; naming any other variable is MDL009 `where-shape`. A family with no member is MDL009 `where-vacuous`. An unknown interface or end is MDL006 with the CT1 closest-name lines.
- **Accept names a member.** `accept RULE on C[X] ...` is matched against the members; a name that is no member is MDL006, and `accept` on the claim itself is MDL009 `accept-names-member`. `Exception.member` is now a list of one or two nodes, so `C[X]` and `C[X, Y]` share one path.
- **The fold groups members.** The claim folds to `family(KIND, VAR, IFACE, END[, EXPR])`; the formatter writes the sentence back as written and it parses to itself.
- **Deferred.** A `uses` family refuses `(ARGS)` and `except via` at parse with a message saying so. A `flows to REF` family is not built. `accept` keeps the existing member wording for two-variable claims.
- **Not verified here.** CT5 adds no rule id, so no rule page is owed. No repository-wide `grimble check` was run for this slice.

### 11.6 CT6a as built, and the choices it made

- **What is built.** `fn NAME(p: T, ...) -> T = EXPR;` is a load-time item. A parameter is a value type, an interface name (a node that implements it) or `key<T>` (the name of an attr declared with type T). A call `NAME(args)` is an expression in `where` and in a `fn` body. The body is type-checked once at load against the signature, with zero callers (R3); a call is checked against the signature only, so a bad argument is reported at the call with no body frame (R7). A call is evaluated by binding the parameters in a frame of its own; a `key<T>` parameter stands for the written key, so `attr k of a` reads the key the call named. The formatter writes a `fn` back as written and `fold` gives it the anchor `fn/NAME`.
- **Codes raised.** DECL001 (a call to a name that is no declared `fn`, with the closest `fn`, and `write attr K of A` when the name is an attr), DECL005 (arity, M11), DECL007 (a cycle of calls, M6, and the page now reads "cycle", slug `cycle`), DECL008 (`today`, `now`, `env`, `read`, `file`, `random`, `http` and `fetch` called, M7), DECL009 (an argument that does not meet its type, interface or `key<T>` bound, M13), DECL012 (a parameter named like a node, M10), and DECL006 for a body that is not its declared result. A second `fn` of one name is DECL014. An unknown interface parameter is MDL006.
- **A broken fn blocks only its dependents (D18).** A `fn` that raised an error, is in a cycle, or calls one, is marked broken; a claim that calls a broken `fn` is not judged and gets no second error.
- **Deferred.** (DECL011, M5 and `some`/`no` are built in 11.7.) EVAL002 with chains, arithmetic and M18; M12 with a `fn`; `in range`, `some`, `no`, `count` and `++` (the CT4 deferrals); the `blocks` line of a `fn` error; a repeated parameter name in one signature; a read through a `key<T>` parameter is not DECL017-checked, and a node without that key is undecided at evaluation.
- **Not verified here.** No repository-wide `grimble check` was run. The generated rule pages and the embedded copies (`cargo dev gen all`) are owed unless the commit list says they were run.

### 11.7 CT7a as built, and the choices it made

- **What is built.** `fail "MESSAGE" when CONDITION;` is an item (at the top level or inside a `system`). The condition is a bool expression and may use `some V: I where E` and `no V: I where E`, which walk the implementers of `I` in sorted full-name order. A `{term}` in the message prints a value (`{{` and `}}` print braces). The rule is checked at definition (the condition is a bool, each term type-checks and names only a variable the condition binds through `some`), then evaluated; a condition that holds is EVAL003 (M8): the author's message quoted, a `where n = full (file:line)` line naming the first witness in sorted order, and a note that the text is the author's. A condition that cannot be decided is also EVAL003 ("could not be decided"), so an unknown fails closed. `assert`, `static_assert`, `require` and `ensure` are near-miss parse errors that show the `fail "m" when not C;` form (10.3).
- **DECL011 (M5), narrow form.** A one-segment path that names nothing, where two or more nodes share that last segment, is DECL011 listing their full names, instead of MDL006. A name that resolves as written is never ambiguous.
- **Arithmetic was built by QZ7** (units slice: `+ - * /` in where conditions with date and duration kinds, UNIT006); CT7a does not touch it.
- **Deferred.** `count` and `++`; `in range`; EVAL002 chains (M18) and EVAL001 (the budget); a quantifier variable named like a node (a DECL012 case); a span per message term (every term error points at the message string); M12 with a `fn`; the other CT6a deferrals; unary minus, `>` and `>=` are built in 11.8, as is the quantifier-variable case of DECL012.
- **Not verified here.** No repository-wide `grimble check` was run. The generated rule pages and embedded copies of DECL011 and EVAL003 are placeholders copied from the sources until `cargo dev gen all` is run.

### 11.8 CT8a as built, and the choices it made

- **What is built.** `>` and `>=` are comparisons in a `where` condition and in a `fn` or `fail` condition, and they are written back as written (a `>` is never rewritten to a swapped `<`). Unary minus is `-E` on a number, an int or a quantity (`ExprKind::Neg`); it binds tighter than `*` and `/`, so `-a * b` is `(-a) * b`, and it evaluates as the product with `-1`, so a quantity keeps its kind and the result is exact. A date has no negative: `-attr began of A` is DECL006 ("a date has no negative") with the `A - B` fix, and a date that only shows up at evaluation is an undecided member. The two-variable single-key form (`attr K of A CMP attr K of B`) keeps its fields for `<`, `<=`, `=` and `!=`; a `>` or `>=` there is the expression form, which the same checks judge (DECL006 for a term with no order, CLAIM003 for a value that is not a number).
- **DECL012 for a quantifier variable.** `some io: crate_node where ...` when a node is named `io` (or ends in `.io`) is DECL012, with the same three-part message as a parameter, and the fix line is the quantifier written with a fresh variable (`some n: crate_node where attr layer of n > 3`). The variable lookup and the fresh-name choice are shared with the parameter check.
- **Order independence is a test, not new code.** The witness of a `fail` rule is the first implementer in the sorted order of full names (7.2, 11.7); `tests/it/ct8a.rs` loads one model as five files in five orders and asserts the findings and the named witness are identical. The digest cache key part of the CT8 row needs the cache and is deferred.
- **Deferred to CT8b and later.** The step definition of 7.3 and its counting, EVAL001 and `[grimble] eval_steps`, `explain eval`, the digest cache and the same-key test; EVAL002 (a division by zero or an overflow is still an undecided member, CLAIM003, not EVAL002) and its chains (M18); `count` and `++`; `in range`; M12 with a `fn`; a span per message term; the other CT6a deferrals. EVAL001 and EVAL002 stay planned in `docs_rule_ids.allow`.
- **Not verified here.** No repository-wide `grimble check` was run. The generated DECL012 rule page and its embedded copy change with the rule's source text; see the commit list for whether `cargo dev gen all` was run.

## 12. Non-goals

- No types as values, user-defined types, type aliases or type parameters (D1). `key<T>` and interface-bound variables are the only genericity.
- No parametric claims, templates, macros or `for_each` that make items (D7, CC D5). The existing `template` item keeps its one job.
- No computed permission: nothing computed appears in `may`, `owns`, `surface`, a flow head, trust, `clearance`, `accept`, `exempt`, `assumed`, `boundary`, `link` or `only` (D3).
- No reading outside the model: no files, environment, clock, network or randomness (D1, DECL008).
- No recursion, no `while`, no mutation (2.3).
- No reading flows, paths or code facts from load-time code (D2).
- No defaults in interfaces (D6), and no structural interface matching (D5).
- No gradual mode: no `any` type, no undeclared keys (D4).
- No computed names: an item's name is always written (members are named from written names).
- No warnings: every DECL and EVAL finding is an error (R11, warnings-to-errors).
- No `accept` of a DECL or EVAL error (7.5).

## 13. Open questions

1. **Positive quantified claims.** Should `A: product_crate depends on lithos.protocol;` (every product reaches the protocol) exist? Recommended: yes, with CC's member machinery, once a model asks. This is the "required flows" of the owner's interface question.
2. **Type syntax polls.** Answered: types-quartzite.md section 8 polled `[s]` against `s`, `quantity<s>` and `duration` and kept `[s]`. `list<T>` against `list[T]` was not re-polled.
3. **`fn` in GRL.** Should GRL accept `fn` as the spelling of `def`, so one word serves both languages (D11)? That is for grl-spec.md.
4. **An ordered bound.** Should `key<ord>` accept any ordered type (int, number, a quantity), so one `below` serves `layer` and `delay`? Recommended: yes, if a second use appears. types-quartzite.md Q12 fixes the quantity case: a `key<ord>` accepts any type with an order, quantities included, and a dimension parameter is refused.
5. **Interface defaults** (D6's losing side), if repetition proves painful.
6. **The `attr k` prefix parameter** (`fn f(attr k)`), which the backward poll proposed first 3 of 5. It was never polled head-to-head, and the one attr-word form that was (`k: attr`) was misread 5 of 5.
7. **Interfaces on flows and contracts.** lithos's 16 contracts all carry `owner_task` and `spec`. An interface for them is the same mechanism. Recommended: wait for a second model.
8. **Range inclusivity in GRL.** Answered: `..=` is closed and `..` is half-open (integers only), in grimble and in GRL (types-quartzite.md Q6). GRL's `in a..b` spelling is planned to follow; it is not built.

## 14. Edits owed to other pages

Status (2027-01-02): the doc-only edits below are made, each marked planned where the feature is unbuilt (the claim-compaction, grmb-items, grmb-rules, grl-spec and units-from-lithos pages, and the types-quartzite section 6 edits to this page). Owed: `gen` for the generated rule pages, the embedded docs and the rules README, for the four DECL rule structs CT1 added (11.2) the six CT2 added (11.3) and the two CT4 added (11.4).

| Page | Edit |
|---|---|
| [LANGUAGE.md](LANGUAGE.md) | rows for `declare`, `interface`, `implements`, `optional`, `fn`, `fail`, `key`, `has`, the bound-variable claim form, the DECL and EVAL families, and the near misses of 10.3 |
| [claim-compaction.md](claim-compaction.md) | 4.1 and 4.2: variables bound to interfaces (D16), the domain is the implementers; open question 1 is answered by DECL013; section 10's "no macro" stands |
| [grmb-items.md](grmb-items.md) | section 4 attr row: values are checked against their declared type; the kind row: a pack kind with typed attrs is a pack interface |
| [grmb-rules.md](grmb-rules.md) | the DECL and EVAL family tables |
| [../shared/grl-spec.md](../shared/grl-spec.md) | the side relations of 10.1; `in a..b` inclusivity; open question 3 |
| [units-from-lithos.md](units-from-lithos.md) | the quantity type form `[s]` |
| [README.md](README.md) | index entries for this page and its polls (done with this page) |
