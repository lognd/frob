+++
id = "01M9R5GPVRPV6929Q6M1DQDKNX"
title = "grimble CAP001 suggested grant path (OrderService::notify) does not resolve for Java; applying it verbatim leaves CAP001 and adds CAP002"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T16:59:28Z"
updated = "2026-12-15T15:37:11Z"
labels = ["no-story", "no-criteria"]
+++

Pilot21 (Java+TSX shop project in C:/t/pilot21/shop). grimble check says: narrowest grant: may net.connect("<host>") at "api/src/main/java/shop/OrderService.java::OrderService::notify". Pasting that grant verbatim into node api: CAP001 stays (still 'no grant') and a new CAP002 'grants net.connect but no use is observed' appears, because the Java adapter (F1) defines no method symbols. Also 'grimble why FILE::OrderService.load' and '::OrderService.total' (the form frob check COV001 prints and the owner lines list) fail with E-USAGE 'defines no OrderService.load'; only the class-level 'FILE::OrderService' resolves. Three different symbol spellings (:: vs . vs class-only) are in play and the suggestion emits one that cannot work. Expected: suggest a grant path that resolves (class level for F1 languages), or say methods are not addressable below F2.
