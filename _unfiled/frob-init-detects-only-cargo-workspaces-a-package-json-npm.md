+++
id = "01M9G9THBJPNAGHQXKHDSK2FTJ"
title = "frob init detects only cargo workspaces: a package.json (npm/pnpm) workspace is not reported or configured"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR67NSPJH9BMN0FYNVP8Y"
reporter = "lognd"
created = "2026-12-10T15:40:49Z"
updated = "2026-12-23T04:10:13Z"
+++

Already satisfied at 843c7e0790: init detects npm/yarn (array and packages object) and pnpm-workspace.yaml workspaces and expands members (crates/frob/src/init/detect.rs). Verified on the ts-monorepo pilot (frob init reports workspace: npm package.json with 2 member(s)). Closing as done.
