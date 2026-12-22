+++
id = "01MAFYPJJSFAR40ZEHM7R8JQG5"
title = "gob-cli: flag negation --/flag validates the flag then disables it"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M48Q27GE8C1P6JS1CXKTCQ3S"
reporter = "lognd"
created = "2026-12-22T22:42:06Z"
updated = "2026-12-22T22:42:06Z"

[[acceptance]]
text = "gob-cli accepts --/flag: the flag is validated exactly as --flag (bad value still errors with the same format message) and then disabled (default/absent); --/help and --/version are accepted and do nothing; help and tutorial list the form; tests cover bool, valued, repeated and required flags"
bound = false
+++
