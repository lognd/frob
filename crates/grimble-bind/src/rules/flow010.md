<!-- mdtest: rule=FLOW010 -->
# FLOW010 flow-mediator-leak

A mediator's surface unit names a type the mediated node owns.

## What it does

Applies to a claim `A depends on B only via C`. Fires once per public unit of `C`'s `surface` whose parameters or return name a type that node `B` owns, and once per unit whose returned `C`-owned type has a public field naming such a type (one level). Rust, Python, TypeScript and TSX signatures are read; an unexported TypeScript unit is not public. A type that cannot be placed is a required Unresolved (`type-unresolved`), never clean: a name no file declares, a name declared in files of different owners, `dyn`, `impl`, a generic parameter, `Any`, a missing Python or TypeScript annotation, `any`, `unknown`, a surface in a language whose signatures are not read, a mediator with no `surface`. The check reads the whole surface of the mediator, not only the units a crossing edge reaches.

## Why it matters

A mediator that hands `B`'s own type to `A` couples the two through field access and pattern matching, which no call or import edge shows. The claim says the dependency goes through `C`, and the type says it does not.

## Remedy

Return a type `C` owns (a DTO). Or, if `A` may know `B`'s shape, drop the claim and declare `A reads B`.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb config="sigleak"
grimble = "2";
module m;
node web : trusted { kind component; owns "web/**"; }
node api : trusted { kind component; owns "api/**"; surface "api/facade.py::*"; }
node db : trusted { kind component; owns "db/**"; }
node d : trusted { owns "design/**"; }
flow w : web calls api { sends Public; }
claim c { web depends on db only via api; }
```

### Clean case 2

```grmb expect=clean file=design/m.grmb config="sigtwin"
grimble = "2";
module m;
node web : trusted { kind component; owns "web/**"; }
node api : trusted { kind component; owns "api/**"; surface "api/facade.py::*"; }
node db : trusted { kind component; owns "db/**"; }
node d : trusted { owns "design/**"; }
flow w : web calls api { sends Public; }
claim c { web depends on db only via api; }
```
