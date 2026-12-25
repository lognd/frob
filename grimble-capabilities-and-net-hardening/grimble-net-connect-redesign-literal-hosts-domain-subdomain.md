+++
id = "01M8MA2ZZ2YCVVNBQFEXSV6HDE"
title = "grimble: net.connect redesign: literal hosts, ** domain+subdomain, any + accept for open form"
type = "bug"
category = "todo"
priority = "high"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-11-29T18:46:42Z"
updated = "2026-12-25T14:48:30Z"
labels = ["no-story"]
+++

F6, F9, F10 (~VXG6BM5). A bare may net.connect is refused under a new MDL id. The open form is host="*"; it takes no until= (D44), a dated open host is an accept. (no parent story: found by security audit 16, report at the notes `audit-16`.)

Why this text is new: MDL035 is now mdl-planned-landed (rules/mdl035.rs). A grant takes no `until=` (D44, MDL013; LANGUAGE.md net grants). netconnect-design.md is not on dev-next. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
