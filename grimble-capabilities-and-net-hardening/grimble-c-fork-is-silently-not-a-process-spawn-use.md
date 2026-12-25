+++
id = "01M9NBB156AE6SADGK58P95W9A"
title = "grimble C: fork() is silently not a process.spawn use"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:30Z"
updated = "2026-12-25T14:44:30Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble reports process creation and raw syscalls in C"
outcome_text = "fork and asm volatile syscall are denied uses or Unresolved"

[[acceptance]]
text = "Given a C function calling fork() When grimble check runs with no grants Then CAP001 process.spawn is reported"
bound = false
+++

Repro: void a(void){ fork(); } void b(void){ asm volatile("syscall"); }. Neither yields CAP001. system, popen, exec* are caught. Source: docs/audits/grimble-redteam-2026-12d.md

Why this text is new: Inline asm in C and C++ is reported as `unsafe` since commit 159210d8f4f. `fork` is still in no C row of capvocab.rs, and the one criterion is about fork. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
