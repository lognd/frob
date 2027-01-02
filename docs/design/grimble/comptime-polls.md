# Load-time evaluation: raw poll tables and bibliography

> **Status:** draft | **Owner:** grimble | **Decisions:** none (the decisions are in [comptime.md](comptime.md)) | **Audience:** contributor

One purpose: keep the raw evidence behind [comptime.md](comptime.md): every reader poll, condensed to one line per answer, and every source the research read, with its URL. The main page cites this one as CP.

## 1. How the polls were run

All readers were Claude Haiku agents started fresh on 2027-01-01, with no repository context, no documentation of the language, no hint of the expected answer and no tools (the error-message readers used one Read call to open the file that held their prompt, and nothing else). No reader saw another reader's answer. One reader answered one sheet; a sheet never held two candidates for the same concept, except in the head-to-head rounds, where that is the point.

| Round | Readers | What each reader saw | Asked |
|---|---|---|---|
| F forward | 15 (5 sheets x 3) | sheet k held candidate k of each of 7 concepts, as a 1 to 3 line snippet with a one-line context (the sheets are in 2.1) | guess the meaning, answer a concrete question, confidence 1 to 5 |
| B backward | 5 | the 7 meanings in plain words, no candidates | propose 3 spellings each, best first |
| H head-to-head | 5 | all 5 candidates per concept, the order rotated by one place per reader | rank best to worst; name the easiest to misread and the misreading |
| E1 errors | 5 | 19 sample error messages (comptime.md section 6.4, first version) | per message: what went wrong, the exact edit, clarity 1 to 5, anything confusing |
| E2 errors re-poll | 3 new | the 7 revised messages (the weak ones of E1 and three with a confusing note) | the same four answers |

The candidates (k = 0 to 4):

| Concept | k0 | k1 | k2 | k3 | k4 |
|---|---|---|---|---|---|
| C1 declared type of an attr (top of file) | `attr layer: int;` | `attr layer is int;` | `declare attr layer: int;` | `schema attr layer: int;` | `expect attr layer: int;` |
| C2 a function the checker computes at load | `def` | `fn` | `comptime fn` | `const fn` | `derive` |
| C3 a parameter that takes an attr NAME | `k: key` | `comptime k: key` | `k: attr` | `k: name` | `static k: key` |
| C4 the author's own load-time error | `assert C else "m";` | `require C because "m";` | `fail "m" when C;` | `error "m" unless C;` | `refuse "m" when C;` |
| C5 a parametric claim | `claim fence(k: key) {..}` | `template fence(k: key) {..}` | `generic claim fence<K> {..}` | `claim fence for k: key {..}` | `def fence(k: key) -> claim = ..` |
| C6 a named set of required attrs, and the node clause that adopts it | `trait` / `impl` | `interface` / `implements` | `role` / `plays` | `protocol` / `conforms` | `class` / `is` |
| C7 the noun in the error "does not match its ___" | type hint | annotation | declared type | schema | signature |

Known bias: a forward sheet held one candidate of every concept, so a reader of sheet 2 saw `comptime fn` next to `k: attr`. Sheets were internally consistent (sheet k used its own C2 word in the C3 and C5 snippets), so no sheet showed two spellings of one concept.

## 2. Forward round (15 readers)

### 2.1 The sheet (sheet 0 shown; sheets 1 to 4 swap in their candidates)

```
S1.  attr layer: int;
     attr crate: str;
     node io : trusted { owns "src/io/**"; attr layer = 3; attr crate = "io"; }
     Q: What do the first two lines do? What would happen if some node wrote `attr layer = "three";`?
S2.  def kernel(n: node) -> bool = attr layer of n <= 3;
     claim no_net { never A uses net where kernel(A); }
     Q: What is `kernel`? When is it computed, and could it read files, the clock or the network?
S3.  def below(a: node, b: node, k: key) -> bool = attr k of a < attr k of b;
     claim fence { never A depends on B where below(B, A, layer); }
     Q: What kind of thing is `k`, and what may a caller pass for it?
S4.  assert attr layer of lithos.io <= 8 else "layers stop at 8";
     Q: What does this line do? When does it take effect, and what happens if the condition does not hold?
S5.  claim fence(k: key) { never A depends on B where attr k of A <= attr k of B; }
     claim crate_fence = fence(layer);
     Q: What does the first declaration define, and what does the second line produce?
S6.  trait crate_node { attr layer: int; attr crate: str; }
     node io : trusted { impl crate_node; owns "crates/io/**"; attr layer = 3; }
     Q: What does the block declare? What does `impl crate_node;` mean? `io` has no `attr crate`: what happens?
S7.  error TYPE001: attr `stage` of node `toolchain.cc_oracle` does not match its type hint: expected int, found string "7"
     Q: Where would you look for the "type hint", and what would you change?
```

