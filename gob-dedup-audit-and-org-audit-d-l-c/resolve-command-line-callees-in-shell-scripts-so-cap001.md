+++
id = "01M9ZQFGFK10NTQN1W2P05K2EE"
title = "Resolve command-line callees in shell scripts so CAP001 stops matching them to gob-exec runner effects and the script-file unresolved-edge accepts can be deleted"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTBG4GWBS2AMWM0FKXJZT"
reporter = "lognd"
created = "2026-12-16T15:28:04Z"
updated = "2026-12-23T07:35:34Z"
+++

Command lines in shell scripts (the version-control calls in ensure-ledger-refs.sh and fixture-loop.sh) are resolved to gob-exec runner clock, env.read and thread leaves by an unresolved callee. Resolve shell command callees to the external tool. Verify: delete the clock, env.read and thread accepts at those two scripts in design/model.grmb and grimble check raises no CAP001 there.
