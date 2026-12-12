# Performance and correctness audit, 2026-12k

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

Scratch projects: 600 CSS files and 600 TSX files with Tailwind classes (crunk), and 400 Rust, 400 TypeScript and 400 Python files (grimble). Release builds, two build jobs.

## Fixed

- Ticket 01M9P8GN16P2G6Q3TXZ1BDAD9S: `crunk check --text` and `grimble check --text` were quadratic in the number of findings. `lines_of` folded unresolved rows with a linear scan per row, and ran twice per run. TSX-only runs took 3.1 s for 100 files, 10 s for 200 and 27.5 s for 300, while the check itself took under a second. The fold now uses a hash map keyed by place and message, in one pass, and the line list is built once.

## Observed, not fixed

- Without `node_modules`, every Tailwind utility is reported as its own unresolved TW001, TW004 or TW005 finding with a long repeated message (96,000 on the scratch project). Folding per file and reason would shrink the output.
- `crunk check --json` still took about 5.9 s on 200 TSX files after the cache was warm. The JSON and gate path should be profiled after the text-view fix.
- `grimble check --text` on 1,200 files took 3 min 39 s, measured while cargo was building, so contention inflated it. It should be re-measured on an idle machine.
- Grimble reports Rust `let _ = ...output()` as an unresolved ERR002 even though the discard is explicit.
- DUP001 on repetitive generated code lists up to twelve places and "and N more", which is readable, but a 12,000-copy group suggests the detector should cap work per group.
