# Language expansion: grammars, comment syntax and public symbols

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor | **Implementation:** partial

One purpose: the per-language facts an adapter author reads before writing an adapter. Informative research.

Split from [language-expansion.md](language-expansion.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "language-expansion.md N" names the section below. Other sections: see the [index in language-expansion.md](language-expansion.md#contents).

## 4. Tree-sitter grammar availability and maturity

### 4.1 What this repository actually uses

The ticket text says the repo "already depends on tree-sitter-language-pack".
It does not. Grep of every `Cargo.toml` finds no such dependency.
Grammars are individual pinned crates in `crates/gob-languages`, each
behind a feature (`rust markdown toml python csharp go java c cpp
typescript tsx javascript jsx css scss html yaml shell`, with `tree-sitter`
pinned `=0.27.0`). `Cargo.toml` at the workspace root carries
`[profile.dev.package.tree-sitter-*]` overrides for the same set. The
pinning rule is documented in `crates/gob-languages/Cargo.toml` ("the pin is part of the cache
identity"). That convention, one exact-pinned crate per language behind a
feature, is what a new language follows. Using the language pack
instead would change the cache identity model and is a separate
decision, not assumed here.

Which targets are already wired (main branch, this worktree):
Python, JavaScript, TypeScript, TSX, JSX, C, C++, C#, Java, Go, Rust,
Shell (grammar `tree-sitter-bash =0.25.1`), PowerShell (grammar
`tree-sitter-powershell =0.26.6`, MIT, `.ps1` and `.psm1`; `.psd1` data manifests
are not read), CSS, SCSS, HTML, YAML, TOML,
Markdown. Symbol adapters exist in `gob-symbols` for C#, Java, Go, C and
C++ (shared), Python, Rust, TypeScript family, Shell, PowerShell (function units and
command call sites; aliases are recorded as written, resolving them to cmdlets
belongs to the capability scanner), CSS, HTML, YAML,
Markdown (`crates/gob-symbols/src/*.rs`).

Zig and CUDA: ticket ~233F9ZV (worktree `/home/logan/projects/frob-wt/233F9ZV`,
NOT landed) adds `Language::Zig` and `Language::Cuda`, features `zig`
and `cuda`, with `tree-sitter-zig =1.1.2` and `tree-sitter-cuda =0.21.2`,
comment discovery for both, and in `gob-symbols/src/lang.rs` maps both to
`Lang::OpaqueText` ("no gob_caps::Lang row yet: symbols treat Zig and
CUDA as text with no adapter"). So at this writing they parse and their
comments are found, but no public-symbol extraction exists. That is the
real starting point for batch 1.

### 4.2 Availability table

"Pack" = listed in the tree-sitter-language-pack README (371 languages,
repo `xberg-io/tree-sitter-language-pack`, crate v1.25.0 updated
2026-11-06) with the upstream grammar repository shown. "Crate" = a
standalone grammar crate on crates.io, with version and last-update
date from the crates.io API. The pack list proves a grammar exists; it
does not prove quality. Maturity here is only what could be
measured: recency of the last crates.io release and, for the repo's own
adapters, that they are used. Anything about parse completeness,
error-recovery or corpus coverage is `(unverified)` and each adapter
ticket must test the grammar on a real corpus of the language before
committing to it.

| Language | In repo now | Pack (upstream) | crates.io crate | Class |
|---|---|---|---|---|
| Python, JS, TS, TSX, C, C++, C#, Java, Go, Rust, Bash, CSS, HTML, YAML | yes | yes | in `gob-languages` | wired |
| SQL | no | yes (`Goldziher/tree-sitter-sql`; also tsql, bigquery variants) | `tree-sitter-sequel` 0.3.11, 2025-10-01 | crate; dialect risk |
| PowerShell | yes (F1 adapter) | yes (`airbus-cert/tree-sitter-powershell`) | `tree-sitter-powershell` 0.26.6, 2026-10-28 | wired |
| PHP | no | yes (`tree-sitter/tree-sitter-php`) | `tree-sitter-php` 0.25.1, 2026-10-06 | crate |
| Kotlin | no | yes (`fwcd/tree-sitter-kotlin`) | `tree-sitter-kotlin` 0.3.8, 2024-08-03; `tree-sitter-kotlin-ng` 1.1.0, 2025-01-09 | crate; two competing grammars |
| Swift | no | yes (`alex-pinkus/tree-sitter-swift`) | `tree-sitter-swift` 0.7.4, 2026-10-04 | crate |
| Ruby | no | yes (`tree-sitter/tree-sitter-ruby`) | `tree-sitter-ruby` 0.23.1, 2024-11-11 | crate |
| CUDA | in ~233F9ZV | yes (`tree-sitter-grammars/tree-sitter-cuda`) | `tree-sitter-cuda` 0.21.2, 2026-09-15 | crate (pending landing) |
| Zig | in ~233F9ZV | yes (`tree-sitter-grammars/tree-sitter-zig`) | `tree-sitter-zig` 1.1.2, 2024-12-22 | crate (pending landing) |
| Scala | no | yes (`tree-sitter/tree-sitter-scala`) | `tree-sitter-scala` 0.26.9, 2026-11-07 | crate |
| Dart | no | yes (`UserNobody14/tree-sitter-dart`) | `tree-sitter-dart` 0.3.0, 2026-10-25 | crate |
| Lua | no | yes (`MunifTanjim/tree-sitter-lua`) | `tree-sitter-lua` 0.5.0, 2026-02-26 | crate |
| Objective-C | no | yes (`tree-sitter-grammars/tree-sitter-objc`) | `tree-sitter-objc` 3.0.2, 2024-12-16 | crate |
| R | no | yes (`r-lib/tree-sitter-r`) | `tree-sitter-r` 1.3.0, 2026-06-19 | crate |
| Terraform / HCL | no | yes (`MichaHoffmann/tree-sitter-hcl`; also `tree-sitter-grammars/tree-sitter-hcl` as "terraform") | `tree-sitter-hcl` 1.1.0, 2025-05-16 | crate |
| Dockerfile | no | yes (`xberg-io/tree-sitter-dockerfile`) | `tree-sitter-dockerfile` 0.2.0, 2024-05-09 | crate; stale |
| Makefile | no | yes (`alemuller/tree-sitter-make`) | not queried | pack only until checked |
| CMake | no | yes (`uyha/tree-sitter-cmake`) | not queried | pack only until checked |
| Groovy | no | yes (`Decodetalkers/tree-sitter-groovy`) | `tree-sitter-groovy` 0.1.2, 2024-11-19 | crate; 0.1 |
| Elixir | no | yes (`elixir-lang/tree-sitter-elixir`) | `tree-sitter-elixir` 0.3.5, 2026-03-02 | crate |
| Haskell | no | yes (`tree-sitter/tree-sitter-haskell`) | `tree-sitter-haskell` 0.24.1, 2026-09-30 | crate |
| F# | no | yes (`ionide/tree-sitter-fsharp`) | not queried | pack only until checked |
| OCaml | no | yes (`tree-sitter/tree-sitter-ocaml`) | `tree-sitter-ocaml` 0.26.0, 2026-09-13 | crate |
| Julia | no | yes (`tree-sitter/tree-sitter-julia`) | `tree-sitter-julia` 0.23.1, 2024-11-11 | crate |
| Perl | no | yes (`tree-sitter-perl/tree-sitter-perl`) | `tree-sitter-perl` 1.1.2, 2025-12-27 | crate |
| Visual Basic .NET | no | yes, as "vb" (`CodeAnt-AI/tree-sitter-vb-dotnet`) | not queried | pack only; unproven (unverified) |
| GDScript | no | yes (`PrestonKnopp/tree-sitter-gdscript`) | not queried | pack only until checked |
| Fortran | no | yes (`stadelmanma/tree-sitter-fortran`) | `tree-sitter-fortran` 0.6.0, 2026-04-24 | crate |
| Ada | no | yes (`briot/tree-sitter-ada`) | `tree-sitter-ada` 0.9.2, 2026-10-28 | crate |
| Delphi / Pascal | no | yes, as "pascal" (`Isopod/tree-sitter-pascal`) | `tree-sitter-pascal` 0.10.2, 2025-12-23 | crate; Delphi dialect coverage (unverified) |
| Erlang | no | yes (`WhatsApp/tree-sitter-erlang`) | `tree-sitter-erlang` 0.21.0, 2026-10-07 | crate |
| Nix | no | yes (`nix-community/tree-sitter-nix`) | not queried | pack only until checked |
| Solidity | no | yes (`JoranHonig/tree-sitter-solidity`) | not queried | pack only until checked |
| Assembly | no | only per-assembler grammars: `asm` (`rush-rs/tree-sitter-asm`), `nasm`, `x86asm` | `tree-sitter-asm` 0.24.0, 2025-02-06 | fragmented |
| MATLAB | no | yes (`acristoffers/tree-sitter-matlab`) | `tree-sitter-matlab` 1.3.3, 2026-11-06 | crate |
| COBOL | no | yes (`nolanlwin/tree-sitter-cobol`) | `tree-sitter-cobol` 0.1.0, 2025-08-22 (617 downloads) | crate; barely used |

Classes used above: **wired** (already a feature here), **crate** (a
standalone crate exists, so the add is a feature plus pin), **pack
only** (a grammar exists in the pack's sources, but no standalone crate
was confirmed; the adapter needs a vendored or git dependency, and the
repo's pinning model must be extended), **none** (no usable grammar).

### 4.3 Targets with no usable grammar

No row in section 3 is entirely without a grammar, but the cost
differs and these need a decision before their batch:

- **Assembly**: no single grammar; the dialect (NASM, GAS, MASM, ARM) is
  not knowable from the extension `.s`/`.asm`. Plan for text-only
  (`OpaqueText`) with comment scanning for the arch family per file. No
  symbols beyond labels.
- **Visual Basic .NET, COBOL, Dockerfile**: a grammar exists, but the
  fetched evidence for quality is weak (VB grammar upstream owner, COBOL
  crate has 617 downloads, Dockerfile last release 2024-05-09).
  Mark each as `OpaqueText` plus lexical directive scanning (the
  existing lexical no-grammar path) until a corpus test justifies promoting it.
- **VBA, ABAP, Ladder Logic, LabVIEW**: out of scope, see section 3.

The lexical fallback is what makes the no-grammar group tractable:
directives are honoured (PARSE002) or reported when the comment syntax
is unrecognised (PARSE001), but they are "matched lexically and still
invisible to structural gates". That is cost-low, value-low, and is the
default for any pack-only or doubtful grammar.

## 5. Comment syntax for the directive DSL

A directive is `frob:<verb> ...` in a comment. Per
`docs/design/shared/code-model.md` it must start a comment line (text
before it on the same comment line makes it prose) and binds to the
next item or the enclosing section. That requires, per language: (a) a
form that can occupy a whole line by itself, (b) a way to know the
comment is a real comment and not a string, heredoc or doc literal, and
(c) a rule for where the binding anchor is.

Notation: `L` line comment opener, `B` block form, `N` yes if block
comments nest. "Directive form" is the form adapters should recognise;
block forms are accepted only where noted. All entries are from the
language specifications as known to the author and were NOT re-fetched
this pass (unverified); the existing C-family, Python, shell and Rust
entries match `crates/gob-languages/src/comments.rs`, which was read.

### 5.1 Plain cases

| Language | L | B | N | Directive form | Awkward notes |
|---|---|---|---|---|---|
| Java, C#, C, C++, CUDA, Go, JS, TS, Kotlin, Swift, Scala, Dart, Rust, PHP, Objective-C, Groovy, Solidity, Zig, Gleam | `//` | `/* */` (not Zig, not Gleam) | Rust, Kotlin, Swift, Scala, Dart: yes (unverified). Java, C#, C, C++, CUDA, Go, JS, TS, PHP, Groovy, Solidity, Objective-C: no | `//` line | Zig has no block comment at all; Gleam too. `///` and `//!` (Zig, Rust, Gleam `///` `////`) are doc comments: a directive on them is allowed only if the adapter treats doc lines as comments (code-model.md rule for `///`). Non-nesting block: a `*/` inside quoted text ends it, so a scanner must be string-aware (the existing `csharp_plain` and `web_plain` do this). |
| PHP (extra) | `//` and `#` | `/* */` | no | `//` | `#[` starts an attribute in PHP 8, not a comment; `#` followed by `[` must not be scanned as a directive start. Also `?>` ends a `//` comment mid-line. Inline HTML outside `<?php` is not code. |
| Python, Ruby, R, Perl, Elixir, GDScript, Julia, Nim-style hash | `#` | Ruby `=begin`/`=end`; Perl POD `=pod`..`=cut`; Julia `#= =#` (nests) | Julia yes | `#` | Python: docstrings are string literals, not comments; a directive in a docstring is not a directive. Significant indentation: the directive line must sit at the indent of the symbol it binds to, and a `#` line never changes indentation parse, so a directive between a decorator and the def is legal but binds to the def. Ruby's `=begin` must start at column 0. Perl `#` also appears in regex `/x` and `qw()`; a heredoc body can contain `#` that is text. |
| Lua | `--` | `--[[ ]]` and `--[==[ ]==]` (level-matched) | only by differing `=` count | `--` | `--[[` opens a block even when intended as a line comment; the scanner must test for `[` `=`* `[` immediately after `--`. |
| Haskell | `--` | `{- -}` | yes | `--` | `--` followed by an operator character (`-->`, `--|`) is an operator, not a comment; `{-# ... #-}` is a pragma, not a comment. |
| OCaml | none | `(* *)` | yes | `(* ... *)` single line | no line comment, so a directive must be a one-line block comment; strings inside comments are lexed, so an unbalanced `"` inside breaks nesting. |
| F# | `//` | `(* *)` | yes | `//` | `(*)` is the multiplication operator in parentheses, not a comment start. |
| Erlang | `%` | none | - | `%` | `%%` and `%%%` conventionally document modules; any count is the same comment. |
| Ada | `--` | none | - | `--` | none. |
| Fortran | `!` (free form) | none | - | `!` | Fixed form: `C`, `c`, `*`, or `!` in column 1; `!` inside a character literal is text. Both forms occur in the wild; treat `.f`/`.F` as fixed and `.f90` and later as free (unverified). |
| COBOL | `*>` (free form) | none | - | `*>` | Fixed form: `*` in column 7; columns 1-6 and 73-80 are not code. No block comment. A directive in fixed form must have `*` at column 7, which constrains the adapter. |
| MATLAB | `%` | `%{` ... `%}` each alone on a line | yes | `%` | `%{` is only a block if alone on its line. `...` begins a continuation that comments out the remainder of the line. |
| SQL | `--` | `/* */` | PostgreSQL yes, most others no | `--` | MySQL requires a space after `--`; `/*! ... */` and `/*+ ... */` are executable hint comments, not prose; dialect is not known from `.sql`. Stored-procedure bodies delimited by `$$` contain code, so comment scanning must not stop at `$$`. |
| PowerShell | `#` | `<# #>` | no | `#` | `<# ... #>` is also help text (comment-based help); here-strings `@" "@` hold `#` text; `#requires` is a statement-like comment. |
| Bash / shell | `#` | none | - | `#` | `#` starts a comment only at the start of a word (`$#`, `${#x}`, `a#b` are not); here-document bodies contain `#` text; `#!` on line 1 is the interpreter line, not a directive. Already handled by `hash_comment_starts`. |
| Dockerfile | `#` | none | - | `#` at line start only | a `#` after an instruction is part of the argument, not a comment. Leading `# syntax=` and `# escape=` are parser directives, not prose. |
| Makefile | `#` | none | - | `#` | A trailing backslash continues a comment onto the next line; a `#` inside a recipe line is passed to the shell, where it is a shell comment. |
| CMake | `#` | `#[[ ]]` and `#[=[ ]=]` | no | `#` | bracket-comment rules like Lua. |
| Terraform / HCL | `#` and `//` | `/* */` | no | `#` or `//` | none beyond string interpolation `"${...}"`. |
| Nix | `#` | `/* */` | no | `#` | `''` multi-line strings contain `#` text. |
| Visual Basic .NET | `'` and `REM` | none | - | `'` | The `''' ` triple form is the XML doc comment. A trailing `_` continues the line. No block comment. |
| Delphi / Pascal | `//` | `{ }` and `(* *)` | no (mixing is allowed) | `//` | `{$...}` and `(*$...*)` are compiler directives that look like comments. |
| Assembly | `;` (NASM, MASM) | `/* */` (GAS) | no | arch dependent | GAS uses `#`, `@`, `//` or `;` depending on target; a `;` can also be a statement separator; nothing is knowable from the extension. |
| Clojure and Lisp family | `;` | `#\| \|#` (Common Lisp, Scheme) | yes | `;` | `#_` discards the next form and `(comment ...)` is real code evaluated to nil; neither is a comment for the scanner. |

### 5.2 Languages with no line comment, or a block that cannot nest

- **No line comment**: OCaml (block only), plus none of the others in
  the list; COBOL fixed form uses a column marker instead of an opener.
  Directive form must be a block comment containing one line.
- **Block does not nest**: Java, C#, C, C++, CUDA, Go, JS, TS, PHP, Groovy,
  Solidity, Objective-C, PowerShell, Delphi, SQL (most dialects), HCL.
  `/* frob:ticket X */` is safe only if the text does not contain `*/`.
- **No block comment at all**: Zig, Gleam, Erlang, Ada, Fortran, COBOL,
  Python, shell, Bash, Make, Dockerfile, R, Elixir. A multi-line
  directive must repeat the line opener on every line.
- **Significant indentation constrains placement**: Python, GDScript,
  Nim, Haskell (layout), F# (offside), Elixir (not significant but
  conventionally aligned), Makefile (tab-prefixed recipes), YAML
  (already handled). Rule: the directive sits on its own line, at the
  indentation of the item it binds to, immediately before it.
- **Comment indistinguishable from other syntax** (parser must decide):
  PHP `#[`, Haskell `-->`, F# `(*)`, Perl `#` in regex, shell `$#`,
  MySQL `--` without trailing space, Lua `--[[`, SQL hint comments.

## 6. What "public symbol" means, per language

The model is the one in `docs/design/shared/code-model.md`: a symbol
carries an `ATTR_VISIBILITY` of `public` or `private` (plus whatever
the existing adapters emit). This section states the intended mapping so
an adapter author does not choose one. "Surface" means what an
obligation gate (`frob:tests`, docstring coverage) treats as public.

Existing rules, read from the adapters in this worktree, which stay
unchanged unless a gap is noted:

- **Rust**: `pub` is public; `pub(crate)`/`pub(super)`/`pub(in ...)`
  are NOT public surface (restricted); private otherwise (unverified for
  the exact adapter edge cases; the Rust adapter was not read for this
  document).
- **Go** (`go.rs`): leading upper-case letter is public, else private.
- **C and C++** (`c.rs`): `static` is private, everything else public.
  Header/implementation split is not modelled: a definition in `.c`
  and its declaration in `.h` are two symbols. Intended rule: a
  declaration in a header is the public symbol; the matching
  definition binds to it (one obligation, not two); a definition with
  no header declaration and not `static` is public-by-linkage but
  flagged `unpublished`; `static` and anonymous-namespace members are
  private. This is a design statement, not what `c.rs` does today.
- **Java** (`java.rs`): `public` or `protected` is public, else
  private. Package-private is therefore private, which matches
  intent: it is not API outside the package. Nested types inherit
  nothing (a `public` member of a non-public class is not reachable;
  intended rule: public only if every enclosing type is public or
  protected (unverified in the adapter)).
- **C#** (`csharp.rs`): `public` (and members of interfaces and enums)
  is public; `internal`, `private`, `protected internal` handling per
  `visibility_of`: `internal` is not public. Types default to
  `internal`, members of classes default to `private`. Intended rule is
  the same as the adapter's; `protected` is treated as public surface
  only for an unsealed `public` type (unverified in the adapter).
- **Python**: no enforced visibility; convention is a leading
  underscore is private and `__all__`, when present, overrides.
- **TypeScript and JavaScript**: `export` is public; a class member is
  public unless `private`/`#name`; `@internal` JSDoc is a hint only.
- **Shell** (`shell.rs`): functions have no visibility; see below.

Intended rules for languages with no adapter yet:

| Language | Public means | Private means | Notes |
|---|---|---|---|
| Zig | `pub` declarations (`pub fn`, `pub const`, `pub var`, `pub usingnamespace`); a `pub` field in a container is absent: fields are always accessible | non-`pub` top-level declarations | `export fn` is the C ABI surface and is ALSO public. `test "name"` blocks are not symbols. The file is itself a struct; `@import` of a file exposes only `pub`. |
| CUDA | as C++ (below) plus kernels: `__global__` functions are public entry points (launchable); `__device__` functions are public only when declared in a header or `extern` | `static`, anonymous namespaces, and `__device__` functions not in a header | `__host__ __device__` is one symbol, not two. `.cuh` is a header. |
| Bash / shell | every function defined at file top level is public: shell has no visibility | none | Convention: a leading underscore (`_helper`) is private (unverified, convention not enforced). Only functions and exported variables (`export X`) are symbols; plain variables are not. A file meant to be `source`d vs executed has the same surface; the rule treats `main` as the entry, not a symbol requiring tests. |
| PowerShell | functions and cmdlets are public unless the module has an `Export-ModuleMember` or a manifest `FunctionsToExport`, in which case only those are public | non-exported module functions; `private:` scope | |
| Kotlin | default is public; `internal` is NOT public; `private`, `protected` not public | `private`, `internal`, `protected` (top-level) | Matches C# `internal` choice. Companion members belong to the class's rule. |
| Swift | `public` and `open` are public; `internal` (the default), `fileprivate`, `private` are not | everything else | Default is internal, so absent modifier means private. |
| Scala | public unless `private` or `protected`; `private[pkg]` is not public | | `object` members are static-like. |
| PHP | `public` members and all top-level functions/classes (PHP has no file visibility) | `private`, `protected` | |
| Ruby | methods are public by default; after a `private` keyword line (or `private :name`) they are private | `private`, `protected` | The `private` keyword is a method call, state changes mid-class; the adapter must track it in order. `module_function` makes copies. |
| Dart | a name beginning with `_` is library-private; all else public | leading `_` | Privacy is per library (file), not per class. |
| Lua | functions assigned into the returned module table (`M.f`, `return { f = f }`) are public; `local function` is private | `local` | Convention-based. Whole-file tables returned by `require`. |
| Objective-C | declared in the `@interface` in a header is public; methods only in the `@implementation` or a class extension are private | | Same header/implementation problem as C. |
| R | package: names in `NAMESPACE` via `export()` are public; a name starting with `.` is private by convention | | `NAMESPACE` is a separate file; the adapter needs it. Script-only R has no public surface. |
| SQL | schema objects (`CREATE FUNCTION/PROCEDURE/VIEW/TABLE`) are public unless in a non-default private schema | | Dialect decides; one rule is not honest. Treat object definitions as the symbols and visibility as `public` for all. |
| Terraform / HCL | `variable` and `output` blocks are the module's public interface; `resource`, `data`, `locals` are private | | |
| Dockerfile | no symbols; stages (`FROM x AS name`) and `ARG`/`ENV` are the only nameable things; treat as public | | |
| Makefile / CMake | targets are public; a target whose name begins with `.` or `_` is private; CMake `function()`/`macro()` are public | | |
| Groovy | default is public; Gradle `build.gradle` is script code with no surface | `private`, `protected` | |
| Elixir | `def` is public; `defp` is private; `defmacro` public, `defmacrop` private | `defp`, `defmacrop` | `@moduledoc false` hides docs only. |
| Haskell | with an export list, only the listed names; without one, everything top-level is exported | names not in the list | Export lists are per module and include re-exports. |
| OCaml | names in the `.mli` are public; without an `.mli`, everything top-level is public | names absent from the `.mli` | Same header/implementation shape as C. |
| F# | public by default; `private`, `internal` restrict; an `.fsi` signature file restricts as `.mli` does | `private`, `internal`, absent from `.fsi` | |
| Julia | names in `export` are public; since Julia 1.11, `public` declares non-exported public names (unverified for version) | everything else | |
| Perl | package subs not beginning with `_` and, if `@EXPORT`/`@EXPORT_OK` present, those; `my` subs private | `_`-prefixed | Convention-based. |
| Visual Basic .NET | `Public` is public; `Friend`/`Private`/`Protected` not | | Defaults mirror C#: types default Friend. |
| GDScript | everything public; a leading `_` is private by convention | `_`-prefixed | |
| Fortran | in a `module`, public by default unless `private` statement or attribute; with `public ::` list, only listed | per module | |
| Ada | declarations in the package specification (`.ads`) are public until a `private` part; the body (`.adb`) is private | spec after `private`, body | Header/implementation split like C. |
| Delphi / Pascal | declarations in the `interface` section are public; `implementation` section is private; class members `public`/`published` are public | | |
| Erlang | functions in `-export([...])` are public | all others | |
| Nix | no visibility; attributes of the returned set are public; `let` bindings private | `let` | |
| Solidity | `public` and `external` functions and state variables are public; `internal` and `private` are not | | Interface and library members follow the same keywords. |
| Assembly | labels declared `.globl`/`global`/`PUBLIC` are public; others private | | Directive spelling per assembler. |
| MATLAB | all functions in a file visible; only the first function in a `.m` file is callable from outside, the rest are local; `classdef` blocks have `Access` attributes | local functions, `Access=private` | |
| COBOL | a program is public by its `PROGRAM-ID`; paragraphs and sections are private to it (CALL targets are the surface) | | The "public symbol" notion is weakest here. |

For every row: the rule is the first design cut. It is checked against
each language's specification and a corpus when the adapter is built,
not before; the right-hand columns were not re-verified against
language specifications in this pass (unverified).
