+++
id = "01MANDDYEVX9TGHC9C3N0YNJ7H"
title = "Pack rows for images and runbooks"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:44Z"
updated = "2026-12-25T14:46:51Z"
idempotency_key = "review-2026-12-N47"
labels = ["no-story"]
scope = ["packs/grimble-sysdesign/**", "crates/grimble-ci/**"]

[[links]]
kind = "blocked-by"
target = "01M7EXWGM03FKWDJ0C297XDMHW"

[[acceptance]]
text = "Both rows fire on a copy of the audited case and are silent on a good file"
bound = false

[[acceptance]]
text = "A file the reader does not understand is Unresolved"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = '`import("/src/plugins/" + name)` with an image that holds only `dist/` is GUAR011'
bound = false

[[acceptance]]
text = "A command in a `sh` block of a page that no program of the repository knows is GUAR012"
bound = false

[[acceptance]]
text = 'Without an image the files that the build makes (`[crunk] built`) count as what ships: `import("/src/plugins/" + name)` with `built = ["dist/**"]` is GUAR011 too'
bound = false
+++

GUAR011: the image does not hold what the started code imports or calls. GUAR012: a runbook or a script names a command, a path or a unit that does not exist. Both come from audits (F18KDVY). GUAR010, the browser policy, is a ticket of its own. GUAR011 also compares the known front of an import that is put together at run time with what the image holds. GUAR012 also reads the `sh`, `bash` and `console` blocks of pages. The rows live in the pack `sysdesign`. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D47, D28). No story: a slice of the language design.

Why this text is new: Two more readings were decided, and the shipped packs have new places. Decided in D57,D59 (docs/design/shared/open-points-2026-12/03-language.md#d57, #d59). The old text stands in the history of this ticket.
