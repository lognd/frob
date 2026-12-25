+++
id = "01MAPT9DVE0SJ39F0A00NJDCMP"
title = "crunk: a rule says what it needs, and what is missing is owed"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:39:42Z"
updated = "2026-12-25T14:39:42Z"
idempotency_key = "open-2026-12-C15"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-check/src/tier.rs", "crates/crunk-check/src/rule_decl.rs", "crates/crunk-check/src/report.rs", "crates/crunk-rules/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT923V2XA985AHVHQNBX4F"

[[acceptance]]
text = "The rule pages show `needs`; a test refuses a rule without it"
bound = false

[[acceptance]]
text = "What cannot run yet is one line with the count: a release waits for them, a landing does not"
bound = false

[[acceptance]]
text = "A rule that ran and could not decide is Unresolved and names the place"
bound = false

[[acceptance]]
text = "`check --release` ends with an error while something is owed"
bound = false

[[acceptance]]
text = "A device with `html = false` does not owe the rules that read HTML, the record of `tryControls` or the two measurements of the helper; `crunk status` says so once"
bound = false

[[acceptance]]
text = "With `--base REF` a finding of a `running` rule is an Error as long as REF does not contain the commit; afterwards it is listed for the repair ticket, and the exit code is 0"
bound = false
+++

`needs = files | layout | pixels | running | controls | person` on every rule in place of T0 to T4. `--tier` goes.

Words: needs, owed.

Takes away: `crunk check` `--changed` `--contrast` `--fail-on` `--gate` `--report` `--static` `--tier` `--trust-node-tailwind`.

Decided in CK16 (docs/design/shared/open-points-2026-12/01-crunk.md#ck16). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C15.

no-story: the story behind it is the decision page; this ticket builds one part of it.
