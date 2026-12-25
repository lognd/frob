+++
id = "01M9NBAZ71G3DDFKSD2F9A6WAK"
title = "grimble Go: syscall.Syscall and a function value in a map literal are silently missed"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:28Z"
updated = "2026-12-25T14:45:54Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble reports ffi and effects behind Go function values"
outcome_text = "cgo calls, raw syscalls and map-held os.Remove are denied uses or Unresolved"

[[acceptance]]
text = "Given a syscall.Syscall call When grimble check runs with no grants Then CAP001 is reported or the use is Unresolved"
bound = false

[[acceptance]]
text = "Given os.Remove held in a map literal and called from it When grimble check runs with no grants Then CAP001 fs.write is reported or the use is Unresolved"
bound = false
+++

Repro:  syscall.Syscall(0,0,0,0); m := map[string]func(string) error{"x": os.Remove}; m["x"]("a") (no fs.write). Assigning o.Remove to a var and ranging via a closure are caught. Source: docs/audits/grimble-redteam-2026-12d.md

Why this text is new: C.system is in the Go vocabulary (commit 17c49d1d7a9, test go_cgo_rpc_unix_exec_and_zip_open_are_attributed). No row for syscall.Syscall exists. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
