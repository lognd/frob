# DUP007 backtest over this repo's history

> **Status:** draft | **Owner:** frob, grimble | **Audience:** contributor | **Written:** 2027-01-02 against `origin/working`. Measurement note; it changes no threshold.

Ticket 01MBA6Z28ZNPEQR4Y7J1CQQ4JN. Closes the backtest asked for in row T5 of [smell-litmus-research.md](smell-litmus-research.md) (section 3.5 defines the rule).

## Harness

`crates/grimble-check/tests/it/dup007_backtest.rs`, an `#[ignore]` integration test (the repo's convention for slow, manual checks; it never runs in CI). Run it by hand:

```text
DUP007_BT_SCRATCH=C:/t/bt-scratch DUP007_BT_SAMPLE=20 DUP007_BT_OUT=report.md \
  cargo test -p grimble-check --test it dup007_replays -- --ignored --nocapture
```

Knobs: `DUP007_BT_SCRATCH` (required, must not exist; a detached git worktree made there and removed at the end), `DUP007_BT_REPO`, `DUP007_BT_TIP` (default `HEAD`), `DUP007_BT_SAMPLE` (commits replayed, default 20), `DUP007_BT_POOL` (recent non-merge commits the sample is spread over, default 500), `DUP007_BT_WINDOW` (follow-up window, default 50), `DUP007_BT_OUT` (markdown report file).

## Method

1. Take the newest `POOL` non-merge commits from the tip, keep those that touch a `.rs` file, and pick `SAMPLE` of them evenly spaced.
2. For each commit C, check it out in the scratch worktree and run the real DUP007 path (`clone_alone_facts` then `analyze_clone_alone`, with the default `DUP_MIN_TOKENS`): head is the tree at C, base is C^, changed set is the diff C^..C. This is what `grimble check --base` does for the rule, minus the rest of the pipeline.
3. The harness regroups the facts itself (classes by base fingerprint, exactly one changed member) to learn which units fired and their siblings, and fails if its count differs from the engine's.
4. Litmus, following the research doc (a clone changed alone is a defect when the siblings later needed the same change): for the `WINDOW` non-merge commits after C toward the tip, a finding is confirmed when a sibling's function text (whitespace folded) changes or the sibling disappears (clones merged). Reported per finding as "touched after n commits" and "removed".

Limits of the litmus, stated so the number is not over-read: "sibling touched" is an upper bound on "the sibling owed the same fix" (it also counts unrelated edits), and a sibling never touched is not proof of a deliberate divergence. Only Rust is replayed (the rule is Rust only today).

## Measured (sample of 12, not 500)

Run on this repo, tip `dc16819ba6f` (origin/working), pool 500 non-merge commits of which 259 touch Rust, sample step 21 commits.

| metric | value |
|---|---|
| commits replayed | 12 |
| commits whose tree holds at least one clone class | 12 |
| DUP007 findings fired | 0 |
| confirmed by a touched or removed sibling | 0 |
| engine versus harness disagreement | 0 |
| wall time | 483 s (about 40 s per commit; the first is cold) |

Precision is undefined at zero firings. What the sample supports: DUP007 fired on 0 of 12 commits, so at 95 percent confidence its firing rate is below about 0.22 per commit (rule of three). The rule is quiet on this repo; it is not shown to be precise or imprecise.

## Runtime and the full run

Cost is linear in the sample: about 40 s per commit with a warm fold cache, because each commit re-folds the changed files and rebuilds the symbol graph for the whole tree. A full 500-commit replay is therefore about 5.5 hours, and needs about 3 GB free RAM with `CARGO_BUILD_JOBS=1`. The sample here is 12 because of the time and RAM limits of the run that produced this note. To get a useful precision number run `DUP007_BT_SAMPLE=500` overnight, or stratify: the run is dominated by commits that cannot fire, so a follow-up could pre-filter to commits that change a function inside a known clone class.

## Threshold recommendation

Keep every fired DUP007 finding a non-required Unresolved (as `analyze_clone_alone` emits today), whatever the eventual precision. Zero firings in 12 commits gives no evidence for promoting it, and the confirmation test cannot separate a missed fix from an unrelated later edit. Revisit only after a full run reports at least 30 fired findings, with a reviewer agent judging a sample of them.
