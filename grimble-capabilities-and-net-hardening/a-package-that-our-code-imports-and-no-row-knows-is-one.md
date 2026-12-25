+++
id = "01M9X0DXWTEZ7QKYYKA48V59XB"
title = "A package that our code imports and no row knows is one question (`unknown-dep`)"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-15T14:06:46Z"
updated = "2026-12-25T14:42:26Z"

[[acceptance]]
text = "The model and the output of D62 are a test"
bound = false

[[acceptance]]
text = "A row answers only for the functions it names, and the other calls of that package stay one `unknown-dep` that lists them"
bound = false

[[acceptance]]
text = "`grimble init` writes the packages of the first day into the baseline, one line each (`package.json::zx = 14 calls`), and one call more is a finding at that call"
bound = false

[[acceptance]]
text = "A package that our code imports and no manifest names is reported at its first import"
bound = false

[[acceptance]]
text = "A new version asks for `vet:` again and shows the `exempt` line beside it"
bound = false

[[acceptance]]
text = "The 31 rows `[[pure_dependency]]` become `exempt` lines of this repository"
bound = false

[[acceptance]]
text = "`duct::cmd(..).run()` no longer passes in silence"
bound = false
+++

One Unresolved per package in every language, at `MANIFEST::PACKAGE`, only for packages that our own code imports; its value is the number of calls. Three answers: a row in the project's pack, `exempt unknown-dep` with a yes, `accept unknown-dep` with an end. See D62.

Why this text is new: D62. Decided in D52 (docs/design/shared/open-points-2026-12/03-language.md#d52). The old text stands in the history of this ticket.
