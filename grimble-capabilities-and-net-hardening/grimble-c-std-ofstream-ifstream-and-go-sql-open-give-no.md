+++
id = "01M9P03TX0HKYYQX3DKMPTAW0Z"
title = "grimble: C++ std::ofstream/ifstream and Go sql.Open give no finding"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T20:46:34Z"
updated = "2026-12-25T14:46:49Z"
labels = ["grimble", "redteam"]

[[acceptance]]
text = "std::ofstream is fs.write and std::ifstream is fs.read"
bound = false

[[acceptance]]
text = "Go sql.Open is net.connect"
bound = false
+++

Measured c09 c13 g14 g13 a17 a25 a36 a39 a40. Go os.Exit/log.Fatal, fmt.Print and unsafe.Pointer were judged out of vocabulary in 12d, not refiled.

Why this text is new: Go C.system, rpc.Dial, unix.Exec and zip.OpenReader are attributed since commit 17c49d1d7a9, and inline asm is `unsafe` since 159210d8f4f. The same code says `filepath.Walk` stays out of the vocabulary, as judged earlier. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
