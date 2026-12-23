# The .grmb language: lexical structure, files and use

> **Status:** draft | **Owner:** grimble | **Decisions:** D6, D58, D65, D70-D74, D77, D124-D133, D139-D207 | **Audience:** rule author | **Implementation:** implemented

One purpose: how a .grmb file is tokenised, which words are keywords, and how files include each other. Normative; implemented in grimble-model (lex, parse, keywords).

Split from [grmb-spec.md](grmb-spec.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "grmb-spec.md N" names the section below. Other sections: see the [index in grmb-spec.md](grmb-spec.md#contents).

## 2. Lexical structure

### 2.1 Encoding and lines

- Files are UTF-8 without a byte-order mark. Invalid UTF-8, a BOM or a
  NUL byte makes the whole file `opaque(reason=not-utf8)` in U (section
  9) and one MDL000 finding; nothing else is read from it.
- Line terminators are LF or CRLF; a bare CR (one not followed by LF) makes the whole file
  `opaque(reason=binary)` and one MDL000 finding, as for invalid UTF-8. `grimble fmt`
  writes LF and exactly one final newline.
- Tabs and spaces are whitespace. Whitespace separates tokens and is
  otherwise insignificant.
- Identifiers and keywords are ASCII. Strings and comments may hold any
  UTF-8 (this repository keeps its own files ASCII by project rule; that is
  not a property of the language).

### 2.2 Tokens

```
ident      = ( ALPHA | "_" ) { ALPHA | DIGIT | "_" } ;
number     = DIGIT { DIGIT } [ "." DIGIT { DIGIT } ] ;
quantity   = number , [ WS ] , unit ;          (* "30 s", "5 req/s", "4KiB", "3 [KiB/(req*s)]" *)
date       = DIGIT DIGIT DIGIT DIGIT "-" DIGIT DIGIT "-" DIGIT DIGIT ;
string     = '"' , { char | escape } , '"' ;
escape     = "\\" ( '"' | "\\" | "n" | "t" | "r" | "u{" HEX { HEX } "}" ) ;
punct      = "{" | "}" | "(" | ")" | "[" | "]" | ";" | "," | ":" | "::"
           | "." | "=" | "->" | "<=" | "&" | "|" | "!" | "~" | "!="
           | "=>" | "-!>" | "*" ;                (* planning tokens, D125 *)
raw_ident  = "r#" ident ;                        (* identifier escape, D155 *)
```

The planning tokens `=>`, `-!>` and `*` are taken by maximal munch; each
was a lexical error (MDL000) before, so their addition is valid within
major 2 (3.4). `->` is never a prefix of a new token (`-!>` differs at the
second character), and `!` keeps its selector meaning: `a -!> b` never
lexes as `a - ! > b`. `*` is a token only in an impl header (`for *`);
inside a selector it is a glob character within a string. `r#` was a
lexical error before as well (`#` is no token), so the escape is additive.

One token, one meaning (D152, evidence E24, E39):

| Token | Meaning, everywhere it appears |
|---|---|
| `->` | follows or moves to: flow and claim endpoints `A -> B`, a scenario link |
| `-!>` | follows on `ok`, collecting every other variant (12.3) |
| `=>` | maps a pattern to its consequence, read left to right: a match `e => { arms }`, an arm `pattern => chain;`, an outcome-map entry `source => variant;` |
| `:` | has kind or type: node trust, flow endpoints, actor kind, step outcome type |
| `*` | every scenario, in `impl S for *` |

One keyword, one meaning, for the words that appear in several clauses
(D176):

| Word | Meaning, everywhere it appears |
|---|---|
| `for` | restricted to: `impl S for SC` (to one scenario), `verified_by ... for PAIR` (to one arm), `exempt A at SEL` (to a selection) |
| `kind` | the kind of this thing: node kind, `kind(...)` unit-kind predicate |
| `on` | about or at a target: `accept R on REF`, `assumed "..." on NODE`, `on page P` |
| `in` | located in: `in node N` on an actor or an impl |
| `as` | renames a prefix: `use ... as P` only |

- A string contains no raw newline; a multi-line text is written as
  adjacent strings joined by the parser (`"a" "b"` is `"ab"`) only in
  value position, never in a selector. There are no raw strings.
- `date` is an ISO calendar date, UTC, validated (month 01-12, day valid
  for the month). It is the only date form (`until=`).
- A `quantity` is a number followed by a unit from the CLOSED table
  below. The unit may be attached (`30s`) or separated by blanks
  (`30 s`); `grimble fmt` prints one space, except `%` which is
  attached. A unit outside the table is MDL009. A unit is a table
  symbol, a bare compound with at most one `/` (`5 req/s`), or the
  bracket form `[...]` (`5 [req/s]`, `3 [KiB/(req*s)]`): `*`, `^`, a
  parenthesised group or a second `/` are allowed only inside brackets
  (a bare one is UNIT005). Inside brackets `*` and `/` read left to
  right, `^` takes an integer power, and `grimble fmt` prints no inner
  spaces. The table is closed
  because a unit is a type, as in v1; a pack may add an alias for an
  existing unit but not a dimension. A model file may name a unit with
  `unit NAME = [NUMBER] UNIT;` (`unit rps = req/s;`, `unit sprint = 14 d;`,
  `unit krps = 1000 req/s;`, an exact positive decimal scale); a name that
  is a table symbol is UNIT008. A quantity also has a kind: the time units
  are the kind `duration` and a `YYYY-MM-DD` date is an `instant`, and a date
  where a duration is expected (or the reverse) is UNIT006; a `bound` metric
  with no registered dimension is UNIT007 (rule pages UNIT001 to UNIT008).

| Dimension | Unit tokens | Notes |
|---|---|---|
| time | `ns` `us` `ms` `s` `min` `h` `d` | durations (`age`, `timeout`) |
| size | `B` `KiB` `MiB` `GiB` `TiB` | binary prefixes only |
| count | `req` `msg` `evt` `op` | dimensionless counts with a name |
| ratio | `%` | |
| rate | `<count or size or ratio>/<time>` | `req/s`, `KiB/s`, `%/month` is not valid: `month` is not a unit, write `%/d` |

Comparison and arithmetic across dimensions is MDL009. Values are
normalized only by the printer's choice of spelling, never converted
(`1000 ms` stays `1000 ms`); the U `lit(kind=quantity)` carries the
lexeme and the kernel converts to base units when it reads it.

### 2.3 Comments and directives

- `// text` runs to end of line. `/* text */` may span lines and nests.
- `/// text` is a doc comment: prose attached to the next item; it
  becomes the Doc facet of that item (section 9). It carries no
  directives.
- A DIRECTIVE is a comment line (in a `//` comment or on a line of a
  `/* */` comment after an optional leading `*`) whose text starts with
  `<namespace>:<verb>`, exactly the rule of docs/design/shared/code-model.md section 4:
  text before the verb on that comment line makes it prose; backslash
  continuation and `frob:quote(...)` work as there; a malformed
  directive is never silently dropped (DSL findings under the parsing
  product's namespace). The directive parser is the shared
  `gob-directives` parser; .grmb defines only where a directive binds
  (section 8) and which verbs it accepts.
- Comments are trivia: they do not appear in the token stream the
  grammar sees and are attached to items by the rule in 8.1.

### 2.4 Line and block structure

Statements end with `;`. A block is `{ ... }`. Nothing is
line-oriented: a statement may span lines and several may share one. A
file is an ordered list of items for printing purposes only; the model
that results is order-independent (section 3.3).

### 2.5 Indentation policy

Indentation carries no meaning. `grimble fmt` prints two spaces per
nesting level, one clause per line, closing brace on its own line, and
wraps a line longer than 100 columns by breaking after `|`, `&` or
`,` with a continuation indent of four spaces. `grimble check` never
reports style: a badly indented file is a `grimble fmt --check`
difference (exit 1), not a rule finding.

### 2.6 Keywords

One table, the single source of the generated editor grammar and of the
parser's word lists (a planned generator would read it from the `Keyword`
derive in grimble-model; D155, evidence E2-E4, E18-E21). Classes:

- RESERVED: a keyword in every position; an identifier equal to one is
  MDL000 unless escaped.
- ITEM HEAD (contextual): a keyword at item position only (top level,
  inside `namespace`, inside a `system` body); an identifier elsewhere.
  An item position never started with an identifier before, so these were
  additive within major 2 (D125).
- PLANNING WORD (contextual): a keyword inside the header or body of a
  planning item only; an identifier everywhere else. Inside planning
  items it is reserved: a planning entity, variant or error name equal to
  one is MDL031 unless escaped.
- DEPRECATED (contextual): a word the parser still recognizes only to
  read a bridged major-2 spelling (11.1) and report MDL012; it is listed
  once, in the scope where the old spelling occurred.
- MARKER: recognized in one slot only (`outside` after a `use` path;
  `lang` as a selector predicate head). `kind(` and `attr(` are the
  reserved words `kind` and `attr` followed by `(`, decided by position.

| Class | Words |
|---|---|
| reserved | `accept age alias artifact as assumed at attr bound boundary claim clearance contract decides decision declassify digest double endorse evidence exempt extend flow for include kind latency link may module namespace never node of offers on owns pack part policy rate ref renamed_from satisfies shape size supersedes surface template tests transport use version versioning via when` |
| item head | `system actor goal step scenario impl page use` (`system` and `page` are also planning words, next row) |
| planning word | `_ atomic chain closed critical else end entry err exclusive fails from handle idempotent in max non_goal ok on_fault one_of open page propagate requires restart retry sorry system terminate unknown verified_by with within` |
| deprecated (words and keys recognized only to report MDL012) | `title` (planning word; `title "t";` is MDL012, D159); the attribute key `review=` (MDL012, D160; the one key the parser must recognize). `evidence`, `tests` (reserved above) carry the deprecated evidence spellings (8.3) |
| marker | `outside` (after a `use` path); `lang` (selector predicate head) |

Notes. `noflow`, `reach`, `never` are claim verbs (and `assumed "..."` a claim form) and metric names
after `bound` are `age`, `rate`, `latency` and `size`, all
reserved. `evidence` and `tests` stay reserved for the
deprecated evidence spellings (8.3), `excuses` for MDL018 (4.8) and
`offers` for capability providers (capabilities.md).
`verified_by` is a planning word inside planning items and a clause word
in every entity body (8.3). Attribute keys (`because=`, `ticket=`, `until=`, `owner=`,
`scheme=`, ...) are recognized only before `=` and are never keywords.
`via` is reserved for the capability grant (`may ... via SELECTOR`, 4.1)
and the `grimble:binds ... via=` key; in a scenario chain it names the flow
a hop crosses (`a.step via FLOW -> b.step`), whose declared `attr delay` a
`bound latency` adds to the sum. `system`
is an item head at item position and a planning word inside planning
items, where `system.X` names a reaction step (11.2). Words that left the
language in cycle 1 with NO bridge (never parsed by P1, so MDL000 like any
unknown word): `budget` (D158), `outcome` and the impl-chain waypoint `via` (D152). A pack realization kind or actor kind equal to any word of this
table is refused when the pack loads (MDL031 on the pack reference),
because `chain {` and `KIND {` could not otherwise be told apart (E2).

Rev 2 audit (~4APZQA2). Every contextual word the rev 2 productions of
11.1 and 15 introduce (`chain sorry unknown open closed one_of exclusive
non_goal on_fault idempotent`) is a row of the planning-word class above
and of `PLANNING_BODY_WORDS` in grimble-model, and the test
`crates/grimble-model/tests/it/keywords.rs` parses this table against the
code. `outcome` and the waypoint `via` are not keywords (they left the
language with no bridge, D152); `via` stays reserved only for capability
grants. Each invented spelling of the former corpus GAPS.md is either
defined in 11.1 or 15, or rejected as MDL000 or MDL012 as noted in 11.1.

ESCAPE. `r#name` is the identifier `name` anywhere, so older models keep
working (E4; C# `@field` E19, SysML `'name'` E24); fmt prints it only
where the bare word is a keyword.

### 2.7 Names

```
name   = ident ;                          (* an entity or namespace name *)
qname  = name { "." name } ;              (* a dotted path *)
ref    = [ "::" ] qname ;                 (* "::" anchors at the model root *)
atom   = [ ident "::" ] ident { "." ident } ;  (* capability atom, pack-qualified *)
```

Entity names are snake_case by convention and case-sensitive. Rule ids
are written in their id form only (`SYS004`, `CAP001`; a token matching
`[A-Z]+[0-9]+` is a `rule` token); slug aliases are not accepted (MDL000)
so a model never depends on a rename of an alias. There are no string
entity names: v1's claim ids such as `"weakness:CWE-78:vet"` are carried
by a pack-generated `attr id` on an identifier-named claim.

Planning names follow the same rules: dotted refs, never `::` paths
(`web_app.customer.place_order`); no string names and no `let`
bindings. A human label is a `///` doc comment (D159).

## 3. Files and `use`

The model follows the Rust crate model (owner decision D77): a crate root
by convention that `Cargo.toml` can override, modules reachable only
through `mod` declarations from the root, `mod foo;` resolving to a file
next to the declaring file, and `#[path]` as the explicit escape hatch.
Here the root is listed in `grimble.toml`, files join the model only
through `use`, a `use` resolves at or below the including file's
directory, and the `outside` marker is the `#[path]` analogue. Where
rustc silently ignores an unreachable file, grimble fails loudly (3.1).

### 3.1 Roots: one model from one declared entry

A MODEL is the set of files reachable from one ROOT file through
`use`. Roots are declared by the materialized enforcement knob

```
[grimble]
models = ["design/model.grmb"]      # the default; `grimble init` writes it
```

- grimble-check loads ONLY the files reachable from the listed roots. It
  never loads every `.grmb` file of the walk; the walk only supplies the
  candidate set and the paths a root may reach.
- A repository may list several roots; each is a separate, independent
  model with its own namespace and no reference crosses a root (section
  14; declared cross-model dependencies are out of scope). Two roots that
  declare one module name are MDL011.
- If `models` is empty, or names a file that is not a `.grmb` file of the
  walk, while `.grmb` files exist, the run reports one Unresolved MDL021
  per problem. It is a REQUIRED Unresolved (the gate fails, reason
  `zero-subjects: MDL021`) telling the user to declare a root. A
  repository with no `.grmb` file at all reports nothing.
- ORPHANS: a `.grmb` file of the walk that no root reaches and that
  `[check] exclude` does not exclude is MDL019 (Warn), naming the file and
  the three remedies: `use` it from a root, list it as a root, or
  exclude it. (Not reported while MDL021 holds, which already says no model
  is loaded.)

Every file in a model starts with the version header (3.4) and then one
of:

```
module frob;          // exactly one per model, in the root file
part of frob;         // every included file; the name must equal the root's
```

A mismatch is MDL011. `grimble init` seeds `design/model.grmb` as
`grimble = "2"; module model;` when the repository has no model file.

### 3.2 `use` semantics

```
use "gob.grmb";                       // one file, at or below this directory
use "services/*.grmb";                // a glob (path glob of section 6.2)
use "api.grmb" as api;                // mount under the prefix api
use "../shared/x.grmb" outside;       // explicitly climbing out (below)
use "../shared/*.grmb" as s outside;  // marker comes last, after `as`
```

Grammar: `use STRING [ "as" REFPATH ] [ "outside" ] ";"`. `outside` is
the only word recognized after the path and is not otherwise reserved
(it stays a valid identifier elsewhere).

- LOCATION MIRRORS HIERARCHY. A `use` may name only files at or below
  the directory of the including file (the way `mod foo;` finds `foo.rs`
  next to the declaring file). A `use` that climbs out is MDL020 and is
  skipped, unless it carries `outside`. Climbing means any `..` segment in
  the written path, or a resulting path (a leading `/` anchors the path at
  the repository root) that is not at or below the including directory.
  Globs follow the same rule: the pattern is checked as written and every
  file it matches must be at or below the including directory. `outside`
  on a `use` that does not climb is accepted and does nothing.
- Paths are POSIX, resolved relative to the directory of the including
  file (a leading `/` is relative to the repository root, never to the
  file system), and must stay inside the repository (a path that leaves it
  is MDL002 even with `outside`; so is a backslash). A glob expands to its
  files in byte-wise lexicographic order; a glob that matches nothing is
  MDL002 (a `use` that names a file that is missing is an error, a
  selector that matches nothing is a warning: `use` is structural,
  selectors are intent).
- A file is read once per model however many times it is used
  (identity by normalized path). The same file used under two
  different `as` prefixes is MDL001 on the first duplicate entity.
- `use ... as P` MOUNTS the file: every top-level entity and
  namespace the file declares gets the prefix `P.` (section 5.2). `as`
  is not allowed on a glob that matches more than one file.
- CYCLES ARE REFUSED. The `use` graph is walked depth first with the
  active stack; reaching a file on the stack is MDL003 naming the cycle,
  and the offending `use` is skipped so the rest of the model still
  loads. A diamond (two files including a third) is not a cycle.
- `use` is the only cross-file mechanism; there is no `import`,
  `export` or `layer` (v1 parse-only forms, dropped). A file that is
  used is a file of the model; one that is not reached is an orphan
  (3.1).

A `use` is a TOP-LEVEL item: written inside a `namespace` or `system`
body it is MDL000 (D181); a prefix comes only from its own `as`.

The spelling `include "path"` of the same item is the major-2 form,
accepted unchanged and reported MDL012 (Warn, deprecated spelling)
through major 2 (the bridge of 11.1); `grimble fmt` prints `use` (D156). `include` keeps exactly one
meaning, scenario invocation inside a chain (12.3); SysML v2 keeps
`include` for use-case inclusion too (E24), so the file form is the one
renamed.

### 3.3 Order independence

The semantics of a model does not depend on the order of items within a
file, on the order of files in an include list, or on which file
declares what. Merge is set union of entities plus additive `extend`
clauses (4.9). Consequently `grimble fmt` may sort items, and a model
split across files is the same model as one file with the same items.
The only ordered things are comments (they travel with the item they are
attached to) and the lexicographic expansion order of globs, which
affects diagnostics only.

### 3.4 Versioning header

```
grimble = "2";
```

- First statement of every file (comments may precede it and bind to the
  file module unit, 8.1). The value is the LANGUAGE major version as a
  string. Missing header or a major this binary does not read is MDL007
  and the file is refused whole (never parsed on a guess).
- All files of one model must carry the same value (MDL007). While only
  major 2 is read every other value is an unsupported major, so the
  mismatched-majors case is unreachable until a second major exists.
- Within a major version, additions only make previously invalid text
  valid; an older binary then reports MDL000 at the new construct. A
  change that would alter the meaning of valid text bumps the major. A
  RESPELLING keeps the old spelling valid with its old meaning through
  the whole major, reported MDL012 with the replacement; the old spellings
  are exactly the closed BRIDGE list of 11.1, and removing one is a major
  bump (D168). This holds for the planning layer as for every other text.
- The header is part of the language parameter of the U terms (the
  "edition" of shared/universal-model.md 2.2 item 5) and of the digest scheme
  input: a major bump makes every entity's digests stale with the reason
  recorded, exactly as a digest-scheme change does (docs/design/grimble/binding.md section 14).
