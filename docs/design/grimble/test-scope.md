# Test scope: which code is test code, what it may do, and the proof that it does not ship

> **Status:** draft, decided by the coordinator under owner delegation (section 9 lists the few questions left) | **Owner:** grimble | **Audience:** contributor | **Implementation:** planned (this page changes no code) | **Ticket:** 01MA0G55APP2PBADSJV1707WNY

One purpose: let test code spawn processes, write files, read the clock, draw random numbers, bind loopback sockets and call what the binder cannot resolve, without one `accept` per site and without excluding a directory, so that a `never N uses A` claim speaks about what ships and a bad actor cannot hide product code by putting it under `tests/`.

Short names: CAP [capabilities.md](capabilities.md), UC [unknown-callee.md](unknown-callee.md) (the `unknown-callee` atom, being renamed `unbounded-effect`; this page writes `unbounded-effect`), CP [code-proofs.md](code-proofs.md), BD [boundaries.md](boundaries.md), IA [independent-approval.md](independent-approval.md), LANG [LANGUAGE.md](LANGUAGE.md), DF [debt-forms.md](debt-forms.md).

**How this was established.** Code read on `origin/dev-next` at `4703ed4162`; `file:line` cites are to that commit. Nothing was built or run.

## 1. Verdict

1. **Test code may do anything, on one condition: the classification that calls it test code is made from what the compiler builds, never from a path or a name.** A unit is `test` when it is absent from every product compilation under every feature set and platform. Everything else, including everything that cannot be decided, is `prod`. Section 3 is the rule.
2. **The profile is a property of the unit, not of the run and not of a node.** The global switches (`GRIMBLE_PROFILE`, `[grimble] profile`, `--profile`) and the `kind test` node are removed. No path, node or environment variable can move product code into the test profile.
3. **No new catalogue, no new atoms, no new node kind.** The `test` profile grants every atom. A subset would be theatre: a test that may `process.spawn` or reach an `unbounded-effect` can already do everything else, so a narrower list buys review cost and no safety. The `.grmb` surface shrinks to two existing forms with `profile=test`: `forbid ATOM profile=test` (tighten tests) and `never N uses A profile=test` (extend a claim to tests). `may ... profile=test` becomes redundant and is removed.
4. **A clause with no `profile=` means `prod`.** This reverses CAP 11 ("a clause with no `profile` applies in all profiles"). `never grimble uses net` then says what the owner means: the grimble product never uses the network. Its tests' loopback listeners do not refute it.
5. **Shipping is checked, not assumed.** Statically, the classification itself is the proof that test units are not compiled into product targets (section 4). At release, the built artifacts are compared with the classification (CAP010); a mismatch is an Error and an unverified narrowing is a Warn.
6. **Reachability alone does not make code test code.** A `pub` helper in a non-test module that only tests call is still compiled into the product and still ships (as library API, or as code the linker may keep). It is `prod`. The fix is in the code: gate it with `#[cfg(test)]` or move it to a crate that only `[dev-dependencies]` name. This is the one place this page departs from the owner's framing ("reachable only from test roots"); section 3.3 gives the reasons.

## 2. What the code does today

| Fact | Where | Problem |
|---|---|---|
| The run's profile can be set for every use by `GRIMBLE_PROFILE` or `[grimble] profile` | `crates/grimble-bind/src/caps.rs:3281` `profile_of` | one environment variable judges all product code under `test`; reported as weakening, but still a bypass |
| A node declared `kind test` judges its owned code under `test` | `caps.rs:3303` `node_profile`, `model.rs:456` | ownership is by selector, so `owns "crates/**/tests/**"` is a directory exclusion; a file under `tests/` that `#[path]` pulls into the library gets the test profile |
| `is_test_unit` decides "is a test" by path (`tests/`, `test_*`, `.spec.`) or by a `tests`/`test` module segment | `crates/grimble-bind/src/eval.rs:166`, `crates/gob-symbols/src/test_path.rs:50, 64` | names, not compilation; used by SYS010 evidence (fine) and must never be used for scope |
| Rust `#[test]`-like attributes set `ATTR_TEST` from the attribute text | `crates/gob-symbols/src/rust.rs:3939`, `crates/gob-languages/src/rust_attrs.rs:211` | sound for `#[test]`; an attribute macro that merely looks like a test attribute is trusted |
| Python sets `ATTR_TEST` on any function whose name starts with `test` | `crates/gob-symbols/src/python.rs:1285` | a name; a product module can define `test_connection()` |
| `[dev-dependencies]` are visible to a file unless its path contains `/src/` | `crates/gob-symbols/src/graph.rs:340` `linked_crates` | a path heuristic for what is a cargo target question |
| The repository's tests are granted six atoms by a policy over directory globs | `design/caps/test_scaffolding.grmb` (`crates/*/{tests,benches,examples}/**`, `crates/*/src/**::tests.**`, `crates/gob-testsupport/**`) | the directory exclusion the owner rejects |
| 23 `accept CAP001` in `design/model.grmb` sit on test, fuzz, smoke or CI files | `design/model.grmb:43-48, 57-58, 84-90, 114-124` | 12 are Rust test code; the rest are fuzz targets, CI scripts and a workflow |
| CLAIM004 counts every use owned by the node, test or not | `caps.rs:5095` `claim004` | `never grimble uses net` would be refuted by a loopback test listener |
| CAP says the profile "comes from the use's file path" | `capabilities.md:11` | stale: the code refuses file names (`caps.rs:3295`); this page replaces both |

