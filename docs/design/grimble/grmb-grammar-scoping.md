# The .grmb language: templates, extend, ceilings, grammar and names

> **Status:** draft | **Owner:** grimble | **Decisions:** D6, D58, D65, D70-D74, D77, D124-D133, D139-D207 | **Audience:** rule author | **Implementation:** implemented

One purpose: the remaining entity forms, the one EBNF of the item grammar, and name resolution. Normative.

Split from [grmb-spec.md](grmb-spec.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "grmb-spec.md N" names the section below. Other sections: see the [index in grmb-spec.md](grmb-spec.md#contents).

### 4.7 template (matrix-build templates, D75)

A TEMPLATE is the only place an excuse can be written. It declares how
capability atoms apply across languages and unit kinds in the grimble IR:
"atom A does not apply to the units S selects, because R". It is not a
claim about a node. It is a matrix-build declaration that shapes the
capability matrix (binding.md 7.2) for every node whose code the
selection reaches. Templates live in two places only: in packs (packs-and-plugins.md
6.7, next to the atoms and detectors they qualify; a built-in pack
may ship them) and in a `template` entity of a model file (this section),
which is how a repository qualifies atoms for its own generated code. A
`template` is never a clause of a `node`.

```
template gen_proto {
  exempt net.listen
    for kind(function) & lang(rust) & attr(generated_by = "protoc")
    because="generated stubs declare a server trait but never bind a socket";
  exempt fs.write
    for "crates/*/src/gen/**" & lang(rust)
    because="build-time generated code only writes under OUT_DIR, which build.script already covers";
}
```

Grammar (EBNF, over the tokens of section 2):

```
template  = "template" name "{" { tclause } "}" ;
tclause   = exempt | alias_etc ;                (* alias_etc of 4.10: no verified_by on a template *)
exempt    = "exempt" atom "for" selector "because" "=" string ";" ;
atom      = ident { "." ident } | ident "::" ident { "." ident } ;
```

`selector` is the grammar of 6.1 and nothing else; it selects UNITS, so
the predicates `lang(L)`, `kind(k...)` and `attr(name [cmp value])` of
6.3 decide the languages, unit kinds and attributes the excuse covers
(`attr(generated_by = "protoc")` is how generated code is told apart; the
attribute comes from the adapter or from a `grimble:` directive).

| Field | Clause | Type | Required | Meaning |
|---|---|---|---|---|
| name | `template NAME` | name | yes | entity name (section 5); the reference the check output, the lock and exceptions use |
| exempt | `exempt ATOM for SELECTOR because="..."` | exempt | list, at least one | the atom does not apply to the selected units; ATOM resolves against the registry (unknown is MDL016); an atom whose registry entry lists no detector for a selected language is still excusable |

Rules.

- `because` is mandatory and a string; a missing or empty reason is
  MDL008. Reasons are judged by EXC rules, as for other reasons (7).
- `for SELECTOR` is mandatory: there is no "exempt everywhere". The
  selector has no `at` default; it never defaults to a node's `owns`
  set, because an excuse is about code, not about an owner.
- An excuse for A covers A and every descendant atom of A: `exempt
  fs.write` covers `fs.write` and nothing broader; `exempt fs` covers
  `fs.read` and `fs.write` (hierarchy, docs/design/grimble/binding.md section 7). An excuse
  with ARGS is not expressible: an excuse never narrows by argument.
- An excuse never hides an observed use. If detectors observe the excused
  atom in covered code, the result is CAP004 (binding.md 7.2), evaluated
  before the excuse; an uncertain detection is Unresolved, never a pass.
- An excuse that overlaps a grant `may A` of the model for the same atom
  (or an ancestor or descendant) is SYS012 (binding.md 6.12): the model
  both permits and declares not-applicable.
- Every template excuse is listed and counted in `grimble check --json`
  (shared/sibling-contract.md): a `template_excuses` array of
  `{template, atom, selector, because, source}` and a `template_excuses`
  total in the summary, so a reviewer sees the full set at a glance.
- Not-applicable is unchanged: it remains declared only by detector data
  (packs-and-plugins.md 6.5), never by a template. A template excuse is `excused`, a
  different cell.

### 4.8 Removed: the node-level `excuses` clause (MDL018)

The D5-era `excuses ATOM because="...";` on a `node` (or in an `extend
node`) is MDL018 (Error, D75; reserved, not yet enforced: grimble-model still
parses the clause and CAP004 reads it, so there is no MDL018 finding and no
page until the clause is removed). Grant the atom if the node uses it, leave it
ungranted if not (denied by default), or move reasoning about a kind of
code into a matrix-build template (4.7).

### 4.9 extend and namespace

```
extend node cli {            // same kind keyword as the target
  may fs.write at "crates/frob-fix/**";
}
namespace tools {            // names inside become tools.NAME
  node linter : trusted { owns "tools/lint/**"; }
}
```

`extend KIND REF { clauses }` adds clauses to an entity declared
elsewhere in the model (for example in a fragment owned by another
team). Only list clauses may be added (`owns`, `may`,
`surface`, `attr` with a new key, `alias`, exception clauses, `producer`
or `consumer` on a flow, links on a vmodel). A scalar field (`trust`,
`kind`, `clearance`, `label`, `shape`, `what`) in an `extend` is MDL008;
an `extend` whose target does not exist is MDL006. The extension is a
`unit` part with role `extension` of the same identity (shared/universal-model.md
2.6): one entity, many parts.

`namespace NAME { items }` groups items under a prefix. It is a
containment node, not an entity: it cannot have clauses.

### 4.10 Item grammar (EBNF)

The file and architecture-item productions (D175). Section 11.1 extends
`item` with the planning items; the field tables above give each clause's
type and multiplicity. A `///` doc comment may precede any item or clause.

```
file      = header [ module_ln ] { item } ;
header    = "grimble" "=" string ";" ;                       (* 3.4 *)
module_ln = ( "module" name | "part" "of" name ) ";" ;       (* 3.1 *)
item      = use | node | flow | contract | claim | vmodel | boundary | pack
          | template | extend | namespace | top_exc | ceiling | plan_item ;
use       = ( "use" | "include" ) string [ "as" ref ] [ "outside" ] ";" ;   (* include: bridged, 11.1 *)
node      = "node" name ":" ident ( ";" | "{" { node_cl } "}" ) ;
node_cl   = "kind" ident ";" | "clearance" ident ";" | "owns" selector ";"
          | "may" grant ";" | "use" name ";" | "surface" selector ";" | common ;
policy    = "policy" name "{" { "may" grant ";" | "use" name ";" | common } "}" ;
flow      = "flow" name ":" ref "->" ref ( ";" | "{" { flow_cl } "}" ) ;
flow_cl   = "label" ident ";" | ( "rate" | "age" | "size" | "growth" ) quantity ";"
          | "fanout" number ";" | "transport" ident { "," ident } ";"
          | "condition" ident ";" | ( "producer" | "consumer" ) selector ";"
          | "contract" ref ";" | common ;
contract  = "contract" name "{" { "shape" selector ";" | "versioning" { keyval } ";" | common } "}" ;
claim     = "claim" name "{" { what | "proof" ident ";" | assumed | common } "}" ;
what      = ( "noflow" | "reach" ) ref "->" ref ";"
          | "never" ref "uses" atom ";"
          | "bound" ident ref "<=" quantity ";"
          | "assumed" string [ "on" ref ] { keyval } ";" ;
assumed   = "assumed" { keyval } ";" ;                       (* the debt key set, 7 *)
vmodel    = "vmodel" name "{" { "kind" ident ";" | "level" ident ";" | "ref" string ";"
          | link | "runnable" selector ";" | "manual" keyval ";" | common } "}" ;
link      = ( "satisfies" | "verifies" | "refines" | "allocates" | "decides"
          | "blocked_by" ) ref ";" | "supersedes" ref keyval ";" ;
boundary  = "boundary" name ( "endorse" | "declassify" ) ref ":" ident "->" ident
            [ "when" string ] ( ";" | "{" { alias_etc } "}" ) ;
pack      = "pack" name "{" { ( "ref" | "version" | "digest" ) string ";" | alias_etc } "}" ;
extend    = "extend" kind_word ref "{" { clause } "}" ;     (* list clauses only, MDL008 *)
namespace = "namespace" name "{" { item - use } "}" ;      (* `use` is top-level only, D181 *)
top_exc   = exc_kind rule "on" ref { keyval } ";" ;
ceiling   = "ceiling" ident "forbids" atom { "," atom } ";" ;   (* 4.11 *)
common    = alias_etc | verified_by ;                        (* verified_by: 8.3, 11.1 *)
alias_etc = ( "alias" | "renamed_from" ) name ";" | attr_cl | exc_kind rule { keyval } ";" ;
attr_cl   = "attr" ident [ "=" attr_value ] ";" ;
attr_value = value | date | "[" value { "," value } "]" ;   (* value of 6.1 *)
exc_kind  = "accept" | "defer" | "hotfix" ;
keyval    = ident "=" ( string | date | ident | number ) ;
```

`grant` is the `may` argument form of 4.1 (capabilities.md
section 2); `value` is the selector value of 6.1; `rule` is a rule-id token
(2.7); `kind_word` is the keyword of the extended entity; `clause` is any
list clause of that entity. A node, flow or boundary may end with `;`
when it has no clauses (`node order_svc : trusted;`); contracts, claims,
vmodels and packs always have a body, because each has a required clause.

### 4.11 ceiling (trust-level capability ceilings)

Node trust (`foreign < authenticated < trusted`, 4.1) otherwise never
reaches capability evaluation: a foreign node could be granted
`process.spawn` or `fs.write` and nothing would object. A `ceiling` item
declares atoms that nodes at or below a trust level may not be granted.

```
ceiling foreign forbids process.spawn, fs.write;
ceiling authenticated forbids process.spawn;
```

- `ceiling LEVEL forbids ATOM {, ATOM};` is a top-level item (also valid
  inside a `namespace`). `LEVEL` is one of `foreign`, `authenticated`,
  `trusted`; an unknown level is ignored with a warning.
- The ceiling binds every node whose declared trust rank is at or below
  `LEVEL`: `ceiling authenticated ...` binds `foreign` and `authenticated`
  nodes. A node with no declared trust is not judged.
- A grant exceeds the ceiling when its canonical atom equals a forbidden
  atom, lies under it (`fs.write.tmp` under `fs.write`) or covers it
  (`may fs` covers a forbidden `fs.write`). Aliases are canonicalised
  (`exec` is `process.spawn`); pack qualifiers are ignored.
- CAP006 (`cap-grant-exceeds-ceiling`, error) fires on the offending `may`
  clause; its message names the ceiling and the file that declares it.
- A `policy NAME { may ...; }` block names a reusable set of grants. A node
  (or another policy) applies it with `use NAME;` (an unknown name is MDL006,
  a cycle is MDL012); its grants then count as the node's own, and
  `grimble status` lists them per node with the policy they came from.
  `policy` and `use` (in a clause position) are keywords.
- `ceiling` and `forbids` are contextual words (an item head and a word
  after it), not rows of the 2.6 table: they remain valid identifiers
  everywhere else.

```
ceiling foreign forbids process.spawn, fs.write;
node a : foreign {
  owns "src/**";
  may process.spawn at "src/**";   // CAP006: exceeds `ceiling foreign forbids process.spawn`
  may fs.read at "src/**";         // fine
}
node b : trusted {
  owns "tools/**";
  may process.spawn at "tools/**"; // fine: trusted is above the ceiling
}
```

## 5. Names and scoping

### 5.1 One namespace per model

All entities of every kind (the eight of section 4 and the seven planning
kinds of section 11), all packs and all namespaces share ONE
flat-with-prefixes namespace per model. A flow and a node cannot share a
name. Capability atoms, lattice elements, rule ids, units and metric
names live in their own registries and never collide with entity names.

### 5.2 Qualified names

The full name of an entity is its declared name prefixed by the
enclosing `namespace` names and the `as` prefix of the `use` that
brought its file in, joined with `.`. `api.handlers` is the entity
`handlers` in `namespace api` or in a file used `as api`; both
spellings denote the same full name and a collision between them is
MDL001.

### 5.3 Resolution of a reference

A `ref` inside an item with enclosing prefix `P1.P2` resolves by looking
up, in order, `P1.P2.R`, `P1.R`, then `R` at the root; the first hit
wins. A leading `::` skips the search and anchors at the root
(`::cli`). A hit whose resolved entity shadows a different entity of the
same name at an outer level is MDL015 Advisory (shadowing is
legal and reported). No hit is MDL006. References are Must edges in the
scope graph (section 9).

### 5.4 Uniqueness

Full names are unique in a model. A second declaration of the same
full name is MDL001 reporting both locations, regardless of which files
or which `use` order produced them; the first in canonical (path,
byte) order is kept so that downstream rules still see one entity. The
`extend` form is the only legal way to add to an existing name. Aliases
and `renamed_from` names occupy the namespace too (an alias equal to
another entity's name is MDL001).

### 5.5 Identity and renames

The identity of an entity (shared/universal-model.md 2.2, docs/design/grimble/binding.md section 14)
is anchored on `(module, full name)`, not on the file path: moving an
entity between files of the same model keeps its identity and moves only
its location. The symref of an entity is
`<path>::<full name>` (for example `design/frob.grmb::cli`); the
logical location used in findings and in `design:` links is
`<kind>/<full name>` (`node/cli`). Content (the facets of section 9) is
not identity.

A rename is a new identity whose Body facet equals a vanished one
(SYS008 shape). To make that deterministic and cheap the author writes
`renamed_from old_name;` in the renamed entity; the ack planner then
migrates lock entries from the old identity to the new one instead of
reporting a rename, and MDL012 Warn fires for every reference that
still uses the old name until it is edited (and, deferred to G12 because it needs lock data, for the clause itself
once no lock entry or reference mentions it, so it gets removed).
`alias` is for names that are meant to stay (a v1 id, a name used by
generated documents).
