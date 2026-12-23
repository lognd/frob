+++
id = "01M9PV62540MDA1NJSTQ99M70V"
title = "A multi-file model has no documented path: MDL019 says add use, MDL011 then says only the root declares module, MDL000 then asks for part of"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01M67VDQ8WGS0SYG4J4NFXNQJE"
reporter = "lognd"
created = "2026-12-13T04:39:39Z"
updated = "2026-12-23T03:40:31Z"
+++

Repro: second file design/plan.grmb with 'module plan;' -> MDL019 'reachable from no model root; add use PATH'. After adding use "plan.grmb"; in model.grmb: MDL011 'included file declares module; only the root does' (no remedy). Delete the module line: MDL000 'expected module NAME; or part of NAME; after the version header'. Only then does 'part of model;' work. docs/guides/grimble.md never mentions part of; the MDL011 message and MDL019 remedy should name it. Also design/plan.grmb needed a top-level 'system NAME {}' otherwise MDL031 which is only in the grammar doc.