(TYPE001 was a placeholder code on the sheets; the real family is DECL, comptime.md D9.)

### 2.2 Results (right = the intended meaning; conf = the three confidences)

| Concept | Candidate | Right | Conf | Notes from the answers |
|---|---|---|---|---|
| C1 | `attr layer: int;` | 3/3 | 4 4 4 | "declares an attribute `layer` of type int"; string rejected as a type error |
| C1 | `attr layer is int;` | 3/3 | 4 4 4 | same |
| C1 | `declare attr layer: int;` | 3/3 | 4 4 4 | same; one added "like TYPE001 below" |
| C1 | `schema attr layer: int;` | 3/3 | 4 4 4 | "schema declarations" |
| C1 | `expect attr layer: int;` | 3/3 on the type | 3 4 4 | **2/3 read it as "every node must have an int `layer`"** (presence, not only type) |
| C2 | `def` | 3/3 | 3 3 3 | "reusable boolean definition"; all three only *inferred* that it cannot read files or the network |
| C2 | `fn` | 3/3 | 3 3 3 | same; "inferred from the `fn` syntax, not from documentation" |
| C2 | `comptime fn` | 3/3 | 3 3 3 | "compile-time function"; "`comptime` suggests it is pure", still inferred |
| C2 | `const fn` | 3/3 | 3 3 4 | "as a `const fn` it should not read files" |
| C2 | `derive` | 3/3 | 3 3 3 | "derived predicate" |
| C3 | `k: key` | 3/3 | 3 3 4 | "an attribute name, not a value" |
| C3 | `comptime k: key` | 3/3 | 3 3 4 | "known before checking runs" |
| C3 | `k: attr` | 3/3 | 4 3 4 | right in this round (but see H3) |
| C3 | `k: name` | 3/3 | 3 3 4 | one asked whether `key` and `name` are the same type |
| C3 | `static k: key` | 3/3 | 3 4 3 | "fixed at check time" |
| C4 | `assert ... else` | 3/3 | 4 3 4 | error with the message when false |
| C4 | `require ... because` | 3/3 | 3 3 3 | one unsure whether it is an error or a warning |
| C4 | `fail ... when` | 3/3 | 4 4 4 | "if the condition is false, nothing happens and the check passes" |
| C4 | `error ... unless` | 3/3 | 4 4 4 | |
| C4 | `refuse ... when` | 3/3 | 4 4 3 | "a guard: refuses the model" |
| C5 | all five | 15/15 | 3 to 4 | every reader: "a parameterised claim; the second line instantiates it with `layer`" |
| C6 | `trait` / `impl` | 3/3 | 3 4 4 | all three: an error for the missing `attr crate`, "not fill in a default" |
| C6 | `interface` / `implements` | 3/3 | 3 4 4 | "report that `io` does not satisfy `crate_node`, naming the missing attribute, rather than passing silently" |
| C6 | `role` / `plays` | 3/3 | 4 3 3 | one: "unless the checker treats role attributes as optional" |
| C6 | `protocol` / `conforms` | 3/3 | 3 3 4 | |
| C6 | `class` / `is` | 3/3 on the error | 3 3 3 | **2/3 read inheritance**: "inherits those attribute declarations", "take on that class's attribute requirements" |
| C7 | all five | 15/15 | 3 to 4 | every reader looked for the `attr stage` declaration and offered both fixes (unquote the value, or change the declared type) |

## 3. Backward round (5 readers, first choice in bold)

