+++
id = "01M7EXWGM03FKWDJ0C297XDMHW"
title = "Pack: compare deployment files with the model"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M7ET180AEP11G148VAGD0PHX"
reporter = "lognd"
created = "2026-11-15T06:21:33Z"
updated = "2026-12-25T01:39:59Z"
labels = ["no-story"]

[[links]]
kind = "blocks"
target = "01M1WJMD4X9V1J73F33REPG8H8"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "A pack declares host/deployment kinds that pass MDL009"
bound = false

[[acceptance]]
text = "Docs describe enabling the pack"
bound = false

[[acceptance]]
text = "GUAR006: the stop time is shorter than the longest `within`, retries included"
bound = false

[[acceptance]]
text = "GUAR007: more than one copy, but a `shared` lock inside one process"
bound = false

[[acceptance]]
text = "GUAR008: a deployment file no node names"
bound = false

[[acceptance]]
text = "GUAR009: a setting the code reads and no deployment file sets"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

Child of H5 (~AGD0PHX), ~/projects/frob-audit2-grimble.md H5 lifecycle coverage. Evidence: requirement/state/field/deployment/risk/glossary all give MDL000, kind host MDL009. Piece 6. deployment gives MDL000 and kind host MDL009. Deliver as a pack (compare existing ~5NR79CM packs epic and ~BSEV8PW compute-shape axis), not grammar.
