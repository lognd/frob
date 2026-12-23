---
id: connect
title: Connect a model to code
status: built
next: vmodel | Trace a need down to a design
defs: d893e54534a60c69
---

A model means something when it points at code. A node does it with `owns`, and the impl of a step does it with a handler clause. Both take a selector: a file glob such as "src/**" or one symbol such as "src/lib.rs::run". This node owns the one function that reads a file, plus the repository's own files, so the check is clean:

```grmb expect=clean
grimble = "2";
module model;
node app : trusted {
  clearance Public; owns "src/lib.rs::run"; owns "design/**"; owns "grimble.toml"; owns ".gitignore";
  may fs.read because="reads the notes file";
}
```

Code that no node owns is outside the model, so no grant or flow covers it. Leave the source out of `owns` and the file is SYS001, and the file read in it is CAP001, because no node owns the code to grant it:

```grmb expect=fire rule=SYS001
grimble = "2";
module model;
node app : trusted { clearance Public; owns "design/**"; owns "grimble.toml"; owns ".gitignore"; }
```

A selector must also match something. A handler that names a symbol that does not exist is SYS004, and so is an `owns` of a symbol that does not exist. A glob that matches no file at all is MDL005 instead. A model that describes nothing real makes every check over it vacuous:

```grmb expect=fire rule=SYS004
grimble = "2";
module model;
node app : trusted {
  clearance Public; owns "src/**"; owns "design/**"; owns "grimble.toml"; owns ".gitignore";
  may fs.read because="reads the notes file";
}
system s { }
goal s { attr dimension = action; buy; }
step s.lands;
scenario sc satisfies s.buy { s.lands -> end ok; }
impl s.lands for sc { handler "src/lib.rs::missing"; }
```

Proof connects the same way: `verified_by` names a test, as the usecases and vmodel topics show. Run `grimble explain SYS004 --text` for a rule page; SYS001 and CAP001 have one too. Binding from language tooling and stricter ownership rules are designed and not built yet, so they are not taught here.
