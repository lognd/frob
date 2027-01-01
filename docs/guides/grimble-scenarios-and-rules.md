# grimble: planning scenarios and writing your own rule

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** user

Tutorial (Diataxis: learning). Two jobs that [grimble.md](grimble.md) does not
walk through. First you will model one user job as a scenario and read it back
as prose and as a verification trace. Then you will write a rule of your own
in GRL, the rule language, and run it. It takes about fifteen minutes and needs
`git` and `grimble` ([install](../../README.md#install)). Start from the
repository of [grimble.md](grimble.md): `git init`, `grimble init`, a
`src/lib.rs`, and a model that owns it.

## Words you need

A **system** is the thing you build. An **actor** is a role that uses it, a
**goal** is a job that role does, a **step** is one thing done toward it and a
**scenario** is an ordered walk through steps that realizes a goal. An **impl**
binds a step to the code or test that does it. Planning entities are described
in [use-case-modeling.md](../design/grimble/use-case-modeling.md).

## 1. Model a scenario

Give the library a function and a test that proves it:

```text
/// Pay.
pub fn pay() -> u32 {
    1
}

#[cfg(test)]
mod tests {
    #[test]
    fn pays() {
        assert_eq!(super::pay(), 1);
    }
}
```

Then write the model. The planning part is the system, the goal, the steps and the
scenario; the two nodes at the end keep the ordinary ownership rules satisfied:

```text
grimble = "2";
module model;

/// The shop.
system shop;

system shop {
  on_fault terminate {
    verified_by "src/lib.rs::pays";
  }
}

/// A person who buys.
actor customer : human;

goal customer {
  buy {
    verified_by "src/lib.rs::pays";
  }
}

scenario checkout satisfies customer.buy {
  customer.pays
     -> system.charge
     -> end ok;
  verified_by "src/lib.rs::pays" for system.charge.ok;
}

/// The customer pays.
step customer.pays {
  in scenario checkout {
    in node app;
    cli "pay";
    verified_by "src/lib.rs::pays";
  }
}

/// The shop charges the card.
step system.charge {
  in scenario checkout {
    in node app;
    handler "src/lib.rs::pay";
    verified_by "src/lib.rs::pays";
  }
}

node app : trusted {
  owns "src/**";
}

node store : trusted {
  clearance Public;
  owns ".gitignore";
  owns "design/**";
  owns "grimble.toml";
}
```

The scenario `checkout` satisfies the goal `customer.buy` and walks two steps.
The body of a step is its impl; `in scenario checkout { ... }` binds code to one
scenario (a body written directly in the step serves every scenario). Every
step used needs an impl, every impl a realization (`cli` for a human step,
`handler` for a system step) and its own `verified_by`; every goal needs
evidence too. Leave one out and the check names it: a step with no impl is
`PLAN003`, a goal or scenario with no `verified_by` is `PLAN005`, and an arm no
test covers is `PLAN006`. `grimble check --text` on this model passes.

## 2. Read a scenario as prose

```text
grimble scenario show --prose checkout --text
```

```text
1. Customer pays.
2. System charge.
3. The scenario ends successfully.
```

`scenario show --prose` renders the steps as numbered English, one line per step, for a
product manager or designer who does not read `.grmb`. The scenario is named by
`name` or `system.name`. The sentences are made from the step names, so choose
names that read as actions.

## 3. Trace its verification

```text
grimble scenario trace checkout --text
```

```text
shop.checkout [verified]
  goal customer.buy
    step customer.pays (bound)
    step system.charge (bound)
  verified_by clauses: 1
```

`scenario trace` walks from the goal down to the steps and says what is proven.
`[verified]` means the scenario has a resolving `verified_by`; `[unverified]`
means it has none. `(bound)` on a step means an impl binds it to code and
`(unbound)` means none does. Delete the two `impl` blocks and `verified_by`
lines and run it again to watch all three change.

## 4. Write a rule

Add a function that the rule should object to, after a blank line at the end of
`src/lib.rs`:

```text
/// Read the flag.
pub fn flag() -> String {
    std::env::var("FLAG").unwrap_or_default()
}
```

Say which line it is, then scaffold a rule from that line. Here the call is on
line 16 of `src/lib.rs`:

```text
grimble rule new ENV001 --from src/lib.rs:16 --text
```

This writes `rules/ENV001.grl`, whose pattern is the call at that spot with its
arguments generalized to `$$$ARGS`. Open it. It holds, in order: the `lang`, a
`find` that binds a name to a pattern, a `report` that says what the finding
says, a `fire` example (code the rule must flag, marked `//~ error`), a
reminder to add a `clean` example, and an `explain` page.

## 5. Make it compile and pass

The scaffold does not compile yet. A rule must carry a `clean` example, code it
leaves alone, so that a rule that fires on everything cannot pass:

```text
grimble rule check --text
```

```text
error[E-NEGATIVE]: rule files do not compile
rules/ENV001.grl:1:1: error GRL011 rule `ENV001` has no `clean` example
```

Edit `rules/ENV001.grl` to say what you mean:

```text
rule ENV001 "no-var" {
  lang rust

  find v: `std::env::var($$$ARGS)`
  report v "read configuration through the Config type, not the environment"

  example fire """
    std::env::var("FLAG").unwrap_or_default()        //~ error
  """

  example clean """
    fn flag(config: &Config) -> bool { config.flag }
  """

  explain """
    Reading the environment deep in the code hides a dependency.

    ## Remedy
    Read the variable once at startup and pass the value in.
  """
}
```

Now the loop is `grimble rule test`, `grimble rule check` and `grimble rule
fmt`:

```text
grimble rule test --text
```

```text
ENV001  fire   ok (1 finding on line 1)
ENV001  clean  ok
```

`rule test` runs every example and exits 1 when one fails. `rule check` prints
each rule's cost class and prefilter and exits 1 on a compile error. `rule fmt`
rewrites a file to the canonical layout, and `rule fmt --check` only reports.
Pass a path to any of them to work on one file.

## 6. Run it on the repository

Your rules need no registration: every `rules/**/*.grl` file next to
`grimble.toml` runs in `grimble check`. The model must own the new directory, or
the check reports `SYS001`, so add `owns "rules/**";` to the `store` node. Then:

```text
grimble check --text
```

```text
src/lib.rs:16:5: error ENV001 read configuration through the Config type, not the environment
```

If a rule does not fire where you expect, ask it why:

```text
grimble rule why ENV001 src/lib.rs:16 --text
```

`rule why` lists the candidates at that spot and the first clause that fails;
here it prints `outcome: fire`. If the rule has `[machine]` fixes,
`grimble rule fix ENV001 src/lib.rs --dry-run` shows the fixed text and
without `--dry-run` rewrites the file. `grimble rule word list` lists the words a rule
may use (kinds, verbs and flags) and suggests the closest one for a typo.

## Where next

[less-common-verbs.md](less-common-verbs.md) has one line for every other
grimble verb, [grimble.md](grimble.md) covers the model and the first rule
families, and the rule language itself is specified in
[grl-spec.md](../design/shared/grl-spec.md).
