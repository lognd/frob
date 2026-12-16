# grimble user guide: model files, check, fmt and the first rules

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** user

Tutorial (Diataxis: learning). You will describe a small program as a model
(nodes, a flow between them, a capability grant), run `grimble check` against
it, read the findings and fix them. It takes about ten minutes and needs `git`
and `grimble` ([install](../../README.md#install)). The example code is Rust;
grimble also reads Python, TypeScript, Go, C#, CSS and HTML.

Every command block below marked `sh` is run against a real repository by the
test `crates/frob/tests/it/doc_commands.rs`, so it stays true. The `sh` blocks
assume a POSIX shell; on Windows see [On Windows (PowerShell)](#on-windows-powershell).
Run step 1 in a new, empty directory.

## Words you need

- **Model**: a tree of `.grmb` files that says what the system is meant to be:
  who owns which files, what may flow where, which capabilities a part may
  use. grimble checks the repository against it.
- **Node**: a part of the system. It `owns` files or symbols by glob, has a
  trust level (`trusted` below) and `may` grants capability atoms such as
  `fs.read`. Anything not granted is denied, and that includes code no node
  owns: an observed capability use in an unowned file is a `CAP001` error. Give
  the code an owner with the grants it needs, or list it in `[check] exclude`.
- **Flow**: data moving from one node to another, with a `label` (here
  `Secret` or `Public`) and a `rate`. A node's `clearance` is the highest label
  it may hold.
- **Boundary**: a point where a label changes, for example `declassify`.
- **Rule family**: rules share an id prefix (`MDL`, `SYS`, `CAP`, `FLOW`, ...).
  `--only` selects by family or by single id.

## 1. Make a repository and initialise grimble

```sh
git init -b main
mkdir src design
printf '/// Read the notes file.\npub fn run() -> String {\n    std::fs::read_to_string("notes.txt").unwrap_or_default()\n}\n' > src/lib.rs
git add -A && git commit -m "seed"
grimble init
git add -A && git commit -m "chore: grimble init"
```

`init` is safe to repeat. It writes `grimble.toml` with every knob at its
default, ignores `.grimble/` and seeds `design/model.grmb`. Once `grimble.toml`
exists, `frob check` also runs the grimble rules: in a repository with no
function in a parsed language, DUP004 examines zero subjects, a required
unresolved, and `frob check` exits 1 (E-NEGATIVE). Add a source file with
functions, or remove `grimble.toml`, to clear it. The seeded model is:

```text
grimble = "2";
module model;
```

The first line is the version header, the second names the module. The
`[grimble] models` key in `grimble.toml` lists the root model files (default
`design/model.grmb`); other `.grmb` files are loaded only when a root
`use`s them (MDL019 names the ones nothing reaches). `grimble doctor
--text` shows how each model file parsed and the state of `grimble.toml`.

## 2. First check

```sh
grimble check --text
```

An empty model passes (exit 0) and reports no errors on the Rust file above.
A Python or shell project is different: the `LOG` rules (not the model) judge
the code itself, so a script that calls `print` or `echo` fails the first
check with `LOG001` (direct output) and `LOG002` (the program configures no
logging crate) before you have written any model. Either route the output
through a logger, list the scripts that print on purpose under `[log] exempt`
in `grimble.toml` (and the logging layer's own files under `[log] modules`), or
waive a single line with `frob:waive LOG001 <reason>`. On the Rust file above it also prints one `unresolved` line ("4 rule/language pair(s) have no detector for rust": `ERR003`, `PAIR001`, `RES001`, `TYPING004`, so the file "cannot be judged"); it does not fail the gate. `check` prints the findings and
exits 1 when any is at or above `fail_on` (default `error`; override with
`--fail-on error|none`; `warn` and `advisory` were retired and are a usage error). The empty-model pass holds for this Rust file only: in a Python, TypeScript or shell project the code rules (`LOG001` for a `print` or `echo`, for example) run before any model exists and can fail the first check. Fix the code, or waive the finding with `frob:waive RULE reason` where the output is intended. Add `--text` for a human view, or pipe
the output for the JSON envelope.

## 3. Write a model

Replace the model with two nodes and a flow. It is written compactly on
purpose:

```sh
cat > design/model.grmb <<'EOF'
grimble = "2";
module model;
node app : trusted {
  clearance Secret;
  owns "src/**";
}
node store : trusted {
  clearance Public;
  owns "design/**";
  owns "grimble.toml";
  owns ".gitignore";
}
flow save : app -> store {
  label Secret;
  rate 1 req/s;
}
EOF
grimble fmt --check || test $? -eq 1
grimble fmt
grimble fmt --check
```

`grimble fmt` rewrites every `.grmb` file in its canonical (alpha-normal)
form; `--check` only reports and exits 1 on a difference, which is what you
run in CI. Here the first `--check` reports the file, `fmt` fixes it, and the
second `--check` is clean.

`grimble check` never reports style: a `.grmb` file that is not in `fmt` form
passes `check` and is caught only by `grimble fmt --check`, so run both in CI.

## 4. Read the findings

```sh
grimble check --text || test $? -eq 1
```

Three errors come back (the third, `SYS004`, is explained in step 5). A `FLOW001` error: the flow `save` carries `Secret`
into `store`, whose clearance is `Public`, and nothing declassifies it. And a
`CAP001` error: `src/lib.rs` reads a file, and `app` has no `fs.read` grant.
Findings print as `path:line:col: severity RULE message`; a finding with no
single source line prints without a location.

Use `--only` to look at one family or one id while you work; each rule has a
page under [../reference/rules/](../reference/rules/):

```sh
grimble check --text --only FLOW || test $? -eq 1
grimble check --text --only CAP001 || test $? -eq 1
grimble check --text --only MDL
```

## 5. Fix them

The data really is allowed to leave: declare a boundary that lowers the label,
and grant the capability the code uses.

```sh
cat > design/model.grmb <<'EOF'
grimble = "2";
module model;

node app : trusted {
  clearance Secret;
  owns "src/**";
  may fs.read because="reads the notes file";
}

node store : trusted {
  clearance Public;
  owns "design/**";
  owns "grimble.toml";
  owns ".gitignore";
}

flow save : app -> store {
  label Secret;
  rate 1 req/s;
}

/// only the scrubbed copy of the secret leaves
boundary scrub declassify save : Secret -> Public;
EOF
printf '\n[rules.SYS004]\nseverity = "off"\nreason = "the flow binds no code yet"\n\n[rules.PLAN005]\nseverity = "off"\nreason = "the guide repository has no tests yet"\n' >> grimble.toml
grimble fmt
grimble check --text
git add -A && git commit -m "feat: model the app and store"
```

The check now exits 0. `SYS004` (the flow binds no code on
either end yet) is an error, so the script turns it off with a reason in the
`[rules.SYS004]` block until the code lands (the `scrub` boundary has no
`verified_by` test either, so `PLAN005` is turned off the same way until a test
exercises it). To bind the flow when it does,
name the code at each end inside the flow (`producer "src/app.rs::save";` and
`consumer "src/store.rs::put";`), or put `// grimble:binds design:flow/save
role=producer` (and `role=consumer`) above the function; then delete the
`[rules.SYS004]` block. `grimble ack flow/save` attests a flow only once both
ends are bound. What remains is an unresolved
`SYS013` edge (a call grimble could not place between owners); it does not
fail the gate unless `fail_on_unresolved` (default `required`) says to.

## The rule families an adopter turns on first

Everything below runs in a plain `grimble check`; the knobs are in
[../reference/config/frob.md](../reference/config/frob.md) under `[grimble]`.

| Family | What it catches | Start here |
|---|---|---|
| `MDL` | The model itself is malformed: syntax errors, bad references (MDL006), a missing include (MDL002), unreachable files (MDL019), no root (MDL021). | Always on; fix these first. |
| `SYS` | Model and code disagree: files nobody owns (SYS001), a binding that matches no code (SYS004), public units no node owns (SYS005, needs `[grimble] modeled`). | `strict = true` turns SYS001 and SYS005 into errors. |
| `CAP` | Code uses a capability its node does not grant, or code no node owns uses one at all (CAP001) or a node grants one nothing uses (CAP002). CAP005: a new or widened `may` grant no attester has approved. | Add `may ATOM;` to the node, or remove the use. For CAP005 a person listed in frob.toml `[evidence] attesters` runs `grimble ack --grants --reason "why"` and commits `grimble.grants.toml`. |
| `FLOW` | A label above the destination's clearance (FLOW001), an endorse missing on a flow into a higher-trust node (FLOW002), no rate on a foreign flow (FLOW003). | Add a `boundary`, change a `clearance`, or add a `rate`. |
| `CLAIM` | A `claim` (`noflow`, `reach`) that the declared flows refute (CLAIM001). | Write claims for the guarantees you care about. |
| `CYCLE`, `LARGE`, `DEAD` | Architecture: crates that import each other, functions longer than `large_lines` (default 400), unreferenced private functions. | Tune `[grimble] large_lines`; 0 turns LARGE001 off. DUP001 (copied blocks) is tuned by `dup_min_tokens` (50) and `dup_min_occurrences` (3). `dup_scan` (false; `GRIMBLE_DUP_SCAN=1`) enables DUP005, the whole-repo structural clone scan the nightly dup-scan workflow runs. `profile` names the active grant profile for `profile=` grants (empty: judged per file path; `GRIMBLE_PROFILE` overrides). `default_proof` (`L1`) is the rung of a claim with no `proof` clause; above `L1` such a claim needs `evidence` or `assumed` (CLAIM003). |
| `PATH` | Code that hard-codes host paths or joins paths with a literal separator. | Pass paths as their own arguments. |

Each rule has a generated page under
[../reference/rules/](../reference/rules/) with a firing and a clean example.

Your own rules need no setup: every `rules/**/*.grl` file next to `grimble.toml`
(what `grimble rule new` scaffolds) runs in `grimble check` and its findings are
reported like any other rule's. A file that does not compile is a warning that
names it, and its rules do not run; `grimble rule check PATH` prints the
diagnostics. A rule with a `lang` reads only files of that language; `lang *`
reads every project language.

## When something is refused

A usage error such as `E-CHECK-ONLY` names the bad `--only` value; an unknown
word is neither a family nor an id. `grimble doctor --text` is the first thing
to run when `check` says a model file did not parse.

## Serving the model to an MCP client (`grimble serve`)

`grimble serve` runs grimble as a read-only MCP server on stdin and stdout.
It offers three tools, `check`, `graph` and `explore` (one node by `id`), and
reads the repository in the directory it was started in (or `--cwd DIR serve`).

Every launch mints a new random token and prints it once on stderr, never on
stdout:

```text
grimble serve: token <64 hex digits>
```

The client that launches the process reads that line from stderr and then puts
the token in `params._meta.token` of every request that has an `id`, for
example:

```text
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{"_meta":{"token":"<token>"}}}
```

A request with no token, an empty one or a wrong one is refused with JSON-RPC
error `-32001` ("unauthorized: bad or missing token") whatever its method, so
a client that has not read the token yet learns nothing. Notifications get no
reply. The token changes on every launch, so it cannot be written into a
client's static configuration: the client has to launch `grimble serve` itself
and capture stderr. A client that only wires up stdout sees `-32001` on its
first request. Design background is in
[cli-contract.md](../design/shared/cli-contract.md) (decision D29).

## On Windows (PowerShell)

The `sh` blocks above assume bash or zsh (or Git Bash, or WSL). In Windows
PowerShell 5.1 (no `&&`, no heredocs) the same steps are below; the `grimble`
commands are identical. Run them in an empty directory.

```powershell
# step 1
git init -b main
mkdir src, design
Set-Content src/lib.rs @'
/// Read the notes file.
pub fn run() -> String {
    std::fs::read_to_string("notes.txt").unwrap_or_default()
}
'@
git add -A; git commit -m "seed"
grimble init
git add -A; git commit -m "chore: grimble init"

# step 3: write the model with a here-string (the closing '@ is at column 0), then format it
Set-Content design/model.grmb @'
grimble = "2";
module model;
node app : trusted {
  clearance Secret;
  owns "src/**";
}
node store : trusted {
  clearance Public;
  owns "design/**";
  owns "grimble.toml";
  owns ".gitignore";
}
flow save : app -> store {
  label Secret;
  rate 1 req/s;
}
'@
grimble fmt --check   # exit 1 here means "would change"; that is expected
grimble fmt
grimble check --text  # exit 1: the FLOW001 and CAP001 findings of step 4

# step 5: after rewriting design/model.grmb as shown there
Add-Content grimble.toml "`n[rules.SYS004]`nseverity = `"off`"`nreason = `"the flow binds no code yet`"`n`n[rules.PLAN005]`nseverity = `"off`"`nreason = `"the guide repository has no tests yet`""
```

A non-zero exit does not stop a PowerShell script; read `$LASTEXITCODE` when
a step must pass.

## Watching grants grow

Give every `may` a reason (`because="..."` or `ticket="..."`); one without is an MDL008 error.
`grimble status` prints grant count and file breadth per node and, against the commit that last
changed `grimble.lock`, names every grant that widened.

It also separates coverage from enforcement. A node that grants every registered atom at one broad
glob (`tests/**`, `scripts/**`) is listed as a declared trust zone, with the files it covers; zones
may overlap and a shared file is counted once. Nodes with no code-owning selector (and that are not
`kind external`) are listed as ungated: no capability check judges them. Manual tests (`manual because=`) are listed with their reason. Prefer argument-scoped
grants such as `may net.connect("api.example.com")` over blanket ones.
A whole-node grant without `at` is scoped to the node's `owns` selectors.

Grant arguments are enforced. Each argument is typed by its atom: `fs.*` takes path globs
(`"config/**"`, no `..`), `net.*` takes `host[:port]` patterns (`"api.example.com:443"`,
`"*.example.com"`, no scheme or `@`), `process.env` takes a variable name and `process.spawn` a
binary name; anything else is an MDL008 error. A use passes only if the argument it calls with is a
literal (or a constant, concatenation or `(host, port)` pair of literals) that matches a granted
argument. A literal outside them is CAP001 naming both; an argument the binder cannot resolve
statically is reported Unresolved, never clean. Paths are compared as written (symlinks are not
followed). A grant with no argument allows any.

## Manual tests

A manual test is a check a person performs, because no runner can. `grimble status`
ends with a `manual tests:` section that lists each one with the reason it is not run
by a machine. Below: how to read that list, how to declare a manual test, and
how to run each one.

### Read the listing

```text
grimble status --text
...
manual tests: 1
  manual: t_hand because needs a person at the console
```

Each row is `manual: <test anchor> because <reason>`. Rows are ordered by anchor.
`grimble status` (without `--text`) returns the same rows as `manual_tests`, a list of
`{test, reason}` objects. A model with none prints `manual tests: 0`; this repository's
own model currently declares none, so the list is empty here.

### Declare one

A test vmodel carries either `runnable` clauses or one `manual because="REASON";`,
never both, and the reason is never empty (MDL014; see
[MDL014](../reference/rules/MDL014.md)). Any other verifiable entity spells it
`verified_by manual because="REASON";` (D150).

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
vmodel t_hand {
  kind test;
  level acceptance;
  manual because="needs a person at the console";
}
```

### Run each listed test

A manual test has no code term, so there is no command that runs it, and
`frob test` and `grimble check` never execute it. To run one:

1. Run `grimble status --text` and note each `manual:` row. The anchor names the test
   and the reason says what a machine cannot do (hardware, a console, a human judgement).
2. Find the anchor in the model (`grep -rn "<anchor>" design/`) and read the entity it
   verifies to see what to check.
3. Perform the check by hand under the condition the reason names, for example at the
   console for "needs a person at the console".
4. Record the outcome where your project keeps verification results (the ticket, the
   release checklist). grimble does not store a pass or fail for a manual test.

The kernel counts manual evidence at the manual rung only: a claim that requires an
automated proof rung cannot be satisfied by a manual test and reports SYS010. To make a
manual test automatic, replace `manual because=` with a `runnable` clause (see
[grmb-spec 4.5](../design/grimble/grmb-spec.md)); it then leaves the status listing.

## Where next

- `grimble --help` and `grimble check --help`: every verb and flag.
- [../reference/config/frob.md](../reference/config/frob.md): every `grimble.toml` key.
- [grmb-spec](../design/grimble/grmb-spec.md): the full `.grmb` language.
- [packs/](../packs/grimble-websec.md): the shipped rule packs ([sysdesign](../packs/grimble-sysdesign.md), [websec](../packs/grimble-websec.md)).
