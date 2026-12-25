# 08. Migrating a v1 rule to the v2 surface

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** rule author

GRL v2 (slice S17) changes how a rule is written, not what it means. The v1 spellings still parse and check, so a
migration is optional and can go one rule at a time. This guide shows each change as a v1 block and a v2 block that
mean the same thing. Every `grl` block below is a whole rule with its own examples, and the integration test
`crates/gob-plan/tests/it/migration_guide.rs` parses, checks and runs all of them: a block tagged `v1` and its
`pair` partner tagged `v2` must both pass, which is what makes them equivalent on their examples. Prose and the
tests cannot drift apart without the test failing.

## 1. The rule shape: `for` plus `forbid` or `require`

v1 binds with `find`, narrows with `where`, and reports when every clause holds, so a missing thing is written `no`. v2 names the thing a rule looks at once
(`for`), then states the policy as a sentence: `forbid` what must not hold, `require` what must.

```grl v1 pair=marker
rule MIG001 "bare-marker" {
  lang *
  severity error

  find c: comment where c.text ~ /\bTODO\b/
  no d: directive "todo" where d adjoins c
  report c "bare work marker: add `frob:todo <ulid>`"

  example fire rust """
    // TODO tidy this              //~ error
  """
  example clean rust """
    // frob:todo 01J9QKX3M8Z4T7N2V5B6C0D1E2
    // TODO tidy this
  """
  example notapplicable json """
    { "note": "TODO" }
  """
  explain """
    A work marker with no ticket is work nobody owns.
    ## Remedy
    File a ticket and put `frob:todo <ulid>` on the marker's line or the line above.
  """
}
```

```grl v2 pair=marker
rule MIG001 "bare-marker" {
  lang *
  severity error

  for c: comment
  forbid c.text ~ /\bTODO\b/ and no d: directive "todo" where d adjoins c
  report c "bare work marker: add `frob:todo <ulid>`"

  example fire rust """
    // TODO tidy this              //~ error
  """
  example clean rust """
    // frob:todo 01J9QKX3M8Z4T7N2V5B6C0D1E2
    // TODO tidy this
  """
  example notapplicable json """
    { "note": "TODO" }
  """
  explain """
    A work marker with no ticket is work nobody owns.
    ## Remedy
    File a ticket and put `frob:todo <ulid>` on the marker's line or the line above.
  """
}
```

How to translate, clause by clause:

| v1 | v2 |
|---|---|
| `find c: K where P` then `no d: ... where Q` | `for c: K` then `forbid P and no d: ... where Q` |
| `find c: K where P` then `where not R` | `for c: K` then `forbid P and not R` |
| `find c: K` then `no d: ... where Q` (the rule fires when nothing matches) | `for c: K` then `require some d: ... where Q` |

A clause either forbids or requires, never both (GRL020, not yet enforced by the checker). `report` and `fix` stay
as they are and still name the `for` variable.

## 2. Anchoring: every quantified variable relates to something

A v2 rule (one with a `for` clause) must tie each variable it introduces to something already in scope. A bare
`require some c: call` asks "is there any call anywhere", which is almost never meant, and is GRL021. Add the
relation.

```grl v1 pair=anchor
rule MIG002 "function-must-log" {
  lang rust
  severity error

  find f: function
  no c: call where c inside f and c.callee == "log"
  report f "a function must call `log`"

  example fire rust """
    fn a() {}                      //~ error
  """
  example clean rust """
    fn a() { log(); }
  """
  explain """
    A function that never logs leaves no trace of what it did.
    ## Remedy
    Call `log` in the function.
  """
}
```

```grl v2 pair=anchor
rule MIG002 "function-must-log" {
  lang rust
  severity error

  for f: function
  require some c: call where c inside f and c.callee == "log"
  report f "a function must call `log`"

  example fire rust """
    fn a() {}                      //~ error
  """
  example clean rust """
    fn a() { log(); }
  """
  explain """
    A function that never logs leaves no trace of what it did.
    ## Remedy
    Call `log` in the function.
  """
}
```

`where c inside f` is the anchor. Without it the checker reports GRL021 and suggests one.

## 3. What did not change

- `lang`, `severity`, `scope`, `knob`, `report`, `note`, `fix`, `example` and `explain` keep their v1
  meaning and spelling. `reads` and `def` do not: `let` replaces `def`, and typed tables replace `reads`
  (04-surface-syntax.md, reserved words).
- `reaches ... via ... within N` keeps its budget reading: running out of budget is Unknown, never No.
- Three-valued outcomes and polarity are the same; `forbid` is the P+ reading and `require` the P- reading of the
  same clause, so a migrated rule keeps its outcome on every example.

## 4. Errors a migration can hit

The v2 checks that exist today. The full table, with the codes still reserved, is in section 10 of
[grl-spec.md](../grl-spec.md).

| code | you wrote | do this |
|---|---|---|
| GRL021 | a `some`, `no` or `all` variable related to nothing in scope | relate it to the `for` variable, as in section 2 |
| GRL022 | the two sides of an `or` introduce different variables | introduce the same variables on both sides, or lift one out |
| GRL023 | a variable used before its clause | move its `find` or quantifier above the use |
| GRL024 | `def`s that call each other through a `no` | break the cycle or merge the defs |
| GRL025 | a join wider than the cap, or a closure with no `within` | name the middle with `def` or add `within N` |
| GRL026 | a `lattice` that is not a chain | write each lattice once, lowest member first |
| GRL029 | a `[machine]` fix that uses one capture twice, or two that overlap | one capture per place, or mark one `[maybe-incorrect]` |
| GRL034 | a `reaches` path that repeats a repetition (`calls+*`) or a branch | one `*`, `+` or `?` per step, each branch once |

## 5. Not done in this slice

See the S17 status paragraph in [07-roadmap.md](07-roadmap.md).
