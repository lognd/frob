# Test scope: which code is test code, what it may do by default, and the proof that it does not ship

> **Status:** draft; core decision set by the owner on 2026-12-16 (tests and examples are analysed, small default grant, no arbitrary execution), the rest decided by the coordinator under owner delegation (section 9 lists the few questions left) | **Owner:** grimble | **Audience:** contributor | **Implementation:** planned (this page changes no code) | **Ticket:** 01MA0G55APP2PBADSJV1707WNY

One purpose: give test and example code a small, fixed default authority (loopback network, temp-dir files, random numbers, the clock), require an explicit, independently approved grant or accept for anything more, never accept arbitrary execution in a test, and decide what counts as test code from what the compiler builds, so that no directory, file name or node declaration can move product code into the test rules.

Short names: CAP [capabilities.md](capabilities.md), UC [unknown-callee.md](unknown-callee.md) (the `unknown-callee` atom, being renamed `unbounded-effect`; this page writes `unbounded-effect`), CP [code-proofs.md](code-proofs.md), BD [boundaries.md](boundaries.md), IA [independent-approval.md](independent-approval.md), LANG [LANGUAGE.md](LANGUAGE.md), DF [debt-forms.md](debt-forms.md).

**How this was established.** Code read on `origin/dev-next` at `4703ed4162`; `file:line` cites are to that commit. Nothing was built or run.

## 1. Verdict

1. **Tests and examples are analysed like product code, under a different default.** Every use in a test unit is detected and judged. The `test` profile starts from a small default grant (section 5.1): loopback `net.connect`/`net.listen`, `fs.read`/`fs.write` inside a temp directory, `rng`, `clock`. Everything else, including `process.spawn`, writes outside a temp directory, non-loopback network, secret `env.read` and any `unbounded-effect`, needs an explicit `may ... profile=test` grant or an `accept` with independent approval (IA).
2. **Arbitrary execution in a test is never acceptable.** `eval` and its kin (`exec`, `Function`, `Invoke-Expression`/`iex`) and a spawned shell whose command body is not a literal (`sh -c "$x"`, `cmd /c` with a computed string) are CAP012, an Error that no grant and no accept covers.
3. **What counts as test code is decided from what the compiler builds, never from a path or a name.** A unit is `test` when it is absent from every product compilation under every feature set and platform. Everything else, including everything that cannot be decided, is `prod`. Examples (`[[example]]` targets) are `test` and get exactly the same rules: they are the likeliest place to hide code, so they get no extra latitude.
4. **The profile is a property of the unit, not of the run and not of a node.** The global switches (`GRIMBLE_PROFILE`, `[grimble] profile`, `--profile`) and the `kind test` node are removed.
5. **Defaults per clause.** A `may` or `accept` with no `profile=` covers `prod` only, so product authority never leaks into tests. A `forbid` with no `profile=` applies to both, since removing authority everywhere is the safe default. A `never` with no `profile=` quantifies over `prod` units, so `never grimble uses net` speaks about what ships; `profile=[prod, test]` extends it to tests.
6. **Shipping is checked separately.** The classification proves statically that test units are not compiled into product targets (section 4). At release, `ship-check` compares the built artifacts with the classification (CAP010, CAP014). This proof is independent of the test grants: a test unit is held to its grants, and it must also be absent from the product.
7. **Reachability alone does not make code test code.** A `pub` helper in a non-test module that only tests call is compiled into the product and ships. It is `prod`. The fix is in the code: `#[cfg(test)]`, or a crate that only `[dev-dependencies]` name (3.3).

## 2. What the code does today

