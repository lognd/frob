<!-- mdtest: rule=STAB001 -->
# STAB001 arch-unstable-dependency

A crate depends on a crate that is less stable than itself, by more than the instability delta.

## What it does

Builds the crate graph from the Cargo manifests (path and workspace dependencies between the repository's own crates; `[dev-dependencies]` are ignored). For each crate it counts Ca (crates that depend on it) and Ce (crates it depends on) and computes the instability I = Ce / (Ca + Ce): 0 is a crate everything leans on and that leans on nothing, 1 is a crate nothing leans on. Martin's stable-dependencies principle says a dependency should point toward stability, so an edge A to B is reported when I(B) > I(A) + delta.

The instability delta is delta = max(0.10, 1 / (Ca(A) + Ce(A))). Martin gives no threshold for the comparison. This delta makes a finding survive the removal of any single edge of the dependent: one more or one fewer dependency changes I(A) by about 1 / (Ca + Ce), so a gap smaller than that could be flipped by one import. The floor of 0.10 keeps large crates from reporting noise. Each finding names both crates with their Ca, Ce and I, the gap, and the delta, and is anchored at the manifest of A. The manifests state the edges exactly, but the thresholds are not yet calibrated against real repositories, so a finding never gates the check: it is a non-required Unresolved (reason `unstable-dependency`) that a developer reads and either fixes or accepts with a reason.

The same judgement runs on the model's nodes: a declared flow makes its subject node depend on its object node (the dependency graph `never A depends on B` claims are decided on), and the node edges get the same I and delta. A node finding is anchored at the dependent node's model file, its anchor is `stab-node/A->B`, and it is the same non-required Unresolved.

## Why it matters

A crate that is easy to change (high I) and is depended on by a stable one drags the stable crate into its churn; a trust or core crate that depends on a CLI crate is the typical surprise.

## Remedy

Move the part of B that A needs into a crate that is at least as stable as A, or invert the dependency behind a trait in A. If the edge is deliberate, adopt it in `frob-baseline.toml` with the reason.

## Examples

### Fires case 1

```toml expect=fire file=app/Cargo.toml config="unstable"
[package] # unresolved[unstable-dependency]: "less stable"
name = "app"
version = "0.1.0"
edition = "2021"

[dependencies]
core = { path = "../core" }
```

### Clean case 2

```toml expect=clean file=app/Cargo.toml config="stable"
[package]
name = "app"
version = "0.1.0"
edition = "2021"

[dependencies]
core = { path = "../core" }
```
