+++
id = "01M9NBAHWW1HAJ12ZN8B7DEW9J"
title = "grimble Rust: <Command>::new(..).status() (qualified-path call) and spawn on a Command parameter are silently missed"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:14Z"
updated = "2026-12-23T06:58:52Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble reports process.spawn in Rust however the Command is named"
outcome_text = "the qualified-path form and a Command received as a parameter are process.spawn uses or Unresolved"

[[acceptance]]
text = "Given <std::process::Command>::new(x).status() When grimble check runs with no grants Then CAP001 process.spawn is reported"
bound = false
+++

Repro: fn a(){ let _ = <std::process::Command>::new("a").status(); } and fn b(c:&mut std::process::Command){ let _ = c.spawn(); }. Neither yields CAP001 process.spawn (Command::new(..) is caught). Source: docs/audits/grimble-redteam-2026-12d.md
