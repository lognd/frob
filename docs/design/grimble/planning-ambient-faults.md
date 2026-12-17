# The .grmb planning layer: ambient faults, holes and open sets

> **Status:** draft | **Owner:** grimble | **Audience:** rule author | **Implementation:** implemented

One purpose: ambient faults, holes, unknown and open sets. Normative.

Split from [planning-semantics.md](planning-semantics.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "planning-semantics.md N" names the section below. Other sections: see the [index in planning-semantics.md](planning-semantics.md#contents).

## 15. Ambient faults, holes, unknown and open sets

### 15.1 Policy

Ambient-fault handling is always on; there is no pedantic profile (D147).
Every system declares ONE ambient-fault policy (AMB001 otherwise);
scenarios inherit it and may override it. A fault inside an included
scenario is handled by the policy of the OUTERMOST (triggered) scenario,
which is the one an on_fault `retry` re-runs; an included scenario's own
`on_fault` applies only when it is itself triggered (D192). Every scenario
counts as triggered (there is no included-only marker; an Unknown or
absent trigger, 12.6, changes nothing here), so the policies applying to
a scenario are its own override, else the system's, plus the override of
every scenario that transitively includes it (D197). There is no `ignore`
value, so no scenario skips the class. A policy may carry its own
fault-injection evidence in a body (AMB008 otherwise):

```
system web_app {
  on_fault restart max 3 within 60 s else propagate {
    verified_by "tests/fault/test_restart.py";
  }
  scenario batch_export { on_fault terminate; ... }
}
```

Vocabulary (the `policy` production of 11.1): `propagate`, `terminate`
(the safe default and the AMB001 quick-fix), and `retry` or `restart`
with the bounded-repeat tail `max N [within T] else POLICY` that scenario
retries share (12.5, D153). The two differ in what survives (D182): an
on_fault `retry` re-runs the faulting scenario from its first SYSTEM step
with state kept (actor steps are never repeated: the event already
happened), so PLAN016 reads it and its repeated path is every system step
of every scenario it applies to (15.1: the scenarios without an override
and their includes, or the override's scenario and its includes); an on_fault `restart` restarts the node or
process with state lost and re-enters at the triggering event, so PLAN016
does not read it (nothing is re-executed against kept state) and AMB009
does. This is OTP's restart intensity `MaxR` within
`MaxT` with escalation to the parent (E34). `propagate` in a scenario
hands the fault to its system's policy; `propagate` in a system's policy
hands it out of the model (to the runtime or the operator), the model's
"parent". One policy covers every ambient class; the classes (`exhausted`,
`defect`, `interrupted`, `killed`, closed and owned by grimble) are the
adapter's vocabulary for deciding what is ambient (15.2), not surface
syntax (D177).

### 15.2 Rules of the ambient class

- A `_` arm NEVER matches an ambient class; ambient arms never propagate
  into `fails with`; they travel their own path (escalation).
- The per-language adapter decides which raised types are ambient (Python
  `MemoryError`, `RecursionError` handled as ordinary only if declared,
  `KeyboardInterrupt`, `SystemExit`, `CancelledError`; Java `Error`; Rust
  panic and alloc failure; Go fatal errors). C++ `noexcept` is an
  unverified claim.
- Exhaustion that the language reports as an ordinary error (Zig
  OutOfMemory) may be a declared domain variant only when the step says so.

Idempotency is a per-STEP fact (the trailing `idempotent` of 11.5), not a
per-step policy. Containment (who restarts what) attaches to the system;
the scenario override is the reaction half. There is no per-node or
per-class override (D177).

### 15.3 `sorry` (D142)

Lean-style `sorry` with the debt keys of section 7 (`because=`, `until=`,
`ticket=` as a string, `owner=`; all optional) is the one incompleteness
primitive (E33, E53). It is legal in exactly the three positions the
grammar of 11.1 gives it: a chain element, a terminal (an arm body,
`declined => sorry because="policy TBD";`), and the whole body of a
scenario, impl or page (`impl buyer.pays for pay sorry;`, the `body`
production; actors, goal variants and steps have no `sorry` body, D197). It is NOT a
U `hole` (9.5): `grimble fmt` prints it and the MDL rules judge the text
around it (a match whose arm is a `sorry` is still checked for
exhaustiveness); only taint and `grimble status --sorry` treat it as a
hole (D180). It checks with PLAN015 (Warn; Error under a release
profile) and TAINTS every dependent entity. `grimble status --sorry` lists
the entities that transitively rest on a sorry, like Lean `#print axioms`.

A WHOLE-BODY `sorry` (`scenario s satisfies g sorry;`, `impl x for s
sorry;`) stands for the body (D189): it satisfies the body's
required-clause rules (MDL026, MDL029 and MDL031 do not fire on it; it
has no trigger, so PLAN007 has no subject); the entity's design status is
`declared`; its own obligations are suppressed in favour of the one
PLAN015 (12.9 law 3): PLAN005 for a scenario, PLAN004 and PLAN005 for an
impl or page (PLAN003 and PLAN006 belong to step uses and pairs and are
not affected, D194). Its header is not a hole: `realizes` still covers
its goals (12.2; they are `declared` by the meet of 12.8 and tainted),
and PLAN002, PLAN010, PLAN027 and MDL006 run. On a scenario, a main chain
of one `sorry` terminal is the whole-body form whatever other members the
body holds (`verified_by`, `on_fault` stay); fmt prints it as `sorry;`
first, encoded as in 9.5 (D196, D197). An includer types it by 12.3:
`Out(include s)` is Unknown as a whole (its `Eok` is Unknown even with
`fails with`), so MDL022-025 there are Unresolved, never a Pass (law 1);
there is no per-arm split (D198). It replaces `todo` and `draft` (C8, C9;
sugar is open, 19).

### 15.4 `_` and `unknown` (D140)

`_` hides variants (MDL028, Warn). `unknown` is legal only when every
KNOWN variant has an arm; a code-side failure that only the `unknown`
arm would receive is PLAN011 with that arm in its detail (D193). `unknown` as a lone arm is MDL032. Outcome sets are `closed`
by default and `open` for externally owned outcomes (MDL033: an `open`
match needs `unknown` or `_`).

### 15.5 Goal groups (D141)

Goal groups default to `all`; `one_of { ... }` selects one alternative,
with an `exclusive` flag (MDL034 when alternatives overlap under
`exclusive`; PLAN018 when no alternative is realized). A `one_of` group
rolls up with the join (12.8, D162). There are no AND/OR formulas.

### 15.6 Further rev 2 additions

- `non_goal NAME;` is deliberately out of scope; realizing it is PLAN027 (C23).
- Budgets are `bound` claims (4.4, D158); unproven they are CLAIM003
  (the retired PLAN024, PLAN025 are in 16.2).
- `grimble explain RULE` prints root cause and fix kinds (`suggest`, `safe`,
  `machine`; bind suggestions are never `machine`; C12, C25).
