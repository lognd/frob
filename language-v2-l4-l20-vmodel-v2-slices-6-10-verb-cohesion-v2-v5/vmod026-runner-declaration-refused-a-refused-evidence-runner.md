+++
id = "01MB7AE8EMH8QYGFBM347AVS0A"
title = "VMOD026 runner-declaration-refused: a refused [[evidence.runner]] table is an error finding"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01M9X0DR2MYFTZ6NM2JFKPF7ZV"
reporter = "lognd"
created = "2027-01-01T00:29:49Z"
updated = "2027-01-01T03:01:47Z"

[[acceptance]]
text = "Given a grimble.toml whose [[evidence.runner]] table is malformed, when grimble check runs, then VMOD026 fires at error severity naming what to fix in grimble.toml, and a valid table or no table is clean"
bound = true
+++

Surface the fail-closed refusal in grimble-bind runner::load as a real finding instead of a warning log.
