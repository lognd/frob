+++
id = "01MAP70PQPAE142317S0H7YXF5"
title = "grimble check loses flow endpoints on the CLI path: FLOW014/FLOW015 never fire and FLOW008 says no flow joins a pair that has one"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-25T09:02:54Z"
updated = "2026-12-25T09:02:54Z"
labels = ["standalone"]

[[acceptance]]
text = "A CLI grimble check on the FLOW014 fixture fires FLOW014; a tutorial fence can show FLOW014 and FLOW015; tests prove it, and FLOW008 no longer claims no flow joins a pair that has one"
bound = false
+++

Standalone: A tutorial builder tried a dozen model variants in the tutorial sandbox through the CLI and saw no FLOW014 or FLOW015, and FLOW008 'no flow joins them' for a pair that has a flow, while grimble_bind::bind called directly fires FLOW014 on an equivalent model (and on the FLOW014 mdtest fixture). So flow endpoints are lost somewhere between CLI model loading and bind.
