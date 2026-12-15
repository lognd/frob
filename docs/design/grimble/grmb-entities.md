# The .grmb language: entities

> **Status:** draft | **Owner:** grimble | **Decisions:** D6, D58, D65, D70-D74, D77, D124-D133, D139-D207 | **Audience:** rule author | **Implementation:** implemented

One purpose: the architecture entities of the language and their clauses. Normative.

Split from [grmb-spec.md](grmb-spec.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "grmb-spec.md N" names the section below. Other sections: see the [index in grmb-spec.md](grmb-spec.md#contents).

## 4. Entities

An ENTITY is a named, declared thing; it is a `unit` in U. There are
eight kinds: `node`, `flow`, `contract`, `claim`, `vmodel`, `boundary`,
`pack` and `template` (`boundary` is kept by D6, `template` added by
D75). The planning layer adds seven kinds (`system`, `actor`, `goal`,
`step`, `scenario`, `impl`, `page`; section 11) in the same namespace.
Every statement inside an
entity body is a CLAUSE; a clause is an `attr` in U. A clause key may be
repeated only where the table says "list".

Common clauses, valid on every entity:

| Clause | Syntax | Meaning |
|---|---|---|
| `alias` | `alias old_name;` | an additional permanent name (list); resolves like the real name, no warning |
| `renamed_from` | `renamed_from old_name;` | transitional name after a rename (list); resolves with MDL012 Warn, and lets the ack planner carry lock entries to the new identity (5.5) |
| `attr` | `attr KEY [= VALUE];` | typed user attribute (list by distinct KEY); VALUE is a string, number, quantity, date, ident or a bracketed list of those |
| `verified_by` | `verified_by SEL [for STEP.VARIANT];` or `verified_by manual because="...";` | the one evidence clause (list; 8.3, D150); not accepted on `actor`, `step`, `boundary`, `pack` and `template` (MDL000); on a `system` it is a bridged spelling, ignored with MDL012 (11.1) |
| exception clauses | section 7 | `accept`, `defer`, `hotfix` (list) |
| doc | `/// text` before the item | the human label and description; the Doc facet (2.3, D159). An item has one Doc facet: when `/// text` and the bridged `title "t";` (MDL012) are both written, the `///` text is the facet and the `title` folds to nothing |

### 4.1 node

```
node cli : trusted {
  kind component;
  clearance Internal;
  owns "crates/frob/**";
  owns "crates/frob-check/src/lib.rs::run";
  may fs.read at "crates/frob/**";
  may net.connect("api.github.com") at "crates/frob-gh/src/lib.rs::GhClient.*";
  surface kind(function) & attr(vis = "pub") & "crates/frob/**";
  attr timeout = 30 s;
}
```

| Field | Clause | Type | Required | Meaning |
|---|---|---|---|---|
| name | `node NAME` | name | yes | entity name (section 5) |
| trust | `: LEVEL` | element of the trust lattice | yes (no security defaults) | `foreign` < `authenticated` < `trusted`; extra elements only from a pack, never from a model file |
| kind | `kind IDENT;` | node kind | no, default `component` | core kinds `component store queue cache gateway external test` (`test` marks a node whose code is judged under the `test` profile, section 7.3; `external` is only for a node that owns nothing; with an `owns` clause it is an MDL008 error; a `test` node may own only test paths: an `owns` path with no `test`, `spec`, `fixture`, `e2e` or `mock` in it is an MDL008 error); a pack may add kinds (the v1 keywords cdn, balancer, queue, cache, secret, resource become kinds with typed attrs) |
| clearance | `clearance LABEL;` | element of the label lattice | yes, no default (MDL008) | maximum data label that may rest here; labels `Public` < `Internal` < `Pii` < `Secret` |
| owns | `owns SELECTOR;` | selector (section 6) | list, none allowed (a node that owns nothing is legal: an external system) | the set of code identities this node owns |
| may | `may ATOM [ "(" ARGS ")" ] [ at SELECTOR ] [ via SELECTOR ] [ because="WHY" ] [ ticket="ID" ];` (full v3 grammar in capabilities.md section 2) | grant | list | capability grant. ARGS is a typed argument list whose slots are defined per atom (host glob, port, scheme, path glob and operation set, binary, env name, ...; capabilities.md section 3); under `grimble = "3"` a call-site argument that cannot be extracted is Unresolved, never a pass (v3 section 4), and under `"2"` a bare string argument is parsed but not enforced. The grant applies at SELECTOR, enforced per symbol (`FILE::SYMBOL` is not collapsed to its file), default the node's whole `owns` set; `via SELECTOR` limits it to uses through a sanctioned provider, `until=DATE` bounds it in time (an expired grant covers nothing and is CAP007, an error naming the date) and `profile=test|prod|NAME` (or `profile=[a,b]`) scopes it to a build profile: a use is judged under `test` only when the node that owns its code is declared `kind test` in the model (a file name such as `test_x.py` or a `tests/` directory never selects it), otherwise `prod`; the `GRIMBLE_PROFILE` environment variable and the `[grimble] profile` config key name a profile for every use, and either is reported as weakening (section 7.3), and a grant with profiles covers only uses in one of them; `owner=` is still planned (v3 sections 10, 11). Each observed use is judged on its own; one covered use never masks an uncovered use of the same atom This replaces v1's `of CONSTRAINT` and the colon form `net.connect:host`. A grant states why it exists with `because=` or `ticket=` (a non-blank string); a grant with neither is MDL008 at Error severity, so adopters can ratchet it. `grimble status` reports grant count and breadth (see the grant ratchet below) |
| surface | `surface SELECTOR;` | selector | list (union) | the intended public API; SYS014 (reserved by binding.md 11.3) compares it with observed public symbols |
| attrs | `attr` | typed value | list | markers and magnitudes (`attr timeout = 30 s;`, `attr idempotency_key;`) |

**Grant ratchet.** `grimble status` reports, per node, the number of `may` grants
and their breadth (distinct files the grants' selectors match; a grant without
`at` covers the node's `owns` files), and the delta against the model as of the
newest first-parent commit that changed `grimble.lock`. Both sides are measured
over the same current walk, so a delta is a grant that changed, not a repo that
grew. Grants are matched by node and canonical grant identity: atom, canonical typed arguments, `at`/`via` selectors and profile set (v3 section 7). A grant that matches
a file its baseline did not is `widened` and listed by name; one that only loses
files is `narrowed`; new and deleted grants are `added` and `removed`. Without a
committed lock there is no baseline: counts only, `baseline` is null and there is
no delta. Grants that state no reason are listed as well.

**Trust zones and ungated nodes.** `grimble status` also lists each node that grants EVERY
registered leaf atom (a parent atom such as `fs` covers its children) at one broad `at` glob, one
without string arguments, whose text has `**` and no `::`, as a declared trust zone with the
files it covers; `trust_zone_files` counts the union, so overlapping zones count a file once.
Nodes that are not `kind external` (owning nothing) and have no `owns` clause with a parsed selector are listed
as ungated (`ungated_nodes`), next to `gated_nodes` and `external_nodes` counts: no capability
rule (CAP001, CAP002) judges them. Pack-declared atoms are not in the every-atom universe.

A node without a `trust` is MDL008. A node carries NO exempt clause:
capabilities are denied by default (binding.md 7.2), so a node never
needs to say "not this atom"; a not-granted atom is simply denied, and
observed use of it is CAP001. Below `trusted` CAP001 is stricter: an ungranted
`env.read` of a secret-class name (the `SECRET_NAME_FRAGMENTS` list of `gob-log`: TOKEN, SECRET,
KEY, PASSWORD, PASSWD, CREDENTIAL) or of the whole environment is an Error whatever the atom row or
`[packs.severity]` says, and any unresolved capability use or cross-node edge (SYS013) in such a
node is a required Unresolved, so the default gate exits non-zero. `trusted` nodes are unchanged. A node-level `excuses ...` clause (the
D5-era spelling) is MDL018 (4.8). Capability atoms are resolved against
the one registry (docs/design/grimble/binding.md section 7); an atom that is in no registry
and no enabled pack is MDL016.

### 4.2 flow

```
flow f_walk : gob -> frob {
  label Internal;
  rate 100 req/s;
  producer "crates/gob-walk/src/lib.rs::walk";
  consumer "crates/frob-check/src/snapshot.rs";
  contract walk_result;
}
```

| Field | Clause | Type | Required | Meaning |
|---|---|---|---|---|
| name | `flow NAME` | name | yes | |
| from, to | `: A -> B` | refs to nodes | yes | directed data movement; `A -> B` where both resolve to `node` entities (MDL006 otherwise) |
| label | `label LABEL;` | label | yes | data label carried (no default: v1's default `Public` was a security default) |
| rate, age, size | `rate Q;` `age Q;` `size Q;` | quantity of the matching dimension | no | demand, staleness bound, payload size |
| fanout | `fanout N;` | number | no | |
| growth | `growth Q;` | rate of ratio per time (`15 %/d`) | no | growth of the flow's rate over time; see open question 8 of 19 |
| transport | `transport ATOM, ATOM;` | list of atoms | no | the atoms `in_process`, `http`, `ipc`, `ffi`, `file` (`in-process` is not lexable as an atom, 2.2); pack-extensible |
| condition | `condition on_ok;` or `condition on_err;` | ident | no | v1 `on Ok/Err` |
| producer | `producer SELECTOR;` | selector | no (SYS004 or SYS009 report absence of symbols, binding.md 6.4 and 6.9) | the code unit(s) that emit; may be any language |
| consumer | `consumer SELECTOR;` | selector | no | the code unit(s) that read |
| contract | `contract NAME;` | ref to a `contract` entity | no | the agreed data shape (4.3) |

Flows may form cycles (request and response, retry loops, feedback);
cyclic flows are legal and the kernel's longest-path age uses SCC
condensation (docs/design/grimble/grmb-spec.md section 20.1). v1's `utility` (non-transitive
hub edge) is `attr utility;` and its meaning is the kernel's.

### 4.3 contract

```
contract walk_result {
  shape "crates/gob-walk/src/lib.rs::WalkResult";
  versioning scheme=semver current="0.1.0" compat=backward;
}
```

| Field | Clause | Type | Required | Meaning |
|---|---|---|---|---|
| name | `contract NAME` | name | yes | |
| shape | `shape SELECTOR;` | selector | yes | the language-neutral shape: ONE unit whose Contract facet (shared/universal-model.md 7.1) is the shape. A selector that does not resolve to exactly one identity is SYS003 kind `ambiguous-singleton` (binding.md 2.5 item 4, G02); here only the grammar is fixed |
| versioning | `versioning scheme=S current="V" compat=C;` | attrs | no | `scheme` one of `semver`, `date`, `integer`, `none`; `current` a string in that scheme; `compat` one of `backward`, `forward`, `full`, `none`. Informational for SYS006: skew is detected from digests, versioning says what skew is allowed to be |

Contracts exist as entities (not as an inline selector in the flow)
because a contract is shared by flows, versioned, and is the subject of
the typed lock entries of docs/design/grimble/binding.md section 14: the flow lock entry
records the `contract` facet digest of each end against this entity.

### 4.4 claim

```
claim no_frob_to_grimble {
  noflow frob -> grimble;
  proof L2;
  verified_by "crates/frob/tests/wiring.rs";
}
```

| Field | Clause | Type | Required | Meaning |
|---|---|---|---|---|
| name | `claim NAME` | name | yes | |
| what | `noflow A -> B;` or `reach A -> B;` or `never NODE uses ATOM;` or `bound METRIC TARGET <= Q;` or `assumed "STATEMENT" [on NODE] because="WHY" owner=ID until=DATE;` | exactly one | yes | the proposition. `noflow` and `reach` take node refs; `never` takes a node ref and a capability atom with optional `(ARGS)` and is judged against the code the node owns (below); `bound` takes a metric (`age`, `rate`, `latency`, `size`, `utilization`), a TARGET and a quantity of the metric's dimension. TARGET is a node or flow, or a planning entity (a step, scenario, goal or system; D158): `bound latency pump.infuse <= 50 ms;` is the time budget of the scenario `pump.infuse`. the statement-form `assumed` is the assumption form with no flow proposition (below). `independent` and `readers(x) == S` of v1 had no surface and stay out |
| proof | `proof LEVEL;` | `L1`..`L5` | no, default from `[grimble] default_proof` | the required rung. The rung ladder is an ordered label to the kernel; its meaning is G03 |
| assumed | `assumed because="..." until=DATE owner=IDENT [ticket="..."];` | the debt key set (7); `because`, `until` and `owner` required | no | the claim is an assumption: named, owned, expiring (v1 `assume`); past `until` is REFUTED, as in v1. `review=DATE` is the major-2 spelling of `until=` (MDL012) |
| evidence | `verified_by SEL;` | list | no | what discharges the claim above L1: test units or a document unit (a markdown anchor is a unit, 4.5.1); the one evidence clause of 8.3. `evidence tests SEL;` and `evidence ref "S";` are the deprecated major-2 spellings |

Verdicts: a `noflow` with a declared flow path, or a `reach` with none, is REFUTED (CLAIM001, naming the path); a claim the model cannot decide, such as every `bound` today, is Unresolved with the reason (CLAIM003). A claim with `proof` above L1 and neither evidence nor `assumed` is likewise Unresolved (CLAIM003). A claim is never silently ok.

`never NODE uses ATOM;` is a negative guarantee checked against code, not against declared flows (CLAIM004). It is REFUTED when code the node owns uses the atom (or a child of it: `net` covers `net.connect`), directly or transitively through callees; the finding names the call path. A use the binding cannot pin to the node (code owned only at `may`, or an unresolved receiver) is Unresolved, never ok. No use observed is not proof of absence beyond what the detectors see. `never NODE uses ATOM(ARGS);` narrows the claim to uses whose statically known argument matches one of ARGS (the same typed matching as a grant argument): a matching use refutes it, a use with another argument does not, and a use whose argument cannot be folded is Unresolved, never refuted and never ok.

CLAIM005 (opt-in) is a lexical taint check over Python and Rust: a name assigned from a secret-named environment read (a variable containing KEY, SECRET, TOKEN, PASSWORD or CREDENTIAL) that reaches a print, log or HTTP call fires, unless the value passes through a symbol a node declares with `provides secret.declassify via SEL;`. It runs only when some node declares that boundary, sees one function at a time, and is not interprocedural.

<!-- frob:ticket 01M4FGYK3ZMG2PFK5FF7N3TMXS -->
The statement-form `assumed`. Many v1 assumptions state no flow at all: a
weakness the team accepts (`weakness:CWE-78:vet`), a data handling duty
(`pii:email:retention`). Encoding one as a `noflow` would be a false
proposition the kernel REFUTES, so `assumed "STATEMENT" [on NODE]
because="WHY" owner=ID until=DATE;` says only "an owner assumes this
holds". It replaces the old `attests` plus a separate `assumed` clause
(`attests` is now MDL000 and names this form; debt-forms.md 4.2). STATEMENT
is a non-empty string (empty is MDL008); `on NODE` names the node it is
about (an unresolved or non-node ref is MDL006; without it the claim is
about the whole model). A statement pins nothing, so `because`, `owner` and
`until` are all required (MDL008); for the other forms a separate `assumed`
clause stays optional. The model cannot decide it: with no evidence it is
Unresolved "attested by OWNER, no evidence" (CLAIM003) whatever its
`proof`, never PROVED by say-so and never REFUTED by the flow graph; with
evidence the kernel (G03) assigns the verdict of an evidenced `assumed`
claim at the declared rung; a past `until` is REFUTED. An `extend` may not
set it (a scalar, MDL008).

```
claim cwe_78_vet {
  attr id = "weakness:CWE-78:vet";
  assumed "shell arguments are vetted before exec" on shell because="inputs come from argv only" until=2026-10-15 owner=logan;
  verified_by "docs/threat/cwe-78.md";
}
```

Kernel findings: a flow whose `label` exceeds the destination clearance with no `declassify` boundary is FLOW001; a flow into a higher-trust node with no `endorse` boundary is FLOW002; a flow from a `foreign` node with no `rate` is FLOW003. Each names the flow.

Verdicts (PROVED, REFUTED with witness, UNPROVABLE, and the three-way
closure) are computed by the kernel and are not part of the language.

### 4.5 vmodel

```
vmodel req_gate_exit {
  kind artifact;
  level requirements;
  ref "docs/design/shared/cli-contract.md#12-output-contract";
  verified_by "crates/frob/tests/check_verb.rs::error_finding_exits_1_and_fail_on_none_exits_0";
}
```

| Field | Clause | Type | Required | Meaning |
|---|---|---|---|---|
| name | `vmodel NAME` | name | yes | |
| kind | `kind K;` | `artifact`, `decision`; `test` is deprecated (below) | yes | v1 node kinds |
| level | `level L;` | a level of the table below | yes | |
| ref | `ref "SYMREF";` | symref of a document anchor (4.5.1) or code unit | artifact: yes | the spec artifact |
| evidence | `verified_by SEL;` or `verified_by manual because="REASON";` | 8.3 | list | the tests (or the manual check) that verify this artifact; their level is the paired test level of the artifact's level, so it is never written |
| links | `satisfies X;` `verifies X;` `refines X;` `allocates X;` `decides X;` `supersedes X because="...";` `blocked_by X;` | ref to a vmodel or a planning entity (13.3) | list | edges from THIS entity to X; v1 `vmodel_edge`, with `supersedes` requiring `because`. The verbs are kept as they are (D164; SysML v2 keeps `satisfy`, `verify` and `allocate`, E24) |

Levels: ten, in five pairs, each pair requirement-side and test-side.
Canonical spellings are the first; the short alias after it is accepted
and printed canonical by the formatter.

| Requirement side | Paired test side |
|---|---|
| `requirements` | `customer_test` (alias `acceptance`) |
| `requirement_spec` | `customer_test_plan` |
| `system_spec` | `system_integration_test_plan` |
| `system_design` | `subsystem_integration_test_plan` |
| `component_design` | `component_unit_test` (alias `unit`) |

DEPRECATED TEST FORM. The major-2 spelling of evidence is a second
vmodel `{ kind test; level customer_test; runnable SEL; verifies
req_gate_exit; }` (or `manual because=...` in place of `runnable`). It
keeps its meaning through major 2: it is read as `verified_by SEL` on the
`verifies` target, the singleton rule below applies to each `runnable`,
and MDL012 (Warn) names the replacement. Its `level` is redundant (the
evidence level is derived from the target, 8.3): it is not checked
against the target's level, the MDL012 message says to drop it, and
PLAN050 judges the evidence scope exactly as for `verified_by` (D170). `grimble fmt` does not rewrite it
(the rewrite moves a clause between entities); a quick-fix of kind
`suggest` does (D150).

Construction errors are model-load errors (MDL014): a link whose
endpoints are of the wrong kind, a missing `ref`, a test vmodel with
neither or both of `runnable` and `manual`, an empty `manual` reason, a
duplicate link, a malformed `ref` (4.5.1). A repeated evidence clause is
MDL017 (below, D170). A link target that
resolves to nothing is MDL006; one that resolves to an entity that is
neither a vmodel nor a planning entity is MDL014. The five structural
closure rules (orphan requirement, unjustified design, untested artifact,
orphan test, trace cycle) and milestone known gaps belong to the kernel
(G03); their rule ids are open (19).

#### 4.5.1 Document anchors in `ref`

Moved to shared/code-model.md 2.1 (document anchors: heading slugs, explicit `{#ID}`, table-row ids, malformed refs, status).

#### 4.5.2 Several runner ids, and manual evidence

Evidence is verified by ALL of its clauses: `verified_by` repeats, one
clause per runner id or per glob,

```
vmodel req_gate_exit {
  kind artifact; level requirements; ref "docs/design/shared/cli-contract.md#12-output-contract";
  verified_by "crates/frob/tests/check_verb.rs::error_finding_exits_1";
  verified_by "web/e2e/gate.test.ts::[gate > shows exit state]";
}
```

A LITERAL clause (6.4 item 5: no wildcard in PATH or QUALNAME, with `::`)
must resolve to exactly one test unit; several are SYS003
`ambiguous-singleton`. A glob or file clause means every test unit it
selects. Two DIFFERENT clauses are never an ambiguity: the singleton
predicate is per clause. A clause whose FILE exists but which selects no test unit is SYS011
(`Error`) on that clause, so one broken runner id of three is named alone;
a clause whose file does not exist yet is `planned` (8.3). Two clauses
spelled identically, or two spellings resolving to the same unit, are one
duplicate: MDL017 (Advisory; `grimble fmt` removes an identical repeat).

Manual evidence is `verified_by manual because="REASON";`. It has no code
term, so SYS011 and SYS003 cannot fire; `grimble status` lists it as
`manual` with its reason, the kernel counts it at the manual rung only
(G03), and manual evidence for a claim that requires an automated proof
rung is that claim's SYS010. An empty REASON is MDL014.

Status: implemented for the deprecated form (ticket ~P7APFVH): `runnable`
repeats, the singleton predicate is per clause, `manual because=` parses
and is exposed as `Binding.manual_tests`, MDL014 covers neither, both and
an empty reason, two identically spelled clauses are MDL017. The
`verified_by` spelling (selector and `manual because=`) is accepted on a
vmodel without MDL000 or MDL012 (ticket ~F9ZNSC3); MDL000 names the
keyword as written. The claim spelling and the `grimble status` listing
follow in the parser ticket of cycle 1 (see
notes/research/grmb-evidence/cycles.md).

#### 4.5.3 Runner ids and the selectors that name them

Moved to shared/code-model.md 2.2 (runner id to selector table, test-unit recognition, status).

### 4.6 boundary and pack

```
boundary b_vet endorse f_install : foreign -> trusted when "checksum_verified";
pack threat { ref "grimble/threat"; version "1.2.0"; digest "blake3:..."; }
```

boundary:

| Field | Clause | Type | Required | Meaning |
|---|---|---|---|---|
| name | `boundary NAME` | name | yes | |
| direction | `endorse` or `declassify` | keyword | yes | the only legal label or trust change |
| flow | `FLOWREF` | ref to a flow | yes | the flow on which it acts |
| from, to | `: A -> B` | lattice elements | yes | trust levels (endorse) or labels (declassify); the pair must be on the right lattice (MDL009) |
| predicate | `when "TEXT";` | string | no | opaque to the language; the kernel treats it as a named obligation |

A boundary ends with `;` or with a block holding common clauses only.
The six-phase block of v1 is dropped.

pack:

| Field | Clause | Type | Required | Meaning |
|---|---|---|---|---|
| name | `pack NAME` | name | yes | the prefix of pack-qualified atoms (`NAME::atom.path`) |
| reference | `ref "ID";` | string | yes | the pack identifier under `packs/` |
| version | `version "X.Y.Z";` | exact semver, no ranges | yes | the pinned version |
| digest | `digest "blake3:HEX";` | string | no, recommended | the digest of the pack contents; mismatch is MDL004 |

A pack named here but not enabled in `grimble.toml`, absent from `packs/`,
or whose version or digest differs from the pin is MDL004. Pins are
exact so that a model and a pack move together and a version change is a
visible edit of the model (no invisible variable).
