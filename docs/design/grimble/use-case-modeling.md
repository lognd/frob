# grimble: use-case modeling, a worked example

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** user, contributor | **Implementation:** implemented

One purpose: show how a project models what its users do in grimble's planning layer, using this repository's own `design/usecases/` as the example. The entity grammar is in [grmb-entities.md](grmb-entities.md) and the chain rules are in [planning-semantics.md](planning-semantics.md); this page is the practice.

## The shape

One file per product, each `part of frob_repo` and loaded by `use "usecases/*.grmb";` in `design/model.grmb`:

| file | system | actors |
|---|---|---|
| `design/usecases/frob.grmb` | `frob_product` | adopter, developer, agent, coordinator, release_manager, ci |
| `design/usecases/grimble.grmb` | `grimble_product` | developer, rule_author, reviewer, ci |
| `design/usecases/crunk.grmb` | `crunk_product` | web_author, reviewer, ci |
| `design/usecases/constraints.grmb` | none | `noflow` and `reach` claims between the products |

A system is named `NAME_product` because the model has a single namespace and `frob`, `grimble` and `crunk` are already nodes (MDL001).

## From a user job to evidence

1. An actor is a real role (`actor coordinator : human;`), never a feature.
2. A goal is a job that role does (`goal coordinator.triage_proposal`), with variants when the job has genuinely different routes (`accept`, `decline`; `online`, `offline`). A goal may `requires` another, as `cut_release requires check_readiness`.
3. A step names what the actor does, and its outcome set lists the real refusals of the verb: `step developer.requests_close : { ok, criteria_unbound, fragment_missing, unmerged_branch };`. The outcomes come from the CLI's refusal codes, not from imagination.
4. A scenario realizes one leaf goal and walks the steps with an exhaustive `=>` arm per outcome. A failure arm ends in `end err(...)`.
5. Evidence is `verified_by "path/to/test.rs::test_fn" for step.outcome;`, one test per arm. An arm with no test is PLAN006, so a refusal nobody tests shows up as a finding.

```
scenario decline_a_proposal satisfies coordinator.triage_proposal.decline {
  coordinator.declines => {
    ok => system.moves_proposal -> end ok;
    no_reason => end err(refused);
  }
  verified_by "crates/frob/tests/it/triage.rs::decline_closes_wont_fix_and_duplicate_closes_with_a_link" for coordinator.declines.ok;
  verified_by "crates/frob/tests/it/triage.rs::snooze_needs_a_future_date_and_decline_a_reason" for coordinator.declines.no_reason;
}
```

## What the checker demands

A scoped `grimble check` of this model showed that the planning rules are all errors (the Advisory severity is retired, grmb-rules.md 16.2), so a model is complete only when it carries:

- an `on_fault` policy per system, with fault-injection evidence (AMB001, AMB008): `system frob_product { on_fault terminate { verified_by "..."; } }`. A bare `system NAME;` marker puts a file in the system; the braced block beside it holds the policy.
- evidence on every goal leaf (PLAN005): `online { verified_by "..."; }`. The evidence on a scenario does not count for the goal, and a `verified_by` written directly in the `goal PATH { }` body (outside a variant) is MDL000: put it inside the variant.
- an `impl` for every step a scenario uses (PLAN003), with a realization (PLAN004) of the kind its owner needs (PLAN007: `cli` for a human, `handler` for a `system` or `external` step) and its own `verified_by` (PLAN005).
- an effect on every non-ok arm that ends `end ok` (PLAN012), and no step that no scenario reaches (PLAN014).
- no reserved word as a name (`accept` is one, MDL000): the triage variant is `approve`.

An arm no test covers is PLAN006 and a goal no scenario realizes is PLAN001: file a ticket instead of deleting the arm. The pinning test `crates/grimble-check/tests/it/usecase_model.rs` fails when a use-case file stops loading, an actor has no goal, a scenario has no `verified_by`, or an evidence path names a file that is gone. Cross-product claims (`noflow frob -> grimble;`) sit in `constraints.grmb` beside the use cases and cite the test that holds them.

## What the project's own model leaves open

Human edit steps (fix a model error, pick a colour) are not modeled: a step needs code to bind to, and an actor's own work has none, so those chains end at the refusal. Each impl binds a whole file, not a function. The ambient `terminate` policy rests on the shared internal-exit test, not on a fault injected into each product. Each is a ticket, not a finished design.
