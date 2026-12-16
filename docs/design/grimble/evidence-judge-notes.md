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
