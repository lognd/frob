# Declared callback bounds

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** rule author

Ticket 01MA47BVQD5JWEAD49N429W1R8. Status: implemented in `grimble-model`, `grimble-bind` (`caps/silent.rs`, `caps/arg_flow.rs`) and `gob-symbols` (`arg_flow.rs`). The 234 functions still carrying `unbounded-effect/opaque-value` are migrated by a separate ticket (see Migration).

## 1. Problem

`unbounded-effect/opaque-value` fires at a call through a function value, such as `f()` where `f` is a parameter. The private-function rule and the whole-tree argument flow (required-findings-review.md section 1d) decide the sites whose every caller passes a closure literal or a plain function name. What is left is mostly functions whose callers the checker cannot enumerate: `pub` functions of published crates and parameters forwarded from another parameter.

Charging the closure's effects to the function that creates it was rejected. It loses blame (the invoker, which is the code that actually runs the effect, no longer carries it), it breaks path-scoped grants and node-level "never writes" guarantees, and it silences the rule rather than answering it.

## 2. Syntax

A clause of a node, in a `.grmb` file (conventionally `design/caps/*.grmb`):

    callback PARAM bound ATOM {, ATOM} at "PATH::FUNCTION" because="...";
    callback PARAM bound none at "PATH::FUNCTION" because="...";

`PARAM` is the parameter name as written in the function signature. `PATH::FUNCTION` is a literal selector: the file and the function name (the last segment of the qualified name). `because=` or `ticket=` is required (MDL008, as for `may`). `bound` stands in for `may` because `may` is an authority word that must start its own line (lex.rs `one_authority_per_line`), and a bound grants nothing: it only describes what a callback is allowed to do. Atoms are canonicalised like `may` atoms; rows naming one parameter merge by union. `none` means the callback is pure.

## 3. Semantics

A row applies to a call `PARAM(...)` inside the function `FUNCTION` of `PATH` when that function is judged by the argument-flow facts (unique name in its file, plain attributes, a free fn, inherent method or nested fn) and `PARAM` is one of its parameters. Python and other languages do not use rows yet.

1. Invoker contribution. For each declared atom the call is a certain use of that atom, owned by the node that owns the function, at the call line. The callee text reads `PARAM (callback bound of FUNCTION)`. The opaque-value finding is not raised. `none` contributes nothing. Grants and blame therefore stay at the call site: a node that never writes still fails when a bound names `fs.write`, and a path-scoped grant still sees the use.
2. Decided sites stay decided. A site decided by the private-function rule or by whole-tree argument flow is judged as before and consumes no row; a row is consulted only for otherwise-undecided sites, and only rows actually consumed are verified.
3. Creator verification. For every call of `FUNCTION` the checker can see, the argument that lands on `PARAM` is classified. A closure literal is checked over its line range; a plain function name is checked over that function's span in the same file. The effects of a creator are the direct and cross-node-carried uses on those lines plus everything its call edges reach (the same closure computation as cross-node propagation). An atom not covered by the bound (the atom or its parent) makes one certain use of `unbounded-effect/callback-bound` in the creator's own unit, an Error in CAP001 that no `accept` parks (`Cause::CallbackBound` is not acceptable). The call of `FUNCTION` itself on those lines is not charged to the callback.
4. Unseen creators. If any creator cannot be seen, the row stays a claim, not a proof. The invoker still gets the declared atoms, and CAP001 emits one Unresolved finding per row at the declaring node, naming what was not seen. Unseen means: `FUNCTION` is `pub` in a published crate or the crate uses `include!`; a spelling of the name is a value reference, macro, rename, field or an unparseable file; the argument is neither a closure literal nor a plain name (a forwarded parameter, a local, a path); the named function is not defined once in the same file. Such a row is a vetted claim and needs independent approval by a reviewer agent or human, and is listed in the review document, never silently accepted.
5. Stale rows. A row consumed by no call, or naming no judged function or parameter, is reported the same way. The finding keeps a deleted or renamed function from leaving a dead claim.
6. Unbounded parameters. A parameter with no row keeps today's `unbounded-effect/opaque-value` finding.

## 4. Soundness argument

Claim: if no CAP001 finding of the callback family is open, no execution of a bounded call charges an effect the invoker's grants did not see. A call through `PARAM` runs some value that was created at a call of `FUNCTION`. Every such creation either is seen (then its effects are covered by the bound or it is an Error) or the row is reported unverified (point 4), so the claim is never silent. The invoker is charged the whole bound at every call, whether or not any callback uses the bound, which is conservative. Functions the callback calls are counted through the call graph; unproven hops in that graph stay Unresolved as everywhere else.

## 5. Failure modes and known limits

- Ranges are line-granular: another call on the same line as a one-line closure counts against the closure (conservative, never missing an effect).
- A closure bound to a local and passed by name, and a parameter forwarded to another function, are unverified for bound checking (`ArgShape::Other`). For the whole-tree decision (a call through the parameter with no row), a parameter forwarded from another plain parameter is decided when that parameter is itself decided by every caller, up to four hops (ticket 01MA5A6GTQ8MVW4ZAF24K3ZWR1); an unseen caller or published `pub` forwarder keeps it opaque-value.
- Dynamic dispatch inside the callback is judged by the same edges as anywhere else (Unresolved when unproven).
- A row whose function is renamed becomes a stale row, reported, not a silent pass.
- An over-wide bound hides nothing from the invoker but over-charges it; the fix is to narrow the row.

## 6. Migration

The 234 residual functions are grouped by the families that share a bound (`wanted`, `pick`, `fits`, `with_reader` and similar helpers take the same kind of callback). Each family gets one reviewed bound per function; the rows go under `design/caps/`, are listed in required-findings-review.md, and unverified rows are approved by a separate reviewer agent. The bulk work is tracked by its own ticket. No row is written for the bulk by this change; the tests carry their own fixtures.
