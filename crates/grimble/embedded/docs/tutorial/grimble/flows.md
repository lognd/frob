---
id: flows
title: Say which nodes talk
status: built
next: usecases | Say why, as goals
defs: 45993b6306312243
---

A flow says that one node depends on another and what crosses between them. The subject depends on the object: `flow f : a writes b` moves data from a to b. The verbs are calls, reads and writes, and a writes flow has a sends line that names the label of what crosses, which is checked against the clearance of the receiving node (FLOW001). Declare the flow as `flow f : n1 writes n2 { sends Public; }` beside the two nodes. Without it, a scenario hop from a step in one node to a step in the other is the error SYS015, because a hop needs a flow that carries its data:

```grmb expect=fire rule=SYS015
grimble = "2";
module model;
node n1 : trusted { owns "src/**"; clearance Public; }
node n2 : trusted { owns "design/**"; owns "grimble.toml"; owns ".gitignore"; clearance Public; kind store; }
system s {
  actor a : human;
  actor b : human;
  step a.one;
  step b.two;
  scenario t { a.one -> b.two => { ok -> end ok; } }
  impl a.one for t { in node n1; }
  impl b.two for t { in node n2; }
}
```

Direction matters: a flow that moves data the wrong way between the two nodes is still reported. Code that imports or calls across two nodes with no flow between them is SYS013. Run `grimble explain SYS015` for the rule page. Claims that promise what the flows must never allow are taught in `grimble tutorial claims`.
