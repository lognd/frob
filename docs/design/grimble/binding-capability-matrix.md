# Binding: the capability matrix as a view over B

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor | **Implementation:** implemented

One purpose: the capability matrix, one cell per node and atom, derived from B and the capability grants. Normative; implemented in crates/grimble-capabilities.

Split from [binding.md](binding.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "binding.md N" names the section below. Other sections: see the [index in binding.md](binding.md#contents).

## 7. The capability matrix as a view over B

Capabilities are denied by default (D75): a regular node's atom that is
not granted is denied, a blank cell means "denied" and not "not yet
considered", and an observed use without a grant is CAP001. Cells are:
uses (detector fired, Exact), undeclared (uses without a grant: CAP001),
declared-unused (a grant without a use: CAP002), denied (blank: no grant
and no use; no finding), excused (a matrix-build template exemption covers
the unit; shown as excused only when no use is observed, a use in
excused code is shown as uses and raises CAP004), not-applicable (the
atom's detector for this language declares the capability impossible,
for example CSS has no network) and unknown (no detector for this atom
in this language, or the detector answered Unknown). `n/a` is retired
as a spelling. `not-applicable` is reported in the matrix and is never
Unresolved; `unknown` is reported as Unresolved in the summary, one per
node, never as clean. A language with no detectors yields a column of
`unknown` and one summary Unresolved per node.
`grimble-bind` enforces this for the languages it can see (ticket
01M5XNNHET0VW6RFJAF0QH7RRS): one CAP001 Unresolved per node owning code in a language with no
detector at all (Dockerfile and other opaque scripts), naming the unknown atoms; TypeScript, JavaScript
and C# have detector rows for the process, filesystem, network, environment,
eval and ffi atoms.

Implementation: `grimble-capabilities` holds the cells (`build`), template exemptions and
CAP004 subjects (`exempt`), and the matrix text and census (`output`); `grimble-bind` derives
the CAP001 subjects from the matrix. `grimble-bind` emits CAP004 (ticket 01M5A75BSA2RK08ERZERAD5ARW): model `template` exemptions are resolved to files, a certain use in excused code is an Error and a May use is Unresolved. The matrix verb is not wired yet. CAP001 severity is per atom (ticket K4EMP90): `[packs.severity]`, else the atom row (a `warn` row or override makes the denied use Unresolved, reason `may-only-owner`, same anchor), else Error; its message carries the row's rationale and safer alternative.

CAP001 severity resolution (ticket K4EMP90). The level of a denied use is the first of these that names one:

 1. `[packs.severity]` for the atom (looked up under the atom as written, then its canonical name), key `CAP001`;
 2. the atom row's `severity` entry for `CAP001`;
 3. Error.

`error` is an Error finding. `warn`, from either source, makes the use Unresolved (reason `may-only-owner`) instead, never a Warning. Any other level string is logged and treated as Error. A `[packs.severity]` entry therefore beats the atom row in both directions: it can promote a `warn` atom to Error or demote an `error` atom.

This section defines
the matrix as a VIEW over B: how a cell is computed from the bound identities,
without storing it, so that the CAP rules (G14) and `grimble status` are one
computation.

### 7.1 The subject sets of a node

For node n and atom a:

- `M(n)`: identities with `owner(i) = Exact(Some(n))` (Must-owned).
- `Y(n)`: identities with n in `hi(owner(i))` but not `lo` (May-owned).
- `H(n)`: the hidden placeholders of n's `owns` clauses (unseen remainder).
- `Grants(n, a)`: the identities in the scope of every `may A'(args) at SEL` clause of
  n with A' covering a (hierarchy: `fs` covers `fs.read`), through `sel` at
  symbol granularity (`FILE::SYMBOL` is not collapsed to its file); the
  default scope is `M(n)`. Scope alone does not cover a use: the grant's typed
  arguments, `via`, `profile` and `until` must also hold for that use
  (capabilities.md sections 3-5, 11).
- `Det(i, a) = detectors(L(i), a)`: NotApplicable | None | Some(precision).
- `Use(i, a) = effects(i)` restricted to a: an Answer over EffectSites; `Use_lo`
  Must uses, `Use_hi` possible uses.

Name-only call edges (ticket 01M642301PNSE0VTM2F313NY13): when the call graph cannot prove a
method call's receiver type it links every same-named method as a May edge
with basis `NameOnly`. Such an edge proves no target, so the use detector
judges the call as if it were unresolved: a project class that merely shares
a name with a capability method (`Path.read_text`, `.get` on a client) never
hides a use, whichever file the decoy sits in. The marker is set by the
universal resolver in gob-symbols (Rust, Python and TypeScript unknown-receiver
paths); adapters with no `VocabEntry` have no capability uses to hide.

Calls into another node (ticket 01M642304NQ5XQP3WWD0T8Z2BM, audit case q07): `Use_lo(n, a)` and
`Use_hi(n, a)` also include the uses of any function a call in n's code resolves to when that
function is owned by a different node, and of everything it reaches through its own resolved calls.
The call is the graph's resolved call edge (imports, aliases, re-exports, proven receivers), so
this holds for every language with a call graph: Python, TypeScript/JavaScript, C# and Rust. The
carried use is Use_lo only if every hop is a proven (`Must`, symbolic) edge and the original use
was certain; a May edge or a name-only guess makes it `Use_hi`, reported Unresolved. Traversal keeps
a visited set, so recursion and call cycles terminate with no depth bound. A call that resolves to
nothing in the repository carries nothing. Not covered: dynamic dispatch the call graph cannot
resolve (it stays an unresolved edge) and module-level code of the callee's file.

Note that ownership is `owner(i)`, not "the identity matched n's selector":
an identity matched by `owns "crates/frob/**"` but owned by a more
specific node m counts for m (2.2).

### 7.2 The cell

The cell of `(n, a)` is computed, in this order:

1. Row exemption. If `M(n) U Y(n) U H(n)` is empty (the node owns no code:
   an external system), every cell of the row is `not-applicable` with reason
   `no-code`, and the row is excluded from the summary Unresolved.
2. Applicability. Partition `M(n) U Y(n)` by language. If `Det(L, a)` is
   NotApplicable for every language present: `not-applicable`. Identities of a
   language with NotApplicable leave the subject set for the rest.
3. Observed uses, BEFORE any exemption. Each use is judged on its own against the
   verdicts of capabilities.md 4.4 (allowed, denied, unresolved,
   deferred); a covered use never masks an uncovered use of the same atom, and
   `covered by a grant` below means the atom, every constrained argument slot,
   `via`, profile and expiry all match with Must values. An argument that cannot
   be extracted makes the use unresolved (CAP006), which sets the cell `unknown`
   exactly as item 4 does, never `uses`-clean.

   `may` arguments in the shipped binder (ticket 5X9CAQE): for the atoms with an argument type
   (`fs`, `fs.read`, `fs.write` path; `net`, `net.connect`, `net.listen` host; `env.read` name;
   `process.spawn`, `process`, `process.exec` binary; typed by `grimble_model::args`) the first argument of
   the call is folded statically (`gob_symbols::call_args`: literals, `+` concatenation,
   single-assignment constants, `(host, port)` pairs, `Path` / `String` wrappers, `os.path.join` of
   literals). A grant with arguments covers a use only if the folded argument matches one grant
   argument: paths lexically (`..` is resolved, `**` globs, symlinks are not followed), hosts by the
   real host after the last `@` with scheme default ports, binaries and names exactly. A folded
   argument that matches no covering grant argument is CAP001 (Error) naming the observed and the
   granted arguments. An argument that does not fold, a use through a receiver (`Path(..).read_text()`),
   or an atom a pack declares is Unresolved (`unresolved-argument` for an argument that does not fold, otherwise `unresolved-edge`), never clean. A grant with no
   arguments covers every argument. A wrong-typed grant argument is an MDL008 error, and an
   argument-scoped grant counts toward a trust zone like any other grant. Observed uses are matched on the import-resolved path of the callee, not its
   spelling: `use` aliases, `import x as y`, `from m import f`, function values and
   literal `getattr`/`import_module` forms resolve to the vocabulary entry (a
   repository type that merely shares a name never hides `std::process::Command`),
   and shadowed names, strings and comments are not uses. A name-computed lookup
   (`getattr`, `__import__`, `importlib.import_module`, `vars(m)[n]`, `m.__dict__[n]`,
   `sys.modules[n]`, and the `require` / `import()` / `obj[k]` and `Type.GetType` forms of
   the other adapters) is decided once by the gob-ir `name_lookup` rule over the bounded
   `const_value` of its name argument (ticket 6CV37RW): a literal name (also by `+`, adjacent
   strings, a module constant or an f-string without a placeholder) resolves to the origin symbol
   exactly as the direct form, and any other name is Unresolved (`unresolved-edge`) against
   every atom its known prefix could reach, never clean and never an error. Rust names
   resolve across the repository (ticket D37NDVN): type aliases, `pub use` chains over inline
   modules and `mod x;` files (`crate::`, `self::`, `super::`, `#[path]`), same-file
   `macro_rules!` bodies and literal `include!` targets reach the origin path. A glob that may
   supply a name, a macro fragment path, a computed `include!`, a missing module file or a chain
   too deep or cyclic is Unresolved, never clean. Cross-file macros are not followed.

   Python code evaluation (ticket T78E2WZ). `eval`, `exec` and `compile` are the atom
   `code.eval`, resolved through the same alias and import rules (`e = eval`, `builtins.eval`,
   `from builtins import exec as run`, `getattr(builtins, 'eval')`, `__builtins__['eval']`). A
   constant source (also by `+`, a module constant or a placeholder-free f-string) is parsed and
   scanned in the scopes of the call, so the uses it names are reported as the direct form. A
   source that is not constant, does not parse, nests beyond three levels, contains an escape
   the folder does not read, or a function value (`map(eval, xs)`) is Unresolved against
   `code.eval` and names the call, never clean and never an error. A shadowing binding is not
   the builtin.

   Typed receivers (tickets YCR4M6H and 01M64230GWHHTH9R7CZ55XRPGG). A Rust vocabulary entry
   written `<type path>.<method>` (`ureq::Agent.run`, `reqwest::Client.get`) names a method call
   whose receiver type resolves, from the syntax tree of the file, to that path: through `use`
   imports (function-local ones too) and aliases, struct fields (`self.agent`), parameters,
   `let` bindings with a stated type or a constructor (`Agent::new_with_defaults()`), the
   declared return type of a function or method defined in the file (`make()`, `B::new().agent()`,
   builder chains that return `Self`), `?`, `unwrap` / `expect`, `if let Some(x)` and
   `match ... { Ok(x) => .. }`, `Arc` / `Box` / `Rc` and lock wrappers (`m.lock().unwrap()`), and
   `clone()`. A `crate::` / `self::` / `super::` type path follows repository re-exports and
   aliases to its origin. Such a call is a Must use (`net.connect` for the HTTP clients).

   Names are scoped lexically: an inner `let`, closure parameter, `for` or `match` binding hides
   the outer name only inside its own block, and the outer binding is intact afterwards. A
   binding whose type is unknown hides the outer one where it is visible.

   A receiver typed by a generic parameter (`T: Client`), `impl Trait`, `dyn Trait`, an
   associated type or a generic field is Unresolved: when its method name is one a typed entry
   names, the call is a May use (an Unresolved finding), never clean. A receiver of any other
   unknown type is not reported. Not followed: return types of functions defined in another file,
   external builder chains, untyped closure parameters and iterator adapters, tuple-struct
   fields, and macro bodies. `File::options` and `fs::symlink` / `symlink_file` / `symlink_dir` /
   `soft_link` are `fs.read` / `fs.write` uses like `OpenOptions::new` and `fs::hard_link`.

   Argument-aware detectors (ticket 01M5XNNHY7KZDKBZKK2MM08TTF). Python `open(p)` is `fs.read`
   only and `open(p, "w")` is `fs.write`; a call is matched to its use by byte offset, so an
   aliased `open` is judged by what it resolves to and a shadowed one is no capability. A mode
   that is not a literal, or a `*args` / `**kw` call, is a May `fs.write` (Unresolved). A Rust
   `OpenOptions::new()` / `File::options()` builder is followed through method chains and `let`
   bindings: `read(true)` alone needs only `fs.read`, `write` / `append` / `create` / `truncate`
   need `fs.write`; a conditional, loop or escaping builder is May. `shutil.copy*` and `fs::copy`
   scope `fs.read` to the source argument and `fs.write` to the destination. Not modeled: `os.open`
   flags, the directions of `shutil.move` / `os.rename`, and other languages' open modes.

   Python socket receivers (ticket 01M6422ZRSX74XT6RD0BG4T2RC). `connect`, `connect_ex`, `send`,
   `sendall` and `sendto` are `net.connect`, and `listen` and `bind` are `net.listen`, when called
   on a receiver built by `socket.socket`, `socket.create_connection`, `socket.create_server`,
   `socket.fromfd` or `socket.SocketType`. The constructor is resolved through the file's imports
   (`from socket import socket as S`, `import socket as sk`), and the receiver keeps its type
   through an assignment, a `with ... as` target, a one-hop copy (`t = s`) and a chained
   `socket.socket().connect(..)`; every binding of the name in scope must agree. Such a call is a
   Must use. A receiver of unproven origin (a parameter, `self.sock`, a name rebound to another
   constructor or to an unknown value, a value from another function or module) in a file that
   imports or uses `socket` is a May use, reported as unresolved. A receiver built by another
   constructor, or any receiver in a file that never reaches `socket`, is not a socket call.
   Not followed: tuple unpacking (`socketpair`), attribute receivers, and values returned by
   functions.
   Let `E(n, a)` be the identities of the
   remaining subject set covered by a template exemption for a' covering a
   (grmb-spec 4.7, packs-and-plugins.md 6.7); it is empty when no template applies. If
   some `i` in `M(n)` has `Use_lo(i, a)` non-empty:
   - `i` not in `E(n, a)` and covered by a grant at i (`i` in `Grants(n, a)`
     Must): the cell is `uses`.
   - `i` not in `E(n, a)` and not covered by a grant: the cell is
     `undeclared` (CAP001 fires: P+ from `lo`). Deny by default: an ungranted
     atom is denied, so the observed use is the finding.
   - `i` in `E(n, a)`: the cell is `uses` and CAP004 fires (P+ from `lo`,
     Error) instead of CAP001 for that use (one root cause, one finding),
     whether or not a grant also covers it. An exemption never masks an
     observed use.
4. Unknown and uncertain. If any remaining language has `None`, or any
   remaining identity has `Use` Unknown, or `H(n)` is non-empty: the cell is
   `unknown` unless a `lo` use already decided it (item 3). When the
   uncertain identities are in `E(n, a)` (a May or Unknown use there, a
   missing or unavailable detector, F0 or F1 fidelity, an opaque cone), CAP004
   is Unresolved for them with the reason of the failed condition and the
   cell is `unknown`, never `excused`: an exemption is not evidence of absence.
5. Excused. If `E(n, a)` is non-empty and items 3 and 4 did not decide the
   cell, the identities of `E(n, a)` leave the subject set for the rest of the
   computation (their detection was complete and found no use). When every
   remaining identity is in `E(n, a)` the cell is `excused` (with the
   template name and reason). A template exemption that overlaps a grant `may A'`
   is SYS012 (6.12) and does not change the cell.
6. Declared-unused. If `Grants(n, a)` is non-empty and the whole grant scope
   is Must-owned, detector-covered (`Some`) and complete: `Use_hi` over the
   scope is empty: `declared-unused` (CAP002 fires: P-, Exact absence only,
   which is also the only case `grimble shrink` acts on).
7. Otherwise, with no grant and no use: the cell is `denied` (shown blank).
   Capabilities are denied by default (D75): a blank cell is a decision, not
   "not yet considered", and it raises no finding. CAP003, which used to
   report such a cell, is retired. The only finding on a denied atom is
   CAP001 when a use is observed (item 3).

   Unowned code (ticket S9HQ7A6). Code no node owns is checked against an
   implicit node with no grants, so denial does not depend on ownership: a
   certain use of any atom in a file no `owns` selector reaches, or in a unit
   no selector claims (`Owner::Foreign`), is CAP001 (Error, anchor
   `cap/unowned/ATOM`) regardless of `[grimble] strict`, which only governs
   SYS001. An unresolved receiver, or a unit whose owner cannot be named (an
   unseen remainder), is Unresolved, never silent; a tie between owners puts
   the use in `Use_hi` of each tied node. Not subjects: frob-owned paths
   (6.1) and anything `[check] exclude` removes from the walk. To make
   unowned code legitimate, give it an owner with the grants it needs, or
   exclude it; there is no per-rule opt-out.

   TypeScript family and C# (ticket PKW7X2J). Files of these languages
   are judged by import resolution alone: a spelled `fs.readFile` proves
   nothing, because the receiver may be a local object named `fs`. The
   resolver follows ES imports (named, renamed, namespace, default),
   `import x = require`, `require` through variables and destructuring,
   the `node:` prefix, ambient globals (`fetch`, `process.env`,
   `globalThis.fetch`, `new WebSocket`) and, for C#, `using`, `using
   static`, `using A = ..`, `global::` and fully qualified names. The
   registry rows (process.spawn, fs.read, fs.write, net.connect,
   net.listen, process.env, code.eval) live in `gob-symbols` `capvocab`,
   and a consistency test ties them to the grimble-check effects table.
   A computed `require(n)`, `obj[n]`, `eval`, `new Function` and
   `Assembly.Load` are Unresolved, never certain and never clean. Java
   resolves callees through single-type, wildcard and static imports,
   fully qualified names, typed locals and `var` aliases. C and C++ resolve
   libc calls through the headers a file includes (`stdlib.h.system`, `stdio.h.fopen`,
   `sys/socket.h.connect`, `dlfcn.h.dlopen`; C++ `<cstdlib>` and `std::system` give the same
   paths) and have detector rows (core-effects 1.14.0, tickets 01MAF117JHYC828NMK561294W2 and
   01MAF11KE2J4J001N2C9YDPNGP) for `fs.read`, `fs.write`, `net.connect`, `net.listen`,
   `env.read`, `env.write`, `process.spawn`, `ffi`, `clock`, `rng`, `exit`, `stdio.read`,
   `stdio.write` and `thread`. core-effects 1.17.0 (ticket 01MAF11M462CFNMB9ZVAVCQNAG) adds
   `code.eval`: `system` and `popen` hand a string to the shell, which evaluates it, so
   they are `code.eval` as well as `process.spawn` (`exec*` are `process.spawn` only, and `dlopen`
   stays `ffi`). `unsafe` stays `unknown` in C and C++ (core-effects 1.18.0, ticket
   01MAF85RD0BKYCTESZPGVJKC8G): inline `asm`, `setjmp`/`longjmp`, a cast to a `volatile` pointer and
   `reinterpret_cast` are read, but unsafety with no spelling (pointer arithmetic, a plain cast, an
   unchecked index) is inherent to C and C++, so no detector row declares the atom decided and a
   `forbid unsafe` stays Unresolved rather than passing over the remainder. Stream functions (`fgets`,
   `fprintf`, `fread`) are `stdio.*` only when called on `stdin` or `stdout`/`stderr`. C++ also
   resolves `std::cout`, `std::cin`, the `std::chrono` clocks, `std::this_thread::sleep_for`,
   `std::thread`, `std::jthread`, `std::async` and `std::random_device` (a type counts as certain
   where it is constructed, as a May use elsewhere), and the bare names under
   `using namespace std;`. Atoms with no libc vocabulary (`db.*`) stay `unknown` in C
   and C++. Shell has a tree-sitter grammar (gob-symbols `shell.rs`) and a command-word scanner
   (`shell_uses.rs`, `sh.<command>` paths with rows in `capvocab`); it is covered by that scanner,
   not by core-effects detector rows.
   Rust has `db.query`, `db.exec`, `db.ddl` and `db.admin` detector rows (core-effects 1.15.0,
   ticket 01MAF11QNSVPH1BWNP8C0QB33H): calls of `sqlx::query` (and `query_as`, `query_scalar`,
   `raw_sql`, the `_with` forms) and `diesel::sql_query`, and the SQL methods of receivers typed as
   `rusqlite::Connection`, `postgres::Client`, `tokio_postgres::Client`, `mysql::Conn` and the diesel
   connections, are refined by their literal SQL like the Go, TypeScript and Java drivers; a built
   string is `unbounded-effect/opaque-value`. A receiver of unprovable type, diesel's query DSL and
   the `sqlx::query!` macros are not read.
   Rust has a `code.eval` detector row (core-effects 1.19.0, ticket 01MAF11RCDM9Y1X36MSJ51V8XB),
   read by `caps/rust_eval.rs` in files that name the crate involved. Certain uses: a running method
   (`eval`, `run`, `load` then `exec`, `eval_file`, `run_code_string`, `instantiate`, ...) on a receiver
   proven to be a rhai `Engine`, mlua `Lua` or `Chunk`, rlua, hlua, pyo3 `Python`, rustpython
   `VirtualMachine`, wasmtime `Linker` or `InstancePre`, wasmi `Linker`, `boa_engine::Context`,
   deno_core `JsRuntime` or rquickjs `Ctx`; `PyModule::from_code`, `wasmtime::Instance::new`,
   `wasmer::Instance::new` and `evalexpr::eval*`; and a std, tokio or async_process `Command::new` of
   a shell or interpreter (`sh -c`, `cmd /c`, `powershell -Command`, `python -c`, `node -e`,
   `perl -e`, `ruby -e`, `php -r`, `deno eval`, also behind `env` or `sudo`) followed through
   `.arg`, `.args([..])` and a `let`-bound builder. Unresolved (May): the same method on a receiver
   whose type is not proven, a shell with no arguments (it reads its script from standard input), an
   argument list or builder that cannot be followed (`.args(v)`, passed on, flag under a branch), and a
   program built at run time given a literal command flag. Not `code.eval`: a lookalike local type, a
   shell given a script file, a named program, and `libloading` or `dlopen`, which load code but
   evaluate no string and stay `ffi` (the C decision). Honest remainder, not detected and not claimed:
   engines of crates outside the list (a registry dependency with no vocabulary is already
   `unbounded-effect/unvouched-dependency`), a program built at run time whose command flag is also a
   value, command macros such as duct and xshell, and the effects of the script a spawned shell runs.

Effect of May ownership. A use found at an identity in `Y(n)` is in `Use_hi`
of n and not in `Use_lo`: it can prevent `declared-unused` (a use might
exist), make `undeclared` Unresolved (not fired) and never create `uses`.
Over-approximated ownership is thus legal for P- cells and illegal as the sole
basis of a P+ finding, exactly the table of shared/universal-model.md 4.2.

Transitive effects (v3 section 6) enter `Use` through per-symbol effect
summaries: a use reached through a wrapper counts for the caller as well as the
callee unless the callee is a declared `provides` boundary.

Unresolved accounting. The summary carries one Unresolved per node for its
`unknown` cells (not per cell), reason `no-detector` or `fidelity`, so an
unmeasured node never reads as clean (section 7).

Implemented in `grimble-bind` `caps.rs` `cap_no_detector` (ticket
01M5XNNHET0VW6RFJAF0QH7RRS): a node that Must-owns executable code in a
language no registered atom or enabled pack has a detector for (shell and
other opaque scripts, Dockerfiles, CI workflow YAML) gets exactly one CAP001
Unresolved, reason `fidelity`, anchor `cap/<node>/no-detector`, naming the
languages and every atom left unknown. Data files (markdown, TOML, JSON, CSS,
dotenv) are not code and do not trigger it. TypeScript, JavaScript and C#
now declare `callee` detectors for `fs.read`, `fs.write`, `net.connect`,
`net.listen`, `process.spawn`, `env.read`, `code.eval` and `ffi`, matched
by import resolution only. TypeScript and JavaScript also declare `stdio.read` and `stdio.write` rows
(core-effects 1.16.0, ticket 01MAF11STKN75KN4XPHYJDQTYD): `process.stdin`, `Deno.stdin` and a
`readline.createInterface` over `process.stdin` (read through that reference) and `fs.readSync(0, ..)` are
`stdio.read`; `process.stdout`, `process.stderr`, `Deno.stdout`, `Deno.stderr`, `console.log`, `error`, `warn`,
`info`, `debug`, `trace`, `table`, `dir` and `fs.writeSync(1 | 2, ..)` are `stdio.write`. The descriptor must be a
literal 0, 1 or 2; `fs.writeSync` is still also `fs.write`. A local object or parameter named `process` or `console`
names nothing, and strings and comments are never uses. `unsafe` is `not-applicable` in TypeScript
and JavaScript: the language has no unsafe block or raw memory access, `@ts-ignore` and `as any` only silence the
type checker, and `eval` and `Function` are `code.eval`. A readline interface over a file stream is not stdio.

#### Status by language (ticket 01MAF11V8CG3QH501TK5FGD4A4)

What the code does today, stated per language; a gap listed here is not detected and not claimed.

- **Rust.** Full call graph. `db.query`, `db.exec`, `db.ddl`, `db.admin` rows (core-effects 1.15.0,
  `caps/db_rust.rs`) and `code.eval` (core-effects 1.19.0, `caps/rust_eval.rs`) as described above.
  Error facts: Exact when the function returns `Result<T, E>` and `E` resolves to a closed enum
  (`error_facts.rs`); an erased or `#[non_exhaustive]` error, an ambiguous selector or an unreadable
  file has no entry and is undecided.
- **C and C++.** Adapter `CAdapter` (`c.rs`); uses are include-resolved by `c_uses.rs`
  (`stdlib.h.system`, `std::system`, namespace aliases followed; transitive includes, a
  `using namespace` that renames a bare name, member functions named like a library function and
  method calls through a stored callable are not modelled, and macro or function-pointer callees are
  Unresolved). Detector rows exist for `fs.read`, `fs.write`, `net.connect`, `net.listen`,
  `env.read`, `env.write`, `process.spawn`, `ffi`, `clock`, `rng`, `exit`, `stdio.read`,
  `stdio.write`, `thread` and `code.eval` (core-effects 1.14.0 to 1.17.0); `unsafe` and `db.*` stay
  `unknown`.
  - Error facts (`c_errors.rs`): never Exact. Each unit has an open `hi`; `lo` holds only a C++
    `throw T(..)` outside a handled `try`, and `errno = EIO;` or `return -EIO;` as `errno::EIO`. An
    unnamed `return -1;`, a dynamic `errno`, a bare `throw;`, a library, member or function-pointer
    call, an overload set and every `new` only widen `hi` with a reason. `abort`, `exit`, `assert`,
    `std::terminate` and a throw in a `noexcept` function are panic reasons. `noexcept` is an
    unproven claim: the unit's facts are Unknown (`cpp:noexcept:claim`). Exact for a leaf function
    (one that provably calls nothing that can fail) is not done.
  - C++ member-call receiver typing (`c_recv.rs`): a receiver is typed only when it is a local or
    parameter with a single spelled-out class type, a data member of the enclosing class declared in
    the same file, or `this->`. Everything else is untyped (`Receiver::Expr`): `auto` and
    `decltype`, call results, chained members, a `typedef`, `using` alias or template-parameter
    type, a double pointer or array, a `->` on a value (overloaded `operator->`), an implicit
    `this` (a bare `f()` inside a member), members inherited from a base class, overloads,
    templates and namespaces. An unprovable receiver is never guessed.
  - Tests (`c_test.rs`): gtest, Catch2, doctest, Boost.Test, Unity, CppUTest and cmocka are read
    lexically; an unrecognised test-shaped macro is reported unknown. `cmake_tests` (CTest
    `add_test` and the `*_discover_tests` helpers) exists and is unit-tested but nothing calls it
    yet: it is unwired.
  - Coverage (`frob-evidence` `coverage/cpp.rs`): gcov text and JSON, `llvm-cov export` JSON and
    lcov, read into the shared lcov model and failing closed on a malformed or unknown report;
    raw reports are read from `.frob/coverage/raw/cpp/` and imports from
    `.frob/coverage/import/cpp/`.
- **Python.** Receiver typing covers annotations, cursors, returned pairs, `os.open` flag names and
  `Path` method directions. Error facts (`python_error_facts`): a `raise E(..)` outside a guarding
  `try` is `lo`, `hi` stays open so the set is never Exact; a `raise` inside a `try` with `except`, or
  of a local value, only widens `hi`; a bare `raise` adds nothing; same-file top-level callees
  contribute their `hi`, every other call is opaque, and imports are not followed. A guarded,
  unnameable or redefined unit is Unknown.
- **TypeScript and JavaScript.** Import-resolved detectors for the process, filesystem, network,
  environment, eval and ffi atoms, plus `stdio.read` and `stdio.write` (core-effects 1.16.0, literal
  descriptors only); `unsafe` is `not-applicable`. Error facts (`typescript/fold.rs`): `throw new E(..)`
  (or `new ns.E(..)`) outside a `try` with a `catch` is `lo`, `hi` stays open, never Exact. Not
  recognised, so Unknown: `throw MyError()` without `new`, `Promise.reject(..)`, a thrown
  variable or other expression, and any throw inside a `try` that has a `catch` (which only widens).
- **C# and Java.** Import resolution as described above; C# declares the same callee atoms as TypeScript; Java
  resolves single-type, wildcard and static imports, fully qualified names and typed locals.
- **Shell.** Grammar and command-word scanner as above; PowerShell, batch and workflow `run:` scripts
  have their own scanners (`powershell_uses`, `batch_uses`, `workflow_uses`) and read each other's
  spawned scripts in place.

### 7.3 The not-applicable declaration

NotApplicable is declared by the detector registry, never by a model file.
A detector row with `detector_kind = none` and `impossible = true` for
`(language, atom)` declares the capability impossible there (CSS has no network;
a Markdown file has no `exec`); the declaration carries a reason, is data
in a pack or in gob-ir (G14, G04), and surfaces as the answer
`detectors(lang, atom) = NotApplicable`. A model cannot declare an
atom not applicable and cannot exemption one on a node. Exemptions exist only in
matrix-build templates (grmb-spec 4.7, packs-and-plugins.md 6.7), each with a mandatory
reason, listed and counted in `grimble check --json`, and an exemption never
hides an observed use (CAP004, 7.2 item 3), so a model can never hide a
measured or unmeasured cell by asserting impossibility or exemption. `not-applicable` is reported in
the matrix and is never Unresolved.

### 7.4 Aggregation across languages

A node with Rust and Python identities has per-language detector answers; the
cell above is the aggregate. The matrix report shows, for each cell, the
per-language breakdown on demand (`grimble explain node/cli fs.write`), with
each contributing identity, its owner row (rank and status) and its detector
precision (Typed or Lexical, section 7.5). A `Lexical` precision
use is in `Use_hi` only for P+ purposes unless the detector row declares it
Typed.

### 7.5 The atom registry and the detectors

The atom registry lives in `gob-ir` as inventory entries, not a closed
Rust enum, so data packs add atoms and detectors with a pack-qualified
id. Atoms are hierarchical (`fs` covers `fs.read` and `fs.write`).
There is one callee-vocabulary table per language; the NEAT
`[neat.effects]` tables and grimble's detectors are views over it (the
NEAT default vocabulary, the `gob-symbols` ambient names and the COH002
IO qualifiers are derived from `gob_ir::registry::callee_names`, and a
`frob:effects` claim word is a registry atom, so a claim on `fs` covers
`fs.read`), and
both `grimble:effects` claims on units and on model nodes name atoms
from the one registry (adding `tokio::fs` once serves both). The
detector registry row is `{atom, language, detector_kind,
pattern_or_vocab_ref, precision: Typed | Lexical, cwe, rationale,
safer_alternative, severity}` with `detector_kind` one of query over U,
callee vocabulary, attribute, pack-declared pattern, or none; it is
exposed as the U capability query `detectors(lang, atom) ->
NotApplicable | None | Some(precision)`.

Capabilities are atoms in one open registry, not a closed Rust enum:
the atom registry and the per-language callee vocabularies live in
`gob-ir` as inventory entries (data packs add atoms through the same
registry with a pack-qualified id such as `pii.collect`), and atoms are
hierarchical (`fs` covers `fs.read` and `fs.write`). The `Capability`
derive in `grimble-capabilities` documents an atom and gives it an id:

```rust
#[derive(Capability)]
#[capability(family = "fs", mode = "write")]
/// Writes to the filesystem outside the repo's own cache dir.
struct FsWrite;
```

Each language adapter contributes detectors (queries over U, callee
vocabulary rows, attributes, pack-declared patterns, or declarative
rule files per docs/design/shared/rules.md section 3) that attribute atoms to symbols. A
grimble node binds to symbols (docs/design/grimble/grmb-spec.md section 20) and declares
`may fs.write;` for what it needs. The matrix is nodes x capabilities.
The cell set (uses, undeclared, declared-unused, denied,
excused, not-applicable, unknown), the detector row schema, the registry and
the Unresolved accounting are defined once in section 7;
this section does not restate them.

Capabilities are denied by default (D75): a node's ungranted atom is
denied and its observed use is CAP001; a blank cell means denied. The v1
practice of waiving irrelevant capabilities with a reason is no longer a
node clause; it survives only as a matrix-build template exemption (grmb-spec
4.7, packs-and-plugins.md 6.7) that shapes how an atom applies to a kind of code, and
an exemption never masks an observed use (CAP004). Scaling: a new atom
needs one registry entry and detectors in the adapters that can
observe it; until a detector exists the cell is `unknown` (reported,
never clean), and once a detector ships its first ungranted use is
CAP001 at the pack's per-atom severity (a pack may ship a new atom at a
lower severity for one release, packs-and-plugins.md 4.4); `grimble check --census
capabilities` lists which cells changed. The finding ids and their
conditions are the one table in section 12. Milestone 2
or later (D36).

