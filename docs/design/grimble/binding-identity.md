# Binding: identity, rename and cross-language edges

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor | **Implementation:** implemented

One purpose: how a binding keeps naming the same thing across commits, renames and languages, and what each v1 mechanism became. Normative.

Split from [binding.md](binding.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "binding.md N" names the section below. Other sections: see the [index in binding.md](binding.md#contents).

## 4. The twelve v1 mechanisms

notes/v1/strata.md section 4.1 lists twelve binding mechanisms, B1-B12.
The table maps each to exactly ONE of the four sources (its primary
source; where it also feeds another source, the note says so), gives its
v2 form, its status and what is dropped. Status words: KEPT (same
purpose and form), CHANGED (same purpose, new form or semantics), MOVED
(same purpose, new owner or home), DEFERRED (kept but specified by a later
ticket), DROPPED (no v2 form). The rows record what v1 did; there is no
migration report because `.strata` models are rewritten by hand (D136).

| # | v1 mechanism | What it did | Source | v2 form | Status | What is dropped |
|---|---|---|---|---|---|---|
| B1 | `code "glob"` on node and store | list of fnmatch globs on a node; per FILE; first partition: exactly one owner, else an ambiguity error; none gives FOREIGN | (b) | `owns SEL` rows, role `owns`; real path globs, qualname globs, `kind` and `lang` predicates; the specificity total order; a tie is SYS002; none is FOREIGN, SYS001 | CHANGED | fnmatch semantics (`*` crossing `/`), file-only granularity, "first partition wins", hard error on any overlap (now: the most specific wins), the `store` keyword (a node `kind store`) |
| B2 | `may "atom" [via ..] [of ..]` | capability grant scoped per file, per observation site (symbol `via`), or by `of` first-string-on-the-line argument | (b) | `may ATOM(args) at SEL`: the scope is a selector evaluated by `sel`; rows are queried, not stored in B (1.2); the cell algebra is section 7 | CHANGED | the colon atom form, `of CONSTRAINT`, `via` and `exclusive`; the `of` argument check stays Unresolved until an adapter answers `const_value` (grimble-review M5) |
| B3 | `frob:channel FLOW`, `frob:boundary B`, `frob:secret NODE` | code comment directive: a CHANNEL, BOUNDARY or SECRET edge from the enclosing symbol to a design id; dangling is an error; missing on a boundary is a warning | (a) | `grimble:binds design:flow/F role=producer\|consumer`, `grimble:binds design:boundary/B`, `grimble:channel`, `grimble:boundary` as sugar (2.1 item 4); dangling is SYS003 `dangling-operand` | CHANGED | the `frob:` namespace (frob never reads grimble directives, D28); the blanket "every boundary needs a directive" warning (replaced by SYS009, which is per flow end and only where a selector is empty); `frob:secret` (the clearance of the code that handles a secret is the node's `clearance` and the kernel's label closure; no code-side attestation remains) |
| B4 | frob:doc, frob:ticket, frob:waive, frob:todo comments above a design construct in the .strata file | the .strata file was a frob grammar; each construct a symbol, so frob directives attached to it by regex-located spans | (a) | the F4 `.grmb` adapter: a directive attaches to an entity unit by the position rule of grmb-spec 8.1, a Must row from the directive's own site; frob reads it only through `grimble graph show --json` (docs/design/grimble/grmb-spec.md section 20.2) | MOVED | regex-located spans (the parser has spans), `frob:waive` (now the exception clauses, grmb-spec section 7); a frob without grimble sees `.grmb` as F0 and reports the directive Unresolved |
| B5 | `attr interface=[Sym,...]` | hand-written list of intended public symbol names; SYS108/110 compared it with the real public surface (14 nodes exempt) | (b) | `surface SEL`: a selector, not a name list; the check is SYS014 (reserved, 11.3) | CHANGED | name lists and the hard-coded exempt-node list; a surface is never generated |
| B6 | flows as import permission | `flow A -> B` allowed Python `import` edges from A's files to B's; D-decision: a flow is directed data movement and code edges run with or against it (pulls and pushes), so a flow in either direction between two owners allows the edge, and direction matters for label checks only; FOREIGN endpoints unchecked | (b) | owners come from `owns` rows; the check is a rule over edges between owners (Q28, Q21) and declared flows: SYS013 (reserved, 11.3) in every language that has edges | CHANGED | Python-only `ast` resolution; an edge whose owner is Unknown is Unresolved, never allowed and never denied |
| B7 | marker attrs and a token scan of bound code | `attr timeout;` on a flow or node; a regex such as `\btimeout\s*=` over every file the node owns | (c) | `attr` markers stay (Attr facet); the "does the code honour it" proof is a pack detector rule (reliability pack, G04) that runs over the node's bound identities and yields May evidence with the pack and rule in provenance | MOVED | pooled-file token scanning; the REL2xx-39x families' bespoke Python (moved to pack data, deferred to G04) |
| B8 | `refine X into {...}` and `abstract` | decomposition tree; code binding legal only on leaves; `frob sys plan` frontier | (d) | none: a node that owns nothing is legal (an external system or an unrefined box) and has the residual of an empty clause list, not a binding | DROPPED | the construct (grmb-spec 14.1 item 16); the migration report lists each `refine` and its leaves so the leaves keep their `owns` |
| B9 | vmodel `code_ref "path[:symbol]"` and `runnable "path::Class.method"` | strings attached to a vmodel node; presence checked, resolution left to frob | (b) | `ref SYMREF` and `runnable SEL` rows with roles `ref` and `runnable`; resolved through Q22 and Q35; SYS011 when they resolve to nothing, SYS003 `ambiguous-singleton` when one clause resolves to several. A document `ref` anchor is a heading slug, an explicit `{#ID}` or a table-row id (grmb-spec 4.5.1); a test may carry several `runnable` clauses, each checked alone, or `manual because="..."` (4.5.2); runner ids map to selectors by the table of grmb-spec 4.5.3 | CHANGED | string-only attributes that nothing resolved; the one-runnable limit |
| B10 | `[graph].exclude` in frob.toml | shared exclusion globs for binding, capability scan and the "fully excluded node" skip | (d) | `[grimble] exclude` (materialized, grimble-review M5): excluded files are not in the walk; they are not in I, so they are not FOREIGN and not Unknown, and a selector says nothing about them (grmb-spec 6.4 step 1). It removes identities, which no source can do, hence rank 4 | MOVED | the "fully excluded node" skip (a node whose files are all excluded is just a node whose clause matches no file: MDL005, SYS004 suppressed) |
| B11 | Unity .asmdef generator (T-4512) | generated a root module with one node per asmdef, `code=<dir>/**`, edges from references | (c) | a pack inference rule over the manifest adapter: an asmdef gives an owner for the directory at May, requested by the node's `attr infer` | DEFERRED (G04 for the pack; the manifest adapter of docs/design/grimble/grmb-spec.md section 20.2) | writing a model file from the generator (the model is never auto-written to match code); the synthetic default assembly |
| B12 | `frob sys init` bootstrap | one node per package directory and one flow per observed import direction, once, never `may` | (c) | `grimble init --propose` prints a skeleton from the same pack rules (names of packages and directories); a human edits it; once edited its clauses are rank 2 | DEFERRED (G18 and the adoption design, grimble-review M10) | any automatic write; flows from observed imports are a suggestion only |

Reading of the table. Every B-mechanism that creates a row of B does so
as rank 1 (B3, B4), rank 2 (B1, B2, B5, B6, B9) or rank 3 (B7, B11, B12);
B8 and B10 create no row and are listed under (d) because their v2
equivalent is the absence of one (the unbound node, the excluded file).
notes/review/grimble-review.md M5 proposed the same mapping by the
words "select queries, annotations, Unresolved"; this table is the
refinement: it gives each mechanism one source and names the rule that
now enforces what the mechanism enforced.

## 5. Identity and rename over time

B is recomputed per snapshot, so "carrying B across commits" means
carrying three things: identities, the lock entries keyed by them, and
the decisions a human recorded about them.

### 5.1 What anchors an identity

- Entity: `(module, full name)` (grmb-spec 5.5). Moving an entity between
  files of the same model keeps its identity. `alias` names are permanent
  alternative spellings of the same identity; `renamed_from` names are
  transitional and resolve with MDL012.
- Code unit: `(symref, unit kind)`, where the symref is
  `<locator>::<qualname>` of docs/design/shared/code-model.md section 2. The symref moves when a
  file moves or a symbol is renamed; the digests do not define identity.
  A multi-part unit has one identity whose Body facet is the ordered
  composition of its parts. An anonymous unit's identity is the enclosing
  symref plus the positional index computed on the alpha-normal form
  (shared/universal-model.md 2.6); it is `Unstable` (5.5).

### 5.2 What is carried

| Thing | Carried by | Keyed by |
|---|---|---|
| a recorded digest of a bound identity | `grimble.lock` symbol entry (gob-lock, typed entries, G05) | identity anchor and facet |
| the digests of a flow's two ends | `grimble.lock` flow entry: flow key, role, the end identity, `end_contract` (the Contract facet of the end symbol) and `shape_contract` (the Contract facet of the contract entity's shape) | flow identity and role |
| an entity's own Body digest at ack | `grimble.lock` symbol entry with `kind = entity` | entity identity |
| a rename decision | `grimble.lock` ack_log entry of kind `rename` and the lock's `renamed` chain `old anchor -> new anchor` | old anchor |
| an exception (accept, defer, hotfix) | the clause or the exception record; the target is an entity (logical location) or an identity | entity identity or identity anchor |

The lock never stores B rows. A row at the time of an ack is derivable:
the lock stores the digests the human attested, and the next check
recomputes the rows, so a binding that changed (a selector now matches
other identities) is not drift by itself; the digests of the identities
the ack covers are what SYS006 and SYS007 compare.

### 5.3 What an ack means for B

`grimble ack <target>` is a human attestation over a set of rows, with a
mandatory reason (as `frob ack`). It records, for each acked
`(e, role, i)`, the facet digests of i at that moment. The rules of what
an ack may cover follow from honesty:

1. Only Must rows with Exact facets can be acked. An ack of a May row or of
   an identity whose facets are Unknown (an F0 or F1 language, an
   `opaque-cone`) is refused with the list of rows, because the tool cannot
   see what a human would be attesting. This is why the P0 rules of section 6
   are never Unresolved for an acked entry in the normal case: an entry
   exists only if it was Exact.
2. Acking an entity role covers the identities of its `shape`. A flow binds
   no code of its own, so it has no acked ends (SYS006 is retired);
   `grimble ack --all` leaves a flow's lock entry alone. Ownership of a whole directory
   is not digest-locked by default, because `owns "crates/gob-*/**"`
   legitimately grows (a new crate is a new identity under the glob, not
   drift). Locking a specific symbol of a node is `grimble ack <symref>`.
   `grimble ack --all --reason R` re-attests every lock entry that is still
   Must and Exact and leaves the others alone with a warning.
3. An ack is evidence about the digest, not a permanent claim about the
   binding: if the row later becomes May or Unknown (the adapter lost
   precision), the P0 rules go Unresolved with the fidelity reason; the
   entry is not discarded.
4. A scheme change (digest scheme, or the `.grmb` language major) makes every
   entry stale with the recorded reason (section 14, grmb-spec 3.4),
   which is SYS007 with kind `scheme` and not a re-key.
5. An ack may re-key an entry for a rename (`--rename old=new`) only when
   the old anchor is gone, the new anchor has no entry and its Body equals
   the acked Body; a lock stale under a scheme change refuses a rename until
   it is migrated.

### 5.4 Rename: the heuristic

A rename of an identity i0 is a new identity i1 whose Body facet equals
the Body of i0, where i0 is gone from the snapshot (SYS008 shape,
section 14). To make it cheap and deterministic:

1. Detection scope. Only lock entries are examined (an identity nobody
   acked has no history to carry); `at_revision(rev)` and
   `diff_symbols(old, new)` (Q43) give the Gone and New sets exactly.
2. Candidate set. For each Gone anchor with entries: the New identities
   with the same unit kind and the same language and a Body digest equal to
   the recorded one (`by_digest(Body, d)`, Q42). Sig is deliberately not
   compared: the name is in Sig, and a rename changes it.
3. Trivial bodies. A Body with fewer than `[grimble] rename_min_tokens`
   tokens (default 12; open question 11.2.10) cannot be paired: an empty
   function body or `return None` matches everything. Such an identity is
   reported Gone (SYS007 kind `gone`), not renamed.
4. Status. One candidate: a May pairing with provenance `Inference{rule =
   body-facet-match, unique}`. Several candidates: May for each; SYS008
   lists them and never picks one. Extra evidence (same parent directory,
   same enclosing type, same Doc facet) only orders the display. The pairing is
   May even when unique, because digest equality of Body does not prove
   the same intent (a copied function and a deleted original).
5. Reporting. A Gone anchor with at least one candidate is SYS008 (Advisory,
   with the suggestion to run `grimble ack --rename OLD NEW`) and NOT
   SYS007: one root cause, one finding. A Gone anchor with none is SYS007
   kind `gone`.
6. Moves of whole directories. If at least `[grimble] rename_min_group`
   (default 5) pairings share one old-prefix to new-prefix mapping, they
   are reported as one finding naming the prefix mapping and the count, and
   `grimble ack --rename-prefix OLD/ NEW/` applies them together.
7. What the heuristic does not touch. Entities with `renamed_from` are paired
   deterministically (Must, declared); an entity rename without
   `renamed_from` uses items 1-5 on the entity's Body facet, except that
   an entity pairing is only offered when the entity kind and the full name
   prefix agree.

### 5.5 What an ack of a rename means

`grimble ack --rename OLD NEW`:

1. verifies the pairing is still May-or-better (OLD still absent, NEW
   present, Body equal) and records an ack_log entry of kind `rename` with
   the reason, actor and date;
2. migrates the lock entries of OLD to NEW (re-keyed, digests kept) and
   adds `OLD -> NEW` to the lock's `renamed` chain, so that a check run
   at an older revision or an exception that still names OLD resolves
   through the chain (exceptions follow the chain; a bare symref that does
   not resolve is reported with the chain's suggestion);
3. after the ack the pairing is a recorded decision, and the digests of NEW
   are compared as a normal entry: if NEW's body differs from the acked body,
   that is SYS007, so a rename that also edits the body is detected at
   the next check, never absorbed;
4. never edits code or a model file (the v1 "suggest, never edit" rule); the
   one file it writes is the lock.

For entities the equivalent is the ack planner migrating the entries of the
`renamed_from` name (grmb-spec 5.5); both paths append to the same
ack_log.

UNSTABLE identities. An identity whose anchor is positional (an anonymous
unit; a cell of a notebook with nbformat before 4.5, which has no stable
cell id) is `Unstable`: it has rows in B, it can be reported on, it is
refused as a lock key (lint-requirements.md section 6 item 2, the
notebook example), and the P0 rules do not apply to it (NotApplicable, not
Unresolved: the language declares it cannot have a stable key). The nearest
named container is the key: a lock entry for a cell with no id is a
file-level entry.

## 12. Declared clauses and what they resolve to

Model side declares intent and ceilings; code side carries sparse
attestations; neither side is ever auto-regenerated to match the other
(the v1 "never auto-widen" lesson). Shrink-only automation is allowed
(`grimble shrink` removes grants never observed, with a reason; with `--apply` on a terminal it
first asks why each grant might stay and, given a reason, keeps it and writes an `excuses` clause
after it; a blank answer removes it, and non-terminal runs never prompt).

| Declared | Where | Resolves to |
|---|---|---|
| `owns SELECTOR` | node, store | set of symbols (docs/design/shared/code-model.md section 2 addresses) |
| `may ATOM[(ARGS)] [at SELECTOR] [via SELECTOR]` | node | capability grant with typed arguments scoped to symbols (capabilities.md; `of CONSTRAINT` is the v1 spelling) |
| `exempt ATOM at SELECTOR because` | matrix-build template (pack or `template` entity), never a node | matrix cell `excused`; a use in covered code is CAP004 |
| `surface SELECTOR` | node | intended public symbols |
| `flow` `producer`/`consumer`/`contract` | flow | three symbols, any languages |
| `vmodel ... ref`, `verified_by` | vmodel (and every verifiable entity) | doc anchor or test symbol |
| `grimble:binds SYMREF via="manual"`, `grimble:node N`, `grimble:channel F role=producer`, `grimble:boundary B`, `grimble:effects SET because "..."` | code comments (grimble namespace; frob never reads them) | attestations checked against the model; `grimble:binds` is the highest-precedence binding source (9.1). `grimble:effects` is the one effect-claim verb for units and model nodes (D120, docs/design/shared/code-model.md section 4) |

The drift findings over these clauses are the SYS rules of section 6
(SYS001-SYS013) and the capability findings CAP001, CAP002 and CAP004 of
section 7 (CAP003 is retired, D75). The earlier drift table that stood here
is superseded by section 6; section 11.3 maps the old ids to the new ones.

grimble has its own `ack` verb and `grimble.lock`; it never reads
`frob.lock`, and frob never reads `grimble.lock`.

Capability observation moves from substring needles to typed call-site
detectors (queries over U plus resolved callee), held in the detector
registry of section 7.5 (row schema there). A language without a detector for
an atom reports that cell as `unknown` (or `not-applicable` when the
detector declares the capability impossible there), and the summary
carries one Unresolved per node for the unknown cells (not per cell)
so an unmeasured node never reads as clean.

Cross-language flows: FFI, IPC, and HTTP edges are never inferred from
text. They are declared flows with a contract symbol; the check is
"producer exists, consumer exists, contract fingerprint acknowledged on
both sides". Where a `binds` edge exists (section 15) the call graph
crosses it, so a Python handler calling a Rust kernel through PyO3 is
one resolved edge and an undeclared flow is caught.

## 13. What "binds" is

A model is a set of entities E (nodes, flows, contracts, claims,
V-model links) declared in .grmb files. The code is a U term with
identities I (shared/universal-model.md 2.2). Binding is a relation
B subset of E x I x {Must, May, Unknown}, produced by four ranked
sources: explicit `grimble:binds` directives (Must), model selectors
resolved through gob-walk and the scope graph (Must or May), pack
inference (May) and nothing (Unknown). binding.md (G02) is the
definition: the relation with roles and provenance, the precise
semantics and precedence of the four sources, the merge and conflict
rules, how SCIP and LSP occurrences enter, what each of the twelve v1
mechanisms became, identity and rename over commits, and the rules
SYS001-SYS012 as predicates over B with their polarity and Unresolved
conditions. "Human symref canonical, SCIP derived" stands: the symref
is the human-facing name of an identity and SCIP occurrences are one
more inference source at May (section 3).

## 14. Identity, the lock and drift on partial languages

### 14.1 Identity, rename and the lock

An identity is the stable symref-anchored id of a `unit`; its content
hash is a facet, not the identity. SYS008 (renamed) is detected as a
new identity whose body facet equals a disappeared identity's body
facet; SYS007 (changed) is the same identity with a different facet.
Lock entries (gob-lock) are typed. gob-lock gains `kind = symbol |
flow`, `digest_scheme` and an optional `attr` facet; `frob.lock` uses
`symbol` entries only and `grimble.lock` uses both; the ack planner
moves from frob-ack to gob-lock (ticket G05); `LOCK_VERSION` is bumped
with a reader for version 1 (docs/design/shared/code-model.md section 2 has the lock
mechanics). A `flow` entry is keyed by the flow and carries the role
(producer, consumer, contract) and the `contract` facet digest of its
end, so SYS-CONTRACT-SKEW compares the two ends of one flow over the
language-neutral Contract facet, not over per-language `sig` digests
(a TS producer and a Rust consumer have different sig digests by
construction). The lock file carries a `digest_scheme` version separate
from the file format version; a scheme change makes every entry stale
(DRIFT, re-ack required) and says why, instead of silently rewriting
digests (REATTEST is an exception state of `accept`, not the drift
state). Digests are computed over the canonical facet stream of U
(shared/universal-model.md 7.1; facets Sig, Body, Doc, Attr and Contract), not
over collapsed text.

### 14.2 Drift on partial languages

SYS-CHANGED, SYS-CONTRACT-SKEW and SYS-RENAMED are equality rules
(polarity P0 in shared/universal-model.md 4.2); CAP-STALE is P- (it fires
only when `hi` lacks a use, so `grimble shrink` acts only on Exact
absence). On an F0 or F1 language, or on an identity whose facets touch
`opaque`, the P0 rules report Unresolved with the fidelity reason, never
clean and never changed. A standalone grimble run computes digests
itself through gob-symbols and gob-lock; frob never does it on
grimble's behalf (D28).

## 15. Cross-language binds edges and the call graph

New first-class edge kind `binds(a, b, via)`, resolved in
`grimble-bind`. It is inferred from binding attributes and stubs
(`#[pyfunction]`, `.pyi`, `wasm_bindgen`, ...); the directive is written
only for `manual` bindings or to override an inference:

```
// grimble:binds crates/kernel/src/lib.rs::closure via="manual"
```
Milestone 2 or later (D36).

Semantics: symbol `a` (where the directive sits) is the same logical
interface as symbol `b` across a language boundary. Per-`via` adapters
(`pyo3`, `pybind11`, `ctypes`, `wasm-bindgen`, `jni`, `napi`, `manual`)
extract both sides' `contract` facet (the normalized `Sig`) and compare
arity, names, and the type lattice; mismatch is `BIND001`, missing counterpart `BIND002`.
This replaces v1's `frob bind` regex, FFI001 pyi scanning, and the pyi
docstring pragma. `affects`, drift, and test-evidence reach traverse
`binds` edges, so a Python test bound to a Rust symbol through PyO3 is
a reached (Must) edge rather than an Unknown one when the call graph crosses a binds edge.
frob traverses `binds` edges only through the edge list in `grimble
--json` and reports Unresolved when grimble is absent.

Call graph: one resolver, import-verified by default. One edge-status
vocabulary across the design set: `Must | May | Unknown`
(shared/universal-model.md 2.2). The landed gob-symbols variants map as
`Resolved` to Must, `Ambiguous` to May (the candidates), `Unresolved`
to Unknown; the earlier `Certain | ImportVerified | NameOnly`
confidences map to Must, Must and May. Public callees are real edges
(v1 omitted them, which caused the COV006 false positives). Bounded BFS
for closure and affects as in v1. A selection built from this graph
(`check --ticket`, `frob test run`) is a lower bound whenever an Unknown
edge leaves a touched symbol: the run reports one Unresolved
("selection incomplete: N unresolved call sites") and widens to the
file's crate (docs/design/shared/rules.md section 4, shared/build-test-ci.md).
