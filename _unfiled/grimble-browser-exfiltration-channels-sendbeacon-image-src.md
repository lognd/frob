+++
id = "01M9NEGAA5X7V8Z48MEW1SV6NS"
title = "grimble: browser exfiltration channels (sendBeacon, Image src, script element, Worker, window.open, location.href, RTCPeerConnection) are not net.connect"
type = "bug"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T15:38:49Z"
updated = "2026-12-23T07:11:51Z"
persona = "a maintainer of a TypeScript web app"
capability = "see net.connect for every browser network sink"
outcome_text = "a node without a net grant cannot exfiltrate through an Image beacon"

[[acceptance]]
text = "Given an unowned or no-grant TS file calling navigator.sendBeacon or new Image().src = url, When grimble check runs, Then CAP001 net.connect fires"
bound = false
+++
