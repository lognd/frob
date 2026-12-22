# Measure coverage across languages

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** developer

How-to guide (Diataxis: task). Read this to collect line coverage for Rust,
Python, JavaScript/TypeScript and C# with one flag, merge it into a single lcov
file, and have `frob check` hold each part of the tree to a minimum (rule
COV004). Design background is in [rules.md](../design/shared/rules.md) section 12.9 (native coverage providers). Ticket evidence is
covered in [quickstart.md](quickstart.md) section 6.

## 1. Collect coverage

Coverage rides on evidence capture. Add `--coverage` to
`frob ticket evidence add` for any test provider:

```
frob ticket evidence add '~ABC1234' --provider nextest --ref "-p my-crate" --coverage
frob ticket evidence add '~ABC1234' --provider pytest  --ref "tests/" --coverage
frob ticket evidence add '~ABC1234' --provider vitest  --ref "src/a.test.ts" --coverage
frob ticket evidence add '~ABC1234' --provider dotnet  --ref "cs/Calc.Tests" --coverage
```

Go and Java have no test selection or coverage provider, and C and C++ measure
coverage through the `command` provider (section 7); see the support matrix in [languages](../reference/languages.md#support-matrix).
There is no `--coverage` flag on `frob test run`; the flag lives on
`ticket evidence add`, which runs the tests and then the coverage tool.

| Language | Provider | Tool it needs | Also needs |
| --- | --- | --- | --- |
| Rust | `nextest` | `cargo-llvm-cov` | a root `Cargo.toml` |
| Python | `pytest` | the `[tests] python` interpreter (else the repository's `.venv`, else `coverage` on `PATH`), with pytest-cov installed in it | a `test_*.py` or `*_test.py` file |
| JavaScript/TypeScript | `vitest`, `jest` | `node` | the runner in `node_modules/.bin`; for vitest also `@vitest/coverage-v8` or `-istanbul` |
| C# | `dotnet` | `dotnet` | a project referencing `coverlet.collector` |

Each run writes its own file, `.frob/coverage/<language>.info` (languages:
`rust`, `python`, `javascript`, `csharp`, `cpp`). Paths are normalised to repo-relative
form, and dependency and build-output records (`node_modules`, `bin`, `obj`) are
dropped. Every `.info` file is then merged into the `[coverage] report` file
(default `lcov.info`), which is the one COV004 reads. The evidence record keeps
a summary per language.

A missing tool is recorded as "not run", never as a failure.

## 2. Set thresholds

In `frob.toml`:

```toml
[coverage]
report = "lcov.info"
require_reports = true

[[coverage.threshold]]
scope = "src/**"
line = 75

[[coverage.threshold]]
scope = "py/**"
line = 80
branch = 60
```

`scope` is a file or glob matched against the report's repo-relative paths;
`line` and `branch` are minimum percentages. See
[config](../reference/config/frob.md) for the keys.

## 3. Read COV004

`frob check` reports one finding per threshold that is not met, naming the
scope, the metric, and measured against required:

```
scope `py/**`: line coverage 80.00% (4/5) is below the required 81.00%
```

Two further outcomes, per language that has tests:

- Tool not installed: an Unresolved finding, `<language> coverage not run:
  <tool> is not installed`.
- Tool ran (or a report is otherwise owed) but no report exists, with
  `require_reports = true`: an error, `<language> has tests but no coverage
  report`. Set `require_reports = false` to stop owing reports.

## 4. Unity editor tests

Unity editor (edit-mode and play-mode) coverage is not supported. The C#
provider measures `dotnet test` projects only. It is tracked as ticket
~KDCJJ4K, "Unity editor coverage under the unity provider".

## 5. Tested end to end

`crates/frob/tests/it/coverage_e2e.rs` builds a fixture repository with Rust,
Python, JavaScript and C# tests, feeds each real provider reader a seeded raw
report, merges them, and runs the real `frob check` to assert that COV004
reports every language against its own threshold. The coverage tools
themselves are not run, so the test needs none of them installed.

Why this exists: see the evidence card in [why/frob.md](../why/frob.md#evidence-and-tests).

## 6. Languages without a provider

`frob test run` cannot select tests for Go, Java, C or C++, so it reports that no
tests reach the touched set. Record the language's own test command through the
`command` evidence provider instead. The program must be in `[evidence]
allowed_tools` in `frob.toml`, or the run is refused with `E-EVIDENCE-TOOL`.
Add it to the existing list:

```toml
[evidence]
allowed_tools = ["cargo", "git", "pytest", "vitest", "jest", "dotnet", "python", "mvn"]
```

Then run the command and record the result:

```
frob ticket evidence add '~ABC1234' --provider command --ref "mvn test"
frob ticket evidence add '~ABC1234' --provider command --ref "go test ./..."
```

Use `gradle` or `go` in `allowed_tools` for those projects. Coverage is not
collected for Go and Java runs; `--coverage` applies to the providers in section 1 and to C and C++ (section 7).

## 7. C and C++ (gcov, llvm-cov, lcov)

Build with coverage instrumentation (`--coverage` for gcc or clang's gcov mode,
or `-fprofile-instr-generate -fcoverage-mapping` for llvm-cov), then record
the test command with coverage:

```
frob ticket evidence add '~ABC1234' --provider command --ref "ctest --test-dir build" --coverage
```

`frob` reads, per language `cpp` (file `.frob/coverage/cpp.info`):

- gcov text (`*.gcov`) and gcov JSON (`gcov --json-format`, uncompressed): `gcov -b -c -p`
  is run over every `.gcda` file in the repository and its `*.gcov` output is read.
- `llvm-cov export` JSON (version 2.x), gcov JSON and lcov `.info` files that you
  produce yourself and drop in `.frob/coverage/import/cpp/` (for example
  `llvm-cov export -instr-profile=x.profdata ./tests > .frob/coverage/import/cpp/llvm.json`).

The format is detected from the content. Fail-closed rules: a malformed or
compressed report, an unknown format or version, an ambiguous JSON, a report
with no measured line, or a report whose files are all outside the repository is
an error recorded as a missing report, never empty or full coverage. A line
reported more than once keeps its highest count. Files outside the repository
(system headers) are dropped. Without `gcov` on `PATH` and without an imported
report the language is reported as not run.
