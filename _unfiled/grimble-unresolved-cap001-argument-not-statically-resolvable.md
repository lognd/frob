+++
id = "01M9R5GR0QDFZ81K5WJ0X6FGN5"
title = "grimble unresolved CAP001 (argument not statically resolvable) is a required gate failure labelled 'node below trusted' though the node is trusted, with raw WARN and no remedy"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T16:59:29Z"
updated = "2026-12-15T15:32:34Z"
labels = ["no-story", "no-criteria"]
+++

Pilot21. node api : trusted with 'may net.connect("mail.example.com") at "...OrderService.java::OrderService"' and code new URL("http://mail.example.com/send?u=" + user).openStream(). grimble check prints 'unresolved CAP001 net.connect ... argument that cannot be resolved statically' and under frob check it is marked [required: evaluation-failed: CAP001: an unresolved use or edge in a node below trusted is not a pass] although the node is declared trusted. A raw tracing line also appears on stderr: 'WARN gob_check::repo: evaluation failed; group result not cached group="repo:binding"'. No remedy says how to make the host resolvable (constant? drop the host argument from the grant?). Expected: wording matching the node's trust level, a remedy line, no raw log line for a normal finding.