| Fact | Where | Problem |
|---|---|---|
| The run's profile can be set for every use by `GRIMBLE_PROFILE` or `[grimble] profile` | `crates/grimble-bind/src/caps.rs:3281` `profile_of` | one environment variable judges all product code under `test`; reported as weakening, but still a bypass |
| A node declared `kind test` judges its owned code under `test` | `caps.rs:3303` `node_profile`, `model.rs:456` | ownership is by selector, so `owns "crates/**/tests/**"` is a directory exclusion; a file under `tests/` that `#[path]` pulls into the library gets the test profile |
| `is_test_unit` decides "is a test" by path (`tests/`, `test_*`, `.spec.`) or by a `tests`/`test` module segment | `crates/grimble-bind/src/eval.rs:166`, `crates/gob-symbols/src/test_path.rs:50, 64` | names, not compilation; fine for SYS010 evidence, never for scope |
| Rust `#[test]`-like attributes set `ATTR_TEST` from the attribute text | `crates/gob-symbols/src/rust.rs:3939`, `crates/gob-languages/src/rust_attrs.rs:211` | sound for `#[test]`; an attribute macro that merely looks like a test attribute is trusted |
| Python sets `ATTR_TEST` on any function whose name starts with `test` | `crates/gob-symbols/src/python.rs:1285` | a name; a product module can define `test_connection()` |
| `[dev-dependencies]` are visible to a file unless its path contains `/src/` | `crates/gob-symbols/src/graph.rs:340` `linked_crates` | a path heuristic for what is a cargo target question |
| The repository's tests are granted six atoms by a policy over directory globs | `design/caps/test_scaffolding.grmb` (`crates/*/{tests,benches,examples}/**`, `crates/*/src/**::tests.**`, `crates/gob-testsupport/**`) | the directory exclusion the owner rejects, and unreviewed `process.spawn` and `fs.write` for every test |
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

`[grimble] ship = ["frob", "grimble", "crunk"]` may narrow the bin roots to named packages or binaries. A narrowed root set is an assumption until the release check of 4.2 confirms it (CAP014). This is how a fuzz package's binaries become `test`: by being shown absent from the release, not by living under `fuzz/`. Once `test`, they are held to the test grants like any test.

### 3.2 Rust: from targets and cfg, never from paths

