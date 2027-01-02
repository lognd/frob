# GRL: the grimble rule language

> **Status:** draft | **Owner:** grimble | **Decisions:** D80, D123 | **Audience:** rule author

Related grimble specs: [grmb-spec](../grimble/grmb-spec.md), [capabilities](../grimble/capabilities.md), [binding](../grimble/binding.md), [rule families](../grimble/rule-families.md).

Provenance: ACCEPTED as the design (D80, ticket ~4QBTKCK); the newcomer test
of section 13 is still to run. Evidence:
notes/research/rule-languages.md (17 rule systems surveyed, six run
locally with their error messages measured, ten frob rules rewritten).
Depends on packs-and-plugins.md (tiers, packs, compilation), universal-model.md
(U, the 47 queries, three-valued answers, polarity), rules.md (rule
metadata, mdtest corpora), cli-contract.md (messages, fixes, explain),
security.md (text origin, fixes owned by the host).

GRL is the only rule language of frob, grimble and crunk (owner
decision: one way to do a thing). Std rules and plugin rules are written
in it; std rules are compiled into the binary, plugin rules run as plans
(packs-and-plugins.md 6.1). Because nobody can escape to a second form, GRL has to
be easy to start with for someone who has never written a lint rule.
That requirement shaped every choice below.

## 1. Principles

Each principle comes from a measured failure or success in the survey
(lesson numbers L1-L15 and pitfalls P1-P15 refer to
notes/research/rule-languages.md sections 6 and 7).

1. **Start from the code you want to catch.** The smallest rule is a
   pasted snippet and a message (L1). Relations are added only when a
   rule needs them.
2. **Every name is checked when the rule is compiled.** A misspelt kind,
   field, relation, metavariable, config column or knob is a compile
   error with a did-you-mean, never a rule that silently matches
   nothing (L2, P1). This is GRL's most important property: frob's
   contract is "never silently clean", and a typo is the most common way
   other tools break it.
3. **Words mean what a reader assumes.** `inside` and `has` look through
   any depth; `directly` marks the one-level form (L3, P2). There is one
   way to say "absent" for a join (`no`) and one for a condition
   (`not`) (L4, P3).
4. **Uncertainty is visible.** A rule never turns "could not decide"
   into "clean". The engine evaluates every clause three-valued; the
   rule's polarity decides what fires and what certifies clean; `why`
   shows which edges were used and why (L5, P10).
5. **The test lives in the rule.** A rule without at least one firing
   and one clean example does not compile (L6). The compiler's own
   errors have golden tests (L7).
6. **You can see why a rule did not match.** `rule why` prints, clause by
   clause, how many candidates passed and where the first one failed,
   using the same engine as `check` (L8).
7. **Its own syntax, not YAML.** Snippets are raw text in backticks; no
   escaping except `$` (L9, P5).
8. **Bounded by construction.** No user recursion, closures are the
   engine's (two-pass and budgeted), the planner orders the work, every
   plan terminates in polynomial time for a fixed rule and reports its
   cost class (L11, P7). A budget
   overrun is Unresolved, never clean.
9. **Small.** Twenty constructs (section 4). Anything new must first be
   expressed with existing constructs (P12).

## 2. Your first rule in five minutes

This section is the newcomer walkthrough; the rest of the document is
reference.

**Goal:** stop `dbg!(...)` from being committed in Rust library code.

**Step 1. Start from real code.** Point the tool at a line that should
be caught:

```text
$ grimble rule new NOPE001 --from src/parse.rs:42
created rules/NOPE001.grl from: dbg!(tokens.len())
```

**Step 2. Read what it wrote.**

```grl
rule NOPE001 "no-dbg" {
  lang rust

  find d: `dbg!($$$ARGS)`
  report d "remove dbg! before committing"

  example fire """
    fn f(x: u32) -> u32 { dbg!(x) }        //~ error
  """
  example clean """
    fn f(x: u32) -> u32 { x }
  """

  explain """
    `dbg!` prints to stderr and is meant for local debugging only.

    ## Remedy
    Delete the call, or log through `tracing` if the value matters.
  """
}
```

Read it top to bottom: in Rust, find every `d` that looks like
`dbg!(...)`, and report it. `$$$ARGS` stands for any arguments. The two
examples are tests: the first must produce an error on the marked line,
the second must produce nothing.

**Step 3. Test it.**

```text
$ grimble rule test rules/NOPE001.grl
NOPE001  fire   ok (1 finding on line 1)
NOPE001  clean  ok (0 findings)
```

**Step 4. Allow it in tests.** Add one line, and an example proving it:

```grl
  find d: `dbg!($$$ARGS)`
  where not d inside test
  ...
  example clean """
    #[test] fn t() { dbg!(1); }
  """
```

`test` is a kind the Rust adapter knows (test functions and `#[cfg(test)]`
modules). If you had typed `tset`, the compiler would say:

```text
error[GRL001]: unknown kind `tset`
  --> rules/NOPE001.grl:5:23
  |
5 |   where not d inside tset
  |                      ^^^^ not a kind, field or relation
  = help: did you mean `test`?
  = explain: grimble explain GRL001
```

**Step 5. Run it on the repository.**

```text
$ grimble check
warning[NOPE001]: remove dbg! before committing
  --> src/parse.rs:42:5
```

If a line you expected is not reported, ask why:

```text
$ grimble rule why NOPE001 src/lexer.rs:17
find d: `dbg!($$$ARGS)`    1 candidate at 17:9
where not d inside test    failed: 17:9 is inside test `lexes_numbers` (src/lexer.rs:12)
```

That is the whole loop: paste, read, test, refine, run, ask why. Section
12 shows the same loop for rules that look across files.

## 3. Lexical structure

- Files end in `.grl`, are UTF-8 with ASCII-only syntax (identifiers,
  keywords, operators); strings and snippets may hold any text. One file
  may hold several rules; std rules use one rule per file named by id.
- Comments: `#` to end of line, outside snippets and strings.
- Identifiers: `[a-z_][a-z0-9_]*` for variables, defs and knobs; rule ids
  `[A-Z][A-Z0-9]*[0-9]{3}`; kinds and relations are lowercase words from the
  catalog (section 6), multi-word relations are written with spaces
  (`resolves to`, `owned by`).
- Strings: `"..."` with `\"`, `\\`, `\n`, `\{` and `\}`. Interpolation `{expr}`
  exists only in message positions: `report` and `note` text, `fix`
  replacement text, `unresolved ... because` reasons and `explain`. There
  `\{` and `\}` write literal braces. In every other position (globs,
  paths, regexes written as strings, config values, knob defaults,
  example inputs) braces are literal and need no escaping, so
  `".github/workflows/*.{yml,yaml}"` is a glob with an alternation.
  Triple-quoted `"""..."""` for blocks, with the common leading
  indentation removed.
- Snippets: backticks, optionally tagged with a language:
  `` `print($$$ARGS)` ``, `` rust`$X.unwrap()` ``. The text is raw; only
  `$` is special (`$$` for a literal dollar). A snippet with backticks
  inside uses double backticks: ``` ``a `b` c`` ```.
- A snippet must parse on its own. For constructs that only exist in a
  context (a Python `except:` clause, a struct field), write the context
  and select the node with `as KIND`: `` python`try: $$$ except: $$$` as
  except_clause `` matches the except clause, and the finding points at
  it. GRL002 shows how the snippet parsed when it does not.
- Metavariables inside snippets: `$X` one node, `$$$XS` a sequence,
  `$_` and `$$$` anonymous; `...` is the language's own ellipsis where
  the adapter supports it (gob-pattern).
- Language ids are bare words (`rust`, `python`, `javascript`,
  `typescript`, `markdown`, `yaml`, `toml`, `json`, ...), never quoted;
  `grimble rule catalog langs` lists them with their comment markers
  (section 9). `lang "*"` is accepted with a warning that says to drop
  the quotes.
- Numbers: integers, decimals for knobs and ratios.
- Regex: `/.../` with flags `i`, `m`; Rust regex syntax, size-limited.
  A regex literal is ASCII-only (write other characters as `\uXXXX`
  escapes) and cannot span lines. A generic type argument list directly
  followed by an equals sign needs a space before it: write `list<T> =`,
  never `list<T>=`.

## 4. The twenty constructs

| # | Construct | Example | Meaning |
|---|---|---|---|
| 1 | rule | `rule TODO001 "bare-work-marker" { ... }` | id, slug, body |
| 2 | header | `lang rust`, `polarity P+`, `severity error`, `scope repo`, `must_measure`, `needs test_items`, `reads diff, lease`, `since "0.5.0"`, `fidelity f2` | metadata (rules.md 2); `needs` names language capabilities, `reads` names side relations, `since` the release the rule first shipped in, `fidelity` the lowest adapter fidelity (`f0` to `f4`) it accepts; `since` and `fidelity` feed `rules list` and are not part of the plan |
| 3 | snippet | `` `print($$$ARGS)` `` ``rust`if $C { $F($$$A) }` as roles`` | code that looks like this |
| 4 | metavariables | `$X`, `$$$XS`, `$_` | holes in a snippet |
| 5 | find | `find f: function where f is public` | bind a variable to each thing of a shape |
| 6 | where | `where c.text ~ /TODO/` | a condition |
| 7 | not, and, or, any | `not d inside test`, `any { a, b }` | three-valued connectives |
| 8 | some, no | `no t: test where t reaches f via calls within 12` | exists, absent (fresh scope) |
| 9 | containment | `inside`, `has`, `directly inside`, `directly has`, `in unit` | ancestors and descendants |
| 10 | position | `before`, `after`, `adjoins` | order and adjacency |
| 11 | edge verbs | `calls`, `imports`, `references`, `resolves to`, `owned by`, `tests`, `extends`, `instantiates` | graph edges with Must/May status |
| 12 | reaches | `a reaches b via calls within 6` | closure; `within` is a budget |
| 13 | count | `count(s: stmt directly inside d) > 40` | counting |
| 14 | fields | `x.name`, `x.text`, `x.line`, `x.unit`, `x is public`, `x has attr "k"` | properties |
| 15 | side relations | `find row: config.invariants.forbid_imports`, `p in diff.changed` | typed tables outside U |
| 16 | def | `def peer_call(s) = s is call and s.unit peer of s` | named, non-recursive predicate |
| 17 | knob | `knob depth: int = 12 "how many call levels to follow"` | typed, documented setting |
| 18 | report, note | `report f "..."`, `note api "entry point"` | the finding and extra spans |
| 19 | fix | `fix d -> `` `x` `` [machine]` | a rewrite with applicability |
| 20 | example, explain, unresolved when | see section 7 | tests, the rule page, author-declared doubt |

## 5. Grammar

