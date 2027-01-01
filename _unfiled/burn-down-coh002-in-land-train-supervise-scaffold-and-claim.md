+++
id = "01MB9BT0Z9VK8FQPQVFJND6WW3"
title = "Burn down COH002 in land_train, supervise, scaffold and claim_loop"
type = "chore"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T19:32:12Z"
updated = "2027-01-01T19:32:12Z"
labels = ["no-story", "standalone"]
+++

## Start here
COH002 (decide on computed data with effects in the branch): crates/frob-land/src/train.rs land_train, crates/gob-exec/src/runner.rs supervise, crates/crunk/src/init/scaffold.rs scaffold, crates/frob-check/src/concurrent.rs claim_loop.

Given a function that branches on computed data and acts in the branch
When it is split into effect first, a pure classifier, and an acting fn on the decision param
Then the frob:accept COH002 comments are gone and behavior is unchanged

Standalone: COH002 burn-down follow-up, no parent story
