---
id: guarantees
title: Promise what survives an outage
status: planned
slice: L12, L13
next: vmodel | Trace a need down to a design
defs: 37d42a49739267b9
---

This topic is planned, not built, so it holds no runnable example. Two sentences will let a model promise things about failure and deployment. The first says a goal still works when a node is down, and the second says two nodes are released together as one deployable. The parser reads both today, and `grimble check` refuses each one on purpose with MDL000 and the slice that will build it. Write one before then and the model fails; nothing is silently ignored:

```text
grimble = "2";
module model;
node app : trusted {
  clearance Public;
  buy survives store;
  ships with store;
}
```

```text
design/model.grmb:5:3: error MDL000 `buy survives store` is not built: slice L12 reads it. Delete it until that lands (language-v2.md 8) [not-built]
design/model.grmb:6:3: error MDL000 `ships with store` is not built: slice L13 reads it. Delete it until that lands (language-v2.md 8) [not-built]
```

Until the slices land, state these promises in the design documents and leave them out of the model. Run `grimble explain MDL000` for the rule page. When a slice lands, this page becomes a built page with checked examples.
