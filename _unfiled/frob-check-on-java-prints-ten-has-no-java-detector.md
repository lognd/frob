+++
id = "01M9R5HAQ73KNRBMSQHTRKC7M7"
title = "frob check on Java prints ten 'has no java detector' unresolved lines per file (COH001-004, ERR001-003, PATH001-003, TIME001-002), burying the real findings"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T16:59:48Z"
updated = "2026-12-15T15:39:01Z"
labels = ["no-story", "no-criteria"]
+++

Pilot21, two Java files plus one TSX file: frob check --text printed 28 unresolved lines, 24 of them 'RULE has no java detector, so FILE cannot be judged' repeated per rule per file (plus TIME001/TIME002 'has no clock roles'). Real findings (LOG001, LOG002, CAP001, COLOR001) sit among them. Scales as rules x files. Expected: one line per language/file summarising 'N rules cannot judge Java files', with the list under -v/--json (the grimble standalone run already does this: 'unresolved: 17 rule/language pair(s) have no detector for java, tsx').
