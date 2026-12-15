+++
id = "01M9PV5Z0Z3Y3XYVP4DBKT1VY2"
title = "SYS013 forces a flow from every test node to each node it calls, and each such flow then fails SYS004 and SYS016 so a model with tests cannot be clean"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-13T04:39:36Z"
updated = "2026-12-15T15:38:01Z"
labels = ["no-criteria"]
+++

Pilot repro: tests/test_api.py imports shortener.api, store and cli. If tests are owned (by any node, including a node with kind test) check gives SYS013 'N edge(s) from node/suite to node/api with no flow between them'. Declaring flow t_api : suite -> api then gives SYS004 'flow without code' (bind test symbols as producer, then SYS003 end-owner or no step) and SYS016 'flow exercised by no step use or waypoint hop'; a step cannot exercise a test flow. Leaving tests unowned gives SYS001 error. Only escape is turning rules off. Expected: test-owned code (kind test) is exempt from SYS013 or its flows exempt from SYS004/SYS016, or docs say how to model it. SYS013 docs never mention tests.
