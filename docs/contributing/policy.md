# Standing policy

> **Status:** current | **Owner:** frob | **Audience:** contributors, agents

Reference (Diataxis: reference). Rulings the owner has made that apply to every contributor and agent. One sentence each, with its
reason. A ruling that a verb already reads is also a `frob.toml` key, named in brackets. Changing a
ruling is a commit to this page; the commit trailer is `Decided-by: owner`.

## Review and approval

- **Approval may be recorded by an agent**, provided it is a separate, capable agent that did not write the change and reviews it genuinely. The reason is that review must not be biased by authorship, not that it must be human. [`[evidence] reviewer_agents`]
- **A model change (an `accept`, a grant) needs that independent review.** The author never records its own approval.
- **Never edit `frob.lock` hashes by hand.** If `frob ack` or `grimble ack` refuses, stop and report; do not spoof attestation.

## Unknowns and strictness

- **A capability unknown fails closed.** An atom the tool cannot classify is a finding until vetted through `accept`. The reason is that a silent pass is the worse failure.
- **Findings are fixed in code, not accepted or baselined**, unless the ruling says the finding is a known, ticketed limitation.
- **Warnings are burned down, then each rule is raised to an error.** The PM008 aging limit stays 120 days.

## Language and naming

- **Before v1, keywords and spellings may be renamed or removed freely.** No compatibility shim is needed for a pre-v1 spelling.
- **Authored `status implemented` is rejected.** Built-ness is derived from evidence, never claimed.

## Tickets and commits

- **Tickets are `task` or `chore`, never `story`.** Every ticket carries criteria and a parent epic.
- **No AI attribution in commits or pull requests.** No `Co-Authored-By` trailer naming an assistant, no session link, no generated-by line.
- **A `// frob:ticket <ULID>` comment sits above each changed function**, and the changelog fragment is named for a real ticket, never an invented id.

## Cleanup and safety

- **Agents delete only their own scratch.** Shared clones (the ledger clone, the landing worktree) and another agent's directory are never deleted.
- **Network, firewall, ssh and remote-state changes are not covered by any blanket approval.** Each needs the owner's instruction.
- **Clone-and-check runs no repository code.** A check never spawns a repo-supplied interpreter or script unless the user or the base ref explicitly trusts it; static analysis is the default.

## Parallelism

- **At most three concurrent builders**, and one heavy job (`frob check`, `grimble check`, `cargo dev gen`) at a time, because the build machine is memory-limited.
