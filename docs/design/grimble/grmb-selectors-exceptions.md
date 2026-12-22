# The .grmb language: selectors, exceptions and directives

> **Status:** draft | **Owner:** grimble | **Decisions:** D6, D58, D65, D70-D74, D77, D124-D133, D139-D207 | **Audience:** rule author | **Implementation:** implemented

One purpose: how a model names code (selectors and their specificity), how a finding is excepted, and how directives bind to entities. Normative.

Split from [grmb-spec.md](grmb-spec.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "grmb-spec.md N" names the section below. Other sections: see the [index in grmb-spec.md](grmb-spec.md#contents).

## 6. Selector expressions

A selector denotes a set of code identities. One grammar serves `owns`,
`surface`, `may ... at`, `producer`, `consumer`, `shape`, `verified_by`,
the planning realizations and the CLI (a planned `grimble select EXPR` verb, not built). The grammar and the
evaluation are owned by gob-walk (ticket G07); grimble-model slices the
selector text from the token stream and calls `Selector::parse`, so
spans map back into the .grmb file.

### 6.1 Grammar

```
selector = disj ;
disj     = conj { "|" conj } ;
conj     = unary { "&" unary } ;
unary    = "!" unary | primary ;
primary  = glob | predicate | "(" selector ")" ;
glob     = string ;                                    (* see 6.2 *)
predicate= "lang" "(" ident ")"
         | "kind" "(" ident { "," ident } ")"
         | "attr" "(" ident [ cmp value ] ")" ;
cmp      = "=" | "!=" | "~" | "<=" ;
value    = string | number | quantity | ident ;
```

Precedence: `!` binds tightest, then `&`, then `|`; parentheses group.
`a & !b` is the set difference. A bare `!a` denotes the complement within
the walked files and is legal (rarely useful; it has the bottom
specificity of 6.4).

### 6.2 Glob strings

A glob string is `PATH [ "::" QUALNAME ]`.

- PATH is a repository-relative POSIX glob over files known to gob-walk.
  `*` matches within one path segment, `**` as a whole segment matches
  zero or more segments, `?` one character, `[abc]` and `[a-z]` a class,
  `{a,b}` alternation. A PATH ending in `/` means that directory
  recursively (`crates/frob/` is `crates/frob/**`). No leading `/` and no
  `..` (MDL009).
- QUALNAME is a dotted pattern over the unit qualnames of
  docs/design/shared/code-model.md section 2: `.` separates segments, `*` matches one
  segment, `**` any depth, `[...]` is the opaque bracket of a symref
  segment (`Type[Trait].method`). Literal text matches literally.
- For a `verified_by` the QUALNAME is the test unit's, and runner ids
  (pytest node ids, cargo test paths, vitest titles) are mapped to it by
  the table of 4.5.3; a bracketed segment `[..]` carries a title that is
  not a name.
- A PATH with no wildcard and no `::` names a FILE (and everything it
  contains); with `::` it names units. The empty PATH is MDL009.

### 6.3 Predicates

| Predicate | True for a unit when | Decided from |
|---|---|---|
| `lang(L)` | the unit's language tag is L (`rust`, `python`, `grmb`, `markdown`, ...) | the adapter's language tag, Exact |
| `kind(k1, k2)` | the unit kind is one of the list (`function`, `method`, `type`, `class`, `const`, `module`, `field`, `variant`, `macro`, plus adapter kinds) | the term, Exact |
| `attr(name)` | the unit carries an attribute `name` | `attr` nodes, Exact at F4, Unknown below F4 |
| `attr(name = v)`, `!=`, `~` (glob match on the string value), `<=` (quantity comparison) | the attribute's payload compares as stated; the visibility attribute is `vis` with values `pub`, `crate`, `private` | `attr` payload; Unknown when the adapter does not provide the attribute |

### 6.4 Semantics over gob-walk and the scope graph

`sel(S)` is a function from a selector and a snapshot (the gob-walk file
set and the U terms of those files) to an `Answer<Set<Identity>>` with a
status per identity, in the answer lattice of shared/universal-model.md 4.1.

1. File step. The files matching PATH are `Exact` (gob-walk is exact).
   Files that match but could not be read, or exceed the size cap, are
   recorded as UNSEEN files: they contribute nothing to `lo` and a hidden
   unit to `hi`. Files excluded by `[check] exclude` are not in the walk
   and are not Unknown: the selector says nothing about them.
2. Unit step. Without `::`, the identities are all units contained in
   each matched file (the file's module unit included). With `::`, they
   are the units whose qualname matches QUALNAME.
3. Status of one identity u in file f. It is MUST when the match depends
   only on Must facts: PATH membership, a Must containment chain from the
   file to u, and predicates that evaluated Yes. It is MAY when any step
   goes through a May edge, an unexpanded `phase`, a region the adapter
   marked as possibly defining units, or a predicate that evaluated
   Unknown (an attribute the adapter does not provide). In the U sense,
   `lo` holds the MUST identities and `hi` holds MUST and MAY ones.
4. The unseen remainder. If a matched file contains an `opaque`, an
   unexpanded `phase` or a `hole` (parse error), then `hi` additionally
   contains one UNKNOWN placeholder for that file: the selector may match
   units the term cannot show. A file at F0 contributes only its
   file-level unit (Must) and, if `::` is present, an Unknown
   placeholder.
5. Literal paths. A selector that is a single glob with no wildcard in
   PATH and no wildcard in QUALNAME is a LITERAL selector. It resolves
   through the symref resolution order of docs/design/shared/code-model.md section 2
   (exact, unique qualname, unique suffix); a unique resolution is Must,
   candidates are May, and no resolution in a file with no unseen
   remainder is `Exact(empty)`.
6. Boolean combinators use Kleene logic on membership (Yes, No, Unknown):
   `&` is the three-valued meet, `|` the join, `!` the complement
   (`Unknown` stays `Unknown`). `lo(!e)` is the walked universe minus
   `hi(e)` and `hi(!e)` the universe minus `lo(e)`, and an unseen
   placeholder is never in `lo`.

Reading of docs/design/grimble/binding.md section 13 ("Must for literal paths, May for globs
that match units with Unknown edges"): a glob is Must exactly where a
literal path would be, and degrades to May only along an Unknown or May
fact; the rule above is the same statement made total.

Polarity consequences (the framework applies shared/universal-model.md 4.2; this
is the instance): `selector matches nothing` (SYS004) is P-: it fires
only when `hi` is empty, so a selector over a file with an `opaque`
region or a macro is never reported as matching nothing; ownership
claims in SYS002 and SYS003 use the P+ reading of 6.5.

### 6.5 Specificity and owner(path)

`owner : Identity -> Answer<Option<Node>>` assigns each identity to at
most one node.

SPECIFICITY of a matching selector against an identity is a vector,
compared lexicographically, larger is more specific:

| Position | Component |
|---|---|
| 1 | LEVEL: 3 if the selector's matching glob has `::` (symbol), 2 if PATH has no wildcard (file), 1 otherwise (directory pattern) |
| 2 | number of literal (wildcard-free) PATH segments |
| 3 | minus the number of `**` segments |
| 4 | minus the number of segments containing `*`, `?`, `[` or `{` |
| 5 | number of literal QUALNAME segments |
| 6 | number of predicates and negations that restrict the match (`lang`, `kind`, `attr` count one each; `!` counts zero) |

For a compound selector: a `|` takes the maximum over the branches that
match the identity; an `&` takes the maximum of the component vectors and
adds the predicate counts; `!` alone has the bottom vector (a negation is
never more specific than a glob). Example from the review (M12):
`src/**` is `(1, 1, -1, 0, 0, 0)` and `src/*/mod.rs` is
`(1, 2, 0, -1, 0, 0)`, so `src/x/mod.rs` belongs to the second; the
order is total on selectors, so the winner never depends on a tool.

Then, for identity u:

1. If a `grimble:binds` directive binds u to an entity (8.2) and one of that
   entity's own `owns` selectors reaches u, that is the owner, status Must,
   and nothing below is consulted (10.3). A directive naming a node whose
   selectors do not reach u is ignored: SYS003 fires as an Error and the
   selector owner stands, so a code comment can never enrol code into a
   node's grants.
2. Else let C be the nodes with an `owns` selector that matches u, with
   specificity and status. The owner is the node whose maximal
   specificity is highest. If two nodes tie at the highest specificity
   the answer is Unknown with both in `hi` and SYS002 fires (a tie is
   never broken arbitrarily). If the winner's status is Must the answer
   is `Exact(Some(node))`; if any candidate with at least equal
   specificity has status May, the answer is `Bounds{lo: Must candidates
   at the top, hi: all at the top}`.
3. Else, pack inference (10.3, rank 3) may suggest an owner at status May.
4. Else `Exact(None)`, which is FOREIGN, if the identity has no unseen
   remainder; otherwise Unknown (the identity might be claimed through
   hidden units).

`owner(path)` on a file path is `owner` of that file's module unit.

## 7. Exceptions inside the model

The four exception kinds of shared/rules.md replace v1's `waive`. In a
.grmb file three of them are CLAUSES (attributes) and the fourth is
synthesized.

### 7.1 The exception kinds

```
node cli : trusted {
  accept CAP001 for process.spawn owner=lognd until=2027-01-31 because="docs/decisions/2026-10-02-bootstrap-path.md";
  defer SYS005 ticket="01J9QKX3M8Z4T7N2V5B6C0D1E2" because="producer lands next cycle" until=2026-12-01;
  hotfix SYS002 ticket="01J9QMA7R2K5W8Y1H3F6G9P4S0" because="split the tie before release";
}
accept SYS004 on cli owner=lognd until=2027-01-31 because="one-way import by design";   // top-level form
```

| Kind | Clause | Required attrs | Optional | Notes |
|---|---|---|---|---|
| accept | `accept RULE [atom="ATOM"] [at="SEL"] [on REF] owner=ID (until=DATE or ticket="ULID" or both) because="..."` | `owner`, `because` (non-blank) and one exit, `until` or `ticket` (both: the earlier wins; with only `ticket=` the accept is live while that ticket is open in the ledger, else CAP007 and the finding returns) | `atom`, `at`, `reason`, and the other exit | one shape (7.2): who owns the deviation, when it ends, why; a capability rule (CAP001, CAP002) also needs `atom=`; REATTEST compares the entity's Body digest with the attested one (docs/design/shared/rules.md section 10.1) |
| defer | `defer RULE [on REF] ticket="ULID" because="..."` | `ticket`, `because` | `until=DATE` | the `ticket` value is an opaque non-empty string to grimble, which checks nothing else (frob checks that it is a full ULID; an abbreviation is frob's DSL002, D178); standalone grimble reports UnresolvedExit |
| hotfix | `hotfix RULE [on REF] ticket="ULID" because="..."` | `ticket`, `because` | | grimble itself sets no expiry from `[exceptions] hotfix_days` (the frob EXC rules, shared/rules.md, apply it); a hotfix of CAP001 or CAP002 carries `atom=`, `owner=` and `until=` like an accept and obeys the same horizon |
| baseline | none | | | never written in a .grmb file: pools live in `<product>-ratchet.lock.json` (docs/design/shared/rules.md section 10.2). `grimble graph show` synthesizes an `attr(baseline)` node on each entity that a pool key names, for display and for suppressed-finding accounting only; a hand-written `baseline` is MDL000 |

THE DEBT KEY SET (D160). Every construct that records owned, expiring
debt uses one set of attribute keys with one type each: `because="..."`
(a non-empty string), `until=DATE`, `ticket="..."` (an opaque string,
never a ref) and `owner=IDENT`. The forms differ only in which keys they
require:

| Form | Required | Optional | Where |
|---|---|---|---|
| `accept` | `because`, `owner`, `until` | `atom`, `at` | above |
| `defer` | `ticket`, `because` | `until` | above |
| `hotfix` | `ticket`, `because` | | above |
| `assumed` | `because`, `until`, `owner` | `ticket` | claim (4.4) |
| `sorry` | none | `because`, `until`, `ticket`, `owner` | planning holes (15.3) |

A key outside the set, or a required key missing, is MDL013 (MDL008 for
`assumed`). `because = "..."` with blanks parses; `grimble fmt` prints
`because="..."` (D161).

- Position. Inside an entity body the target is that entity and `on` is
  omitted (writing it is MDL013). At top level `on REF` is required and
  names an entity (MDL006 if it resolves to nothing). A target is always
  an entity of this model: an exception that parks a rule at a code
  symbol is a `grimble:` directive in the code or a `[[grimble.exception]]`
  record in `exceptions.toml`, not a .grmb clause.
- One spelling per file kind. The directive spelling
  `grimble:accept RULE because="..."` is for code files; written in a
  .grmb comment it is MDL013 (use the clause). There is no
  `because "..."` (bare string) form: every attribute is `key=value`,
  matching the `because=` spelling of the shared directive parser (v1's
  bare `because "..."` is gone).
- Reasons are judged by EXC rules (reason quality, budgets, STALE,
  EXPIRED; docs/design/shared/rules.md section 10.6), not by MDL rules; MDL013 only
  checks structure (kind and attribute combination, position, known
  rule id, `ticket` and `until` shape).
- An accept parks an Unresolved finding only with `reason=CODE` (one of
  `unresolved-edge`, `unresolved-argument`, `may-only-owner`, `no-detector`,
  `unknown-dep`, `unseen-remainder`) and a site (`at=`); otherwise it parks
  nothing and is EXC016, checked at evaluation, not at parse. The list and
  the verdict are the one definition `gob_rules::Vouch`, shared with frob.
- Matching: an exception on entity E suppresses findings of RULE whose
  logical location is `E` or lies inside E's clauses (for example
  `node/cli` and `node/cli/owns`). Rule id equality is exact.

### 7.2 The one accept shape (audit 16 F3, ticket ~39CKVKD)

```
accept RULE [atom="ATOM"] [at="SEL"] [reason=CODE] [on REF] owner=ID until=DATE because="...";
```

- `reason=CODE` names the kind of unknown a capability accept vouches for
  (see 7.1 for the codes); it takes effect only with `at=`, and the same
  key is written on a code directive, `frob:accept RULE reason=CODE
  because="..."`, bound to a symbol. An unknown code is MDL013.
- `because` must be non-blank. A blank or whitespace string is MDL013.
- `until` is required and capped: at most `[grimble] accept_max_days` days
  from today (default 90, hard ceiling 3650: a larger setting is clamped). A later date is MDL013 and the message names
  the cap. Renew an accept by a reviewed edit when it lapses.
- `owner` is required: a free identifier (`lognd`, `team-sec`; letters,
  digits, `.`, `_`, `-`) or an email address (`a@example.com`). Grimble
  records it and shows it in `grimble exceptions list`; it never
  resolves it against a directory, so the repo decides what an owner is.
- An accept that suppresses nothing is an error: CAP009 for an accept
  of CAP001 or CAP002 (also a `defer` or `hotfix` of them, which carry
  the same `owner=` and horizon) that matched no use or grant, and for an
  accept of another rule that parked no finding; MDL013 is not used for
  it (the finding set decides, not the syntax). A key written twice in
  one clause is MDL013. An accept past its `until=` date, or whose `ticket=` is closed, dropped, missing or
  unreadable in the ledger, is CAP007 and the finding it excused is live again.
  An accept with neither `until=` nor `ticket=` is MDL013 (a permanent acceptance).
- Guard rules cannot be excepted by any exception kind: CAP005, CAP006,
  CAP007, MDL008, MDL013, MDL016 and SYS003. They police the policy
  itself, so excepting them would void it. MDL013 names the fix
  (for CAP006, "remove the grant or raise the node's trust level").
- No older spelling is accepted: an accept without `owner=`, or without
  both `until=` and `ticket=`, is MDL013, with the missing key named.
- A capability exception (CAP001, CAP002) written inside a `policy` body is
  MDL013: a policy lends only its `may` grants to the nodes that `use` it, so
  an exception there would apply to no node. Write it in the node.
- `until=` on a `may` grant is a date, not bounded by `accept_max_days`: a
  grant with no `until=` never expires, so a horizon on dated grants would
  protect nothing. A lapsed one is CAP007.

### 7.3 Policy weakened outside the model (audit 16 F5, ticket ~D2HPPJ0)

The model is the one source of authority. These config settings can still
make a run judge less than the model says, and every `grimble check` that
has one of them says so once: a header line in text output
(`policy is weakened outside the model by config (N): ...`) and a
`weakened_by_config` array of sentences in the JSON document (absent when
nothing is weakened):

- a `[packs.severity]` demotion of a CAP rule below `error`;
- a `[check] exclude` pattern that hides files some node `owns`;
- a profile selected by `[grimble] profile` or `GRIMBLE_PROFILE`;
- any other rule switched off with `[rules.ID] severity = "off"`;
- an `[grimble] accept_max_days` above the default 90.

The header is printed in text output whether the gate passes or fails.

Further, `[rules.ID] severity = "off"` is a config error for every `CAP*`
rule and every guard rule (7.2): none can be lowered below Error by config. The `test` profile applies only
to the code of a node the model declares `kind test`; the name of a file
(`test_x.py`, a `tests/` directory) never selects it.

### 7.4 Legacy ticket aliases and design-first suppression (ticket ~GB502FM)

LEGACY `ticket=` VALUES. `defer RULE ticket=T-0042 ...` in a repo migrated
from v1 is valid. `ticket=` stays an opaque non-empty string to grimble
(grimble never reads tickets), so a v1 id such
as `T-0042` raises no MDL013: MDL013 fires only on an empty or missing
`ticket`, never on its spelling. Who resolves the alias: frob alone, through
the aliases the v1 import recorded in the ledger (the same resolution as
`frob:todo T-####` and `frob:ticket T-####`, ticket ~KP5659Y). grimble never
resolves, rewrites or validates the value. When the alias is unknown to the
ledger the finding is frob's DSL002 (unresolvable ticket reference); the
defer then does not count as a live exit, so the parked finding is reported
again rather than silently suppressed. Standalone grimble, with no ledger,
keeps reporting UnresolvedExit as above.

DESIGN-FIRST WITHOUT A TICKET. A selector for code not yet written is MDL005
(Warn). The way to park it needs no ULID and no ticket: an EXPIRING ACCEPT,
`accept MDL005 on REF because="code lands with the parser work" until=2026-12-01;`.
`accept` requires `until=DATE` (7.2): past the date it is EXC EXPIRED and the
MDL005 finding is live again, so the planned marker cannot rot. `defer` is not
used for this case because it requires a ticket.

In U each exception clause is an `attr(name=accept|defer|hotfix)` on the
entity unit (section 9), so it is in the Attr facet and does not change
the Body digest: adding an accept never makes its own entity "changed".

## 8. Directives inside .grmb

### 8.1 Where a directive binds

Directives are parsed from comments by the shared parser (2.3) and bind
to ITEMS: an entity, a namespace, a `use`, a clause or the file.

1. A directive comment binds to the first item whose first token follows
   it, skipping other comments (a blank line does not detach it).
2. A comment that follows an item on the same line (after its `;` or its
   opening `{`) binds to that item.
3. A comment immediately before a closing `}` with no following item
   binds to the enclosing entity.
4. A comment before the `grimble = "2";` header or with no item after it
   binds to the file's module unit.

This is the same rule as for code units (docs/design/shared/code-model.md section 4),
applied to the U term of section 9, so the directive's target is a `unit`
or an `attr` node and every downstream query (`attachments`,
`directives_for`) works unchanged.

### 8.2 Verbs accepted

| Verb | Binds to | Effect inside a .grmb file |
|---|---|---|
| `frob:doc PATH#anchor` | entity or file | the design doc for this entity; DRIFT is evaluated between the doc's digest and the entity's Body and Doc facets through `grimble graph show --json` (docs/design/grimble/grmb-spec.md section 20.2) |
| `frob:ticket ULID` | entity or clause | the work item that changed this hunk; REF check by frob from the JSON |
| `frob:todo ULID` | entity or clause | deferred work marker |
| `frob:invariant`, `frob:decision`, `frob:deprecated`, `frob:until` | entity or clause | as in docs/design/shared/code-model.md section 4, bound to a unit |
| `grimble:binds SYMREF [via="manual"]` | entity (node, flow end, contract, claim, vmodel) | explicit binding, source rank 1 of 10.3: the entity is bound to the identity SYMREF at Must. For a node it is honoured only for units the node's own `owns` selectors already reach (otherwise SYS003 and the selector owner stands); on a flow it is accepted before a `producer`, `consumer` or `contract` clause to bind that end |
| `frob:tests SYMREF` | any entity that accepts `verified_by` | reverse evidence binding: the target entity's evidence includes this test (normally written in test code, 8.3) |
| claim verbs `grimble:effects`, `grimble:core`, `grimble:shell`, `grimble:calls` (D120; the dropped spellings are DSL003 findings, not claims) | entity | parsed and bound (a `unit` is a legal target); the NEAT rules answer NotApplicable on `grmb` units (no effects), so they never produce findings here; reserved so a future claim about a model entity has a place (19, question 9) |
| `grimble:accept`, `grimble:defer`, `grimble:hotfix` | none | MDL013: use the clause (section 7) |
| `grimble:node`, `grimble:channel`, `grimble:boundary` | none | these are code-side attestations naming an entity; written in a .grmb file they are MDL013 |

A `frob:` directive evaluated by frob needs `grimble graph show --json`; a
frob without grimble reports it Unresolved (docs/design/grimble/grmb-spec.md section 20.2). The
directive grammar, the verb registry and the typed validators are the
shared ones of docs/design/shared/code-model.md section 4; this file adds no verb.

### 8.3 The one evidence relation

`Evidence(e, u)` relates an entity e to a test unit or document unit u.
It has ONE clause spelling on the model side and one on the code side
(D150; SysML v2 has one `verify` keyword per relation, E24, and StrictDoc
one link plus a code-side marker, E30):

- `verified_by SEL [for STEP.VARIANT];` in the body of e, on every entity
  kind that can be verified (4); with `for`, the evidence covers only the
  arms that match that pair (13.2) or the waypoint it sits on (14.2);
- `verified_by manual because="REASON";` for a check a person performs
  (4.5.2);
- `frob:tests <symref of e>` written on the test (8.2).

The relation is the union of both sides, each row with its status from
6.4 (a literal is Must, a glob as in 6.4). The level of the evidence is
derived from e (the paired test level of e's level, 4.5 and 13.3); it is
never written.

One ladder decides what a clause that resolves to nothing is (D171):

| State of a `verified_by SEL` clause | Verdict |
|---|---|
| PATH matches no file in the walk (the test is not written yet) | `planned`: no Error; it counts as no evidence, so the entity keeps its PLAN005 obligation; MDL005 is not reported for `verified_by` (the clause exists to name future code) |
| PATH matches a file, but no test unit | SYS011 (Error): a wrong id |
| selects test units | evidence (`covered` once the entity is bound, 12.8) |

Deprecated major-2 spellings that produce the same rows,
each reported MDL012 (Warn) with the replacement: `evidence tests SEL;`
and `evidence ref "S";` on a claim, and the test vmodel of 4.5. A claim
above L1 with an empty Evidence set that is not `assumed` is UNPROVABLE
(kernel, G03); a `frob:tests` that names no entity is MDL006 reported from
the .grmb side by `grimble graph show`.
