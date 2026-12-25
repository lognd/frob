+++
id = "01MANDDDREYCSWPB8YA99361HW"
title = "Where a secret field ends up: logs, keys, file names, command lines"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:27Z"
updated = "2026-12-25T14:44:40Z"
idempotency_key = "review-2026-12-N37"
labels = ["no-story"]
scope = ["crates/grimble-bind/**", "crates/grimble-capabilities/**", "packs/**", "docs/design/grimble/**"]

[[links]]
kind = "blocked-by"
target = "01MANDD295MS66SMH0NZTYHK91"

[[links]]
kind = "blocked-by"
target = "01MANDDC3JF1NMRR3K8GZ1F15P"

[[acceptance]]
text = "The four lines of the Python snippet in D36 are a fixture: one clean, three FLOW025. The last one, a hash in the audit log, comes from an audit (BSGQXJJ)"
bound = false

[[acceptance]]
text = "`if row.pickup_code == request.code` without a label on `request.code` is FLOW026"
bound = false

[[acceptance]]
text = "A value that gets lost on a way that still leads to a log is Unresolved, a value that gets lost elsewhere is nothing"
bound = false

[[acceptance]]
text = "CLAIM005 goes: its cases are FLOW025"
bound = false

[[acceptance]]
text = "The planned `taint` item is struck from capabilities.md 9, LANGUAGE.md:44 and :302"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = 'A secret in the arguments of a command is a finding, also in a shell script: `pg_dump "postgres://app:$DB_PASSWORD@db/shop"` is one, `PGPASSWORD="$DB_PASSWORD" pg_dump ...` is none'
bound = false
+++

FLOW025 follows a value only from the few places that read a labelled field or hand on a whole record. File names, command lines, web addresses and the keys of a cache or a queue count as `Internal`; a log too, unless the model has it as a node with a flow. A field of another record counts as its own label. FLOW026 asks for a line when the code compares a field with a more secret one or fills one from it. A field that is only named like a usual secret (the names are pack data) is a hint. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D36). No story: a slice of the language design.

Why this text is new: D54: a name alone is a guess. Decided in D54 (docs/design/shared/open-points-2026-12/03-language.md#d54). The old text stands in the history of this ticket.
