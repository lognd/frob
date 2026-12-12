# Output atoms: every way a program writes, per language

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Provenance: research for ticket ~JXNJRTQ (owner request 2026-10-26),
the data source for the logging rule ~JKKJPTT ("all output goes through
a logging crate"). The atoms were enumerated from each language's
standard library surface (module and type indexes of the Rust `std`,
`libc` and `log`/`tracing` ecosystems, the Python library reference,
Node.js and WHATWG console docs, the .NET BCL and Unity scripting API,
the Java SE API, the Zig std, the POSIX/ISO C library and the Bash
reference manual), not guessed. Nothing here changes code; the rule reads
the TOML blocks below.

## Contents

Normative: sections marked normative state the language or its checks; informative sections explain or record. Implementation status is per file (implemented, partial, planned).

| Sections | File | Purpose | Implementation |
|---|---|---|---|
| 4 | [output-atoms-languages.md](output-atoms-languages.md) | Every way a program writes, per language (Rust, Python, JS/TS, C#, Java, Zig, C/C++, Bash) | partial |

## 1. What an output atom is

An output atom is the smallest named symbol or syntactic form through
which a running program causes bytes or events to leave the process.
The logging rule treats an atom as a violation when a call (or macro
use, redirect, or FFI call) resolves to one of the symbols below and the
call site is outside the configured logging module.

Channels (`ch`), the destinations the rule reasons about:

| Channel | Meaning |
|---|---|
| `stdout` | the process standard output stream or fd 1 |
| `stderr` | the process standard error stream or fd 2 |
| `stream` | a writer whose destination is a parameter (file object, writer); only an output when the argument resolves to a std stream |
| `file` | a file opened or written by path; these atoms are advisory (a data file is not log output), except logging-framework file sinks such as `py.logging-file` |
| `fd` | a raw file descriptor or handle write, or a path that names a std stream (`/dev/stdout`, `/proc/self/fd/1`) |
| `syslog` | syslog, journald, the Windows event log, Android log |
| `debugger` | a debugger or IDE channel (`OutputDebugString`, `Debug.WriteLine`, the V8 inspector console) |
| `ffi` | output reached through a foreign call (libc `printf`, `write`) |
| `shell` | output by spawning a process whose stdio is inherited |
| `implicit` | output the runtime emits itself (panic message, uncaught exception trace, warnings); the atom is the API that triggers or redirects it |

Forms (`form`): `fn`, `macro`, `method`, `attr` (a std handle object
such as `sys.stdout`), `builtin`, `type` (a handle or sink constructor),
`cmd` (shell command or builtin), `redirect` (shell syntax), `ffi`.

## 2. Machine-readable data

Two kinds of fenced block carry the data. The rule (and
`gob-dev gen`) parse every fence whose info string is exactly
`toml output-languages` or `toml output-atoms`; prose, headings and
other fences are ignored, so adding an atom is one line and no code
change.

`output-languages` holds `[[language]]` rows:

| Key | Meaning |
|---|---|
| `id` | the `gob_languages::Language::name()` value, or a planned id (`java`, `zig`, `bash`, `c`) |
| `status` | `supported` (grammar in the workspace today) or `planned` (language-expansion epic) |
| `grammar` | the tree-sitter grammar crate that must parse the file |
| `resolution` | the symbolic resolution classes (section 3) the language needs; each atom's `via` is a subset |
| `replacement` | the sanctioned logging facade named in the finding message |

`output-atoms` holds one `language` key and an `atoms` array of inline
tables with: `id` (unique, `<lang>.<name>`), `ch`, `sym` (fully
qualified symbol path as the language writes it; `*` stands for any
path segment or receiver, `{1,2}` for an fd or stream argument filter),
`form`, `via` (the resolution classes that can hide this atom), `why`
(the reason it counts), `use` (the sanctioned replacement at the call
site). An optional `when` narrows the match to an argument condition
(for example only fd 1 or 2) and `sev = "advisory"` marks implicit or
low-signal atoms; the rule loads them but does not report them (see
section "Implementation status"). An optional `mode_arg` (0-based index
of the mode or flags argument, also read from a `mode=`/`flags=` keyword)
makes the atom fire only when that argument is a string literal naming a
writing mode (`w`, `a`, `x` or `+`), so a read-only `open(path)` is clean.

Detection is symbolic, never a text needle: the rule parses with the
named grammar, builds a per-file scope (imports, assignments, local
shadowing) and resolves each call target to a symbol path before looking
it up in `sym`. A local named `print`, a string or a comment never
matches.

## 3. Resolution classes

| Class | What the resolver must follow | Example |
|---|---|---|
| `import-alias` | `import a as b`, `use a as b`, `using B = A` | `import sys as s; s.stdout.write(x)` |
| `from-import` | name imported from a module, optionally renamed | `from sys import stdout as o` |
| `glob-import` | wildcard or `using static` | `use std::io::*;`, `using static System.Console;` |
| `assign-alias` | a variable bound to the symbol, then called | `p = print; p(x)`, `const log = console.log` |
| `attr-chain` | dotted member access resolved through the module graph | `os.path` style, `System.Console.Out` |
| `builtins-module` | the builtin namespace reachable as a module | `import builtins; builtins.print` |
| `dynamic-getattr` | string-keyed lookup of a known module member | `getattr(sys, "stdout")`, `process["stdout"]` |
| `reexport` | a wrapper module that re-exports or re-wraps the symbol | `from .util import say` where `say = print` |
| `destructure` | members pulled out by pattern | `const { log } = console` |
| `bind-call` | `fn.bind`, `functools.partial`, closures that capture the symbol | `console.log.bind(console)` |
| `macro-path` | macro invoked by absolute path or imported by name | `std::println!`, `use std::eprintln as e;` |
| `macro-wrap` | user `macro_rules!` or `#define` that expands to an atom | `macro_rules! say` |
| `global-object` | the global object spellings | `globalThis.console`, `window.console`, `self.console` |
| `require` | CommonJS and dynamic import forms | `require("node:fs").writeSync` |
| `handle-flow` | a std handle stored in a value then written elsewhere | `let mut o = io::stdout(); o.write_all(..)` |
| `path-literal` | a string constant that names a std stream path | `"/dev/stdout"`, `"/proc/self/fd/2"` |
| `capture-kwarg` | a call that captures its child output (`capture_output=True`) is not an inherited-stdio use | `subprocess.run(c, capture_output=True)` |
| `std-sink` | an atom whose `when` names a "std stream" fires only when a call argument resolves to a std stream handle (`sys.stdout`, `process.stderr`, `Console.Out`, `System.out`), also through an alias | `json.dump(o, sys.stdout)`, `csv.writer(out)` after `out = sys.stderr` |
| `fd-literal` | integer constant 1 or 2 flowing to a write | `os.write(1, b"x")` |
| `redirect-target` | shell redirects and `exec` fd rewiring | `echo x >&2`, `exec >log` |
| `extern-decl` | a foreign symbol declared by the program | `extern "C" { fn puts }`, `[DllImport]`, `ctypes.CDLL` |

Dynamic forms that cannot be resolved statically (computed attribute
names, `eval`) are reported as an `unresolved-dynamic` note, never
silently accepted.

A mode-aware call (`open(path, mode)`, `fs.openSync(path, flags)`) whose
mode argument is present but not a string or integer constant (a `const`
or single-assignment name is followed) is reported as unresolved, because
whether it opens for writing cannot be decided. A Rust `macro_rules!`
body that expands to output is reported at the definition, like a C
`#define`; `extern "C"` blocks are the `rust.extern-c` atom. A shell
redirect whose descriptor is chosen at run time (`>&$fd`,
`>/dev/fd/$n`) is reported as unresolved; a redirect to a variable file
name is not, since it is overwhelmingly a plain file. JavaScript
`console[name]` with a non-literal name is unresolved.

For JavaScript and TypeScript the resolver follows `const` string and
integer bindings, nested and computed-literal destructuring, parameter
defaults, `with (console)` blocks, `require` and `createRequire`
aliases, `Reflect.get` with a literal key and `Reflect.apply`. It
reports as unresolved: a computed member name or `with` target it
cannot resolve, a non-literal `import()`/`require()` specifier, `eval`,
`Function`, `vm` runners, `setTimeout` with a code string, property
descriptor reflection over an output object, and `fs.writeSync` to an
fd that is not a known integer.

For C# the resolver reads `global::` qualified names as absolute paths,
follows `typeof(T).GetMethod("M")` and `Type.GetType("T")` (also through
a local variable) to the symbol `T.M`, and resolves base lists
symbolically (`using` aliases, namespaces and `global::`) into a
project-wide class hierarchy, so `print` inherited from
`UnityEngine.MonoBehaviour` is found through any chain of project
classes, across files, unless the class declares its own `print`.
`[DllImport]` and `[LibraryImport]` externs bind the managed method name
(or its `EntryPoint`) to `DllImport.<lib>.<entry>`, which the
`cs.pinvoke` row matches. It reports as unresolved: a reflective lookup
with a computed member name or type that could reach an output atom, a
`print` call in a class whose base class the project cannot see, and a
computed `EntryPoint`. `NativeLibrary.GetExport` and
`Marshal.GetDelegateForFunctionPointer` resolve as catalogue calls, but
the function they bind is not followed, so they also report as unresolved:
`GetDelegateForFunctionPointer` always, `GetExport` and
`Delegate.CreateDelegate` unless the member name is a literal no output atom
ends in, and `Activator.CreateInstance` unless its type is `typeof(T)`.

For Python the resolver follows `from module import *` of a project
module (the names its literal `__all__` lists, `+=` extensions included;
without one, every public export, names starting with `_` excluded) and
re-export chains of any length: exports are linked to their origin
symbol, and scanning repeats until the project export table stops
changing. It scans `exec` and `eval` of constant source (string
literals, implicit and `+` concatenation, names bound once to such a
constant, `compile(<constant>, ..)`) as Python in the calling scope,
with hits attributed to the call; a `globals` argument written as a dict
literal with string keys (and no `locals`) replaces the calling scope with
exactly those names, while `globals()` or any other mapping keeps the calling
scope as an over-approximation. It reports as unresolved: `exec` or
`eval` of any other source, constant source that does not parse, and
nesting deeper than four layers. Known limits: a non-literal `__all__` is
treated as absent, and names a star-imported module defines locally (rather than aliases)
do not shadow builtins.

Python capability entry points (ticket 01M6422ZVVSTEKVMY0PR269X33): the registry in
`gob_symbols::capvocab` covers the os exec/spawn/fork family, `pty`, asyncio subprocess and
stream constructors, `http.client`, urllib3, httpx, smtplib, ftplib, `os.environ` reads (call,
index or iteration), ctypes loaders, pickle-family loaders and archive extraction. Methods on
the connection objects they return, and asyncio loop methods, are not registered.

A capability use also reaches the node that calls into the code that uses it (ticket
01M642304NQ5XQP3WWD0T8Z2BM): the finding's examples name the call and, after `->`, the original
use site; an unproven hop is reported Unresolved on the `/receiver` anchor.

Python capability uses (CAP001) also follow a name across project
modules and across several bindings (ticket 7XKRQQ2). `from helpers
import r` and `import helpers; helpers.r(..)`, absolute or relative
(`from .helpers import r`, `from . import helpers`), resolve through the
project module's own imports, aliases and re-export chains to the origin
symbol (`subprocess.run`); a name the module only defines locally is a
repository item and is no capability. A name with more than one possible
binding (an import followed by a definition or assignment, a `try` /
`except ImportError` fallback, a conditional shadow) is reported once
per possible origin, as unresolved; bindings that agree stay certain.
Function parameters and locals still shadow an import. Known limits:
bindings are not ordered flow-sensitively, so an import followed by a
rebinding is reported unresolved even when the rebinding is dead, and
`x = run` of a multiply bound name is not followed.

## 5. Cross-cutting rules for the resolver

1. Transitive wrappers. A function whose body calls an atom becomes an
   atom itself for callers outside the logging module (`re-export` and
   `macro-wrap` are the one-hop cases; the call graph handles the rest).
   The logging module is the allow-listed boundary; calls inside it are
   never reported.
2. Argument conditions. Atoms with `when` match only when the argument
   constant-folds (or flows through `handle-flow`/`fd-literal`) to the
   named condition; if the argument cannot be resolved the finding is
   `unresolved-dynamic`, reported advisory, not silent.
3. Shadowing. A binding in an enclosing scope (parameter, local,
   `def print`, `let console`) removes the atom for that scope;
   scopes follow the language grammar, not indentation.
4. Strings and comments are never searched; docstrings and test fixtures
   are plain string nodes.
5. Tests and build scripts. `#[cfg(test)]`, `tests/`, `build.rs`, `__main__`
   guards and CLI entry points are exempted by the rule's path
   configuration, not by this catalogue.
6. `sev = "advisory"` atoms are reported at warn level by default and can
   be promoted per project; every other atom is a waivable error
   (`frob:waive` with a reason).

## 5a. Universal-model witness

`log/universal.rs` resolves output calls for the Rust and
Python groups through gob-symbols `calls` and `uses`, with no callee text
matching. Argument conditions are queried from U: each call's byte span
(`start`/`end`) is split into positional and keyword arguments, and `when`
(fd or path literals such as `write(1, ..)` or `open("/dev/stdout")`),
`mode_arg` and `capture-kwarg` (`subprocess.run(.., capture_output=True)`
suppresses the atom) are evaluated against them. An argument that is a
literal or a dotted path (resolved through `uses` aliases) is decided; a call
with no known span has empty arguments. Handle-flow is followed one hop: a name
bound exactly once in the file (`h = sys.stdout`, `fd = 1`) stands for its right-hand side
when it is an argument; a rebound name is not followed, so the scanner result stands. A mode-aware
call whose `mode_arg` is neither a literal nor a once-bound name is listed by
`mode_unresolved_calls`; the `pass.rs` cross-check reports each such call the scanner did not
already hit or flag as a LOG001 Unresolved finding (anchor `universal-mode`), never silently clean.
Deeper flow (through fields, calls, or method receivers) needs type inference and stays with the scanner.
`pass.rs` cross-checks it against the language scanners: a call
the model resolves that the scanner neither reports nor lists as unresolved
becomes a LOG001 Unresolved finding, so disagreement is never clean. Matching is by
byte offset: gob-symbols records each call site's `start`/`end` byte span, and a model call is
covered only when its span overlaps a scanner hit or unresolved range, so a second call on a line
the scanner already reported is still caught (a call with no known span is reported, not hidden).
JavaScript/TypeScript and C# are resolved too: C# `using Ns;` globs and `using A = Ns.T;` aliases
are expanded to candidate paths, and the C# adapter records each call's byte span, so C# calls
are covered by span like the others (span-less sites in other languages fall back to the line). Java is
resolved with byte spans: the Java adapter records every method invocation and object creation in a
method or constructor, and its imports (`import a.B;`, `import a.*;`, `import static a.B.m;`) become
uses; a bare head also tries each wildcard package and the implicit `java.lang`. Bash is resolved too:
the shell adapter records each plain simple command (not captured or redirected ones) with its byte
span, and the command name is the callee. C/C++ is resolved too: the adapter records call sites with byte spans and `using` declarations as
uses, and `::` is the path separator.

## 6. Coverage against ~JKKJPTT

| ~JKKJPTT criterion | Where |
|---|---|
| 1 direct calls: Rust macros, Python `print`, JS `console.*`, C# `Console.Write*` | `rust.print*`, `py.print`, `js.console-*`, `cs.console-write` |
| 4 Python list (print, sys streams, writelines, flush, `__stdout__`, `os.write`, `os.fdopen`, `/dev/stdout`, subprocess, traceback, pprint, warnings, handlers, redirect_stdout) | `py.print`, `py.sys-*`, `py.os-*`, `py.path-std`, `py.subprocess`, `py.traceback`, `py.pprint`, `py.warnings`, `py.logging-*`, `py.redirect` |
| 5 symbolic detection with alias and re-export fixtures | section 3 classes, each atom's `via` |
| 6 catalogue read by the rule | section 2 blocks |

## 7. Open points

- Method receivers on user types (a field of type `Stdout` passed through
  several structs) need type inference; the first release resolves one
  hop of `handle-flow` and reports the rest as `unresolved-dynamic`.
- Languages beyond the table (Kotlin, Go, Swift, Ruby, PHP) are out of
  scope until grimble supports them; the schema needs no change to add
  them.
- Third-party printers (`rich`, `chalk`, `click`) are listed advisory
  because their set is open-ended; projects extend the table by adding
  rows in a local override block of the same shape.

## Implementation status (LOG001 and LOG002)

The `grimble-check` rules LOG001 and LOG002 read this catalogue at build
time (`include_str!`), so a new row needs no code change. Known gaps,
each tracked as a follow-up ticket:

- Atoms with `sev = "advisory"` are loaded but not reported, because
  `gob_rules::Severity` has only Unresolved and Error.
- Atoms whose `when` is a data-flow condition (not an fd or path
  literal) are skipped; `handle-flow` is not tracked past one binding.
- A `mode_arg` that is not a string literal is skipped, not flagged.
- Rust `macro_rules!` expansion and `extern "C"` FFI atoms are not
  resolved.
- Java, C/C++, CUDA (tree-sitter-cuda, run through the C scanner), Zig and
  Bash are scanned, with `when`-conditioned shell and stdio atoms reported by the scanner.
- Dynamic JavaScript targets such as `console[name]` are not yet
  reported as Unresolved.

## Section map

Each numbered section below lives in the file named under it; the numbers are the citation numbers of this document ("output-atoms.md section N").

## 4 Languages
In [output-atoms-languages.md](output-atoms-languages.md#4-languages).
