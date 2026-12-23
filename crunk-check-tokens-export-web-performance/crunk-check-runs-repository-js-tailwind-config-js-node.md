+++
id = "01M9R5FJNNZG9SGN75075G7HWS"
title = "crunk check runs repository JS (tailwind.config.js, node_modules/tailwindcss) via node by default; breaks clone-and-check no-repo-code invariant"
type = "security"
category = "todo"
priority = "high"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-13T16:58:50Z"
updated = "2026-12-23T18:35:06Z"
+++

Code path: crates/crunk-spec/src/table.rs TailwindEngine default = Node; crates/crunk-tailwind/src/runtime/exec.rs spawns 'node helper.mjs' with cwd=project root; crates/crunk-tailwind/node/helper.mjs does createRequire(projectRoot/package.json) then require('tailwindcss/...') and loadConfig(configPath), so a hostile repo's tailwind.config.js, node_modules/tailwindcss or v4 CSS plugins execute arbitrary JS. Only guard is notice::first_run, which prints text and does not block; CRUNK_QUIET_EXEC_NOTICE=1 silences it. frob check runs crunk as a sibling so CI and clone-and-check reach it, contradicting docs/design/shared/security.md invariant that clone-and-check runs no repository native code. Fix idea: default to static engine unless user/base-ref-trusted opt-in.
