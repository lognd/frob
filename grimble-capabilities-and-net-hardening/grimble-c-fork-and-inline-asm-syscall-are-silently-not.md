+++
id = "01M9NBB156AE6SADGK58P95W9A"
title = "grimble C: fork() and inline asm syscall are silently not process.spawn or ffi uses"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:30Z"
updated = "2026-12-23T08:02:36Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble reports process creation and raw syscalls in C"
outcome_text = "fork and asm volatile syscall are denied uses or Unresolved"

[[acceptance]]
text = "Given a C function calling fork() When grimble check runs with no grants Then CAP001 process.spawn is reported"
bound = false
+++

Repro: void a(void){ fork(); } void b(void){ asm volatile("syscall"); }. Neither yields CAP001. system, popen, exec* are caught. Source: docs/audits/grimble-redteam-2026-12d.md
