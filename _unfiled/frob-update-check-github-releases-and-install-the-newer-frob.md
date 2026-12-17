+++
id = "01M9N1GDHZEJJE83AZY2VQ4D4F"
title = "frob update: check GitHub releases and install the newer frob, grimble and crunk binaries"
type = "story"
category = "done"
outcome = "fixed"
priority = "medium"
points = 8
reporter = "lognd"
created = "2026-12-12T11:51:40Z"
updated = "2026-12-17T19:00:00Z"
persona = "frob user with installed frob, grimble and crunk binaries"
capability = "run frob update (optionally --nightly) to check GitHub releases and install newer binaries"
outcome_text = "I stay current without reinstalling by hand or downgrading a newer dev build"
labels = ["no-criteria"]

[[acceptance]]
text = "Given an installed frob, when frob update --check runs, then it reports current, newer or dev-ahead without installing anything"
bound = false

[[acceptance]]
text = "Given a dev build newer than the latest stable release, when frob update runs, then it is not downgraded, and given an older dev build then it upgrades"
bound = false
+++
