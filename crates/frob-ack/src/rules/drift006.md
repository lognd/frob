<!-- mdtest: rule=DRIFT006 -->
# DRIFT006 tier-not-met

A lock row does not meet the approval tier its drift class is configured for.

## What it does

Judges every `frob.lock` row of a class that `frob.toml` configures under `[drift.<class>]` (`doc_code`, `doc_doc`, `tutorial`) against that class's `tier`, using the same judge `frob ack` uses. At tier `review` a row needs `reviewer = "agent:NAME"` with the name listed in `[evidence] reviewer_agents` at the base ref and a non-empty reviewed digest; a self-ack never meets it. At tier `dual` the row needs two such reviewer marks on the state it holds, the first as `reviewer` and the second as `second_review`, from reviewers distinct under `[approval] distinct` at the base ref (different models of record by default) and at its `dual` assurance floor; one mark reads `under-tier`, and a stored rejection next to an approval reads `escalated` (a person decides). Tier `human` needs an approver a lock row cannot record, so every row of such a class fires. The tier is the stricter of the working tree and the base ref (`[check] base`, default `main`): a branch that lowers a tier gains nothing, and an unreadable base falls back to the built-in tiers and an empty reviewer list. A `frob.toml` whose `[drift.*]` tables cannot be read fires once. Severity follows `severity` of the class; with `error_after` set a row younger than that is reported as `unresolved` (the rule system has no warning level) and an older one (or one whose time cannot be read) an error; `warn` is reported at the lowest severity the rule system keeps, `unresolved`. Age never makes a row pass.

A class with no `[drift.<class>]` table in the working tree or the base ref is never judged (its defaults still gate `frob ack`), so a repository that configures nothing sees no finding.

## Why it matters

A tier is a promise that someone other than the author read the change. A row written by hand or by a self-ack does not keep that promise, and without this rule the lock would still look green.

## Remedy

Have a listed reviewer review the packet and re-ack: `frob ack KEY --reason "..." --review` (the base ref's `[review] runner`), or `--reviewer NAME --verdict FILE` with a verdict from a listed reviewer (`--dry-run --json` prints the packet). A row that records a reviewer but no stored verdict (a digest-only review) does not meet `review`; re-ack it the same way. For `dual`, a second listed reviewer with a different model re-acks the same state with `frob ack KEY --review --reviewer NAME --reason "..."` (the second verdict is recorded on top of the first). For `human` record the approval in the approvals ledger, or lower the tier in a reviewed change to the base branch.

## Examples

### A self-acked row at tier review fires

```text expect=fire
=== frob.toml
[drift.tutorial]
tier = "review"
=== frob.lock
version = 2
digest_scheme = 2

[[symbol]]
identity = "docs/tutorial/frob/first.md"
symref = "docs/tutorial/frob/first.md"
sig = "a"
body = "b"
doc = "c"
attr = "d"
contract = "e"
acked_by = "me"
acked_at = "2026-12-18T00:00:00Z"
reason = "read it"
```

### No drift table means nothing is judged

```text expect=clean
=== frob.lock
version = 2
digest_scheme = 2

[[symbol]]
identity = "docs/tutorial/frob/first.md"
symref = "docs/tutorial/frob/first.md"
sig = "a"
body = "b"
doc = "c"
attr = "d"
contract = "e"
acked_by = "me"
acked_at = "2026-12-18T00:00:00Z"
reason = "read it"
```
