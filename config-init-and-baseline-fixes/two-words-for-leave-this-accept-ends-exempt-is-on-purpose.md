+++
id = "01MAPT90SWA5KQCT26J533EG33"
title = 'Two words for "leave this": `accept` ends, `exempt` is on purpose'
type = "story"
category = "todo"
priority = "high"
points = 5
parent = "01MAGAR67NSPJH9BMN0FYNVP8Y"
reporter = "lognd"
created = "2026-12-25T14:39:29Z"
updated = "2026-12-25T14:39:29Z"
idempotency_key = "open-2026-12-F19"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-directives/**", "crates/gob-rules/src/exception.rs", "crates/gob-ticket-standing/**", "crates/frob-check/**", "crates/grimble-check/**", "crates/crunk-check/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = "`accept` needs `owner=`, `because=` and one end, `until=` at most 90 days ahead or `ticket=`; `exempt` needs `owner=` and `because=`; `owner=` takes any name. `count=N` says for how many places at that spot it holds: one more is a new finding, one less is EXC013 with the number to write"
bound = false

[[acceptance]]
text = "Both cover one item or statement; `scope=`, a pattern and a line that is not directly above are refused with the right line"
bound = false

[[acceptance]]
text = "EXC003, EXC013, EXC014, EXC016 and EXC017 fire as in FL22 in all three programs; one shared function decides that an exception has ended"
bound = false

[[acceptance]]
text = "`explain FINGERPRINT` prints the finished line, the file and the place"
bound = false

[[acceptance]]
text = "`exceptions list` shows all exceptions and debts, by end: `accept`, `exempt`, `sorry`, `planned`, `assumed`, rules that are off, and the baseline; no command writes one"
bound = false

[[acceptance]]
text = 'A file that cannot hold a comment gets `[[accept]] at = "FILE"` in `frob.toml`'
bound = false

[[acceptance]]
text = "A finding about a whole file is covered by a line in the first comment of the file, on a page above its first heading; it covers nothing that names something inside"
bound = false

[[acceptance]]
text = "`<!-- frob:accept ... -->` on a page and `/* frob:accept ... */` in a style sheet are read by all three programs; above one CSS declaration it covers only that one"
bound = false

[[acceptance]]
text = "`frob:invariant`, the folder `invariants/` and INV001 are gone; its one use in our code becomes an ordinary comment"
bound = false

[[acceptance]]
text = "EXC013 also reads the model, so an `accept` there that nothing needs is found; CAP009 goes with its page"
bound = false
+++

`waive`, `defer`, `hotfix` and `grimble:accept` go in one step together with the 98 lines that use them. `exceptions.toml` goes. What 11QE91E still asks for the model (no pattern after `at`) stays in that ticket.

Words: accept, exempt, exceptions list.

Rules: EXC003 EXC008 EXC013 EXC014 EXC016 EXC017.

Takes away: `[directives] namespaces`.

Decided in FL22, D44 (docs/design/shared/open-points-2026-12/04-frob.md#fl22; docs/design/grimble/review-2026-12/01-decisions.md#d44). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F19.

no-story: the story behind it is the decision page; this ticket builds one part of it.
