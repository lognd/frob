<!-- mdtest: rule=DRIFT006 -->
# DRIFT006 tier not met

A lock row of a configured drift class that does not meet its tier fires.


## A self-acked row at tier review fires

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

## No drift table means nothing is judged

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

## A reviewed row by an unlisted agent fires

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
reviewer = "agent:rev"
reviewed = "abc"
acked_at = "2026-12-18T00:00:00Z"
reason = "read it"
```

## A digest-only row by a listed agent is clean while verdicts are not required

```text expect=clean
=== frob.toml
[drift.tutorial]
tier = "review"

[review]
require_verdict = false

[evidence]
reviewer_agents = ["rev"]
=== git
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
reviewer = "agent:rev"
reviewed = "abc"
acked_at = "2026-12-18T00:00:00Z"
reason = "read it"
```

## Tier human is never met by a row

```text expect=fire
=== frob.toml
[drift.tutorial]
tier = "human"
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
reviewer = "agent:rev"
reviewed = "abc"
acked_at = "2026-12-18T00:00:00Z"
reason = "read it"
```
