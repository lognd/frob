---
id: capabilities
title: Say what a node may do
status: built
next: first | Your first model
defs: c51f7697c5032d00
---

A node owns files and says which capabilities its code may use. Nothing is allowed unless it is granted, so each `may` grant is a decision you can read. This node owns the repository and grants file reads:

```grmb expect=clean
grimble = "2";
module model;
node app : trusted {
  clearance Public;
  owns "src/**";
  owns "design/**";
  owns "grimble.toml";
  owns ".gitignore";
  may fs.read because="reads the notes file";
}
```

The same model without the grant fails closed, because the code reads a file and no grant covers it:

```grmb expect=fire rule=CAP001
grimble = "2";
module model;
node app : trusted {
  clearance Public;
  owns "src/**";
  owns "design/**";
  owns "grimble.toml";
  owns ".gitignore";
}
```

Code that no node owns and that uses a capability is also CAP001. Run `grimble explain CAP001` for the rule page. A use you accept for now is an `accept` with an owner and an expiry, never a silent pass.
