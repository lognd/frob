+++
id = "01M9R5GQDX3XAD6PBQ11BJS961"
title = "grimble flow producer/consumer naming a Java method gives SYS009 'binds no code' with no hint the symbol did not resolve"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T16:59:28Z"
updated = "2026-12-15T15:32:43Z"
labels = ["no-story", "no-criteria"]
+++

Pilot21. flow order : web -> api { producer "web/src/App.tsx"; consumer "api/src/main/java/shop/OrderService.java::OrderService.total"; } yields 'SYS009 the consumer end of flow/order binds no code while the other end does'. The message never says the bound symbol was not found (java F1 has no method symbols); binding to ::OrderService (class) works. Same for ::OrderService::total. Expected a finding naming the unresolvable symbol, at the producer/consumer line. Also a flow web(TSX) -> api(Java) over HTTP has no meaningful way to bind both ends, and SYS013 'edge web/src/App.tsx -> react cannot be placed between owners' stays unresolved forever for any React import (a package import with no owner).