```text
file       = { rule } ;
rule       = "rule" RULE_ID STRING "{" { header } { clause } { example } explain "}" ;

header     = "lang" lang_set
           | "polarity" ( "P+" | "P-" | "P0" | "Pn" | "Pc" )
           | "severity" "error"
           | "scope" ( "file" | "repo" )
           | "must_measure"
           | "lattice" NAME "{" NAME { "<" NAME } "}"
           | "needs" need { "," need }
           | "reads" need { "," need }
           | "since" string
           | "fidelity" ( "f0" | "f1" | "f2" | "f3" | "f4" )
           | "rollup" ( "file" | "directory" | "unit" )
           | knob ;
need       = NAME | "vocab" "(" NAME ")" ;
lang_set   = "*" | "-" | LANG | "[" LANG { "," LANG } "]" ;
knob       = "knob" NAME ":" type "=" literal STRING ;
type       = "int" | "float" | "string" | "bool" | "glob" | "regex"
           | "vocab" | "list" "<" type ">" ;

clause     = find | where | quant | def | report | note | fix | unresolved ;
find       = "find" NAME ":" source { rel } [ "where" cond ] ;
source     = shape | side ;
field_eq   = [ "." ] NAME "=" literal ;         (* `.tag = "img"` and `tag = "img"` parse alike; the printer emits the bare form *)
shape      = KIND [ "(" field_eq { "," field_eq } ")" ]
           | SNIPPET [ "as" ( KIND | "roles" ) ]
           | "(" shape { "|" shape } ")" ;
side       = side_path ;                       (* config.x.y, diff.changed, lease.globs, model.nodes *)
where      = "where" cond ;
quant      = ( "some" | "no" ) NAME ":" source { rel } [ "where" cond ] ;
def        = "def" NAME "(" [ NAME { "," NAME } ] ")" "=" cond ;

cond       = disj ;
disj       = conj { "or" conj } ;
conj       = unary { "and" unary } ;
unary      = "not" unary | "any" "{" cond { "," cond } "}" | "(" cond ")" | quant | atom ;
atom       = term rel
           | term CMP term
           | term "~" ( REGEX | term )              (* regex match; a list means any *)
           | term "matches" term                    (* glob match; a list means any *)
           | term "in" term                         (* membership; ranges a..b allowed (planned: spelt `a..=b` closed and `a..b` half-open, integers only; section 17); a side column
                                                      (config.layers.value) tests the column's values;
                                                      text is compared to an integer cell by parsing *)
           | term "is" ( KIND | WORD )              (* kind test or boolean field: is public *)
           | term "has" "attr" STRING
           | term "is" SNIPPET [ "as" "roles" ]
           | NAME "(" [ term { "," term } ] ")"    (* def call *)
           | "exists" term ;
rel        = [ "directly" ] ( "inside" | "has" ) object
           | "in" "unit" object
           | "under" term                           (* module or path segments, not characters *)
           | ( "before" | "after" | "adjoins" ) object
           | VERB object
           | "reaches" object "via" ( VERB { "," VERB } | "(" VERB { "," VERB } ")" | path ) [ "within" term ] [ "avoiding" object ]
           | [ "certainly" | "possibly" ] VERB object ;
path       = pseq { "|" pseq } ;                    (* regular path over edge verbs, grl-v2 03-core 3.6 *)
pseq       = ppost { ppost } ;                      (* juxtaposition continues only at "(" or a verb word *)
ppost      = patom [ "*" | "+" | "?" ] ;
patom      = VERB | "(" path ")" ;
object     = term | shape ;                         (* a bound variable, or an anonymous shape *)
term       = NAME { "." NAME } | literal | "knob" "." NAME | count | term ARITH term ;
count      = "count" "(" NAME ":" source { rel } [ "where" cond ] ")" ;

report     = "report" NAME STRING [ "when" cond ] ;
note       = "note" NAME STRING ;
fix        = "fix" [ ( "before" | "after" ) ] NAME "->" SNIPPET "[" APPLICABILITY "]"
           | "fix" "delete" NAME "[" APPLICABILITY "]"
           | "fix" "host" NAME "(" term { "," term } ")" "[" APPLICABILITY "]"   (* std only *)
           | "fix" "manual" STRING ;
unresolved = "unresolved" "when" cond "because" STRING ;

example    = "example" EXPECT [ LANG ] [ STRING ] "{" { input } "}"
           | "example" EXPECT [ LANG ] [ STRING ] TRIPLE ;
EXPECT     = "fire" | "clean" | "unresolved" | "notapplicable" | "known-gap" ;
input      = "file" STRING TRIPLE | "config" TRIPLE | "model" TRIPLE
           | "diff" "[" STRING { "," STRING } "]" | "lease" "[" STRING { "," STRING } "]"
           | "expect" STRING                         (* "line 3: error", for languages without comments *)
           | "fixed" TRIPLE ;                        (* the expected output of the rule's fix *)
explain    = "explain" TRIPLE ;                     (* markdown; must contain "## Remedy" *)

APPLICABILITY = "machine" | "maybe-incorrect" | "has-placeholders" ;   (* shipped names; the v2 design calls `machine` `safe` and the other two `review`: grl-v2/07-roadmap.md *)
CMP        = "==" | "!=" | "<" | "<=" | ">" | ">=" ;
ARITH      = "+" | "-" | "*" ;
```

Three rules keep every source to one parse:

- **A binding's `where` filter stays on the binding's line.** A `where` that starts a
  line is always a clause of the rule, even straight after an unfiltered `find`, `some`
  or `no` (`find f: function` then `where f.public` on the next line is two clauses; for
  a P+ rule that equals the filter, for a P- rule the clause belongs to the good thing,
  not the subjects).
- **A quantifier body binds as far right as it can, unless it is braced.** In
  `A and no t: T where B and C` the `where` body is `B and C`: `C` is inside the `no`.
  To end the body before a connective, brace it: `A and no t: T where { B } and C` is
  `A and (no t: T where B) and C`. The same `where { cond }` is accepted after `find` and
  `count`. The braces carry no meaning of their own, so the printer drops them and
  parenthesises the quantifier instead (`(no t: T where B) and C`), which round-trips.
- **Inside `any { }` a comma ends the item.** A bare `via a, b` list therefore ends
  at the first verb there; write several verbs as `via (a, b)`, which is accepted
  everywhere and is how the formatter prints every multi-verb list.

`VERB`, `KIND` and the field names come from the relation catalog
(section 6), so the grammar is closed but the vocabulary is generated
from the engine; an unknown word is GRL001, not a parse error.

## 6. The relation catalog

The catalog is the single list of everything a rule can name: kinds,
each kind's fields (with types and one example), verbs, side relations,
and language ids with their comment markers, each with its type, its universal
query (universal-model.md 5), which languages answer it, and whether its
answer can be Unknown. It is generated from the engine's registry into
`docs/reference/grl/catalog.md` and embedded in the binary, so the page,
the compiler and the engine read one source. `grimble rule catalog
[WORD]` prints it. The core:

| Word | Kind of word | Query | Notes |
|---|---|---|---|
| `artifact`, `file` | kind | Q01, Q02 | `file` is an artifact with text; `f is markdown` tests its language |
| `unit`, `function`, `method`, `type`, `module`, `field`, `param` | kind | Q04, Q06, Q15 | adapter kinds map onto these closed core kinds |
| `test` | kind | Q35 | NotApplicable where a language has no test convention |
| `call`, `import`, `comment`, `literal`, `stmt`, `branch`, `loop`, `assignment` | kind | Q12, Q13, Q14, Q16 | `branch` and `loop` are U roles, so they work in universal rules |
| `heading`, `link`, `fence`, `table` | kind | Q11 | prose |
| `key` | kind | Q19 | TOML, JSON, YAML keys; `key(path = "/jobs/*")` addresses by key path |
| `element`, `attribute` | kind | Q48, Q51 | markup in tsx, jsx, html; `element(tag, kind)`, `attribute(name, value, spread, tokens)`; `.value` is a `const_value` answer and may be Unknown; `e has attribute(name = "alt")` is Unknown when a spread may supply it; `.tokens` is `class_tokens` |
| `style_rule`, `at_rule`, `declaration`, `custom_property` | kind | Q49 | css and scss; `declaration` also from tsx and jsx inline style objects; `style_rule(selector)`, `at_rule(name, prelude)` (its declarations are descendants: `a has declaration(property = "font-display")`), `declaration(property, value, important)`, `custom_property(name, value)` |
| `directive` | kind | (gob-directives) | `directive "todo"` |
| `effect_use`, `node`, `grant`, `excuse`, `cell` | kind | Q34, Q36, grimble/binding.md 7 | grimble; `cell` is the capability matrix cell, computed by the engine |
| `.name`, `.text`, `.line`, `.file`, `.path`, `.kind`, `.role` | field | Q03, Q05, Q06 | on every kind; `.file` is a file, `.file.path` its repository-relative path |
| `call(.callee, .args)` | fields | Q13, Q20 | `.callee` is the callee as written (`exit`, `sys.exit`, `std::process::exit`); `.callee.name` its last segment |
| `link(.target, .text)` | fields | Q11 | `.target` is the destination as written; `.target.path`, `.target.anchor`, `.target.scheme`, `is relative`; `.text` is the visible text |
| `function(.name, .params, .returns)` | fields | Q15 | `is public`, `is async` where the language has them |
| `key(.path, .name, .value)` | fields | Q19 | `.path` is the slash path from the document root: `/` then the enclosing key names and the key itself joined by `/` (`/jobs/build/steps/0`; sequence items are named by zero-based index). In `key(path = "...")` the string is a pattern: `*` matches within one segment, `**` crosses segments, the rest is literal. Only simple keys (ASCII alphanumerics, `_`, `-`) are keys; quoted, dotted and flow-collection keys and the contents of flow mappings are not, duplicate keys are each a member, an empty document has none. `.value` is the inline scalar on the key's first line (trailing ` #` comment and one pair of matching quotes removed); a key that holds a mapping, a sequence, a flow collection or a block scalar has no `.value`, so a comparison on it is false |
| `comment(.text)`, `literal(.value)`, `heading(.text, .level, .slug)` | fields | Q10, Q14, Q11 | |
| `.bucket`, `.component` | field | Q02 | path-derived, on every kind and via `.file`: `.bucket` is the name of the file's immediate parent directory, `.component` its file stem (`css/components/card.css` is bucket `components`, component `card`); absent when the path has none. A host that knows the style root stamps the file root with the `file.bucket` and `file.component` attributes (exported as `BUCKET_ATTR`, `COMPONENT_ATTR`); a stamp, found on the node or its nearest stamped ancestor, wins over the path, and an empty stamp means the file has no bucket or component (a crunk `bucket_for` result relative to `css_root`); `crunk-ingest` stamps both (`sheet_attrs`) plus a `file.outside_css_root` flag (`"true"` for an ungoverned `.css` file outside `css_root`, via `outside_attrs`) for ORG005 |
| `.unit` | field | Q05 | the nearest enclosing unit (not any ancestor) |
| `is public`, `is exported` | field | Q07, Q33 | may be Unknown |
| `has attr "k"` | field | Q08 | |
| `.doc` | field | Q09 | |
| `inside`, `has`, `directly inside`, `directly has` | relation | Q27 | transitive unless `directly` |
| `in unit` | relation | Q05 | `c in unit fn` means fn is c's nearest enclosing unit |
| `before`, `after` | relation | location order | within one file |
| `adjoins` | relation | location order | same line, or the line directly above the first line |
| `peer of` | relation | Q27 | same parent unit |
| `under` | relation | Q21, Q23 | module or path prefix by segments (`a.b` is under `a`, `ab` is not) |
| `calls`, `references`, `imports`, `extends`, `instantiates` | verb | Q28, Q29 | Must, May or Unknown status |
| `resolves to` | verb | Q20, Q21 | One, Candidates or Unknown |
| `owned by` | verb | Q32, Q36 | the grimble node owning a unit |
| `tests` | verb | Q35 plus `frob:tests` | a test linked to a callable |
| `reaches ... via ... within N` | closure | Q30 | Yes, No or Unknown with the frontier |
| `vocab(NAME)` | value | Q47 | an empty vocabulary is a NotApplicable cell decided per (rule, language) through `needs` (7.0.7); inside a formula it is the empty set |
| `config.<table>` | side relation | config schema | typed from docs/schemas/config.json |
| `diff.changed`, `diff.added` | side relation | gob-git | declare `reads diff` |
| `lease.globs`, `lease.ticket` | side relation | frob-lease | declare `reads lease` |
| `model.nodes`, `model.selectors`, `model.units`, `model.artifacts`, `model.flows`, `model.flow_paths`, `model.attrs`, `model.attr_paths`, `model.requirements`, `model.traces`, `model.evidence` | side relation | grimble-model | declare `reads model` |
| `is integer` | flag | built in | a string value that is a whole signed integer; `auto` and units are not, so `x in config.layers.value` (never true for `auto`) plus `x == "auto"` exempts the keyword |
| `is bem_kebab`, `is bem_snake`, `is bem_camel` | flag | built in | a string whose BEM segments (split on a doubled `_` or `-`) are each in that case; select the case by comparing `config.org.class_case` with a literal |
| `glob(s)`, `resolve(path, from)`, `slug(s)`, `valid_glob` | function | built in | typed signatures in the catalog |

