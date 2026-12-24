+++
id = "01MAMS77V33C5XM8MA4V0554N1"
title = "frob test run fails on Windows with os error 206 when the selected nextest filter exceeds the 32767-char command line (MAX_FILTER_BYTES is 64 KiB)"
type = "bug"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-24T19:42:33Z"
updated = "2026-12-24T20:21:56Z"
labels = ["standalone"]
scope = ["crates/frob-tests"]

[[acceptance]]
text = "frob test run with 1500+ selected nextest tests chunks its filter under the Windows CreateProcess limit and records evidence"
bound = false
+++

Seen with frob 0.533.8-dev on Windows: 'frob test run --base dcd570505a70~1' selected 1593 tests (grimble-bind 963) and failed E-INTERNAL 'failed to spawn child: The filename or extension is too long. (os error 206)'. crates/frob-tests/src/run.rs MAX_FILTER_BYTES = 64 KiB assumes Linux limits; the Windows whole-command-line cap is 32767 chars. Fix: a smaller budget under cfg(windows) (e.g. 24 KiB).

Standalone: friction found closing evidence-only tickets
