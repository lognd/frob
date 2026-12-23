+++
id = "01M9NBAZ71G3DDFKSD2F9A6WAK"
title = "grimble Go: cgo C.system, syscall.Syscall and a function value in a map literal are silently missed"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:28Z"
updated = "2026-12-23T06:55:24Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble reports ffi and effects behind Go function values"
outcome_text = "cgo calls, raw syscalls and map-held os.Remove are denied uses or Unresolved"

[[acceptance]]
text = 'Given import "C" and a C.system call When grimble check runs with no grants Then CAP001 ffi is reported'
bound = false
+++

Repro: import "C" then C.system(nil) (no ffi); syscall.Syscall(0,0,0,0); m := map[string]func(string) error{"x": os.Remove}; m["x"]("a") (no fs.write). Assigning o.Remove to a var and ranging via a closure are caught. Source: docs/audits/grimble-redteam-2026-12d.md