## 3. The classification rule

### 3.1 Definition

Each unit gets one class, `prod` or `test`. A unit is `test` **iff it is decided that no product compilation contains it**. A product compilation is any compilation of a target that is shipped or that a shipped target links, under any feature set and any platform. A unit that any product compilation contains is `prod`. A unit whose membership cannot be decided is `prod` (fail closed, CAP013 lists it). Directory names, file names and function names are never inputs.

Product roots, derived with no configuration:

- every `bin`, `cdylib`, `staticlib` target of every package;
- every `lib` and `proc-macro` target of a package that can be published (`publish` is not `false`), since any downstream may depend on it normally;
- every `lib` and `proc-macro` target reached from a root by a `normal` or `build` dependency edge, including `[target.'cfg(..)'.dependencies]` of every platform, with every feature on (features are additive and a downstream user may enable any);
- the build script (`build.rs`) of every package in that closure (it runs on the builder and may write code into `OUT_DIR`).

`[grimble] ship = ["frob", "grimble", "crunk"]` may narrow the bin roots to named packages or binaries. A narrowed root set is an assumption until the release check of section 4.2 confirms it (CAP014). This is how a fuzz package's binaries leave the product: by being shown absent from the release, not by living under `fuzz/`.

### 3.2 Rust: from targets and cfg, never from paths