Side relations are typed from their JSON schemas (config, diff, lease,
model); a misspelt column is GRL001 like any other name (survey 8.5
item 2). A rule that reads a side relation must declare it in `reads` (not `needs`, which names
language capabilities), which also decides when the rule must re-run (rules.md 3). The older spelling `needs diff` (a side relation under `needs`) is still accepted as a deprecated alias of `reads diff` and logs a deprecation warning; write `reads`.

`rules list --json` gives a GRL rule the same row as a Rust std rule and a pack rule (`RuleRow`): `since` and `fidelity` fill the `since` and `fidelity` fields, `needs` and `reads` list the capabilities and side relations.

In a kind pattern the field name may be written with or without its
leading dot: `element(.tag = "img")` and `element(tag = "img")` are the
same pattern. The bare form is canonical and is what the printer emits
(decision recorded under ~1PBDXSF); the dotted form is accepted because
the dot is how the same field is read in a condition (`e.tag`, section 6).

## 7. Semantics

### 7.0 Denotational semantics

This section is the meaning of a rule; 7.1-7.4 are readings of it for
authors. A rule denotes a function from a structure to an outcome per
binding: [[rule]] : Structure -> (Binding -> Outcome). It is defined
compositionally over the abstract syntax of sections 4 and 5 (the
concrete parse of a quantifier body followed by a connective is fixed by
section 5, ~K0FVJFM; the denotation does not depend on it).

#### 7.0.1 The semantic domain

