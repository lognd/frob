+++
id = "01M3DG64EBREVXRQER8DSYX0M9"
title = "A changed fixture file chooses the tests that read it, and never stops a run"
type = "bug"
category = "todo"
priority = "low"
points = 2
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "agent"
created = "2026-09-26T00:00:00Z"
updated = "2026-12-25T14:45:38Z"
aliases = ["T-6603"]
labels = ["v1-cluster:C4a", "triage:accepted"]
scope = ["src/frob/testing/_runners.py", "src/frob/testing/_collect.py", "docs/design/testing.md"]

[[acceptance]]
text = "A ticket that touches `tests/fixtures/a.html` and nothing else: the tests whose code names that file are chosen, and with none the answer is ok with one line that says so"
bound = false
+++

Reported by the crunk session (2026-09-26, crunk T-0224): `frob test` on a
ticket whose touched set includes new tests/fixtures/*.html files exits
with NoRunner. Verified on dev c897d821a6: `_runners.py` returns
Err(NoRunner) whenever a language has selected tests but no
`[[test.runner]]` declares that language, and the touched-set language
classification treats a fixture .html under tests/ as a selected "html"
test file, so a data file with no runner refuses the whole run.

Deliver: files under a fixtures/ (or data/, __snapshots__/) directory
of the test tree, and any file whose suffix is not a test-source suffix
for a configured runner, are classified as fixture data, never as a
language with selected tests; a touched fixture selects the tests that
reference it by path (a git grep of the relative path inside test
sources), else contributes nothing; the run summary lists the fixture
files it mapped or skipped. Positive control: a touched set of one
.html fixture plus one test that reads it runs exactly that test; an
.html fixture nobody references runs nothing and exits 0 with a
"fixture data, no referencing test" line, not NoRunner.

The Python files named above are gone. What counts today is the criterion.

Why this text is new: The Python runner is gone; the case still has to be tested. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