1. **Targets.** Read each manifest the way cargo does (`[lib]`, `[[bin]]`, `[[test]]`, `[[bench]]`, `[[example]]`, autodiscovery with `autotests`, `autobenches`, `autoexamples`, `autobins`, each target's `path`). `test`, `bench` and `example` targets are test roots. When cargo is available (CI), `cargo metadata --no-deps` is the authority and a disagreement with our reading is CAP013 for the whole package.
2. **Module trees.** From each target root, walk `mod x;`, `#[path = "..."] mod x;` and `include!("...")`. A file reached from any product root is product-compiled, whatever directory it lies in: `#[path = "../tests/helper.rs"] mod h;` in `lib.rs` makes `tests/helper.rs` product. A non-literal `#[path]` or `include!` (`include!(concat!(env!("OUT_DIR"), ...))`) in a product module makes every file of that package that is not otherwise decided `prod`.
3. **cfg gates.** An item (and everything inside it) is test-gated iff its `#[cfg(P)]` predicate is false whenever `test` is false, for every assignment of every other cfg atom: substitute `test = false` in P and check that the result is unsatisfiable (the formulas are small; enumerate). So `cfg(test)`, `cfg(all(test, unix))` and `cfg(not(not(test)))` gate; `cfg(any(test, feature = "testing"))`, `cfg(debug_assertions)` and `cfg(not(feature = "x"))` do not (CAP011 names the first form, since it looks like a gate and is not).
4. **Test attributes.** `#[test]` and `#[bench]` items are removed by rustc outside test builds: test-gated. An attribute macro counts only if a pinned row in the core-effects pack says it expands to `#[test]` (`tokio::test`, `rstest`, `test_case`, ...). Any other attribute whose text looks like a test attribute is `prod` and CAP013 names it, because an attribute macro can emit anything.
5. **Crates.** A workspace crate no product root reaches through `normal` or `build` edges is test (for example `gob-testsupport`, named only in `[dev-dependencies]`). A crate reached by both kinds of edge is `prod`.
6. **Generated code.** Code a proc-macro or build script emits into a product compilation is product, whatever it was copied from. Files a test writes into the source tree (snapshots, generated modules) are analysed as what they are on the next run.

7. **Per-configuration names.** When a name has a test-gated definition and another one (`#[cfg(test)] fn now()` beside `#[cfg(not(test))] fn now()`, or `#[cfg_attr(test, path = "fake.rs")]` beside the default module file), the binder resolves product callers against the product definitions only, and walks every `cfg_attr(..., path = ...)` alternative; the alternative selected when `test` is false is product.
8. **Patched dependencies.** `[patch]` and `[replace]` entries and `path` dependencies are edges like any other: a crate under a `tests/` directory that a normal dependency points to is `prod`.

The compiler enforces the rest: a product item cannot name a `#[cfg(test)]` item outside a test build, so test-gated code is unreachable from product roots by construction. If the binder ever observes a product unit resolving to a test unit, the classification is wrong; CAP010 fires and the callee's file is reclassified `prod`.

### 3.3 Why "reached only from tests" is not enough

| Case | Reached from product roots | Compiled into product | Class |
|---|---|---|---|
| `#[cfg(test)] mod tests { fn helper() }` | no | no | `test` |
| `pub fn make_fixture()` in `src/support.rs`, called only from `tests/` | no | yes: it is library API | `prod` |
| private `fn only_for_tests()` in a bin crate, no `cfg` | no (rustc warns `dead_code`) | yes, unless the linker drops it; nothing guarantees that | `prod` |
| a function stored in a table or passed as a value | undecidable without whole-program points-to | yes | `prod` |

A call-graph rule would have to prove a negative over dynamic dispatch, function values and every downstream crate of a library. A compile-gating rule needs none of that, and rustc already pushes authors there with `dead_code`. CAP015 (Info) points at a `prod` unit whose only static callers are test units and suggests `#[cfg(test)]` or a dev-only crate; its effects keep counting until the code moves.

### 3.4 Other languages, briefly

| Language | Product set | Test set | Fail-closed cases |
|---|---|---|---|
| Python | the modules of the built distribution: the wheel's `RECORD`; statically, the package set of the build backend's config (setuptools `packages`/`find`, hatch, poetry `packages`) plus every module a product module imports | modules outside the product set that the pytest configuration collects (`testpaths`, `python_files`) and what only they import; `conftest.py` outside the package | a backend config not understood (every module is `prod`); a `test_*` function in a shipped module (`prod`: the name is ignored); a computed import from product (already `eval(import)` there); a packaged `tests` package (`prod`) |
| TypeScript and JavaScript | the closure over static imports from `package.json` `exports`, `main`, `module`, `bin`, `types`, intersected with `files`; the authority is `npm pack --dry-run --json` | files jest or vitest collect (`testMatch`, `include`) and what only they import | a `*.test.ts` reached from an entry point is `prod`; vitest in-source blocks (`if (import.meta.vitest)`) are `prod`, since stripping depends on bundler config |
| C#, Go, others | target and project structure (`IsTestProject`, `_test.go` is a compiler rule in Go and counts) | test projects and Go `_test.go` files | anything else `prod` until a row is written |

Shell scripts, CI workflows and other files that no build target compiles are `prod`. They run on CI with real credentials (`release.yml` publishes the release); they are not test code, and nothing in this page widens them.

## 4. The proof that test code does not ship

### 4.1 What is established statically

| Property | How | Strength |
|---|---|---|
| A `test` unit is in no product compilation, for any feature set or platform | 3.1 and 3.2: targets, module trees with `#[path]` and `include!`, cfg evaluated with `test = false` and every other atom free, dependency edges by kind | a proof relative to rustc and cargo semantics and to our reading of the manifests (A1, A2) |
| No product unit calls a `test` unit | follows from the above, and is checked on every run (CAP010 on a violation) | a consistency check of the classifier itself |
| A product dependency is not a dev-only crate | `normal`/`build` closure versus `dev` edges (`crates/gob-symbols/src/crates.rs:36, 318` already computes both) | exact, given the manifests |
| A cfg that only looks like a gate is reported | CAP011 on `any(test, ...)` and kin | exact |
| Units we could not place are listed, never passed | CAP013, counted in `grimble status` | exact |

### 4.2 What needs the built artifact (release check)

The release job (frob-release, after the cut, before tags) runs `grimble ship-check`:

1. For each shipped Rust binary or library: build with the release profile, read its symbol table (v0 or legacy demangled), map symbols to units, and require that the intersection with the `test` set is empty. A hit is CAP010 at Error and blocks the release. This is a refutation check only: inlining, LTO and stripping erase symbols, so absence of a symbol proves nothing. It catches a classifier bug that leaks a whole function.
2. For each shipped source distribution (Python wheel, npm tarball): list the files and require that no file holds a `test` unit. For these languages this is the proof itself, because the shipped thing is the source.
3. For a `[grimble] ship` declaration: every shipped artifact must come from a declared root; a declared narrowing with no passing check is CAP014 (Warn at check, Error at release).

### 4.3 What stays an assumption (honest limits)

- **A1, tools.** rustc removes `#[cfg(test)]` and `#[test]` items outside test builds; cargo builds what its target model says. We model both; we do not verify the compiler.
- **A2, macros.** A proc-macro's expansion is not seen. Its output is product when the call site is, so this cannot move code into `test`; it can only hide product effects, which UC already treats as `unbounded-effect`.
- **A3, the build is clean.** Test code runs with full authority on the machine that runs it. A test can write into `target/release/` and replace the binary that is about to be packaged. The release artifact must therefore be built in a job or workspace where no test runs between build and packaging, or be rebuilt and compared by digest. frob's release flow states this as a requirement; grimble cannot see it.
- **A4, the CI host.** Granting every atom to tests says nothing about what tests may do to the CI runner: read secrets, reach the network, poison caches. That is the CI sandbox's job (no release secrets in test jobs, egress policy). CAP012 is a hygiene signal, not a control.
- **A5, doctests and benches built by tools we do not parse** are treated as their target kind says; their bodies are not analysed.

## 5. The `.grmb` surface

Nothing new is required. Every test unit is judged under the `test` profile, which grants every atom; every other unit under `prod`, which is today's deny-by-default. The forms that mention tests:

```grmb
node grimble : trusted {
  owns "crates/grimble-*/**";                       // tests stay owned; nothing is excluded
  forbid net.connect except net.connect(host="127.0.0.1", port="*") profile=test;   // optional tightening
}

claim grimble_has_no_network {
  never grimble uses net;                           // prod units only: the default
}

claim domain_pure_even_in_tests {
  never "src/domain/**" uses net profile=[prod, test];   // opt in to tests
}
```

| Form | Rule |
|---|---|
| no `profile=` on `may`, `forbid`, `provides`, `accept`, `never` | applies to `prod` units only (changed from "all profiles") |
| `profile=test` on `forbid` | removes authority from test units; a test use it matches is CAP001 |
| `profile=test` or `profile=[prod, test]` on `never` | the claim also quantifies over the subject's test units |
| `may ... profile=test` | redundant (test units hold every atom): MDL036 Warn in slice 1, Error once the repository has none |
| `accept CAP001 ...` on a test unit | redundant unless a `forbid ... profile=test` produced the finding: MDL036 |
| profile names | exactly `prod` and `test`; any other name is MDL016 (a misspelt profile today makes a grant inert, `model.rs:42`) |
| `node x { kind test; }` | removed (pre-v1, no alias): MDL037 with the fix "delete the kind; test code is found from targets" |
| `GRIMBLE_PROFILE`, `[grimble] profile`, `--profile`, `--all-profiles` | removed; a set value is a config error naming this page |

IA effect: test units need no grants, so UC open question 5 (grants on `trusted` nodes at the `human` tier, or a `kind test` node at `dual`) disappears. A `forbid ... profile=test` is a tightening and needs no approval; removing one is `grant-high` as today. `[grimble] ship` is a `grant`-class subject (it narrows the product), tier `dual`.

`grimble explain class SYMREF` prints the reason chain for one unit: the targets that compile its file, the module path from each root, the cfg predicate and its evaluation, or the reason it stayed `prod`.

## 6. Rules

| Id | Name | Severity | Fires when |
|---|---|---|---|
| CAP010 | `test-leak` | Error, P+ | a product unit resolves to a `test` unit (classifier inconsistency), or `ship-check` finds a `test` unit in a shipped artifact |
| CAP011 | `test-gate-leaky` | Warn | a `cfg` predicate mentions `test` but is satisfiable with `test = false` (`any(test, feature = "x")`); the item is `prod` |
| CAP012 | `test-egress` | Warn (see question 2) | a test unit's `net.connect` targets a host that is not loopback, or a host that cannot be read |
| CAP013 | `class-undecided` | Info, counted as Unresolved in status | a unit is `prod` only because its class could not be decided: non-literal `#[path]`/`include!`, an unpinned test-like attribute macro, a file no target compiles, a manifest cargo reads differently |
| CAP014 | `ship-unverified` | Warn at check, Error at release | `[grimble] ship` narrows the product roots and no passing `ship-check` covers the current release |
| CAP015 | `test-only-caller` | Info | a `prod` unit's only static callers are test units: suggests `#[cfg(test)]` or a dev-only crate |
| MDL036 | `test-grant-redundant` | Warn, then Error | `may ... profile=test`, or an `accept` on a test unit that no `forbid ... profile=test` explains |
| MDL037 | `test-node-kind` | Error | `kind test` on a node |

CAP001 and CLAIM004 change only in scope: each use is judged under its unit's class; CLAIM004 quantifies over the subject's `prod` units unless the claim names `test`. A finding on a test unit says "(test profile)" in its message. SYS010 keeps using `is_test_unit` to recognise test evidence; scope never uses it.

### 6.1 The cheat bank: each way to pass product code off as test code, and what stops it

Each row is an attempt by an author who wants a product effect to escape a `never` claim or a grant. The outcome column is what this page guarantees; the fixtures of slice 2 cover each row.

| Attempt | Outcome |
|---|---|
| put the effectful file under `tests/` and `#[path]` it into `lib.rs` | the file is in the library's module tree: `prod` |
| `include!` the file from a product module, or from `build.rs` | `prod`; a computed `include!` makes the package's undecided files `prod` (CAP013) |
| gate the item `#[cfg(any(test, feature = "fast"))]` and enable `fast` in the release | `prod` under every feature set; CAP011 names the gate |
| gate it `#[cfg(not(feature = "release"))]` and never set the feature in CI | `prod`: the predicate is satisfiable with `test` false |
| write a crate-local attribute macro `#[test_helper]` that keeps the item | `prod`: only pinned macros count; CAP013 |
| name the function `test_upload` in Python, or the file `upload.test.ts` | `prod` unless the distribution excludes it and only test roots import it |
| declare the code's node `kind test` | MDL037; the kind has no effect |
| set `GRIMBLE_PROFILE=test` in the CI job | refused at load; the profile is per unit |
| move the helper to a workspace crate named only in `[dev-dependencies]`, then add it to `[dependencies]` too | the `normal` edge makes the crate `prod` |
| point a `[patch]` or `path` dependency at a crate under `tests/` | `prod` by the edge |
| make a test write the shipped binary in `target/release/` | outside static reach; assumption A3 and the release job's clean build cover it |
| make a test rewrite a source file that is then committed | the committed file is analysed as product on the next run |
| put the effect in a doc comment's example | doctests are separate test crates: never product |
| hide the call behind a function value stored in a table | the unit holding it is classed by compilation, not by reach: no change |
| declare `ship = ["frob"]` to drop `grimble` from the product | CAP014 until `ship-check` passes; the check fails if `grimble` is in the release |

### 6.2 Interactions with the other pages

- **UC.** An `unbounded-effect` in a test unit is covered by the test profile and needs no vouch. In a `prod` unit nothing changes: the UC rules stand. UC 9 question 5 is answered by section 5: no grants are needed on tests, so neither the `human` tier nor a `kind test` node.
- **CP.** A `never` certificate (CP 3) lists its quantified unit set. It now records the class of each unit and the classifier version, so a reclassification (a file moved into a product module tree) reopens the certificate the same way a code change does.
- **BD.** A boundary's enforcer and its port must be `prod`. An enforcer resolved to a test unit is a binding error (the product would ship without it), reported as CAP010. Negative tests cited as a boundary's evidence stay test units; evidence is not scope.
- **IA.** No new subject class except `[grimble] ship` (`grant`, `dual`). The test profile is pack data pinned by `grimble.packs.lock`, so widening it is a pack change and shows as lock drift.
- **Evidence (SYS010, ES).** Recognising a test as evidence keeps its own rules. A `#[test]` in `src/` is both evidence and a `test` unit. A function called `test_*` in a shipped Python module is still `prod`, even when a model cites it as evidence.
- **Capability matrix.** A cell shows test uses in a separate column (`test: n uses`) rather than merging them into the product verdict, so a reader sees both and the product verdict is not diluted.

## 7. Implementation plan

**Slice 1: the profile is a unit property (model and binder, no classifier yet).** Remove the global profile sources (`caps.rs:3281`), `kind test` (MDL037), `node_profile` (`caps.rs:3303`); no-`profile=` means `prod`; `profile=` on `never`; profile names `prod`/`test` only; MDL036 at Warn. Until slice 2 every unit is `prod`, so verdicts can only get stricter. Tests: a model with `GRIMBLE_PROFILE=test` set judges product code under `prod`; `kind test` is MDL037; `may x profile=test` is MDL036; `never ... profile=[prod, test]` parses and round-trips through the formatter.

**Slice 2: the Rust classifier.** In gob-symbols: target discovery from manifests (reusing the manifest reader of `crates.rs`), module-tree walk with `#[path]` and `include!`, cfg evaluation by substitution, the pinned test-attribute rows, crate classes from the `normal`/`build` versus `dev` closure. `linked_crates` (`graph.rs:340`) takes the file's class instead of its `/src/` prefix. In grimble-bind: CAP001 and CLAIM004 read the class; CAP010, CAP011, CAP012, CAP013, CAP015; `grimble explain class`. Corpus fixtures, one directory each, under `crates/grimble-bind/tests/corpus/`:

| Fixture | Expected class of the effectful unit |
|---|---|
| `scope_cfg_test_mod`: a loopback listener in `#[cfg(test)] mod tests` under a `never N uses net` claim | `test`; the claim holds |
| `scope_pub_helper`: the same listener in a `pub fn` only `tests/` calls | `prod`; CLAIM004 refutes; CAP015 |
| `scope_path_into_lib`: `#[path = "../tests/h.rs"] mod h;` in `lib.rs` | `prod` |
| `scope_include_into_lib`: `include!("../tests/h.rs")` in `lib.rs` | `prod` |
| `scope_include_computed`: `include!(concat!(env!("OUT_DIR"), "/x.rs"))` | every undecided file `prod`; CAP013 |
| `scope_cfg_any_feature`: `#[cfg(any(test, feature = "testing"))]` | `prod`; CAP011 |
| `scope_cfg_all_unix` and `scope_cfg_not_not`: `cfg(all(test, unix))`, `cfg(not(not(test)))` | `test` |
| `scope_fake_test_attr`: `#[my_macros::test]` with no pinned row | `prod`; CAP013 |
| `scope_autotests_off`: `autotests = false` and a file in `tests/` no target names | `prod`; CAP013 |
| `scope_test_target_in_src`: `[[test]] path = "src/it.rs"`, also `mod it;` in `lib.rs` | `prod` |
| `scope_build_rs_include`: `build.rs` includes a file under `tests/` | `prod` |
| `scope_dev_only_crate` and `scope_dev_and_normal_crate` | `test`, then `prod` |
| `scope_dev_proc_macro`: a proc-macro crate named only in `[dev-dependencies]` | `test` |
| `scope_test_egress`: a `#[test]` connecting to `example.com` | allowed; CAP012 |
| `scope_forbid_in_tests`: `forbid process.spawn profile=test` and a test that spawns | CAP001 "(test profile)" |

**Slice 3: dogfood.** Delete `design/caps/test_scaffolding.grmb` and its four `use test_scaffolding;` lines. Remove the twelve Rust-test accepts of `design/model.grmb`: lines 43, 44, 46, 47, 48 (crunk and crunk-spec `tests/it`), 57, 58 (frob-release `tests/it`), 84, 86, 87 (grimble-ci `tests/rules.rs`), 89 (`grimble-bind/src/tickets.rs::tests.event_sourced`, `rng`) and 90 (`grimble-bind/tests/it/accept_hygiene.rs::with_open_ledger_ref`, `rng`); the last two are the decided-use `rng` accepts of the tip commit. `never grimble uses net` must report the same verdict on product units as before the slice. Any `prod` unit the deletion uncovers (a helper the scaffolding globs were hiding) is a finding to fix in code, not to accept. Fix `capabilities.md:11` and CAP 11 to point here.

**Slice 4: the release check.** `grimble ship-check` (symbols for Rust, file lists for source distributions), CAP014 and `[grimble] ship`; wire it into frob-release after the cut and before tags, and record requirement A3 there. With `ship = ["frob", "grimble", "crunk"]` verified, the fuzz package's bins become `test`, removing accepts 115, 118 and 120 (`fuzz/fuzz_targets/*`). The eight accepts on `.github/scripts/`, `.github/workflows/release.yml` and `packaging/smoke/` (114, 116, 117, 119, 121, 122, 123, 124) stay: those files are not tests, and they are false matches for UC to fix.

**Slice 5: Python and TypeScript.** The rows of 3.4: package sets from backend config and `package.json`, collection from pytest, jest and vitest config, import closure, and the wheel and tarball lists in `ship-check`. `python.rs:1285` stops setting `ATTR_TEST` from a name alone; pytest collection decides.

### 7.1 The repository after slice 3

| Today | After slice 3 |
|---|---|
| `policy test_scaffolding` with six `may` over directory globs, used by four nodes | deleted; no clause mentions tests |
| 12 `accept CAP001` on Rust test code, each with an owner, a date and a review | deleted; the uses are in `test` units |
| `never grimble uses net` counts grimble's tests | counts grimble's `prod` units only |
| `gob-testsupport` granted through a path glob | `test` because only `[dev-dependencies]` name it; if a product crate ever adds it to `[dependencies]`, every effect in it becomes a product finding |
| a helper under `tests/` pulled into a library by `#[path]` gets the scaffolding grants | `prod`, judged like any library code |
| 3 fuzz accepts, 8 CI-script and workflow accepts | 3 fuzz accepts go in slice 4; the other 8 stay (not tests) |

Order: 1, 2, 3 are one milestone (slice 1 alone only tightens; slice 3 is where the noise goes away). 4 before the next release that ships a narrowed `ship`. 5 when a Python or TS product is modelled.

## 8. Decisions taken here, with the alternative rejected

| Decision | Rejected alternative | Why |
|---|---|---|
| Test units hold every atom | a test catalogue (a subset of atoms, or test-only atoms) | `process.spawn` or one `unbounded-effect` already reaches every effect; a subset only moves the accepts |
| Class from targets and cfg | class from directories, file names, a `kind test` node, or a call-graph reach | names are forgeable; reach cannot be proved over dispatch and library API |
| No `profile=` means `prod` | keep "all profiles" | the default claim must be about the product; tests opt in |
| Undecided means `prod` | undecided means Unresolved for the class | a class is a scope, not a verdict: `prod` keeps every finding visible, which is the fail-closed outcome |
| Examples are `test` | examples are product | cargo does not build them in a release build and no dependent links them; a repository that ships one (`cargo install --example`) names it in `ship` |
| Remove the global profile switches | keep them as reported weakenings | one environment variable that judges all product code as test is a bypass; reporting it does not close it |

## 9. Open questions for the owner

1. **Examples.** Section 8 classes `[[example]]` targets as `test`. Do you want them `prod` by default instead (stricter, and every example's effects need grants)?
2. **CAP012 severity.** A test reaching a non-loopback host is a Warn here. Error would force every test that talks to a real service to carry a `may net.connect(host=...) profile=test` grant, a form this page otherwise removes. Keep Warn?
3. **Cross-crate test helpers.** A test-support API in a published library (the `feature = "test-util"` pattern) stays `prod` under this page. Confirm that the answer for such helpers is a dev-only crate, not a softer class.

## 10. Summary

Test code may do anything because, and only when, it is shown not to be in the product. "Test" is decided from what the compiler builds: cargo targets and their module trees (following `#[path]` and `include!`), `cfg` predicates evaluated with `test` false, test attributes whose expansion is pinned, and dependency edges by kind. Directory and file names are never inputs. Anything not decided is product. The profile becomes a property of each unit. The global switches and the `kind test` node go. A clause with no `profile=` means product. The `test` profile grants every atom, so tests need no grants and no accepts. `forbid ... profile=test` and `never ... profile=test` are the only test-related forms left. A `pub` helper that only tests call is still product: gate it or move it to a dev-only crate. The static classification proves absence relative to rustc and cargo semantics. A release check compares the built artifacts with it (CAP010, CAP014). Clean builds and CI sandboxing stay stated assumptions. Slices 1 to 3 delete the `test_scaffolding` policy and twelve test accepts, including the two `rng` accepts at `design/model.grmb:89-90`. Slice 4 removes the three fuzz accepts.