### 7.6 Files with no grammar: lexical directive scan

A file whose extension has no registered grammar is never parsed and is
invisible to structural gates. Because `frob:` directives are a fixed
literal prefix inside a comment, frob still scans such files textually
for them (`Scanner::scan_unparsed_in`, gob-directives `unparsed.rs`):
a directive behind a `#`, `//`, `;`, `--` or `%` leader is honoured as a
file-level directive and reported once as PARSE002 (advisory). A
directive whose comment syntax is not recognised is PARSE001 (error),
naming the file, line and directive, so a `frob:waive` or debt marker is
never silently ignored. Every such finding carries the marker
"matched lexically (no grammar for .ext; text scan, not parsed)". A
no-grammar file with no directives stays quiet, and parsed languages are
scanned exactly as before.

## CAP exceptions and the ledger (T-73YMCSS)

An `accept`/`defer` of CAP001 or CAP002 must carry `atom=` (the one atom silenced) and `until=` (an expiry date); the exception covers that atom of that node only and stops silencing after the date. Atoms are canonicalised through the registry, so `exec` and `process.spawn` are one identity. Each such exception is a row of `grimble.grants.toml` (with `rule` and `until`) and is a CAP005 finding until an attester acks it; a later `until` is a widening. A `grimble.grants.toml` that is unparsable is a CAP005 Error (it never turns CAP005 off). One that was in `HEAD` and is now missing is a CAP005 finding too, but that tripwire sees only the last commit: once the deletion is committed it no longer fires. A repository that wants a permanent guard sets `[grimble] require_ledger = true`, which makes an absent ledger a CAP005 Error on every run. An `at "SELECTOR"` on an exception limits it to the uses in the selected files. A `defer` or `hotfix` of CAP001 or CAP002 needs `atom=`, `owner=` and `until=` and obeys the same horizon (`[grimble] accept_max_days`) as an `accept`. An `accept` parks a decided finding only: it never parks an Unresolved one (EXC016), so the Error for a secret-class `env.read` below `trusted` is decided and an accept silences it, which is why the exception itself needs an attester ack (CAP005).

**Decision (~SVNY6BB): CAP005 stays opt-in.** A repository with no `grimble.grants.toml` and no git record of one has no CAP005 subject, even when its model carries `may` grants. Creating the ledger is the first `grimble ack --grants`, the same way `grimble status` has no findings before a baseline exists. Firing on a missing ledger would turn every existing grimble repository red on upgrade for a file nobody has had a reason to create, and would make the first `grimble check` after `grimble init` fail before an attester could act. The gap (a repository that never ran ack gets no review of new grants) is closed by policy, not by the rule: a project that wants the gate commits an initial ledger. A ledger deleted since `HEAD` fires once, and `[grimble] require_ledger = true` fires on every run. `grimble_bind::grant_ack` keeps a test (`grant_changes_need_a_human_ack`) that pins the opt-out.
