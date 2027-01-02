# grimble user guide: model files, check, fmt and the first rules

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** user

Tutorial (Diataxis: learning). You will describe a small program as a model
(nodes, a flow between them, a capability grant), run `grimble check` against
it, read the findings and fix them. It takes about ten minutes and needs `git`
and `grimble` ([install](../../README.md#install)). The example code is Rust;
grimble also reads Python, TypeScript, Go, C#, CSS and HTML.

Prefer the terminal? `grimble tutorial` prints short topics, offline, each ending in the next command to run.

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

Replace the model with two nodes and a flow. `app` owns the code and the
repository's own files; `store` is `kind external` (a store the code writes to
but this repository does not own), so the flow needs no code-level seam. It is
written compactly on purpose:

```sh
cat > design/model.grmb <<'EOF'
grimble = "2";
module model;
node app : trusted {
  clearance Secret;
  owns "src/**";
  owns "design/**";
  owns "grimble.toml";
  owns ".gitignore";
}
node store : trusted {
  kind external;
  clearance Public;
}
flow save : app writes store {
  sends Secret;
  rate 1[req/s];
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

Two errors come back. A `FLOW001` error: the flow `save` carries `Secret`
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
  owns "design/**";
  owns "grimble.toml";
  owns ".gitignore";
  may fs.read because="reads the notes file";
}

node store : trusted {
  kind external;
  clearance Public;
}

flow save : app writes store {
  sends Secret;
  rate 1[req/s];
}

/// only the scrubbed copy of the secret leaves
boundary scrub declassify save : Secret -> Public;
EOF
printf '\n[rules.PLAN005]\nseverity = "off"\nreason = "the guide repository has no tests yet"\n' >> grimble.toml
grimble fmt
grimble check --text
git add -A && git commit -m "feat: model the app and store"
```

The check now exits 0. (The `scrub` boundary has no `verified_by` test yet, so `PLAN005` is
turned off with a reason in a `[rules.PLAN005]` block until a test exercises it.) A flow binds no
code of its own: its ends are derived from the code that crosses between the two nodes, so there is
nothing to name or ack on the flow itself. What remains is an unresolved
`SYS013` edge (a call grimble could not place between owners); it does not
fail the gate unless `fail_on_unresolved` (default `required`) says to.

## The rule families an adopter turns on first

Everything below runs in a plain `grimble check`; the knobs are in
[../reference/config/frob.md](../reference/config/frob.md) under `[grimble]`.

| Family | What it catches | Start here |
|---|---|---|
| `MDL` | The model itself is malformed: syntax errors, bad references (MDL006), a missing include (MDL002), unreachable files (MDL019), no root (MDL021). | Always on; fix these first. |
| `SYS` | Model and code disagree: files nobody owns (SYS001), a binding that matches no code (SYS004), public units no node owns (SYS005, needs `[grimble] modeled`). | `strict = true` turns SYS001 and SYS005 into errors. |
| `CAP` | Code uses a capability its node does not grant, or code no node owns uses one at all (CAP001) or a node grants one nothing uses (CAP002). CAP005: a new or widened `may` grant no attester has approved. | Add `may ATOM;` to the node, or remove the use. For CAP005 a person listed in frob.toml `[evidence] attesters` runs `grimble approve grants --reason "why"` and commits `grimble.grants.toml`. A separate reviewer agent may approve instead, see "Approval by a reviewer agent" below. |
| `FLOW` | A label above the destination's clearance (FLOW001), an endorse missing on a flow into a higher-trust node (FLOW002), no rate on a foreign flow (FLOW003). | Add a `boundary`, change a `clearance`, or add a `rate`. |
| `CLAIM` | A `claim` (`never A flows to B`, `A flows to B`, `never A depends on B`) that the declared flows refute (CLAIM001). | Write claims for the guarantees you care about. |
| `CYCLE`, `LARGE`, `DEAD` | Architecture: crates that import each other, functions longer than `large_lines` (default 400), unreferenced private functions. | Tune `[grimble] large_lines`; 0 turns LARGE001 off. DUP001 (copied blocks) is tuned by `dup_min_tokens` (50) and `dup_min_occurrences` (3). `dup_scan` (false; `GRIMBLE_DUP_SCAN=1`) enables DUP005, the whole-repo structural clone scan the nightly dup-scan workflow runs. `profile` names the active grant profile for `profile=` grants (empty: judged per file path; `GRIMBLE_PROFILE` overrides). |
| `PATH` | Code that hard-codes host paths or joins paths with a literal separator. | Pass paths as their own arguments. |

Each rule has a generated page under
[../reference/rules/](../reference/rules/) with a firing and a clean example.

Your own rules need no setup: every `rules/**/*.grl` file next to `grimble.toml`
(what `grimble rule new` scaffolds) runs in `grimble check` and its findings are
reported like any other rule's. A file that does not compile is a warning that
names it, and its rules do not run; `grimble rule check PATH` prints the
diagnostics. A rule with a `lang` reads only files of that language; `lang *`
reads every project language.


## Approval by a reviewer agent

A person at a terminal is not the only approver of capability grants. A **separate reviewer agent** may run `grimble approve grants` when all of these hold; any doubt refuses, and without `--review` or `--verdict` the person-only rules above apply unchanged.

1. The owner lists its name under `[evidence] reviewer_agents` in `frob.toml`. Only the committed file counts, so an uncommitted edit lists nobody (`E-REVIEW-NOT-LISTED`).
2. The grants are judged by one shared review: `grimble approve grants --review --reason "..."` launches the base ref's `[review] runner`, or `--reviewer NAME --verdict FILE` takes a verdict document from an external reviewer (`--dry-run --json` prints the packet to review). A verdict of another state is void (`E-REVIEW-VERDICT-VOID`), a rejection is `E-REVIEW-REJECTED`, and the verdict is stored under `frob.reviews/`.
3. It is not an author: NAME may not equal the name, address or address prefix of any git author or committer of the grant source files, any `Co-Authored-By`, `Authored-By`, `Agent` or `Builder` trailer on their commits, or the git user of the checkout running the command (`E-REVIEW-SELF`). Uncommitted or history-less sources cannot show an author, so they refuse (`E-REVIEW-AUTHOR-UNKNOWN`).
4. The reason says what was checked: at least 20 characters and three words that are not stock phrases such as "lgtm" or "reviewed and approved" (`E-REVIEW-REASON`).

The ledger row is `reviewer = "agent:NAME"` with `reviewed` (the digest of what it read) and `verdict` (the stored verdict). A row with no `verdict` (a digest-only review, or an old `attester = "agent:NAME"` row, which is read as one) does not count while `[review] require_verdict` is true, the default; re-approve with `--review`, which rewrites the row. `grimble status` lists each such row ("approved by a reviewer agent, not a person") so a person can audit it; deleting the row, or removing NAME from `reviewer_agents`, revokes it. A name cannot be proven: a builder that picks a listed name is not stopped by this check, which is why the list belongs to the owner and why the status line stays.

## When something is refused

A usage error such as `E-CHECK-ONLY` names the bad `--only` value; an unknown
word is neither a family nor an id. `grimble doctor --text` is the first thing
to run when `check` says a model file did not parse.

## Serving the model to an MCP client (`grimble serve`)

`grimble serve` runs grimble as a read-only MCP server on stdin and stdout.
It offers three tools, `check`, `graph` and `explore` (one node by `id`), and
reads the repository in the directory it was started in (or `--cwd DIR serve`).

The client that launches the process (an MCP harness such as Claude Code) owns
its stdin and stdout, so by default no token is asked for and a standard client
can shake hands and list the tools. `initialize` answers with `instructions`
naming where to start. One line on stderr says how the session is gated:

```text
grimble serve: stdio session, no token
```

A harness that wants a token anyway sets `GOB_SERVE_TOKEN` before launching
`grimble serve`; every request that has an `id` must then present it in
`params._meta.token`, for example:

```text
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{"_meta":{"token":"<token>"}}}
```

A request with no token, an empty one or a wrong one is then refused with
JSON-RPC error `-32001` ("unauthorized: bad or missing token") whatever its
method. Notifications get no reply. The token is never printed. The tokenless
form is for stdio only: a network transport always requires a token. Design
background is in [cli-contract.md](../design/shared/cli-contract.md) (decision
D29).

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
  owns "design/**";
  owns "grimble.toml";
  owns ".gitignore";
}
node store : trusted {
  kind external;
  clearance Public;
}
flow save : app writes store {
  sends Secret;
  rate 1[req/s];
}
'@
grimble fmt --check   # exit 1 here means "would change"; that is expected
grimble fmt
grimble check --text  # exit 1: the FLOW001 and CAP001 findings of step 4

# step 5: after rewriting design/model.grmb as shown there
Add-Content grimble.toml "`n[rules.PLAN005]`nseverity = `"off`"`nreason = `"the guide repository has no tests yet`""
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
`kind external`) are listed as ungated: no capability check judges them. Prefer argument-scoped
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

## Where next

- `grimble --help` and `grimble check --help`: every verb and flag.
- [../reference/vocabulary.md](../reference/vocabulary.md): the cheat sheet of every grimble and GRL word, grouped by concept, with its status.
- [../reference/config/frob.md](../reference/config/frob.md): every `grimble.toml` key.
- [grmb-spec](../design/grimble/grmb-spec.md): the full `.grmb` language.
- [packs/](../packs/grimble-websec.md): the shipped rule packs ([sysdesign](../packs/grimble-sysdesign.md), [websec](../packs/grimble-websec.md)).