| Meaning | R1 | R2 | R3 | R4 | R5 | Tally of first choices |
|---|---|---|---|---|---|---|
| M1 declared type, top of file | **`attr-type layer = int;`**, `require attr layer: int;`, `typed layer: int;` | **`attr layer : int;`**, `type layer = int;`, `declare attr layer : int;` | **`attr layer : int;`**, `schema layer is int;`, `type attr layer = int;` | **`attrtype layer = int;`**, `require attr layer is int;`, `check attr layer: int;` | **`attr layer: int;`**, `type attr layer = int;`, `require-type layer: int;` | `attr layer: int` 3, `attr-type`/`attrtype` 2 |
| M2 load-time function keyword | **`fn`**, `const fn`, `compute` | **`fn`**, `derive`, `func` | **`fn`**, `func`, `calc` | **`fn`**, `derive`, `calc` | **`fn`**, `const fn`, `define` | **`fn` 5/5** |
| M3 parameter taking an attr name | **`attr p`**, `p: attrname`, `p: key` | **`key k`**, `attr a`, `name n` | **`attr a`**, `key: attrname`, `key: attr` | **`attrname k`**, `key k`, `by attr k` | **`attr k`**, `k: attrname`, `k: attr` | `attr k` (prefix) 3, `key k` 1, `attrname k` 1 |
| M4 author's own load-time error | **`assert C "m";`**, `ensure`, `fail unless` | **`assert C, "m";`**, `ensure`, `require` | **`assert`**, `require`, `ensure` | **`assert C else "m";`**, `ensure ... else`, `fail unless` | **`assert`**, `require`, `abort unless` | **`assert` 5/5** |
| M5 parametric claim | **`claim NAME(p)` + `use NAME(layer);`**, `template claim`, `claim NAME(p: attr)` | **`template claim NAME(p)`**, `claim NAME(p)` + `use`, `generic claim NAME<p>` | **`template claim NAME(attr)`**, `claim NAME(attr)` + `check`, `claim NAME for attr` | **`template NAME(params)` + `use`**, `claim` + `apply`, `macro` + `expand` | **`template claim NAME(p)`**, `claim NAME(p)`, `macro claim` | `template` 4, `claim NAME(p)` 1 |
| M6 set of required attrs / adopting clause | **contract / provides**, interface / implements, shape / satisfies | **contract / provides**, interface / implements, profile / satisfies | **interface / provides**, contract / implements, shape / conforms to | **contract / provides**, interface / implements, profile / satisfies | **contract / provides**, interface / implements, trait / impl | set word: contract 4, interface 1; clause word: **provides 5/5**; interface / implements second 4/5 |
| M7 noun for the declared type | **attribute type**, key type, value type | **attribute type**, value type, attribute schema | **type**, kind, sort | **attribute type**, attr type, key type | **attribute type**, key type, attribute kind | **attribute type 4/5**, type 1 |

## 4. Head-to-head round (5 readers, rotated order)

Borda: 4 points for a first place down to 0 for a last. "Misread" counts the readers who named that option the easiest to misread.

| Concept | Option | Borda | Best | Worst | Misread | Misreadings given |
|---|---|---|---|---|---|---|
| H1 | `declare attr layer: int;` | **19** | 4 | 0 | 0 | |
| H1 | `attr layer is int;` | 10 | 0 | 0 | 0 | |
| H1 | `schema attr layer: int;` | 10 | 1 | 1 | 0 | |
| H1 | `expect attr layer: int;` | 6 | 0 | 1 | 1 | "a runtime test assertion" |
| H1 | `attr layer: int;` | 5 | 0 | 3 | **4** | "assigning layer the value `int`", "a node setting layer", "an assignment or default" |
| H2 | `fn` | **16** | 3 | 0 | 0 | |
| H2 | `def` | 12 | 1 | 1 | 0 | |
| H2 | `comptime fn` | 9 | 1 | 0 | 0 | |
| H2 | `const fn` | 8 | 0 | 1 | 1 | "a fixed constant value, not a callable function" |
| H2 | `derive` | 5 | 0 | 3 | **4** | "a stored, auto-derived attribute value", "generated code" |
| H3 | `k: key` | **18** | 3 | 0 | 0 | |
| H3 | `k: name` | 17 | 2 | 0 | 0 | |
| H3 | `k: attr` | 8 | 0 | 1 | **5** | "receives the attribute's value, not its name" (all five) |
| H3 | `comptime k: key` | 5 | 0 | 1 | 0 | |
| H3 | `static k: key` | 2 | 0 | 3 | 0 | |
| H4 | `fail "m" when C;` | **17** | 2 | 0 | 0 | |
| H4 | `error "m" unless C;` | 14 | 2 | 0 | 0 | |
| H4 | `assert C else "m";` | 10 | 1 | 1 | 1 | "a runtime assertion, or a debug check that gets stripped" |
| H4 | `require C because "m";` | 7 | 0 | 1 | 3 | "a dependency", "a requirement with a note, not the error text" |
| H4 | `refuse "m" when C;` | 2 | 0 | 3 | 1 | "rejecting the author's input or edits" |
| H5 | `template fence(k: key)` | **14** | 1 | 0 | 0 | |
| H5 | `def fence(k: key) -> claim` | 12 | 1 | 0 | 0 | |
| H5 | `claim fence(k: key)` | 10 | 2 | 2 | 2 | "an already-enforced concrete claim", "a claim already checked for one k" |
| H5 | `generic claim fence<K>` | 7 | 1 | 2 | 1 | "generic over types, like Rust or Java" |
| H5 | `claim fence for k: key` | 7 | 0 | 1 | 2 | "a loop applying the claim to every key" |
| H6 | `interface` / `implements` | **18** | 3 | 0 | 0 | |
| H6 | `role` / `plays` | 13 | 1 | 0 | 0 | |
| H6 | `trait` / `impl` | 9 | 0 | 0 | 0 | |
| H6 | `protocol` / `conforms` | 9 | 1 | 1 | 0 | |
| H6 | `class` / `is` | 1 | 0 | 4 | **5** | "inheritance", "io a subclass of crate_node" |
| H7 | declared type | **20** | **5** | 0 | 0 | |
| H7 | schema | 14 | 0 | 0 | 0 | |
| H7 | annotation | 8 | 0 | 0 | 0 | |
| H7 | type hint | 4 | 0 | 3 | **5** | "an optional, unenforced suggestion the checker ignores" (all five) |
| H7 | signature | 4 | 0 | 2 | 0 | |

