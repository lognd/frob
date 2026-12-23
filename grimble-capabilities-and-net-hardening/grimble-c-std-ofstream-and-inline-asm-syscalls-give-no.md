+++
id = "01M9P03TX0HKYYQX3DKMPTAW0Z"
title = "grimble: C++ std::ofstream and inline asm syscalls give no finding; Go cgo C.system, sql.Open, os.Exit, stdio and crypto/rand give none"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T20:46:34Z"
updated = "2026-12-23T07:12:10Z"
labels = ["grimble", "redteam"]

[[acceptance]]
text = "std::ofstream/ifstream are fs.write/fs.read; asm volatile syscall is unsafe or ffi"
bound = false

[[acceptance]]
text = "Go C.system(C.CString(..)) is process.spawn; sql.Open and rpc.Dial are net.connect; golang.org/x/sys/unix.Exec is process.spawn; zip.OpenReader and filepath.Walk are fs.read"
bound = false
+++

Measured c09 c13 g14 g13 a17 a25 a36 a39 a40. Go os.Exit/log.Fatal, fmt.Print and unsafe.Pointer were judged out of vocabulary in 12d, not refiled.
