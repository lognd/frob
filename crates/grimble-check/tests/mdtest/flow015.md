<!-- mdtest: rule=FLOW015 -->
# FLOW015 flow-skew-unsafe

The shape of a wire contract changed in a way its declared compat does not survive, or changed without a new version.

## What it does

Judges each `sends` or `returns` direction of a wire flow (an object of kind `store`, `queue`, `cache` or `external`) whose contract writes `versioning(compat=backward|forward|full)`. The live members of the contract's `shape "path::Type"` are diffed, member by member, against the pin that `grimble ack contract/NAME` recorded in `grimble.lock` (`[[contract_pin]]`). A required member added breaks `backward`. A required member removed or renamed breaks `forward`. An optional member becoming required breaks `backward`; required becoming optional breaks `forward`. `full` breaks on both. An optional or defaulted member added or removed is clean. Any shape change while `current` is unmoved is `unversioned`. It is Unresolved, and gates the run, when the shape's language is not Rust or Python (`fidelity`), when a member changed type in any way but gaining or losing an outer `Option`/`Optional` (`diff-unknown`), when the shape cannot be read, or when the contract has no pin yet (`no-pin`). A `compat` of `none` or none at all is FLOW014's finding. A window `accept FLOW015 on FLOW ticket=T owner=ID until=DATE because="..."` records a reviewed reason.

## Why it matters

Two ends deployed apart meet in versions nobody tested together, and what is persisted outlives every deploy. A required field added to a type that old data lacks, or removed from one an old reader needs, is a runtime failure that no compiler on either side sees.

## Remedy

Make the added member optional or defaulted (`Option<T>`, `#[serde(default)]`, a Python default), or keep the removed one. When the change is intended, move `current` in the contract's `versioning`, then run `grimble ack contract/NAME --reason "..."` to record the new shape. Run `grimble explain FLOW015` for this page.

## Examples

### Fires case 1

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node db : trusted { kind store; }
node d : trusted { owns "design/**"; }
flow f : a writes db { sends Row contract c; }
contract c { shape "a/lib.py::Row"; versioning(scheme=semver, current="1.0.0", compat=backward); }

=== a/__init__.py
=== a/lib.py
class Row:
    id: int
```

### Clean case 2

```text expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node db : trusted { kind store; }
node d : trusted { owns "design/**"; }
flow f : a writes db { sends Row contract c; }
contract c { shape "a/lib.py::Row"; versioning(scheme=semver, current="1.0.0", compat=none); }

=== a/__init__.py
=== a/lib.py
class Row:
    id: int
```