Per-reader rankings (letters are that reader's rotated order; candidate k is letter (k - r) mod 5 for reader r):

| Reader | H1 | H2 | H3 | H4 | H5 | H6 | H7 |
|---|---|---|---|---|---|---|---|
| r0 | C>A>B>D>E | B>A>C>D>E | A>D>C>B>E | C>B>D>A>E | A>B>C>E>D | B>A>C>D>E | C>D>A>B>E |
| r1 | B>A>C>D>E | A>E>C>B>D | C>E>A>D>B | C>B>A>D>E | D>A>E>C>B | A>B>C>E>D | B>A>C>D>E |
| r2 | A>B>E>C>D | D>E>B>A>C | D>B>A>E>C | D>A>B>E>C | A>C>E>B>D | A>E>B>D>C | A>B>C>E>D |
| r3 | A>E>D>B>C | D>B>C>E>A | C>A>E>B>D | A>E>C>D>B | C>A>D>B>E | A>D>E>C>B | E>A>D>B>C |
| r4 | D>A>B>C>E | D>E>A>C>B | E>B>D>C>A | D>B>E>A>C | C>A>E>D>B | C>B>D>A>E | D>E>B>C>A |

## 5. Error-message rounds

### 5.1 Round E1: 19 messages, 5 readers

Clarity scores (1 to 5) per reader, and the confusions they wrote down.

| Msg | What it reports | Scores | Mean | Every reader's "what went wrong" right? | Confusions written |
|---|---|---|---|---|---|
| M1 | wrong type | 5 5 5 5 5 | 5.0 | 5/5 | none |
| M2 | interface member missing | 5 5 5 5 5 | 5.0 | 5/5 | "which values to use is my choice" |
| M3 | unit mismatch | 5 5 5 5 5 | 5.0 | 5/5 | none |
| M4 | step budget exhausted | 4 4 4 5 4 | **4.2** | 5/5 | "what a step is", "why gap costs about 40 steps", "whether raising eval_steps is the right choice" |
| M5 | ambiguous name | 5 5 5 5 5 | 5.0 | 5/5 | none |
| M6 | fn cycle | 4 4 4 4 4 | **4.0** | 5/5 | "is_leaf's body is not shown, so the break point is unclear"; "suggested fix is vague" |
| M7 | clock read | 4 4 4 5 4 | **4.2** | 5/5 | "debt form and accept syntax are never explained" |
| M8 | author's `fail` | 5 5 5 5 4 | 4.8 | 5/5 | "unclear whether layer or rule is wrong" |
| M9 | out of declared range | 5 5 5 5 5 | 5.0 | 5/5 | none |
| M10 | shadowing | 5 5 5 5 5 | 5.0 | 5/5 | none |
| M11 | wrong arity | 5 5 5 5 5 | 5.0 | 5/5 | none |
| M12 | result not a claim | 4 5 4 5 5 | 4.6 | 5/5 | "difference between a claim and a proposition is not explained" |
| M13 | key argument of the wrong declared type | 5 5 5 5 5 | 5.0 | 5/5 | none |
| M14 | interface attr on a non-implementer | 4 5 5 5 4 | 4.6 | 5/5 | "whether adding implements is wanted"; "implementing would require setting every crate attr; effort unstated" |
| M15 | conflicting declarations | 4 5 5 5 5 | 4.8 | 5/5 | "which interface should own the key" |
| M16 | unbound variable reads an interface attr | 5 5 5 5 5 | 5.0 | 5/5 | none |
| M17 | undeclared key (typo) | 5 5 5 5 5 | 5.0 | 5/5 | none |
| M18 | division by zero deep in a call | 4 4 4 4 4 | **4.0** | 5/5 | "which fix is preferred"; "the `1..` range syntax is unexplained" |
| M19 | super-interface not listed | 5 5 5 5 5 | 5.0 | 5/5 | none |

Mean over the 19: 4.81. Every reader named the right cause for every message (95 of 95). The four under 4.5 were revised, and so were M8, M12 and M14, whose notes named a fixable gap.

### 5.2 Round E2: the 7 revised messages, 3 new readers

| Msg | Change made | Scores | Mean (was) | Confusions left |
|---|---|---|---|---|
| M4 | headline says "needs more than the 1,000,000 steps allowed"; a `cost` line with the exact arithmetic; a `step` line defining a step; one concrete rewrite first, the knob second | 5 5 5 | **5.0** (4.2) | none |
| M6 | both fn bodies shown, the two calls that close the cycle marked with carets | 5 5 5 | **5.0** (4.0) | none |
| M7 | "there is no today at load time: delete this rule"; `accept` glossed as "a dated exception" | 5 5 5 | **5.0** (4.2) | none |
| M8 | a `fix` line naming both places (the value and the `fail` rule) | 5 5 5 | **5.0** (4.8) | "the headline reads like grimble's, though the message is the author's" (fixed in the final version: the headline quotes the author) |
| M12 | a `why` line: "a proposition is a sentence such as `never A uses net`" | 5 4 5 | 4.7 (4.6) | "the `never A: crate_node` binding is unexplained" |
| M14 | two fixes split by the question that decides them ("if repo_support is a crate ...", "if it is not ..."), naming the other attrs | 5 5 5 | **5.0** (4.6) | "needs a decision: is repo_support a crate?" (inherent) |
| M18 | the same split: "if units can never be 0 ...", "if 0 is a real value ..."; `1..` glossed as "1 or more, no upper limit" | 5 4 4 | 4.3 (4.0) | "which fix is right depends on whether zero units is real" (inherent: the reader must decide a fact of the model) |

Lesson recorded in comptime.md 6.3 (rule R9): when the fix depends on a fact only the author knows, the message says which fact decides it and gives one fix per answer.

## 6. Bibliography

Every URL below was fetched by a research subagent on 2027-01-01, unless marked. A fact the main page marks *unverified* had no fetched page behind it.

### 6.1 Compile-time evaluation

- Zig language reference (comptime, `@compileError`, `@setEvalBranchQuota`, memoized comptime calls, "compile-time duck typing"): https://ziglang.org/documentation/master/
- Zig comptime budget error with "called at comptime here" notes: https://codeberg.org/ziglang/zig/issues/31316
- Zig reference-trace notes: https://ziglang.org/download/0.12.0/release-notes.html, https://ziglang.org/download/0.14.0/release-notes.html, https://ziglang.org/download/0.15.1/release-notes.html
- Zig interface proposals and their rejection: https://github.com/ziglang/zig/issues/1268, https://github.com/ziglang/zig/issues/17198
- D CTFE, `static assert`, `static foreach`, `import("file")` behind `-J`: https://dlang.org/spec/function.html, https://dlang.org/spec/expression.html, https://dlang.org/spec/version.html, https://dlang.org/spec/template.html, https://dlang.org/spec/statement.html
- D CTFE with no step budget: https://bugzilla-archive.dlang.org/bugs/14419/; recursion limit message: https://issues.dlang.org/bugs/24107/; `static assert` "instantiated from here": https://lists.puremagic.com/pipermail/digitalmars-d-learn/2021-July/121517.html
- C++ `constexpr`, `consteval`, `static_assert`: https://en.cppreference.com/w/cpp/language/constexpr, https://en.cppreference.com/w/cpp/language/consteval, https://en.cppreference.com/w/cpp/language/static_assert
- Clang `-fconstexpr-steps` (1048576) and `-fconstexpr-depth` (512): https://clang.llvm.org/docs/UsersManual.html; GCC `-fconstexpr-ops-limit` (2^25), `-fconstexpr-loop-limit` (2^18): https://gcc.gnu.org/onlinedocs/gcc/C_002b_002b-Dialect-Options.html; Clang step counter only on jumps: https://lists.llvm.org/pipermail/cfe-commits/Week-of-Mon-20260209/805584.html
- Rust constant evaluation: https://doc.rust-lang.org/reference/const_eval.html; `long_running_const_eval`: https://doc.rust-lang.org/rustc/lints/listing/deny-by-default.html; the hard limit replaced by the lint: https://github.com/rust-lang/rust/pull/103877; post-monomorphization tests: https://rust.googlesource.com/rust/+/HEAD/tests/ui/generics/post_monomorphization_error_backtrace.stderr, https://rust.googlesource.com/rust/+/HEAD/tests/ui/inline-const/const-expr-generic-err.stderr, https://rust.googlesource.com/rust/+/HEAD/tests/ui/consts/timeout.stderr
- Nim compile-time VM and its limits (`maxLoopIterationsVM` 10,000,000, `maxCallDepthVM` 2,000): https://nim-lang.org/docs/manual.html, https://raw.githubusercontent.com/nim-lang/Nim/devel/compiler/options.nim, https://raw.githubusercontent.com/nim-lang/Nim/devel/compiler/vm.nim, https://raw.githubusercontent.com/nim-lang/Nim/devel/compiler/vmdef.nim, https://raw.githubusercontent.com/nim-lang/Nim/devel/compiler/commands.nim, https://raw.githubusercontent.com/nim-lang/Nim/devel/compiler/msgs.nim
- Carbon checked generics vs templates: https://raw.githubusercontent.com/carbon-language/carbon-lang/trunk/docs/design/generics/goals.md, https://raw.githubusercontent.com/carbon-language/carbon-lang/trunk/docs/design/generics/terminology.md, https://raw.githubusercontent.com/carbon-language/carbon-lang/trunk/docs/design/generics/overview.md
- Mojo parameters, `comptime if`/`for`, constraints: https://mojolang.org/docs/manual/parameters, https://mojolang.org/docs/manual/control-flow/, https://mojolang.org/docs/manual/metaprogramming/constraints/
- Jai `#run`: only an unofficial primer exists (https://github.com/BSVino/JaiPrimer/blob/master/JaiPrimer.md); nothing on the main page rests on it
- Lean 4 recursive definitions and termination: https://lean-lang.org/doc/reference/latest/Definitions/Recursive-Definitions/; Idris 2 totality: https://idris2.readthedocs.io/en/latest/tutorial/theorems.html; Agda termination checking: https://agda.readthedocs.io/en/latest/language/termination-checking.html, message sample https://gist.github.com/emilyhorsman/088bde74b31f8b81775838f5d463821f

### 6.2 Total configuration languages

- Dhall: https://dhall-lang.org/, https://docs.dhall-lang.org/discussions/Safety-guarantees.html, https://docs.dhall-lang.org/tutorials/Language-Tour.html, https://github.com/dhall-lang/dhall-lang/blob/master/standard/imports.md, https://github.com/dhall-lang/dhall-lang/blob/master/README.md, https://hackage-content.haskell.org/package/dhall-1.42.3/docs/Dhall-Tutorial.html, Gabriella Gonzalez "Why Dhall advertises the absence of Turing-completeness": https://www.haskellforall.com/2020/01/why-dhall-advertises-absence-of-turing.html
- CUE: https://cuelang.org/docs/reference/spec/, https://cuelang.org/docs/about/, https://cuelang.org/docs/concept/how-cue-enables-data-validation/, https://cuelang.org/docs/howto/mark-a-field-as-required, https://cuelang.org/docs/tour/types/optional/, https://cuelang.org/docs/tour/types/closed/, required fields in v0.6.0: https://github.com/cue-lang/cue/releases/tag/v0.6.0
- Nickel: https://nickel-lang.org/, https://nickel-lang.org/user-manual/typing/, https://nickel-lang.org/user-manual/contracts/, https://nickel-lang.org/user-manual/syntax/, https://github.com/tweag/nickel/blob/master/doc/manual/contracts.md
- Jsonnet: https://jsonnet.org/, https://jsonnet.org/ref/language.html, https://jsonnet.org/ref/spec.html, https://jsonnet.org/articles/design.html, https://jsonnet.org/learning/tutorial.html
- Starlark: https://raw.githubusercontent.com/bazelbuild/starlark/master/spec.md
- Pkl: https://pkl-lang.org/, https://pkl-lang.org/main/current/language-reference/index.html, https://pkl-lang.org/blog/using-types.html, https://github.com/apple/pkl
- Datalog (secondary source): https://en.wikipedia.org/wiki/Datalog

### 6.3 Type annotations and gradual typing

- PEPs: https://peps.python.org/pep-3107/, https://peps.python.org/pep-0484/, https://peps.python.org/pep-0526/, https://peps.python.org/pep-0544/, https://peps.python.org/pep-0586/, https://peps.python.org/pep-0604/, https://peps.python.org/pep-0563/, https://peps.python.org/pep-0649/
- Python glossary ("annotation", "type hint"): https://docs.python.org/3/glossary.html; typing: https://docs.python.org/3/library/typing.html; TypedDict: https://typing.python.org/en/latest/spec/typeddict.html; dataclasses: https://docs.python.org/3/library/dataclasses.html
- mypy: https://mypy.readthedocs.io/en/stable/command_line.html, https://mypy.readthedocs.io/en/stable/error_code_list.html, https://mypy-lang.org/
- pyright: https://raw.githubusercontent.com/microsoft/pyright/main/docs/configuration.md, https://raw.githubusercontent.com/microsoft/pyright/main/docs/mypy-comparison.md, https://raw.githubusercontent.com/microsoft/pyright/main/README.md
- Gradual typing (Siek and Taha 2006): https://research.cs.cornell.edu/tpls/papers/20140224.shtml, https://en.wikipedia.org/wiki/Gradual_typing (the workshop PDF did not parse; venue *unverified*)
- TypeScript: https://www.typescriptlang.org/tsconfig/#strict, https://www.typescriptlang.org/docs/handbook/2/everyday-types.html, https://www.typescriptlang.org/docs/handbook/typescript-in-5-minutes.html
- JSON Schema: https://json-schema.org/understanding-json-schema/about, https://json-schema.org/understanding-json-schema/reference/type, https://json-schema.org/understanding-json-schema/reference/object, https://json-schema.org/understanding-json-schema/reference/annotations
- Clojure spec: https://clojure.org/guides/spec; OCaml signatures: https://ocaml.org/docs/modules

### 6.4 Traits and interfaces

- Rust: https://doc.rust-lang.org/error_codes/E0046.html, https://doc.rust-lang.org/error_codes/E0119.html, https://doc.rust-lang.org/reference/items/implementations.html, https://doc.rust-lang.org/reference/items/traits.html, https://rust-lang.github.io/rfcs/2451-re-rebalancing-coherence.html
- Swift: https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Protocols.md, https://raw.githubusercontent.com/swiftlang/swift/main/test/decl/protocol/conforms/fixit_stub.swift, https://raw.githubusercontent.com/swiftlang/swift/swift-5.0-RELEASE/test/decl/protocol/conforms/fixit_stub.swift
- Haskell: https://downloads.haskell.org/ghc/latest/docs/users_guide/using-warnings.html, https://downloads.haskell.org/ghc/latest/docs/users_guide/exts/instances.html, https://downloads.haskell.org/ghc/latest/docs/users_guide/exts/default_signatures.html, https://errors.haskell.org/messages/GHC-06201/
- Go: https://go.dev/doc/faq, https://go.dev/ref/spec#Interface_types, https://github.com/golang/go/issues/13551
- C++ concepts and concept maps: https://en.cppreference.com/w/cpp/language/constraints, Stroustrup in Overload 92: https://accu.org/journals/overload/17/92/stroustrup_1576/, https://isocpp.org/wiki/faq/cpp0x-concepts-history
- Scala 3: https://docs.scala-lang.org/scala3/reference/contextual/, https://docs.scala-lang.org/scala3/reference/contextual/givens.html, https://docs.scala-lang.org/scala3/reference/changed-features/implicit-conversions.html, https://docs.scala-lang.org/scala3/reference/contextual/relationship-implicits.html, Odersky "Principles for Implicits in Scala 3": https://contributors.scala-lang.org/t/principles-for-implicits-in-scala-3/3072
- Python ABC wording change: https://docs.python.org/3/library/abc.html, https://mail.python.org/pipermail/python-checkins/2022-May/176461.html, https://mail.python.org/pipermail/python-checkins/2022-November/179910.html
- TypeScript: https://www.typescriptlang.org/docs/handbook/2/classes.html, https://www.typescriptlang.org/docs/handbook/type-compatibility.html
- Java: https://docs.oracle.com/javase/specs/jls/se21/html/jls-8.html#jls-8.1.1.1; C#: https://learn.microsoft.com/en-us/dotnet/csharp/misc/cs0535; Kotlin: https://kotlinlang.org/docs/interfaces.html

### 6.5 Error messages

- C++: P0800R0 (Di Bella): http://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/p0800r0.html; GCC concepts output: https://gist.github.com/dexonsmith/040912b08b6b2ee8c203bfc3f003acc4; Clang concepts test: https://sources.debian.org/src/llvm-toolchain-19/1%3A19.1.7-3/clang/test/CXX/temp/temp.param/p10-2a.cpp; Stroustrup "Concepts: The Future of Generic Programming" (announcement; PDF did not parse): https://isocpp.org/blog/2017/01/good-concepts; GCC diagnostic formatting: https://gcc.gnu.org/onlinedocs/gcc/Diagnostic-Message-Formatting-Options.html
- Clang Expressive Diagnostics: https://clang.llvm.org/diagnostics.html
- Rust: https://rustc-dev-guide.rust-lang.org/diagnostics.html, https://rustc-dev-guide.rust-lang.org/diagnostics/error-codes.html, https://doc.rust-lang.org/reference/attributes/diagnostics.html, https://doc.rust-lang.org/error_codes/E0277.html, https://doc.rust-lang.org/error_codes/E0080.html, https://blog.rust-lang.org/2024/05/02/Rust-1.78.0/, https://github.com/rust-lang/rust/pull/119888, https://rust-lang.github.io/rfcs/3368-diagnostic-attribute-namespace.html, https://rust.googlesource.com/rust/+/HEAD/tests/ui/error-codes/E0277.stderr, Argus trait debugger: https://cel.cs.brown.edu/argus/
- Swift (Doug Gregor, mirrored): https://chanhi2000.github.io/bookshelf/douggregor.net/swift-for-cpp-practitioners-4.html; https://github.com/apple/swift-issues/issues/7343
- Go: https://go.googlesource.com/proposal/+/master/design/43651-type-parameters.md, https://github.com/golang/go/issues/41125, https://github.com/golang/go/issues/57564, https://github.com/golang/go/issues/46442, https://github.com/golang/go/issues/63447
- GHC: https://downloads.haskell.org/ghc/latest/docs/users_guide/exts/typed_holes.html, https://downloads.haskell.org/ghc/latest/docs/users_guide/exts/type_errors.html, https://errors.haskell.org/
- Elm (Evan Czaplicki): https://elm-lang.org/news/compiler-errors-for-humans, https://elm-lang.org/blog/compilers-as-assistants, https://github.com/elm/error-message-catalog; Roc: https://github.com/roc-lang/roc/issues/4314
- Lean: https://github.com/leanprover/lean4/pull/2913, https://lean-lang.org/doc/reference/latest/Elaboration-and-Compilation/
- TypeScript: https://www.typescriptlang.org/docs/handbook/2/understanding-errors.html, https://www.typescriptlang.org/play/3-7/syntax-and-messaging/flattened-error-reporting.ts, https://github.com/microsoft/TypeScript/pull/32079, https://github.com/microsoft/TypeScript/issues/25971
- Nim: https://github.com/zevv/npeg/issues/68; D: https://gnu.googlesource.com/gcc/+/e5cfb9cac1d7aba9a8ea73bfe7922cfaff9d61f3/gcc/testsuite/gdc.test/fail_compilation/fail278.d, https://bugzilla-archive.dlang.org/bugs/5738, https://dlang.org/dmd-windows.html
- Usability research: Becker et al. 2019, ITiCSE-WGR, DOI 10.1145/3344429.3372508 (https://iticse19-wg10.github.io); Marceau, Fisler, Krishnamurthi, "Mind Your Language", Onward! 2011 (https://cs.brown.edu/~sk/Publications/Papers/Published/mfk-mind-lang-novice-inter-error-msg/); Traver 2010, DOI 10.1155/2010/602570

### 6.6 Could not verify

- Creator attributions named in the brief but not stated on any fetched page: Andrew Kelley (Zig), Walter Bright (D), Andreas Rumpf (Nim), Chandler Carruth (Carbon), Chris Lattner (Mojo), Marcel van Lohuizen (CUE), Eric Traut (pyright), Anders Hejlsberg as TypeScript's creator (he is the author of TypeScript issue 25971, which is fetched), Jukka Lehtosalo as mypy's creator (he is a PEP 484 author, which is fetched). These are widely reported and not used as evidence for any decision.
- Jai semantics (no primary source exists). Zig's default `-freference-trace` depth. Clang's `-ftemplate-depth` default. Mojo's `constrained[]` (the pages 404'd). The Siek and Taha venue. Pkl's Turing-completeness. Go's type-set error wording. Elm's sample errors (images only).
