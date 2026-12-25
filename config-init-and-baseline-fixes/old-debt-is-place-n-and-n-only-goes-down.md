+++
id = "01MAPT91EWW5SSDVAN3D68TRGQ"
title = "Old debt is `PLACE = N`, and N only goes down"
type = "story"
category = "todo"
priority = "high"
points = 8
parent = "01MAGAR67NSPJH9BMN0FYNVP8Y"
reporter = "lognd"
created = "2026-12-25T14:39:30Z"
updated = "2026-12-25T14:39:30Z"
idempotency_key = "open-2026-12-F18"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-rules/src/baseline.rs", "crates/gob-check/**", "crates/frob-check/**", "crates/frob-land/**", "crates/*/src/baseline_cmd.rs", "frob-baseline.toml"]

[[links]]
kind = "blocked-by"
target = "01MANH35Q8T3JRXR62RM3C4TJB"

[[links]]
kind = "blocked-by"
target = "01MAPT90SWA5KQCT26J533EG33"

[[acceptance]]
text = "A function of 286 lines in the baseline that grows to 330 is an Error with both numbers. The rule writes its unit (`= 286 lines`, `= 14 calls`)"
bound = false

[[acceptance]]
text = "The last job of the quick checks lowers a number only where this ticket made it fall: the base shows the old number, the tree a lower one, and the rule ran and could judge the place (never at `not_run`, `skipped`, `vacuous`, TOOL001 or `parse-error`). `check --fix --only RULE` lowers everywhere, for whoever changes that rule; only `baseline adopt` adds lines, only for findings that the rule as it is now also reports on the base, only with a yes for `baseline:TOOL.RULE.TICKET`"
bound = false

[[acceptance]]
text = '"New against the base" is one function for the check, the ticket view and the landing, so a ticket that changes only documentation is not disturbed by old findings'
bound = false

[[acceptance]]
text = "A closed or dropped ticket cannot own debt; `close` and `drop` say what is left, and the link `superseded-by` hands it on, only to a ticket that nobody else holds, without an edit of the file"
bound = false

[[acceptance]]
text = "After a merge with two lines for one place the lower number counts"
bound = false

[[acceptance]]
text = "A finding on a line that this change wrote is new, also when the number does not rise; only for a size or a time the number alone decides, never for a count"
bound = false

[[acceptance]]
text = "Debt that is handed on a second time needs the yes for `baseline:TOOL.RULE.NEW`; `exceptions list` prints how many tickets have owned it"
bound = false

[[acceptance]]
text = "The exact reverse of a landed commit brings back what was there: nothing in it is new and none of it asks for a yes, and `frob land` writes back the lines that the landing had lowered. Moved code keeps its number, by `refactor` and by hand, when the body is the same, the old place is gone and the sum is not higher"
bound = false

[[acceptance]]
text = "The first word of a table is the program that owns the rule, not the one that ran it"
bound = false

[[acceptance]]
text = "Without a ledger the third part is a word one chooses, and the table has `owner` and `until`, at most 90 days ahead, written by `baseline adopt RULE --name WORD --owner WHO --until DAY --reason TEXT`; after that day its findings are new again. There `accept` needs `until=`, and `ticket=` is refused"
bound = false

[[acceptance]]
text = "That job writes the file in a commit of its own that holds nothing else, and its mark stands on that commit. `check` on the builder's computer says how many lines can go down and stops nothing"
bound = false
+++

N is what a measuring rule reports, otherwise the number of findings at that place. The sums over place and message go; the baseline file is converted in one step with the same number of findings.

Words: baseline adopt, superseded-by.

Rules: BASE001 BASE002.

Takes away: `frob baseline prune`, `grimble baseline prune`, `crunk baseline prune`.

Decided in FL22 (docs/design/shared/open-points-2026-12/04-frob.md#fl22). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F18.

no-story: the story behind it is the decision page; this ticket builds one part of it.
