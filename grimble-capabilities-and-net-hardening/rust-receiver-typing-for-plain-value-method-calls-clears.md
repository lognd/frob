+++
id = "01M9ZPRRQCCV141HEAHC58VZSP"
title = "Rust receiver typing for plain-value method calls: clears unresolved-edge env.read, process.spawn, thread and net.connect accepts"
type = "chore"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-16T15:15:39Z"
updated = "2026-12-23T11:23:59Z"
+++

The binder cannot type the receiver of calls such as .get, .len, .push, .iter, .path and .collect on std, toml and Vec values, so CAP001 matches them to unrelated effect leaves (gob-cli env var_os, gob-exec Command::new and thread spawn, net get). Resolve those receivers. Delete once the resolver types them: the 29 crunk env.read accepts, the 5 net.connect accepts (crunk rename.rs, frob-land train_state.rs, frob-release bump.rs, gob-dev main.rs and ci.rs), the thread accept at grimble rule_cmd.rs and the process.spawn accept at grimble rule_cmd.rs in design/model.grmb.
