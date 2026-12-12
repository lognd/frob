+++
id = "01M9N1GDHZEJJE83AZY2VQ4D4F"
title = "frob update: check GitHub releases and install the newer frob, grimble and crunk binaries"
type = "story"
category = "todo"
priority = "medium"
points = 8
reporter = "lognd"
created = "2026-12-12T11:51:40Z"
updated = "2026-12-12T12:43:51Z"
persona = "frob user with installed frob, grimble and crunk binaries"
capability = "run frob update (optionally --nightly) to check GitHub releases and install newer binaries"
outcome_text = "I stay current without reinstalling by hand or downgrading a newer dev build"

[[acceptance]]
text = "frob update --check reports current, newer, or dev-ahead without installing"
bound = false

[[acceptance]]
text = "a newer dev build is never downgraded to the latest stable release and an older dev build upgrades"
bound = false
+++
