+++
id = "01M9P03QYDMMHG35W3KSBFJ39G"
title = "grimble: a dynamic argument under an argument-restricted grant passes the gate"
type = "bug"
category = "done"
outcome = "fixed"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-12-12T20:46:31Z"
updated = "2026-12-15T15:35:57Z"
labels = ["grimble", "redteam", "no-criteria"]

[[acceptance]]
text = "With may net.connect('api.example.com'), urlopen('https://'+h+'/x'), fetch(u) and fetch('//evil.com') (protocol-relative) are an error or a required unresolved, not exit 0"
bound = false

[[acceptance]]
text = "Protocol-relative URLs are parsed for their host"
bound = false
+++

Today these give only a non-required unresolved finding, so the restricted grant can be bypassed by making the argument non-literal.
