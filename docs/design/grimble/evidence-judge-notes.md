# Evidence judge: open questions

> **Status:** draft | **Owner:** grimble | **Audience:** contributor | **Implementation:** `crates/grimble-bind/src/judge.rs` (unwired, slice 6 seam)

The judge implements [evidence-foundations.md](evidence-foundations.md) 8.1 and [evidence-strength.md](evidence-strength.md) 4 to 6 as one pure function. Where the docs are silent it fails closed. Each choice below is open for the owner. Kill-date: delete this page when the walk feeds `Facts` and each item is decided.

1. **Absent or unknown never counts.** A path with no listed check passes only if every catalogued defeater is listed `No`; an item with no path is `Defeated [no-path]`. The walk must list every defeater.
2. **Derived sorry for a skip is unconditional.** 8.1 SORRY-D requires a `?` or Gap candidate; section 7 says any skip or `xfail` is a derived sorry. The judge follows section 7: a not-live item is a derived sorry.
3. **Lapsed assumption.** 8.1 `L` holds only valid links, but a lapsed double has no rule. A path whose assumption is in `Facts.lapsed` does not count; if it would otherwise count, the item is a derived sorry `assumption-expired`. It suppresses nothing (decision 4).
4. **An assumed premise never reaches proven.** `Verdict::proven()` is `Met` with empty assumptions and no taint. `Met on assumptions` is a separate state.
5. **Run events.** `ran = fail | skipped` defeats (decision 6); `none` is not a defeater except under `Facts.release`, which also requires `pass`. MET-C requires `pass` on both items always (8.1 text), even off release.
6. **Which path represents an item.** The docs say "i counts with asm(p)" for some path. The judge takes the least path by (assumptions, doubles, hand-seeded). Consequence: adding a link can shrink a counting item's assumptions, which 8.3 item 2 ("never fewer assumptions") does not say; the test only asserts a counting item stays counting.
7. **Which pair admits MET-C.** Among valid pairs the judge takes the one with the smallest assumptions union, then fewest accepts. Only items with a non-empty `asm` need an accept.
8. **`accepted` is plain data.** The caller decides liveness (independent approval at the strict tier). The judge never reads an accept for a normal tier.
9. **STATIC.** A static item discharges alone only with `certificate`, empty `asm` and `ran = pass`; without a certificate it is an ordinary kind. A refuting code check is `Obligation.refuted` and overrides all (REFUTED).
10. **Sorry counter.** A written sorry and derived ones on one obligation are one entry that lists the derived item ids (section 7). Lapsed assumptions are derived entries. 8.3 item 8 lists them as separate summands; "counted once" was read as one entry per obligation when a written sorry exists.
11. **Taint scope.** The judge sets `tainted` for the obligation only; propagation up `realizes` and `satisfies` is the caller's.
12. **Property tests.** `proptest` is in `Cargo.lock` but not a dependency of grimble-bind, so invariants 1 to 9 are hand-rolled over a seeded generator. Invariant 5's anchor half is structural: `required_kinds` takes only the tier, and anchors are consumed by the walk.
13. **Not modelled.** The cheat corpus mutation tests of 8.4, `link`/`double` validity checks (the walk's), and `hand_seeded` on critical beyond the one-free-item rule.

## VMOD021 emission: open questions (not implemented)

VMOD021 is named in many pages but emitted nowhere. Wiring it needs facts the code does not produce, and the docs leave the semantics open. Nothing is built; each question fails closed (an undecided check is Unresolved, never a pass) until the owner decides.

1. **What is VMOD021 actually?** evidence-strength.md 7 defines it as "counting items give fewer distinct kinds than the tier needs", listing why each item does not count. boundaries.md and links.md use it per defeater (`not-negative`, `mocked`, `asserts-before-hop`), and code-proofs.md says keyword-specific reasons are not introduced. Is it one finding per obligation carrying a reason list (the judge's `Defeated [..]` ids), or one finding per defeater? One finding per obligation is assumed by boundaries.md row 8, which is the reading to confirm.
2. **Tier input.** `critical;` and the derived-critical list (slice 4) are not built, so the judge's `Tier` has no source. Until then only the normal tier (one kind) can be evaluated; is VMOD021 allowed to ship for the normal tier alone?
3. **`mocked` detection.** 4.1 says a patch of a symbol in the target (`mock.patch`, `jest.mock`, `mockall`) means the call does not count, but only a file-level reading is stated. Is a patch anywhere in the test file enough, or only a patch of a unit on the counting path (foundations 6.2 "target replaced")? What does a dynamic patch target (a variable, `patch.object(self.x, ...)`) yield: Unresolved `mocked`?
4. **Fault-injection exemption.** foundations 6.2 allows a patch that raises or delays, for a fault-property obligation. Is `side_effect=` with an exception class the whole detector, or must the replacement also call through?
5. **`not-negative` needs the entry's rejecting exits** (boundaries.md 11: status code, exception type, "no change" state read). No code extracts a handler's exits, so a negative item is undecided in every case. Is `negative-undecided` Unresolved acceptable as the only outcome until slice 6 supplies a reach walk, or should the rule stay silent?
6. **No walk feeds `Facts`.** The only reach code is `Reach::repeats` / `Reach::idempotent` (direct call-site repetition), which is not a path with `direct`, `gap`, or `link`. Should the first slice be a per-test call-resolution query (slice 6) before any VMOD021 emission, with `Path.checks` filled only for `mocked` and the rest listed `Unknown` (and so never counting)?
7. **Overlap with PLAN005/PLAN006/VMOD018.** The "one root cause, one finding" rule means VMOD021 must be suppressed whenever an item resolves to nothing (PLAN005) or a decided level miss fires (VMOD018). Confirm that an item defeated only by `Unknown` checks is VMOD021 Unresolved, not VMOD018.