**Truth values.** K3 = {No, Unknown, Yes}, Kleene's strong three-valued
logic (SEP "Many-valued logic", https://plato.stanford.edu/entries/logic-manyvalued/).
Two orders matter:

- the truth order No < Unknown < Yes, in which `and` is min, `or` is
  max and `not` swaps Yes and No;
- the information order <=_k, in which Unknown <=_k Yes and
  Unknown <=_k No, and Yes, No are incomparable. Unknown is "not yet
  decided", never a third answer.

Every construct below except `certainly` and `possibly` is monotone in
<=_k. That is the property soundness rests on: refining an Unknown input
to Yes or No can refine the output, never flip a Yes to a No (Cousot and
Cousot 1977, https://doi.org/10.1145/512950.512973; Sagiv, Reps and
Wilhelm 2002, https://doi.org/10.1145/514188.514190).

**Structures.** A rule is evaluated over a structure
S = (U, {(R_lo, R_hi)}_R, {D}) where:

- U is the finite set of nodes of the U terms in the rule's scope, plus
  the values their fields take (names, text, numbers, paths);
- for every relation R of the catalog (section 6: containment, position,
  edge verbs, `resolves to`, `tests`, ...) there is a pair
  R_lo <= R_hi of finite relations. A pair in R_lo is certain (a Must
  edge), a pair in R_hi but not R_lo is possible (a May edge). An
  Unknown or unclassified edge out of a node `a` puts `a` on the
  frontier: (a, b) is in R_hi for every b (gob-ir `Relation::unknown_out`,
  the H1 fix ~NZMJSTK);
- each kind `K` names a Bounds domain D_K = (lo, hi, open): lo <= hi are
  the nodes certainly and possibly of kind K, and `open` is true when
  the domain may have members that are not in U at all (an opaque
  region, a partial parse, an Unknown subject answer in scope).

**Adapter hypothesis (H).** For every relation, R_lo <= R_true <= R_hi,
where R_true is the relation in the source; for every domain,
lo <= D_true, and D_true <= hi unless `open`. This is the soundness
contract of universal-model.md 4.4, stated as an inequality. A
concretisation of S is any classical structure C over U (plus hidden
members of open domains) that satisfies the same inequalities;
gamma(S) is the set of them. Under (H) the true source is one of them.

**Atoms.** For a relation R and a tuple t:

    atom_R(t) = Yes      if t in R_lo
                No       if t not in R_hi
                Unknown  otherwise

and for a domain, mem_D(x) = Yes if x in lo, Unknown if x in hi minus
lo, No otherwise.

**Values and counts.** A term denotes a value or `unknown` (a field the
adapter cannot fix, a `const_value` over budget). A number-valued term
denotes an interval [l, h] with 0 <= l <= h <= inf; a known number n is
[n, n].

An environment `eta` maps the variables in scope to elements of U.
[[c]] eta is in K3.

#### 7.0.2 Conditions

| Construct | Denotation [[ . ]] eta |
|---|---|
| `t REL o` (containment, `in unit`, `under`, position, `peer of`) | atom_REL(eta t, eta o). These relations are syntactic, so lo = hi on parsed regions; a pair that touches an `opaque`, `hole` or parse-error node is Unknown. |
| `t VERB o` (`calls`, `imports`, `references`, `resolves to`, `owned by`, `tests`, ...) | atom_VERB(eta t, eta o) over the verb's (lo, hi) pair, frontier included. |
| `t VERB SHAPE`, `t inside SHAPE` (anonymous shape) | [[some x: SHAPE where t VERB x]] eta, x fresh (7.1). |
| `x is KIND`, `x is public`, `x has attr "k"` | the query answer as K3: Yes or No when the adapter answers it, Unknown when its answer is Unknown. |
| `t CMP t'` on values | the classical comparison when both values are known; Unknown when either is `unknown`. |
| `t CMP t'` on numbers | interval comparison of [a, b] and [c, d]: `<` is Yes iff b < c and No iff a >= d; `<=` is Yes iff b <= c and No iff a > d; `==` is Yes iff a = b = c = d and No iff the intervals are disjoint; `>`, `>=`, `!=` by symmetry and `not`. Otherwise Unknown. |
| `t ~ r`, `t matches g`, `t in xs` | classical on known values; a list on the right is the `or` over its elements; Unknown when `t` is `unknown`. |
| `x is SNIPPET` | Yes if the snippet matches the node; No if it does not and the match never inspected a `hole`, `opaque` or unexpanded `phase` node; Unknown otherwise. A metavariable used twice is an equality test, and the equality is alpha-equivalence of U terms (review 3.5). |
| `exists t` | Yes if the value is known to be present, No if known absent, else Unknown. |
| `not c`; `c and c'`; `c or c'`; `any { c1, ..., cn }` | Kleene: swap; min; max; max over the list. |
| `some x: SRC RELS where c` | the `or`, over x in hi(SRC), of mem(x) and [[RELS and c]] eta[x], and additionally `or` Unknown when SRC is `open` (a hidden member might satisfy c). |
| `no x: ...` | `not` of the matching `some`. |
| `count(x: SRC RELS where c)` | the interval [l, h] with l = #{x : mem(x) and [[RELS and c]] = Yes} and h = #{x in hi(SRC) : mem(x) and [[RELS and c]] != No}, and h = inf when SRC is `open`. |
| `t ARITH t'` | interval arithmetic: [a,b] + [c,d] = [a+c, b+d]; [a,b] - [c,d] = [a-d, b-c]; `*` takes the min and max of the four endpoint products (0 * inf = 0). Sound; it loses the correlation between two counts over the same domain (NEAT031), which can only add Unknown. |
| `a reaches b via V within N` | see 7.0.3. |
| `a reaches b via V` (no `within`) | see 7.0.3. |
| `certainly c`, `possibly c` | see 7.0.4. |
| `d(t1, ..., tk)` (def call) | V_d(eta t1, ..., eta tk), where V_d : U^k -> K3 is the def's view: V_d(u) = [[body]] [params := u], computed once per structure and stored. GRL009 forbids recursion and forward reference, so the views form strata in text order. A view has the same meaning as inlining (substitution) and polynomial cost; inlining a chain `d_i = d_{i-1} and d_{i-1}` is exponential (review 2.5 item 1). |

Two consequences worth stating. Evaluating a non-monotone predicate at
the endpoints of an interval is unsound ("count is even" with l = 1,
h = 3 is odd at both ends, but 2 is possible), which is why `count`
offers only interval comparison and arithmetic (Ross and Sagiv 1992,
https://doi.org/10.1145/137097.137852). And `not` needs no special
treatment: because (H) bounds R_true from above, an absent pair is No
only when it is outside R_hi, so `not t calls f` is Unknown, not Yes,
when the only call is a May edge.

#### 7.0.3 Closures

Let E be the union of the relations named in `via`, with E_lo and E_hi.

**Unbounded: `a reaches b via V`.** Two classical least fixpoints, one
per bound: Yes iff (a, b) is in E_lo^+, the transitive closure of the
certain edges; No iff (a, b) is not in E_hi^+ and no node reachable from
`a` in E_hi (`a` included) is on the frontier; Unknown otherwise, with the frontier
nodes as the reason. This is the two-pass computation of
`Relation::closure` (gob-ir eval/relation.rs). It is NOT the
information-order (Kripke-Kleene, Fitting 1985,
https://doi.org/10.1016/s0743-1066(85)80005-4) fixpoint, which leaves an
unfounded loop Unknown even on a closed structure (review 2.2 item 4);
on a closed structure lo = hi and the answer is the classical one.

**Bounded: `a reaches b via V within N`.** Unbounded reaches are legal; N is a budget, not part of
the question: the rule asks whether `a` reaches `b`, and N says how far
the engine may look. Let H_k be the nodes reachable from `a` by at most
k edges of E_hi.

- Yes iff a path of at most N certain edges leads from a to b.
- Otherwise Unknown, reason `may-edge`, if b is in H_N.
- Otherwise Unknown, reason the frontier, if some node of H_N is on the
  frontier.
- Otherwise No if H_(N+1) = H_N: the possible-edge search was
  exhausted within N steps, so no path of any length exists.
- Otherwise Unknown, reason `budget`: the search was truncated.

A certain path longer than N therefore gives Unknown `budget`, never No.
This is what keeps COV001 honest (review 2.4): a test that reaches `f`
at depth 13 with `within 12` makes the binding Unresolved, not a fire.
The cost is O(N * |E_hi|) per source.

When `b` is a call site, the closure ends at the unit containing it
(7.1).

An unbounded `reaches` is a two-pass fixpoint and always terminates, which is why
D123 retires GRL010 (closure without `within`) once the plan lowering evaluates it.
Until then the lowering refuses an unbounded `reaches`, so GRL010 stays in force and
a closure without `within` is a compile error (section 10).

#### 7.0.4 `certainly` and `possibly`

    [[certainly c]] = Yes if [[c]] = Yes, else No
    [[possibly c]]  = No  if [[c]] = No,  else Yes

They collapse Unknown, so they are not monotone in <=_k, and no
positional restriction alone makes them sound: in a positive position of
a P+ rule, `certainly` turns a May edge into No and certifies clean on a
guess, and `possibly` fires on a guess. Two rules together make them
sound:

1. **Position (GRL017).** They may occur only in positive positions:
   under an even number of `not` and `no`. Inside an `unresolved when`
   condition they are allowed, because that condition only adds doubt.
   This keeps each word meaning what it says (`certainly` can only
   remove fires, `possibly` can only add them).
   Positions are counted through `def` calls (a call under `not` carries
   the negation into the def body, whose own `not` and `no` count too),
   through `count` (a `count` on the side that is true when it is small,
   that is left of `<` and `<=`, right of `>` and `>=` and either side of
   `==` and `!=`, and a subtrahend are negative in what they count) and through `report ... when` (a `when`
   with a later `report` behind it is negative, because that later
   report is chosen only when the earlier `when` is not Yes).
2. **Collapse is an assumption.** Let V1 be the binding's value as
   defined above and V0 its value with every `certainly` and `possibly`
   read as the identity. Then V0 <=_k V1 (induction on the formula:
   both operators send a definite value to itself and every other
   construct is monotone), so a collapse can turn Unknown into a
   definite answer but never flip one. When V0 is Unknown and V1 is
   definite, the outcome is a conditional answer with reason
   `assumed:certainly@<span>` or `assumed:possibly@<span>`, as for
   unverified claims (7.0.6). A conditional fire is capped at Advisory.

#### 7.0.5 From value to outcome: polarity

A binding is an assignment of the `find` variables. Each `find x: SRC`
ranges over hi(SRC); the binding's value is

    F(eta) = (and over finds of mem(x)) and (and over where and quantifier clauses) and W

where W is the `or` of the `report ... when` conditions (W = Yes when a
`report` has no `when`). If a `find` source is `open`, the hidden
members are one Unresolved per opaque region, as in universal-model.md
4.2 subject accounting (vacuous, opaque subjects and `must_measure` are
unchanged). The polarity maps F to the outcome; no author code is
involved:

| Polarity | F = Yes | F = Unknown | F = No |
|---|---|---|---|
| P+ (the formula describes the bad thing) | fire | Unresolved | clean |
| P- (the formula describes the good thing) | clean | Unresolved | fire |

P0, Pn and Pc are the P+ map over a restricted formula: P0 is the P+ map
over an equality, and its formula is an equality or inequality of values (Unresolved unless both sides are
known), Pn's is an interval comparison of a count with a limit (max-type
`count > N` fires iff l > N and is clean iff h <= N; min-type
`count < N` fires iff h < N and is clean iff l >= N), Pc's is a closure
atom (7.0.3). The headers stay because they fix the formula shape GRL
accepts and the wording of the Unresolved message.

The reasons of an Unresolved are the reasons of the Unknown leaves F
depends on: `may-edge`, the frontier, `budget`, `parse-error`,
`opaque:<reason>`, `capability gap:<cap>`, `conflict:<a>-vs-<b>`
(universal-model.md 4.4.1), `assumed:<claim>`. A Belnap conflict between
two sources of one fact is resolved by the knowledge meet over the whole
fact, so the dependent answer is Unresolved with reason
`conflict:<a>-vs-<b>`. `rule why` prints them,
clause by clause; this is why-provenance (Green, Karvounarakis and
Tannen 2007, https://doi.org/10.1145/1265530.1265535) with a Must/May
annotation.

**`report ... when`.** In a P+ rule (and P0, Pn, Pc) a firing binding
uses the first `report` in text order whose `when` is Yes; earlier
clauses whose `when` is Unknown are attached as notes ("may also: ...").
A firing binding always has such a clause, because F = Yes implies
W = Yes. `report ... when` in a P- rule is a compile error (the next free GRL
code; no rule in section 12 needs it, and its message selection has no
sound reading when F is No).

**Witnesses.** A message names the first witness in source order whose
`some` body is Yes; an Unresolved message names the first whose body is
Unknown, as "possible witness".

**`unresolved when C because "r"`.** If [[C]] is Yes or Unknown for a
binding, its outcome is Unresolved with reason r, replacing fire or
clean.

#### 7.0.6 Conditional answers

An atom whose lo or hi bound rests on an UNVERIFIED claim (a
`grimble:effects` claim on an unanalysable body, an annotation without
checker closure, a `grimble:calls` directive that narrows an Unknown
resolution) is evaluated with the claim, and every outcome whose
definiteness depends on it is conditional, with reason
`assumed:<claim>` (grimble/rule-families.md D121; D119's rule that an unverified
claim never narrows hi on its own). Dependence is decided as for
`certainly` in 7.0.4: evaluate once without the claim; if that value is
Unknown and the value with the claim is definite, the outcome is
conditional. A conditional clean counts as clean in check and CI and as
Unresolved at the release gate (D121). A conditional fire is emitted as
Advisory with the assumption in the message, never as Error or Warn
(universal-model.md Theorem 3(b) is about Error and Warn).

#### 7.0.7 NotApplicable is not a value

K3 has three values; there is no fourth. NotApplicable is a property of
a (rule, language) pair, decided before evaluation from the capability
matrix (gob-caps):

    needs(rule) = the capabilities declared in `needs`
                  plus the capability of every `find` source's kind
    App(rule, L) = NotApplicable                  if some cap in needs(rule) is NA in L
                   Unresolved("capability gap:c")  else if some cell c is a gap in L
                   Applicable                      otherwise

Inside a formula, a kind or relation whose cell is NA in L denotes the
empty set exactly (lo = hi = empty, not open). So `not d inside test` in
a language with no test convention is Yes, which is the classical
answer, and a P- rule that quantifies over tests (COV001) is excluded
by declaring `needs test_items`, not by a value that silently erases
every subject. An empty vocabulary is the same: a rule that is
meaningless without `vocab(NAME)` declares it in `needs`; otherwise
`v in knob.sources` is simply No. GRL018 is the compile-time special
case: a word that no language in `lang` answers can only ever be empty.
A NotApplicable pair produces no finding and is counted once per
language in the fidelity report (7.2).

#### 7.0.8 Cost

GRL is non-recursive first-order logic with counting over finite
relational structures, plus the engine's closures and external
relations: in database terms, non-recursive Datalog with stratified
negation and aggregation (universal-model.md 4.3). Such languages are
local and cannot express reachability (Libkin 2003,
https://doi.org/10.1016/s0304-3975(02)00736-3), which is why `reaches`
is a built-in.

- **Data complexity is polynomial for a fixed rule, when defs are
  materialised views (7.0.2).** A clause with k simultaneously live
  variables costs at most O(|U|^k) over stored relations; an unbounded
  closure is two graph searches per source, O(|V| * (|V| + |E|)); a
  bounded one is O(N * |E|) per source.
- **Engine relations are the engine's cost.** `cell`, owner resolution,
  `resolves to`, `const_value` and the closures each run under a stated
  budget; an overrun is Unknown with reason `budget`.
- **Snippets.** Matching a snippet whose metavariables each occur once
  is linear in the tree for a fixed pattern (such patterns are regular
  tree languages: Thatcher and Wright 1968,
  https://doi.org/10.1007/bf01691346; Doner 1970,
  https://doi.org/10.1016/s0022-0000(70)80041-1). A repeated SEQUENCE
  metavariable (`$$$XS` used twice) makes matching NP-complete in the
  size of the pattern (Angluin 1980,
  https://doi.org/10.1016/0022-0000(80)90041-0; Ehrenfeucht and
  Rozenberg 1979, https://doi.org/10.1016/0020-0190(79)90135-2); it is
  polynomial, n^k for k such variables, only for a fixed pattern. GRL
  therefore bounds them: a snippet may repeat at most two sequence
  metavariables (proposal: a new compile error, the next free GRL
  code), and every match runs under the rule's budget.
- **Combined complexity is not polynomial.** For the first-order core
  it is PSPACE-complete (Vardi 1982, https://doi.org/10.1145/800070.802186),
  and the plan validator's limit of 1024 variables makes "polynomial"
  meaningless for a hostile pack. The runtime budget is the guard, and
  `grimble rule check` reports, besides per file, per repository and
  closure depth, the plan's width: the largest number of simultaneously
  live variables. Joins are bounded by the AGM bound (Atserias, Grohe
  and Marx 2008, https://doi.org/10.1109/focs.2008.43), and acyclic
  joins run in time linear in input plus output (Beeri, Fagin, Maier and
  Yannakakis 1983, https://doi.org/10.1145/2402.322389).

### 7.1 Bindings and findings

- A rule is a conjunction of clauses. Clause order does not matter; the
  planner orders the work.
- A variable is bound by exactly one `find` (or by the head of `some`,
  `no` and `count`, inside their own scope). Using a name again is an
  equality test, never a rebinding (L10, P6). Binding a name twice is
  GRL004; binding a name and never using it is warning GRL013.
- `some` and `no` are conditions and may appear anywhere a condition
  can, including inside `any` and inside another quantifier; a
  quantifier written as a clause (`no t: test where ...`) is the same as
  `where no t: test where ...`. A def's parameters are its own scope.
  Inside a quantifier every variable of the enclosing rule is visible
  (`no t: test where t calls f` uses the outer `f`).
- Relations and verbs are conditions, usable in any `where`: `t calls
  f`, `p inside test`. Their object is a bound variable or an anonymous
  shape: `p inside function(name = "main")`, `p inside test`,
  `c inside `@cli def $_($$$): $$$``. An anonymous shape is the same as
  `some x: SHAPE where p inside x`, without having to name `x`.
- `directly inside` means one structural level: the statements directly
  inside a function are its top-level body statements, not those nested
  in its branches and loops.
- `a reaches b via calls within N` asks whether `a` reaches `b`; N is a
  budget on the search, and a longer path gives Unknown `budget`, never
  No (7.0.3). `b`
  may be a unit, or a call site (then the closure ends at the unit that
  contains the call): `f reaches call(callee = "exit") via calls within 3`.
  Verbs never introduce names: to name the target of an edge, bind it
  with `some` (`some v: unit where c resolves to v`).
- `not`, `no` and `unresolved when` use variables but never bind them;
  every variable they use must be bound by a positive clause outside
  them (L4). The error names the variable and suggests the `find` that
  would bind it (GRL003).
- **One finding per binding.** A finding is produced for each distinct
  assignment of the `find` variables that satisfies every clause. If a
  rule has several `report ... when` clauses, the first in text order
  whose `when` is Yes produces the finding and earlier clauses whose
  `when` is Unknown become notes, so one binding never yields two
  findings (survey 8.6, 7.0.5). `report ... when` is a compile error in
  a P- rule.
- **Witnesses.** A `report` message may name a variable bound by `some`;
  it shows the first witness in source order (file path, then byte
  offset) whose body is Yes, or Unknown for an Unresolved message,
  which is deterministic (7.0.5).
- Lists on the right of `in`, `~` and `matches` mean "any element":
  `p matches lease.globs` is true if any glob matches. There is no
  second spelling.

### 7.1a `for`, `forbid` and `require`

`for x: Kind` binds a subject exactly like `find x: Kind`. `forbid C` makes the rule fire for a subject when C is Yes; `require C` makes it fire when C is No (that is, `forbid not C`). Several `forbid` clauses are OR-ed together. `find x: K where C` remains sugar for `for x: K` with `forbid C`.

Lowering: a rule with only `forbid` clauses lowers with P+ polarity and a `where` equal to the OR of the forbids. A rule with any `require` lowers with P- polarity: the good-thing formula is every `require` AND NOT (any `forbid`), and an explicit `polarity` header is overridden. A rule has one `report`; per-clause reports, `let`, `exists`/`all` and `table` are not yet implemented. `for`, `forbid` and `require` are reserved words.

### 7.2 Three values and polarity

Every condition evaluates to Yes, No or Unknown (Kleene's strong
three-valued logic, 7.0). Sources of Unknown: May edges, the Unknown
frontier of a resolution, Unknown visibility, partial parses, opaque
regions, budget overruns (including a `within` bound), and source
conflicts (`conflict:<a>-vs-<b>`). NotApplicable is not a value: it is
decided per rule and language before evaluation (7.0.7).

The rule's polarity (default P+) maps the three-valued value F of each
binding (7.0.5) to its outcome, with no author code:

| Polarity | Shape of the formula | F = Yes | F = Unknown | F = No |
|---|---|---|---|---|
| P+ (a bad thing exists) | any | fire | Unresolved, naming the Unknown atoms | clean |
| P- (a good thing is missing) | any; the formula describes the good thing | clean | Unresolved, naming the Unknown atoms | fire |
| P0 (a fact or an equality) | equality or inequality of values | fire | Unresolved unless both sides are known | clean |
| Pn (a count crosses a limit) | interval comparison (7.0.2) | fire (max-type: l > N; min-type: h < N) | Unresolved | clean (max-type: h <= N; min-type: l >= N) |
| Pc (a closure property) | closure atom (7.0.3) | fire (a path of certain edges) | Unresolved, naming the frontier | clean (no path even through possible edges) |

The formula is evaluated once, in K3, with May edges and Unknown
answers as Unknown atoms; no clause chooses an edge set. `certainly`
and `possibly` collapse Unknown; they are allowed only in positive
positions (GRL017) and an answer that depends on the collapse is
conditional, capped at Advisory when it fires (7.0.4). `unresolved when COND because "reason"` adds doubt the
engine cannot see (a malformed config entry). Hits on parse-error nodes
and absence claims over partially parsed files are Unresolved with
reason `parse-error`. NotApplicable never produces a finding; it is
counted once per language in the fidelity report.

`grimble rule why` and `explain` always print the polarity and, for
each clause, its value and the atoms that made it Unknown ("Unknown
because `t calls f` is a May edge at a.py:12; under `not` this keeps
the rule Unresolved"), so the invisible part of the semantics is
visible on request (survey 8.5 item 7).

### 7.3 Universal rules and roles

`lang *` rules may use only universal words: kinds, roles, fields and
verbs that the catalog marks universal. A plain snippet in a universal
rule is GRL006. A snippet with `as roles` is allowed: it is parsed in
its tagged language, lifted to U operators and role attributes (Q46),
and matched in every language; any node that does not lift to a
universal operator is GRL007, naming the node. This is the bridge from
"paste code" to universal structure:

```grl
find b: rust`if $C { $F($$$A) }` as roles     # a branch whose body is one call, in any language
```

Lowering reads a roles snippet by shape only: the root word (`if`, `match`,
`switch` for a branch; `for`, `while`, `loop` for a loop) and a body that is
empty or exactly one call. `x is SNIPPET as roles` becomes `x is branch`, plus
`some k: call where k directly inside x` for a call body. An `else`, several
statements, a nested block or any other body is refused by name (the lowering
stand-in for GRL007; the checker reports GRL007 on the snippet itself,
parsed in its language by the grammar engine). A relation object may be a field path of a bound
variable, as in `p peer of s.unit`.

In a binder (`find b: SNIPPET as roles`) each named single-node metavariable
also binds a role node, usable by the rest of the rule under its lowercase
name (`$C` is `c`): the first child of a branch or loop is `condition`, the
first child of the call is `callee`, later children are `arg`. `$_`, sequences
(`$$$XS`) and a repeated name bind nothing; a name that clashes with another
binder is a duplicate-name error. The condition form (`where b is SNIPPET as
roles`) binds nothing.

`lang -` rules read only side relations (SCOPE001); `lang [rust,
python]` rules may use those adapters' words and snippets in those
languages.

### 7.4 Bounds and cost

No construct recurses. `def` may call earlier defs but never itself or
a later one (GRL009). An unbounded `reaches` is an engine closure
(two-pass fixpoint) and `within N` is a budget (7.0.3); D123 retires
GRL010, which stays in force until the lowering evaluates the fixpoint. Counts and arithmetic are over finite sets. Every plan
therefore terminates, in polynomial time for a fixed rule with defs as
materialised views; combined complexity is not polynomial and the
budget is the guard (7.0.8, universal-model.md 4.3).
`grimble rule check` prints the plan's cost class (per file; per
repository; closure depth N), the plan's width (the largest number of
simultaneously live variables) and its prefilter (the node kinds a file
must contain for the rule to run), and a run over its budget reports
Unresolved `budget` (packs-and-plugins.md 6.5).

## 8. Messages, notes, fixes and explain

- `report x "text {x.name}"`: the primary span is `x`. Interpolation
  takes fields, knobs and witnesses; it never takes arbitrary
  expressions. Rendered text from a pack carries `origin = pack:NAME`
  and is escaped (security.md 2.10).
- `note y "text"` adds a secondary span.
- `fix x -> `...` [applicability]` replaces `x`; `fix before x` and
  `fix after x` insert; `fix delete x` removes; `fix manual "steps"` is
  the help text when no edit exists. Metavariables bound in `find`
  snippets may be used in the replacement. Applicability is required
  (no default), and a plugin's fix may edit only inside the finding's
  primary span unless the pack holds `fix.machine` (security.md 2.10).
  Fixes that edit another file (CAP001 adds a grant to the model) are
  std-only and use a host fix by name: `fix host add_grant(n, u.atom)
  [has-placeholders]`.
- Lowering carries every fix into the plan (format version 4): the template stays
  unrendered, a `Replace` with a `before`/`over`/`after` place, `Delete`, `Host` or
  `Manual`, each with its target variable and applicability. The executor
  (`gob_plan::exec::fix::render_fixes`) re-finds the snippet matches on the row's
  node and renders the template over their metavariable bindings with
  `gob_pattern::grammar::render`; an unbound metavariable is an error.
- `explain """..."""` is the rule page: markdown, must contain
  `## Remedy` (GRL012), rendered by `explain RULE` and into
  docs/reference/rules/ID.md with the rule's GRL source as the first code
  block (L12).

## 9. Examples are tests

- Every rule needs at least one `fire` and one `clean` example (GRL011).
  A universal rule also needs one `notapplicable` or `unresolved`
  example in a language that lacks the feature (rules.md 2).
- An example's language defaults to the rule's `lang`; examples of a
  multi-language or universal rule must name one.
- Expected findings are marked with the language's comment introducer
  followed by `~` and a severity, on the line where the reported node
  starts (for `report f` on a function, the line of its header, not of
  the call inside it): `//~ error` (Rust, C, JavaScript, TypeScript,
  Java, Go), `#~ error` (Python, YAML, TOML, shell), `--~ error` (Lua,
  SQL), `<!--~ error -->` (Markdown, HTML). `//~ unresolved` marks an
  expected Unresolved. For languages without comments (JSON), use
  `expect "line 3: error"` lines in the example header.
- Inputs other than one source file are sub-blocks: `file "path"
  """..."""` (several allowed), `config """toml"""`, `model
  """grmb"""`, `diff ["path", ...]`, `lease ["glob", ...]`.
  The runner reads a `model` input as a grmb file (the `grimble` version
  header and `module` line are supplied when the text has none) and
  supplies `model.nodes` (name, kind, path; kind defaults to
  `component`, namespaces join names with `.`) and `model.selectors`
  (one row per `owns`) to rules that `reads model`.
- `known-gap` examples document a known miss; they must not fire, and
  they turn into failures when they start firing (so a fix is noticed).
- `example ... fixed """..."""` asserts the output of the rule's fix. The
  example takes exactly one `file`. The runner renders the fixes of every
  firing binding, keeps the `[machine]` byte edits (`maybe-incorrect`,
  `has-placeholders`, `host` and `manual` fixes are shown, never applied),
  applies them as one batch of linear span rewrites and compares the result
  to the block byte for byte. Two edits that overlap (or insert at one point)
  are a critical pair: the later one is rejected, the example fails with GRL016
  and the message says so, because the next run would pick it up
  (`gob_plan::exec::fix_batch::apply_machine_fixes`). `rule fix ID FILE [--dry-run]`
  (frob and grimble) applies the same batch to a real file and names `rule test`
  or `rule check` when it cannot. Showing fixes in findings and the re-run loop of
  grl-v2 section 5.2 rule 3 are follow-up (ticket 01MADYTJKVFXH33RCN8T2D1028).
- `grimble rule test` runs every example, prints per-example results,
  and is part of `frob check` for std and repository packs. `frob check`
  runs it over every `.grl` file in the repository as rule GRL016 (one
  finding per failing example or compile error; passing examples are the
  rule's subject count). The std pack joins once its compiled-in bytes exist.
- `frob check` also runs the repository's own rules (ticket 01MADYTKXNB3PQKJ5SWC9FK5ZW).
  Every `.grl` file named by `[grl] paths` in `frob.toml` (default `rules/`) is
  compiled and each rule executes over the walked source files of the languages
  it reads; a fired binding is a finding under the rule's own id, Error severity,
  anchored at its node, whose message names `frob rule why ID FILE:LINE` and
  `frob rule test`. A file that does not compile is a warning naming
  `frob rule check PATH` and its rules do not run; a source file that cannot be
  parsed is an Unresolved finding (never a silent clean); a rule scoped to
  another language stays quiet (scope, not a gap). `[grl]` keys: `enabled`
  (default true), `paths` (directory prefix ending `/` or one file), `disable`
  (rule ids that do not run) and `only` (when non-empty, only these ids).
  Implementation: `crates/frob-check/src/grl_rules.rs`.

## 10. Compile errors (each has a golden test)

| Code | Meaning | Help line shape |
|---|---|---|
| GRL001 | unknown word (kind, field, verb, relation, knob, config column) | did you mean `X`? plus the catalog command |
| GRL002 | snippet does not parse in its language | shows the parse tree it got and suggests `as KIND` (checked by the snippet parser, ~PKVAH8E) |
| GRL003 | variable used in `not`, `no` or `unresolved when` but bound nowhere | add `find v: ...` that says where it comes from |
| GRL004 | variable bound twice | rename one; use `==` to compare |
| GRL005 | type mismatch (string compared with int, glob used as regex) | the expected type |
| GRL006 | language-specific word or plain snippet in a universal rule | use a role, or `as roles`, or narrow `lang` |
| GRL007 | `as roles` snippet contains a node with no universal operator | names the node |
| GRL008 | metavariable used in a fix or message but bound by no snippet | |
| GRL009 | def recursion or forward reference | |
| GRL010 | closure without `within` (retirement decided 2026-10-08 in D123, pending the lowering of an unbounded `reaches`) | add `within N` or `within knob.NAME`: `within N` is a budget, not part of the question (7.0.3) |
| GRL011 | missing fire or clean example (or the universal third example) | a scaffold of the missing example |
| GRL012 | explain without `## Remedy` | |
| GRL013 | (warning) variable bound and never used | |
| GRL014 | side relation used but not in `needs` | add it to `reads` |
| GRL015 | fix without applicability, or a plugin fix outside its span | |
| GRL016 | example expectation does not match (a test failure, not a compile error); includes a `fixed` block that differs from the machine-fix output or whose fixes overlap | the diff of expected and actual findings or text |
| GRL017 | `certainly` or `possibly` in a negative position (under `not` or `no`) | "move it out of the negation, or drop the word: the rule's polarity already decides whether Must or May edges count" (7.0.4) |
| GRL018 | a word no language of `lang` answers (the rule would be NotApplicable everywhere) | add a language that answers it to `lang`, or remove the clause (7.0.7) |
| GRL019 | a syntax error: the text is not a rule (the span is the offending token; nothing in the file is checked or run) | `did you mean` the closest header, clause, `example` or `explain` word when a word is misspelled |
| GRL021 | a v2 rule (one with `for`) quantifies a variable that no condition relates to anything in scope | relate it to the `for` variable: `where c inside f` (migration guide section 2) |
| GRL022 | the two sides of an `or` introduce different variables | introduce the same variables on both sides, or lift one out |
| GRL023 | a variable used before the clause that introduces it | move the `find` or quantifier above the use |
| GRL024 | `def`s that depend on each other through a `no` or an aggregate | break the cycle or merge the defs |
| GRL025 | a join wider than the pack cap, or a closure with no `within` | name the middle with `def` or add `within N` |
| GRL026 | a `lattice` header that is not a chain: fewer than two members, a repeated member, or a name declared twice | write each lattice once, lowest member first (grl-v2 03-core 3.3) |
| GRL034 | a `reaches` path that repeats a repetition (`calls+*`) or lists the same branch twice (`calls \| calls`) | write one `*`, `+` or `?` per step and each branch once |
| GRL029 | a `[machine]` fix that uses one captured metavariable twice, or two `[machine]` fixes of one rule that edit the same place of the same variable | use each capture once and give each place one fix, or mark one `[maybe-incorrect]` (grl-v2 03-core 5.2) |

A plain verb list after `via` (`calls`, `calls, imports`, `(calls, imports)`) keeps its v1 meaning,
one or more steps along any listed verb. Any `|`, `*`, `+`, `?`, juxtaposed sequence or `( a | b )`
group is a regular path with its exact regex meaning, so `calls*` includes the empty walk and
`(calls | imports)` is exactly one step. `avoiding OBJ` asks for a walk in the graph without the
nodes of `OBJ`, endpoints included; it is a boundary, not a negation, so stratification is unaffected.
`check::reach` is the reference evaluator (Yes, Maybe through a May edge, No, Budget when `within`
cut the walk). The lowering takes `verb` and `verb+` only; every other path and `avoiding` is an
unsupported-construct error until the executor gains a path closure.

`lattice label { public < internal < secret }` declares a finite chain sort. Its `join` is the
higher member and its `meet` the lower, computed from the written order (`check::LatticeSort`);
a pack cannot supply either, so monotonicity holds by construction. The declaration is checked
and printed; comparing fields of a lattice sort, `min`/`max`/`sum` aggregates and dimensioned
sorts are not in the language yet (grl-v2 roadmap S4, deferred parts).

These codes are compiler diagnostics of `gob-plan` (`crates/gob-plan/src/check`),
each with a golden test, not registered rules: only GRL016 is a rule with a page
(docs/reference/rules/GRL016.md), so GRL001-GRL015, GRL017, GRL018 and GRL019 have
no page of their own and are explained by this table.

Error messages use the user's words, never the theory's: "`d` is only
used inside `no`; add a `find d:` clause" rather than "ungrounded
variable" or "unable to stratify" (P11).

## 11. Tooling

All verbs exist in every product (gob-cli), so frob, grimble and crunk
rules are written the same way.

| Verb | What it does |
|---|---|
| `rule new ID --from FILE:LINE` | scaffolds a rule from real code: the snippet at that line with names turned into metavariables, a fire example from that code, an empty clean example, an explain stub |
| `rule test [PATH]` | runs the examples |
| `rule why ID FILE:LINE` | per-clause trace for one location: candidates, the first failing clause, edges and polarity used |
| `rule check [PATH]` | compiles without running: errors, cost class, prefilter |
| `rule catalog [WORD]` | the relation catalog |
| `rule fmt` | the canonical layout (one clause per line, examples last) |
| `explain ID` | the rule page |

`rule why` finds the rule by ID in any `.grl` file under the workspace
root, takes the language from the extension of FILE, prints the trace
(candidates, first failing clause, edges and polarity used) and exits 0.
It exits 2 when the ID is defined in no rule file or the location is
malformed.

A playground may come later; if it does it runs the same engine
compiled to WASM, never a second implementation (survey L8: ast-grep's
playground and CLI disagree).

### 11.1 Reference interpreter and mutation fuzz

`gob_plan::reference` is a test oracle, not a second product engine: it reads the parsed rule and a table of
comment facts with naive nested loops and shares no code with the plan executor. It is the third voice of the
parity harness (`docs/design/shared/grl-v2/06-parity.md`), so an engine bug that a native rule happens to share
cannot pass as agreement.

| Row | Rule |
|---|---|
| R1 | Subset: `comment` and `directive "name"` shapes; `find`, `for`, `where`, `some`, `no`; `and`, `or`, `not`, `any`; `~` against a regex literal or knob; `==`, `!=`, `<`, `<=`, `>`, `>=` on `text`, `line`, `name`; `before`, `after`, `adjoins`. |
| R2 | Closed world: these facts never produce Unknown, so the reference answers Yes or No. |
| R3 | Anything outside the subset is refused with a named error (`does not implement ...`), never guessed; a refused rule cannot count as parity. |
| R4 | Mutation fuzz (`frob_check::parity_fuzz`) deletes, duplicates or swaps a token or a line of a fixture, seeded by `FROB_PARITY_SEED` (fixed default in CI, rotating in the nightly lane); a mutant that does not fold is skipped. |
| R5 | On every mutant the reference must equal the production engine exactly, and the native rule must equal them modulo `parity-divergences.toml` on mutants that only reorder, repeat or drop whole lines (token-level mutants are checked reference against engine only). |

### 11.2 Generated worlds and monotone refinement

Parity tiers T4 and T5 (`docs/design/shared/grl-v2/06-parity.md`) run on the production engine over seeded generated
models, so Unknown (a May edge) is exercised where fixtures rarely reach it.

| Row | Rule |
|---|---|
| M1 | A world generator (`crates/gob-plan/tests/it/model_gen.rs`) builds 2 to 5 functions and `calls` / `tests` edges, each absent, Must or May, from a seed (`FROB_PARITY_SEED`, fixed default in CI, rotating nightly; `FROB_PARITY_ROUNDS` sets the count). The same seed gives the same world. |
| M2 | Refinement: every May edge is learned as Must and as absent; the outcome of each binding (Fire, Unresolved, Clean) is compared before and after. |
| M3 | Only Unresolved may change. Fire stays Fire and Clean stays Clean; Fire to Unresolved, Fire to Clean and Clean to Fire all fail the property. |
| M4 | The property runs over P+ and P- plans using `some`, `no` and two-clause conjunctions, and none of them may use `certainly` or `possibly`. |
| M5 | `certainly` and `possibly` collapse Unknown and are the documented exception (7.0.4); a test requires the same check to flag a `certainly` plan, so the property cannot pass by being blind. |

### 11.3 Ported std forms

Wave-1 ports (`docs/design/shared/grl-v2/06-parity.md` section 6) keep the native rule authoritative until the parity
ledger has stayed empty long enough to replace it (section 7 there).

| Row | Rule |
|---|---|
| W1 | A ported GRL form lives in `packs/std/ported/<ID>.grl`, outside the `rules/*.grl` glob the std pack provides, so it is neither compiled into `packs/std/generated` nor run by `frob check` beside the native rule. Moving it to `rules/` and running `cargo dev gen std-rules` is the promotion step. |
| W2 | A ported form carries its own `example fire` and `example clean` blocks, and they pass under the example runner. |
| W3 | Each ported rule has a parity test (`crates/frob-check/tests/it/parity_ci.rs`) that runs the native rule and the GRL form over the same fixture files and compares `(rule, path, line)` through `frob_check::parity`; a difference needs a ticketed ledger entry. |
| W4 | Wave 1 ports `CI001` (`pinned-ref`) and `CI003` (`ci-permissions-write-all`); the YAML-key `key(path = ...)` addressing and `any { ... }` over a `directly inside` child carry the logic. |
| W5 | A `lang -` rule is compared with `frob_check::parity::grl_side_observed`, which runs the plan over `SideData` (`diff.changed`, `lease.globs`, `lease.ticket`, `config.<table>`) with no source, and observes each fired finding at `(key of its report row, line 0)`; the native side is observed the same way (a finding with no span has line 0 and the path it names). |
| W6 | Wave 2 ports `SCOPE001` (`packs/std/ported/SCOPE001.grl`, parity test `parity_scope.rs`). The GRL form does not replicate the native own-changelog-fragment exemption or the skip of globs covering other tickets' fragments; a parity fixture holds no `changelog.d` path. `INV002` and the aggregate rules are deferred (`docs/design/shared/grl-v2/07-roadmap.md`, S12 status). |
| W7 | Wave 3 ports `VMOD001` and `VMOD002` (`packs/std/ported/VMOD001.grl`, `VMOD002.grl`, parity test `parity_vmod.rs`). The V-model tables are `model.requirements` (`id` = the artifact's full name, `text` empty), `model.artifacts` (`path` = full name, `kind` = canonical level) and `model.traces` (`from`, `to` = full names of a resolving `satisfies` link, from any vmodel entity). |
| W8 | An example `model` fills those tables through the reader installed with `gob_plan::examples::install_artifact_reader`; with none installed they are empty. The GRL form relies on the same name resolution as the kernel, so a `satisfies` that resolves to nothing is no trace. FLOW, UNIT and the MDL parse-level rules are deferred (`docs/design/shared/grl-v2/07-roadmap.md`, S13 status). |

## 12. The ten rules, rewritten

These are the acceptance examples: existing rules from the design set
written in this grammar. Each fits on one screen with its tests; the
survey's notes on what was awkward were folded into the language
(`in unit`, `adjoins`, typed side relations, sub-block inputs, the
witness rule, `as roles`).

### TODO001 bare-work-marker

```grl
rule TODO001 "bare-work-marker" {
  lang *
  severity error
  knob markers: regex = /\b(TODO|FIXME|XXX|HACK)\b/ "words that need an owner"

  find c: comment where c.text ~ knob.markers
  where not c.text ~ /\b[A-Z]+\([0-9A-Z]{26}\)/
  no d: directive "todo" where d adjoins c
  report c "bare work marker: file a ticket, then add `frob:todo <ulid>`"

  example fire rust """
    /* TODO tidy this */           //~ error
  """
  example clean rust """
    // frob:todo 01J9QKX3M8Z4T7N2V5B6C0D1E2
    /* TODO tidy this */
  """
  example clean rust """
    fn a() -> &'static str { "TODO inside a string" }
  """
  example notapplicable json """
    { "note": "TODO" }
  """
  explain """
    A work marker with no ticket is work nobody owns.
    ## Remedy
    File a ticket and put `frob:todo <ulid>` on the marker's line or the line above.
  """
}
```

### DOC002 broken-markdown-link

```grl
rule DOC002 "broken-markdown-link" {
  lang markdown
  severity error

  find l: link where l.target is relative
  def dest_exists(l) = some f: file where f.path == resolve(l.target.path, l.file)
  report l "link target {l.target.path} does not exist" when not dest_exists(l)
  report l "no heading #{l.target.anchor} in {l.target.path}"
    when exists l.target.anchor
     and no h: heading where h.file.path == resolve(l.target.path, l.file) and slug(h.text) == l.target.anchor

  example fire """
    See [gone](missing.md).        <!--~ error -->
  """
  example clean {
    file "a.md" """
      See [b](b.md#intro).
    """
    file "b.md" """
      # Intro
    """
  }
  explain """
    A relative link must point at a file (and heading) that exists.
    ## Remedy
    Fix the path or anchor, or remove the link.
  """
}
```

### COV001 untested-public-function

```grl
rule COV001 "untested-public-function" {
  lang *
  polarity P-  severity error  scope repo  must_measure
  knob depth: int = 12 "call levels a test may go through"

  find f: function where f is public and not f inside test
  where any { some t: test where t reaches f via calls within knob.depth,
              some t: test where t tests f }
  report f "public {f.kind} `{f.name}` has no test that reaches it"

  example fire rust """
    pub fn double(x: i32) -> i32 { x * 2 }       //~ error
  """
  example clean rust """
    pub fn double(x: i32) -> i32 { x * 2 }
    #[cfg(test)] mod tests { #[test] fn d() { assert_eq!(super::double(2), 4); } }
  """
  example unresolved python """
    def helper(): pass                            #~ unresolved
    def run(cb): cb()
    def test_run(): run(helper)
  """
  explain """
    Public callables should be reached by at least one test.
    ## Remedy
    Add a test that calls it, or link one with `frob:tests`.
  """
}
```

Polarity P- means the `where` describes the good thing: the rule fires
when no test reaches `f` even through May edges, is Unresolved when only
May edges reach it, and is clean when a Must path exists.

### INV002 forbidden-import

```grl
rule INV002 "forbidden-import" {
  lang *
  severity error  scope repo
  reads config

  find row: config.invariants.forbid_imports              # columns from, to, reason (typed)
  find i: import where i.file.path matches row.from and i.target under row.to
  report i "{i.file.path} imports {i.target}: {row.reason}"
  unresolved when not row.from is valid_glob because "invalid glob in [invariants] forbid_imports"

  example fire python {
    config """
      [[invariants.forbid_imports]]
      from = "src/core/**"
      to = "requests"
      reason = "no network in core"
    """
    file "src/core/a.py" """
      import requests              #~ error
    """
  }
  example clean python {
    config """
      [[invariants.forbid_imports]]
      from = "src/core/**"
      to = "requests"
      reason = "no network in core"
    """
    file "src/core/a.py" """
      import requests_mock
    """
  }
  example unresolved python {
    config """
      [[invariants.forbid_imports]]
      from = "src/[core/**"
      to = "requests"
      reason = "no network in core"
    """
    file "src/core/a.py" """
      import requests              #~ unresolved
    """
  }
  explain """
    Some modules must not depend on others; the table lives in [invariants].
    ## Remedy
    Remove the import or move the code; change the table only with a decision.
  """
}
```

`under` compares module path segments (`requests` is not under
`requests_mock`), which a string prefix would get wrong.

### SCOPE001 path-outside-lease

```grl
rule SCOPE001 "path-outside-lease" {
  lang -
  severity error  scope repo
  reads diff, lease, config

  find p: diff.changed
  where not p matches lease.globs and not p matches config.lease.shared_files
  report p "{p} is outside the scope lease of {lease.ticket}"
  fix manual "widen the lease with `frob lease widen`, or move the change to a ticket that owns the path"

  example fire {
    lease ["crates/a/**"]
    diff ["crates/b/src/lib.rs"]
  }
  example clean {
    lease ["crates/a/**"]
    config """
      [lease]
      shared_files = ["Cargo.lock"]
    """
    diff ["Cargo.lock"]
  }
  explain """
    A ticket may only change the paths its lease covers.
    ## Remedy
    Widen the lease or move the change.
  """
}
```

`lang -` rules have no source-code examples; their expectations are on
the inputs (a `diff` entry with a finding is expected to fire per entry
unless the example is `clean`).

### SYS001 unowned

```grl
rule SYS001 "unowned" {
  lang *
  polarity P-  severity error  scope repo  rollup directory
  reads model, config

  find a: artifact where not a.path matches config.grimble.exclude
  where some u: unit where u inside a and some n: node where u owned by n
  report a "no node owns any part of {a.path}"

  example fire python {
    model """node app { owns "src/app/**"; }"""
    file "scripts/legacy.py" """
      def f(): pass                  #~ error
    """
  }
  example clean python {
    model """node app { owns "src/app/**"; }"""
    file "src/app/a.py" """
      def f(): pass
    """
  }
  example notapplicable json {
    model """node app { owns "src/app/**"; }"""
    file "src/app/a.json" """{ "owned": true }"""
  }
  explain """
    Every file should belong to a design node.
    ## Remedy
    Add an `owns` selector to a node, or exclude the path in grimble.toml.
  """
}
```

P- makes the `where` the good thing: the rule fires when no unit of the
artifact has an owner even on May facts, and a May-only owner is
Unresolved.

### CAP001 undeclared-capability

```grl
rule CAP001 "undeclared-capability" {
  lang *
  severity error
  reads model

  find c: cell where c.observed and not c.granted and not c.excused
  report c "node {c.node.name} uses {c.atom} without a grant (deny by default)"
  fix host add_grant(c.node, c.atom) [has-placeholders]

  example fire rust {
    model """node frob { owns "src/**"; }"""
    file "src/a.rs" """
      fn serve() { std::net::TcpListener::bind("0.0.0.0:0"); }   //~ error
    """
  }
  example clean rust {
    model """node frob { owns "src/**";
      may net.listen; }"""
    file "src/a.rs" """
      fn serve() { std::net::TcpListener::bind("0.0.0.0:0"); }
    """
  }
  example notapplicable json {
    model """node frob { owns "src/**"; }"""
    file "src/a.json" """{ "listen": "0.0.0.0:0" }"""
  }
  explain """
    Capabilities are denied unless granted (D75).
    ## Remedy
    Add `may ATOM;` to the node, or remove the use.
  """
}
```

The capability matrix is an engine computation (grimble/binding.md 7.2); GRL
consumes its `cell` relation rather than re-deriving precedence, excuses
and overlaps. Engine-level relations are in the catalog like any other
word; whether a relation is engine-level or defined in GRL in the std
pack is invisible to rule authors.

### NEAT013 ambient-source-call

```grl
rule NEAT013 "ambient-source-call" {
  lang *
  severity error
  needs vocab(sources)
  knob sources: vocab = vocab("clock", "rng", "env", "fs", "net", "stdio", "exit") "ambient sources"

  find fn: function where not fn has attr "grimble:shell"
  find c: call where c in unit fn
  where some v: unit where c resolves to v and v in knob.sources
  report c "{fn.name} calls {v.name}, an ambient source; inject it or mark the unit grimble:shell"

  example fire python """
    def now_str():
        return time.time()          #~ error
  """
  example clean python """
    # grimble:shell
    def now_str():
        return time.time()
  """
  example notapplicable lua """
    local t = os.time()
  """
  explain """
    Calls to clocks, randomness, the environment, files, network or stdio make a
    function impure and hard to test.
    ## Remedy
    Pass the source in as a parameter, or mark the unit `grimble:shell`.
  """
}
```

`v` is a witness of `some` (7.1), so the message can name it; NEAT013
declares the vocabulary in `needs` (`needs vocab(sources)`), so Lua is NotApplicable for the
rule as a whole and not reported clean; inside the formula an empty
vocabulary is the empty set (7.0.7).

An unimported stdlib call such as python `time.time()` resolves to an external ambient unit: an
unresolved `ref` whose name is in the language's ambient vocabulary (`clock`, `rng`, `env`,
`stdio`, `exit`; registered in `gob-symbols`), so `c resolves to v` binds `v` and `v in knob.sources`
holds. `has attr "frob:shell"` also holds when a `frob:shell` comment sits just before the node.

### NEAT031 dispatch-site-owns-logic

```grl
rule NEAT031 "dispatch-site-owns-logic" {
  lang *
  severity error
  knob ratio: float = 0.7 "share of statements that are calls or guarded calls"

  def peer_call(s) = s is call and some p: function where s resolves to p and p peer of s.unit
  def guarded_call(s) = s is rust`if $C { $F($$$A) }` as roles and some k: call where k directly inside s and peer_call(k)

  find d: function
  where count(s: stmt directly inside d where peer_call(s) or guarded_call(s))
        >= knob.ratio * count(s: stmt directly inside d)
  find b: (branch | loop) where b in unit d and not guarded_call(b)
  report b "{d.name} dispatches to peers; this {b.role} does more than guard a call"
  note d "dispatcher by shape"

  example fire python """
    def run(ctx):
        a(ctx)
        if ctx.x:                   #~ error
            y = ctx.x * 2
            b(y)
        c(ctx)
  """
  example clean python """
    def run(ctx):
        a(ctx)
        if ctx.x: b(ctx)
        c(ctx)
  """
  example notapplicable json """
    {}
  """
  explain """
    A function that mostly dispatches to its peers should not also own logic.
    ## Remedy
    Move the logic into the callee or a named predicate.
  """
}
```

### CI002 permissions-declared

```grl
rule CI002 "permissions-declared" {
  lang yaml
  severity error

  find w: file where w.path matches ".github/workflows/*.{yml,yaml}"
  no k: key(path = "/permissions") inside w
  some j: key(path = "/jobs/*") inside w where no p: key(name = "permissions") directly inside j
  report w "workflow has no top-level permissions and job {j.name} declares none"

  example fire { file ".github/workflows/ci.yml" """
    name: ci                                 #~ error
    jobs:
      build:
        runs-on: ubuntu-latest
  """ }
  example clean { file ".github/workflows/ci.yml" """
    name: ci
    permissions: { contents: read }
    jobs:
      build: { runs-on: ubuntu-latest }
  """ }
  explain """
    Without explicit permissions a workflow token gets the repository default,
    often write access.
    ## Remedy
    Add `permissions:` at the top level or to every job.
  """
}
```

The report names the first job without permissions (the witness rule,
7.1). A workflow that fails to parse makes `no k` Unknown, so the result
is Unresolved, not clean.

## 13. Validating "intuitive"

The owner's condition for one language is that it be intuitive, which a
design document cannot prove. Before the grammar is frozen:

1. **Newcomer test.** Three readers who have never written a lint rule
   (people, or fresh agents given only section 2 and the catalog) each
   write three rules from plain-language descriptions: one pattern rule,
   one with `not ... inside`, one with a relation. Record the time, the
   errors they hit and their first-attempt syntax. Any construct that
   two of three get wrong on the first try is redesigned or gets a
   better error message.
   Round 1 (2026-10-04, three fresh agents given only sections 2-6
   and 9, nine rules): the three plain pattern rules were written
   correctly with high confidence; every low-confidence answer traced
   to five gaps, all fixed above: relations that take a shape
   (`inside function(name = "main")`), the callee name of a call, a
   `reaches` that ends at a call site, snippets for constructs that
   need context (`as KIND` selection), and per-kind fields, language
   ids and comment markers in the catalog. Scoping of outer variables
   in quantifiers and the meaning of `directly` are now stated. Round 2
   runs with people, or with the implemented `rule test`, before the
   grammar is frozen.
2. **Error goldens** for GRL001-GRL018 written before the compiler, so
   the messages are designed, not accidental.
3. **The std pack as corpus.** Every std rule is written in GRL, and its
   source is the first block of its reference page (L12).

## 14. Decisions taken here

1. `find NAME: SHAPE` is the first word of every rule. Rejected
   alternatives: implicit variables (ESLint, Semgrep), which cannot
   scale to relational rules without a second spelling; `for x in`,
   which suggests iteration order. The newcomer test may revisit this.
2. `report ... when` is allowed, tried in text order, one finding per
   binding (DOC002).
3. A `some` variable in a message shows its first witness in source
   order (CI002).
4. Lists on the right of `in`, `~`, `matches` mean any element; there
   is no `any` function form.
5. Engine-level relations (the capability matrix, owner resolution,
   test reachability) are consumed through the catalog, not
   re-derived in GRL.
6. Grammar versions of pattern rules are pinned in the pack lock
   (packs-and-plugins.md 8); hits on parse-error nodes are Unresolved
   `parse-error`.
7. Fixes that edit other files are host fixes, std only (security.md
   2.10).

## 15. Examples: model inputs, node, cell and owned by

Merged from the former grl-spec.md.

How a GRL example supplies a design model and how the executor answers
the model-backed parts of a rule (docs/design/shared/grl-spec.md section 6). Rules that
`need model` are checked against the `model` input of each example.

### 15.1 The model input

An example may carry `model """..."""`, the text of a grmb model. The
runner reads it through the installed model reader
(`gob_plan::examples::install_model_reader`; the grimble binary installs
`grimble_check::example_model::read_example_model`). Two side tables come
from it:

- `model.nodes`: one row per node (name, kind, path).
- `model.selectors`: one row per `owns` selector (node, selector), with
  the surrounding quotes removed.

An example with no `model` input that runs a rule using `node`, `cell` or
`owned by` is refused with a run error. It is never silently clean. A
model that does not parse is a model error.

### 15.2 node and owned by

`find n: node` ranges over `model.nodes` in model order. `u owned by n`
holds when the file of `u` matches one of the `owns` globs of `n`. A
glob that cannot be compiled is refused with a bad-pattern error rather
than treated as matching nothing. A model with no `owns` selectors owns
nothing, so every file is unowned.

### 15.3 cell

`find c: cell` ranges over `engine.cells`, which the runner computes for
the example file when the rule mentions `cell`. One row exists per (owner
node, atom) pair where the file calls a name in the atom's callee
vocabulary for the example language. Columns:

| column   | meaning                                                      |
|----------|--------------------------------------------------------------|
| node     | the owning node                                              |
| atom     | the capability atom observed                                 |
| observed | always true for computed rows                                |
| granted  | the node has an unscoped `may` covering the atom             |
| excused  | the node has an `excuses` clause covering the atom           |
| line     | the first line where the atom is used                        |

A grant covers its own atom and every dotted descendant, so `may net`
covers `net.listen`. A file that no node owns yields no cells. A finding
on a cell reports the line column.

### 15.4 Limits

- A `may ... at "FILE::SYMBOL"` grant covers only the calls inside the
  selected file and symbols (a symbol pattern also covers nested symbols);
  a cell is granted when every use of its atom is covered. Grant arguments
  are ignored.
- Observed atoms come from callee names only, with no data-flow.

## Decision records

The decisions homed here, moved from the old design/README.md log. The index is [docs/decisions/README.md](../../decisions/README.md), generated from decisions.toml.

### D80

GRL, the one rule language (~4QBTKCK): rules start from pasted code (`find d: `dbg!($$$ARGS)``) and add relations only when needed; every name is checked at compile time against a generated relation catalog and typed side-relation schemas (a typo is GRL001, never a silent no-match); `inside`/`has` are transitive, `directly` is the one-level form; one absence spelling per level (`no` for joins, `not` for conditions); three-valued evaluation with polarity deciding fire/Unresolved/clean, made visible by `rule why`; mandatory embedded fire and clean examples (plus a third for universal rules) with multi-input sub-blocks; `as roles` lifts a snippet to universal structure; no recursion, bounded closures, cost class printed; GRL001-016 with golden tests; the ten existing rules rewritten as acceptance; a newcomer test before the grammar is frozen

### D123

Formal review 2026-10-08: (1) `within N` is a budget, truncation is Unknown with reason budget, never No; (2) an unbounded `reaches` is legal (two-pass fixpoint) and GRL010 is retired; (3) answers that depend on a certainly/possibly collapse are conditional (reason assumed:certainly@span) and a conditional fire is capped at Advisory; (4) `report ... when` in a P- rule is a compile error; (5) a Belnap conflict between sources takes the knowledge meet over the whole fact and is Unresolved with reason conflict:a-vs-b; (6) P0 is the P+ map over an equality

Also logged against: formal review 2026-10-08 and grl-spec 7.0.

## 16. The v2 surface and migrating from v1

The v2 surface (`for` with `forbid` and `require`, anchored quantifiers, lattices, regular paths, linear fixes) is
specified in [grl-v2](grl-v2/README.md) and is a superset of what sections 1 to 15 describe: every v1 rule still
parses, checks and runs. [grl-v2/08-migration.md](grl-v2/08-migration.md) is the migration guide; its rules are
parsed, checked and run by `crates/gob-plan/tests/it/migration_guide.rs`, so the guide cannot drift from the
implementation. The checker codes that exist today are GRL021 to GRL026, GRL029 and GRL034 (the table in section 10);
GRL020, GRL027, GRL028 and GRL030 to GRL033 are reserved and not yet emitted.

## 17. Planned: parity with load-time declarations

Planned, not built. These follow from [comptime.md](../grimble/comptime.md) 10.1 (ticket 01MBACM33QG0VES6135RPP9RAB) and [types-quartzite.md](../grimble/types-quartzite.md) Q6 (ticket 01MBAEB9VSEAHMJ90SD19J3AR0). None of it is in the grammar or the catalog above today.

- **Side relations.** `model.implements(node, interface)` and `model.attr_decls(key, type, interface, optional)` are new side relations read with `reads model`, each with a parity test that its rows equal the model's `implements` clauses and declarations. `model.attrs` values are emitted in their declared type, so `model.attr_paths` cannot silently drop a value.
- **Ranges.** `x in a..b` does not say today whether the upper end is inclusive. The planned spelling is the grimble one: `a..=b` is closed, `a..b` is half-open and legal only on integers, `..=b` and `a..` are one-sided, and a quantity end carries its unit. The current `a..b` reading stays until that lands.
- **Open question (comptime.md 13, question 3).** Whether GRL accepts `fn` as a second spelling of `def`, so one word serves both languages. comptime.md D11 chose `fn` for grimble because a grimble `fn` returns any declared type, while a GRL `def` is a boolean condition. Undecided here; until then `def` is the only spelling.
- **Lowering.** A grimble `where` expression lowers to a GRL `cond`, with each `fn` that returns `bool` as a `def` and other `fn`s inlined as terms. The generated rule pages need `gen` when any of this lands.