1. **Targets.** Read each manifest the way cargo does (`[lib]`, `[[bin]]`, `[[test]]`, `[[bench]]`, `[[example]]`, autodiscovery with `autotests`, `autobenches`, `autoexamples`, `autobins`, each target's `path`). `test`, `bench` and `example` targets are test roots. When cargo is available (CI), `cargo metadata --no-deps` is the authority and a disagreement with our reading is CAP013 for the whole package.
2. **Module trees.** From each target root, walk `mod x;`, `#[path = "..."] mod x;` and `include!("...")`. A file reached from any product root is product-compiled, whatever directory it lies in: `#[path = "../tests/helper.rs"] mod h;` in `lib.rs` makes `tests/helper.rs` product. A non-literal `#[path]` or `include!` (`include!(concat!(env!("OUT_DIR"), ...))`) in a product module makes every file of that package that is not otherwise decided `prod`.
3. **cfg gates.** An item (and everything inside it) is test-gated iff its `#[cfg(P)]` predicate is false whenever `test` is false, for every assignment of every other cfg atom: substitute `test = false` in P and check that the result is unsatisfiable (the formulas are small; enumerate). So `cfg(test)`, `cfg(all(test, unix))` and `cfg(not(not(test)))` gate; `cfg(any(test, feature = "testing"))`, `cfg(debug_assertions)` and `cfg(not(feature = "x"))` do not (CAP011 names the first form, since it looks like a gate and is not).
4. **Test attributes.** `#[test]` and `#[bench]` items are removed by rustc outside test builds: test-gated. An attribute macro counts only if a pinned row in the core-effects pack says it expands to `#[test]` (`tokio::test`, `rstest`, `test_case`, ...). Any other attribute whose text looks like a test attribute is `prod` and CAP013 names it, because an attribute macro can emit anything.
5. **Crates.** A workspace crate no product root reaches through `normal` or `build` edges is `test` (for example `gob-testsupport`, named only in `[dev-dependencies]`). A crate reached by both kinds of edge is `prod`.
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

A call-graph rule would have to prove a negative over dynamic dispatch, function values and every downstream crate of a library. A compile-gating rule needs none of that, and rustc already pushes authors there with `dead_code`. CAP015 (Info) points at a `prod` unit whose only static callers are test units and suggests `#[cfg(test)]` or a dev-only crate.

### 3.4 Other languages, briefly

| Language | Product set | Test set | Fail-closed cases |
|---|---|---|---|
| Python | the modules of the built distribution: the wheel's `RECORD`; statically, the package set of the build backend's config (setuptools `packages`/`find`, hatch, poetry `packages`) plus every module a product module imports | modules outside the product set that the pytest configuration collects (`testpaths`, `python_files`) and what only they import; `conftest.py` outside the package | a backend config not understood (every module is `prod`); a `test_*` function in a shipped module (`prod`: the name is ignored); a packaged `tests` package (`prod`) |
| TypeScript and JavaScript | the closure over static imports from `package.json` `exports`, `main`, `module`, `bin`, `types`, intersected with `files`; the authority is `npm pack --dry-run --json` | files jest or vitest collect (`testMatch`, `include`) and what only they import | a `*.test.ts` reached from an entry point is `prod`; vitest in-source blocks (`if (import.meta.vitest)`) are `prod`, since stripping depends on bundler config |
| C#, Go, others | target and project structure (`IsTestProject`; `_test.go` is a Go compiler rule and counts) | test projects and Go `_test.go` files | anything else `prod` until a row is written |

Shell scripts, CI workflows and other files that no build target compiles are `prod`. They run on CI with real credentials (`release.yml` publishes the release); they are not test code.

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
- **A2, macros.** A proc-macro's expansion is not seen. Its output is product when the call site is, so this cannot move code into `test`; it can only hide effects, which UC already treats as `unbounded-effect` (in a test unit: not in the default grant, so it needs an approved accept).
- **A3, the build is clean.** A test with a granted `fs.write` outside temp, or with `process.spawn`, could replace a binary in `target/release/` before packaging. The release artifact must be built in a job or workspace where no test runs between build and packaging, or be rebuilt and compared by digest. frob's release flow states this as a requirement; grimble cannot see it. The small default grant narrows this risk but does not remove it.
- **A4, the CI host.** The test grants bound what detectors see. Effects the detectors miss (a gap in a language's detector table) are still possible on the machine that runs the tests; the CI sandbox (no release secrets in test jobs, egress policy) remains the last line.
- **A5, doctests.** Doc comment examples are compiled as separate test crates. Their bodies are not analysed today; they are `test` and outside the product, and they are a known detector gap.

## 5. The `.grmb` surface

### 5.1 The default test grant

The default is pack data in core-effects (`policy test_default`), pinned by `grimble.packs.lock` and applied to every `test` unit. Widening it is a pack change and shows as lock drift. It reads:

```grmb
policy test_default {
  may rng;
  may clock;
  may net.connect(host="127.0.0.1", host="::1", host="localhost", port="*");
  may net.listen(host="127.0.0.1", host="::1", host="localhost", port="*");
  may fs.read(tmp="**");
  may fs.write(tmp="**");
}
```

- **Loopback** means a literal `127.0.0.0/8` address, `::1` or `localhost`. A listener on `0.0.0.0`, `::` or a computed address is not loopback. A non-literal host is Unresolved and fails closed (CAP001, Error).
- **Temp directory** is a value-provenance rule, not a path glob. A path is inside temp when it is built from a temp source by joins of literal components with no `..`. Temp sources include `std::env::temp_dir()`, `tempfile::{tempdir, TempDir, NamedTempFile, Builder}` and their `.path()`, Python `tmp_path`/`tmp_path_factory`/`tempfile.*`, and Node `os.tmpdir()`/`fs.mkdtemp`. A helper returning such a path is followed within the fold budget (CAP 5). Past the budget, or for a path from a parameter or the environment, the use is Unresolved: it needs a grant. LANG 7.1 gains the `tmp` root for the `fs` path slot (slice 2).
- Every other atom, and every use these slots do not cover, is CAP001 at Error under the test profile. That includes non-loopback network, which is an Error and not a Warn.

### 5.2 What a test needs beyond the default, and who approves it

| Use in a test unit | Form | IA class and tier |
|---|---|---|
| spawn a known program: `git`, the crate's own binary (`env!("CARGO_BIN_EXE_frob")` resolves to the slot value `target:frob`) | `may process.spawn(program="git") profile=test because="...";`, `may process.spawn(program="target:frob") profile=test because="...";` | `grant-high` (IA 4), so an independent approver at the `human` tier, which IA decision 3 lets an independent reviewer principal satisfy |
| spawn a program whose name is computed | `accept CAP001 atom="process.spawn" at="FILE::SYMBOL" reason=... ` with independent approval | `accept`, `review`; the packet shows the call site |
| write or read outside temp (checked-in fixtures, a corpus) | `may fs.read(path="crates/grimble-bind/tests/corpus/**") profile=test because="...";` | `grant`, `dual` |
| non-loopback network | `may net.connect(host="api.example.com") profile=test because="...";` | `grant-high` (an open host is never allowed in a test) |
| a secret `env.read` | `may env.read(name="X_TOKEN") profile=test because="...";` | `grant-high` |
| `unbounded-effect` | a site-pinned UC vouch (`accept CAP001 atom="unbounded-effect" at=... reason=...`) | `accept`, `review`; UC 6 rules apply unchanged |
| arbitrary execution (CAP012) | none: no grant or accept is loaded (MDL038) | - |

**CLI integration tests that spawn need vouches.** frob, grimble and crunk test their CLIs by running the built binary and `git` against a fixture repository. That is legitimate and stays. Each node that does it carries `process.spawn(program="target:NAME")` and `process.spawn(program="git")` grants with `profile=test`, approved once by an independent principal. Each grant is site-free (scope comes from the class, not from `at`), and it is reapproved when its fingerprint changes. A test that composes its argv from fixtures is fine. A test that hands a computed string to a shell is CAP012.

### 5.3 Forms and model rules

```grmb
node grimble : trusted {
  owns "crates/grimble-*/**";                                   // tests stay owned; nothing is excluded
  use test_scaffolding;                                         // the repository's approved test grants (7.1)
}

claim grimble_has_no_network {
  never grimble uses net;                                       // prod units: the default
}

claim domain_pure_even_in_tests {
  never "src/domain/**" uses net profile=[prod, test];          // opt in to tests
}
```

| Form | Rule |
|---|---|
| `may`, `accept` with no `profile=` | `prod` units only (changed from "all profiles", CAP 11) |
| `forbid` with no `profile=` | both profiles; `profile=test` or `profile=prod` narrows it |
| `never` with no `profile=` | `prod` units; `profile=test` or `[prod, test]` widens it |
| `may ... profile=test` within `test_default` | redundant: MDL036 (Warn) |
| `accept` on a test unit for a use within `test_default` | redundant: MDL036 (Warn) |
| `may eval profile=test`, a shell spawn grant with a non-literal body, an `accept CAP012` | MDL038 (Error): refused, not loaded |
| profile names | exactly `prod` and `test`; any other is MDL016 (a misspelt profile makes a grant inert today, `model.rs:42`) |
| `node x { kind test; }` | removed (pre-v1, no alias): MDL037 |
| `GRIMBLE_PROFILE`, `[grimble] profile`, `--profile`, `--all-profiles` | removed; a set value is a config error naming this page |

`grimble explain class SYMREF` prints the reason chain for one unit: the targets that compile its file, the module path from each root, the cfg predicate and its evaluation, or the reason it stayed `prod`.

## 6. Rules

| Id | Name | Severity | Fires when |
|---|---|---|---|
| CAP001 | (existing) | per pack table; Error for every test-profile use outside its grants | a test use outside `test_default` and the node's `profile=test` grants; message says "(test profile)" |
| CAP010 | `test-leak` | Error, P+ | a product unit resolves to a `test` unit, or `ship-check` finds a `test` unit in a shipped artifact |
| CAP011 | `test-gate-leaky` | Warn | a `cfg` predicate mentions `test` but is satisfiable with `test = false`; the item is `prod` |
| CAP012 | `test-arbitrary-exec` | Error, no exception form | a test unit uses `eval` (any `kind`, including `iex`/`Invoke-Expression`), or spawns a shell (`sh`, `bash`, `cmd`, `powershell`, `pwsh`, ... from a pack row) whose command body is not a literal |
| CAP013 | `class-undecided` | Info, counted as Unresolved in status | a unit is `prod` only because its class could not be decided |
| CAP014 | `ship-unverified` | Warn at check, Error at release | `[grimble] ship` narrows the product roots and no passing `ship-check` covers the release |
| CAP015 | `test-only-caller` | Info | a `prod` unit's only static callers are test units |
| MDL036 | `test-grant-redundant` | Warn | a `profile=test` grant, or an accept on a test unit, inside `test_default` |
| MDL037 | `test-node-kind` | Error | `kind test` on a node |
| MDL038 | `test-arbitrary-exec-excused` | Error | a grant or accept that would cover a CAP012 use |

CLAIM004 quantifies over the subject's `prod` units unless the claim names `test`. SYS010 keeps using `is_test_unit` to recognise test evidence; scope never uses it.

### 6.1 The cheat bank

Each row is an attempt to give product code test latitude, or to give a test more than it was approved for. The slice 2 fixtures cover each row.

| Attempt | Outcome |
|---|---|
| put the effectful file under `tests/` and `#[path]` it into `lib.rs` | `prod` |
| `include!` the file from a product module, or from `build.rs` | `prod`; a computed `include!` makes the package's undecided files `prod` (CAP013) |
| gate the item `#[cfg(any(test, feature = "fast"))]` | `prod`; CAP011 |
| write a crate-local attribute macro `#[test_helper]` | `prod`; CAP013 |
| name the function `test_upload` (Python) or the file `upload.test.ts` | `prod` unless the distribution excludes it and only test roots import it |
| hide a `process.spawn` in an example | the example is `test`; the spawn needs an approved grant (CAP001) |
| `sh -c "$CMD"` or `eval(src)` in a test | CAP012; no exception is loaded (MDL038) |
| write `tmp.join("../../.git/hooks/pre-commit")` | the `..` drops temp provenance: CAP001 |
| bind a test listener on `0.0.0.0` | not loopback: CAP001 Error |
| declare `kind test`, or set `GRIMBLE_PROFILE=test` | MDL037; config error |
| move a helper to a dev-only crate, then add it to `[dependencies]` | the `normal` edge makes it `prod` |
| point a `[patch]` or `path` dependency at a crate under `tests/` | `prod` by the edge |
| make a test write the shipped binary in `target/release/` | needs an approved `fs.write` outside temp; assumption A3 covers the rest |
| declare `ship = ["frob"]` to drop `grimble` from the product | CAP014 until `ship-check` passes |

### 6.2 Interactions with the other pages

- **UC.** An `unbounded-effect` in a test unit is outside the default grant and needs a site-pinned vouch with independent approval. UC 9 question 5 is answered: true test uses get `profile=test` grants at the IA tier of their class (5.2). There is no `kind test` node, and no grant falls to a lower tier because it is in a test.
- **CP.** A `never` certificate (CP 3) records the class of each quantified unit and the classifier version, so a reclassification reopens it like a code change.
- **BD.** A boundary's enforcer and port must be `prod`. An enforcer resolved to a test unit is CAP010. Negative tests cited as evidence stay test units.
- **IA.** New subjects: `profile=test` grants (by atom class, 5.2) and `[grimble] ship` (`grant`, `dual`). The default grant is pack data, not a model subject.
- **Capability matrix.** A cell shows test uses in a separate column (`test: n uses, m outside grants`), so the product verdict is not diluted and test findings stay visible.

## 7. Implementation plan

**Slice 1: the profile is a unit property (model and binder, no classifier yet).** Remove the global profile sources (`caps.rs:3281`), `kind test` (MDL037) and `node_profile` (`caps.rs:3303`). Apply the per-clause defaults of 5.3 and `profile=` on `never`. Restrict profile names to `prod`/`test`. Until slice 2 every unit is `prod`, so verdicts only get stricter. Tests: `GRIMBLE_PROFILE=test` is a config error. `kind test` is MDL037. `never ... profile=[prod, test]` round-trips through the formatter. A profile-less `forbid` applies to a unit forced to `test` in a unit test.

**Slice 2: the Rust classifier and the test default.** In gob-symbols: target discovery from manifests (the reader of `crates.rs`), the module-tree walk with `#[path]` and `include!`, cfg evaluation by substitution, pinned test-attribute rows, and crate classes from the `normal`/`build` versus `dev` closure. `linked_crates` (`graph.rs:340`) takes the file's class instead of its `/src/` prefix. In grimble-bind: CAP001 and CLAIM004 read the class. Add `test_default` to core-effects, the temp-provenance fold, the `tmp` root and `target:NAME` program values. Add CAP010 to CAP013, CAP015, MDL036, MDL038 and `grimble explain class`. Corpus fixtures under `crates/grimble-bind/tests/corpus/`:

| Fixture | Expected |
|---|---|
| `scope_cfg_test_mod`: a loopback listener in `#[cfg(test)] mod tests` under `never N uses net` | `test`; within the default; the claim holds |
| `scope_pub_helper`: the same listener in a `pub fn` only `tests/` calls | `prod`; CLAIM004 refutes; CAP015 |
| `scope_path_into_lib`, `scope_include_into_lib`, `scope_build_rs_include` | `prod` |
| `scope_include_computed` | every undecided file `prod`; CAP013 |
| `scope_cfg_any_feature` | `prod`; CAP011 |
| `scope_cfg_all_unix`, `scope_cfg_not_not` | `test` |
| `scope_fake_test_attr`, `scope_autotests_off` | `prod`; CAP013 |
| `scope_test_target_in_src`: `[[test]] path = "src/it.rs"`, also `mod it;` in `lib.rs` | `prod` |
| `scope_dev_only_crate`, `scope_dev_and_normal_crate`, `scope_dev_proc_macro` | `test`, `prod`, `test` |
| `scope_test_tempdir`: `tempdir()?.path().join("a.txt")` written | allowed |
| `scope_test_dotdot`: the same path joined with `..` | CAP001 |
| `scope_test_egress`: a `#[test]` connecting to `example.com`; `scope_test_any_addr`: a listener on `0.0.0.0` | CAP001 Error each |
| `scope_test_spawn_git`: spawn `git` with and without a `profile=test` grant | CAP001, then clean |
| `scope_test_shell_dynamic`, `scope_test_eval`, and each with a grant or accept | CAP012; MDL038 refuses the exception |
| `scope_example_spawn`: an example spawning a program | CAP001 (examples get the same rules) |

**Slice 3: dogfood.** Rewrite `design/caps/test_scaffolding.grmb`: drop every `at` directory glob, add `profile=test`, delete the `clock` grant (default), narrow `fs.write` and `fs.read` to what remains outside temp (checked-in corpora, by path), narrow `process.spawn` to `program="git"` and `program="target:*"`, and keep `env.read` (by name) and `thread`. Each surviving grant goes through independent approval at its tier. Remove from `design/model.grmb` only the accepts inside the default grant: lines 46 and 86 (`rng` in `crunk/tests/it/parity.rs` and `grimble-ci/tests/rules.rs`), 89 (`rng`, `grimble-bind/src/tickets.rs::tests.event_sourced`) and 90 (`rng`, `grimble-bind/tests/it/accept_hygiene.rs::with_open_ledger_ref`). The `ffi` accepts (43, 44, 57, 58, 84) and the `stdio.write` accepts (47, 48, 87) stay. They are false matches through unresolved receivers, and they go when UC resolves those receivers, not through this page. `never grimble uses net` must report the same verdict on product units as before. Fix `capabilities.md:11` and CAP 11 to point here.

**Slice 4: the release check.** `grimble ship-check`, CAP014 and `[grimble] ship`, wired into frob-release after the cut and before tags, with requirement A3 recorded there. Once `ship = ["frob", "grimble", "crunk"]` is verified, the fuzz package's bins become `test`. That removes accept 115 (`clock`, `fuzz/fuzz_targets/directives.rs`). Accepts 118 (`env.read`) and 120 (`ffi`) stay, now judged under the test profile. The eight accepts on `.github/scripts/`, `.github/workflows/release.yml` and `packaging/smoke/` (114, 116, 117, 119, 121 to 124) stay: those files are not tests.

**Slice 5: Python and TypeScript.** The rows of 3.4 and the temp sources of 5.1. `python.rs:1285` stops setting `ATTR_TEST` from a name alone; pytest collection decides. Add `exec`, `Function` and `iex` rows to CAP012 where the pack lacks them.

### 7.1 The repository after slice 3

| Today | After slice 3 |
|---|---|
| `policy test_scaffolding`: six `may` over directory globs, no review | `profile=test` grants with no `at`, narrowed by argument, each independently approved |
| 12 `accept CAP001` on Rust test code | 4 `rng` accepts removed; 8 `ffi`/`stdio.write` false matches stay for UC |
| `never grimble uses net` counts grimble's tests | counts grimble's `prod` units only |
| `gob-testsupport` granted through a path glob | `test` because only `[dev-dependencies]` name it; held to the same test grants |
| a helper under `tests/` pulled into a library by `#[path]` gets the scaffolding grants | `prod` |

Order: slices 1 to 3 are one milestone. Slice 4 lands before the next release that ships with a narrowed `ship`. Slice 5 waits until a Python or TS product is modelled.

## 8. Decisions taken here, with the alternative rejected

| Decision | Rejected alternative | Why |
|---|---|---|
| A small default (loopback, temp, `rng`, `clock`); everything else granted and approved (owner) | test units hold every atom | tests run on machines with credentials and write near the release artifact; an unreviewed spawn is the cheapest place to hide an effect |
| Arbitrary execution in tests has no exception form (owner) | allow it with a `grant-high` approval | an approved `eval` makes every other grant meaningless |
| Examples get the test rules unchanged (owner) | examples as product, or exempt | they are not built into the release, but they are the likeliest hiding place |
| Class from targets and cfg | directories, file names, a `kind test` node, call-graph reach | names are forgeable; reach cannot be proved over dispatch and library API |
| `may`/`accept` default to `prod`; `forbid` to both | one default for every clause | authority must not leak into tests; removing authority may |
| Undecided means `prod` | undecided means Unresolved for the class | a class is a scope: `prod` keeps every finding, the fail-closed outcome |
| Temp by value provenance | a temp path glob (`/tmp/**`) | the temp root differs per platform and run, and a glob invites `..` |

## 9. Open questions for the owner

1. **`thread`, `stdio.write` and non-secret `env.read` in the default.** Your list leaves them out, so each test that starts a thread, prints, or reads `CARGO_MANIFEST_DIR` at run time needs a grant. Keep them out (stricter, more grants), or add them to `test_default`?
2. **Cross-crate test helpers.** A test-support API in a published library (the `feature = "test-util"` pattern) stays `prod`. Confirm that such helpers belong in a dev-only crate.

## 10. Summary of changes in this revision

- **Core decision reversed.** Test units no longer hold every atom. `test_default` grants loopback `net.connect`/`net.listen`, `fs.read`/`fs.write` under temp by value provenance, `rng` and `clock`.
- **Everything else needs approval.** Every other test use needs a `profile=test` grant or an accept, approved independently at its IA tier (5.2). CLI integration tests that spawn `git` or their own binary carry approved `process.spawn` grants.
- **New CAP012 (`test-arbitrary-exec`).** `eval`/`iex` and dynamic-body shells in tests are an Error. MDL038 refuses any grant or accept for them.
- **Examples** get the same rules. Non-loopback network in tests is a CAP001 Error. The old CAP012 Warn is gone.
- **Clause defaults.** `may`/`accept` default to `prod`, `forbid` to both profiles and `never` to `prod`. MDL036 now flags only grants and accepts inside the default.
- **Accepts removed.** Slice 3 removes only the four `rng` accepts (`design/model.grmb` lines 46, 86, 89, 90) and rewrites `test_scaffolding` without globs. Slice 4 removes the fuzz `clock` accept (115). The `ffi`, `stdio.write`, `env.read` and CI accepts stay.
- **Unchanged.** The compiled-target classification, the `ship-check` proof and its stated assumptions.
