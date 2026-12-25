+++
id = "01MAPT9YAJ5C3XXFDZJ94S94DM"
title = "A line for users is asked for when the change shows that they can notice it"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01M4065Y4N6DQG30TRSP2QNP8T"
reporter = "lognd"
created = "2026-12-25T14:39:59Z"
updated = "2026-12-25T14:39:59Z"
idempotency_key = "open-2026-12-F53"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-release/**", "crates/frob-land/**", "crates/frob-pm/**", "crates/frob/src/**", "changelog.d/**"]

[[links]]
kind = "blocked-by"
target = "01MA66P7P10ZVZVHKD7TTT7E5Z"

[[links]]
kind = "blocked-by"
target = "01MAPT8YYSBKG4C82DPSVKN680"

[[links]]
kind = "blocked-by"
target = "01MAPT92R8NW192ANAX614SC7T"

[[links]]
kind = "blocked-by"
target = "01MAPT9662FNWWQSKVB2GE981V"

[[acceptance]]
text = "The output of FL32 is a test: what can be seen at home `frob land` asks before it sends anything, the rest after the quick checks, with `E-CHANGELOG-MISSING` and two finished lines; a commit that only adds files in `changelog.d/` keeps the mark of the commit below it"
bound = false

[[acceptance]]
text = "`frob changelog new K --kind added 'SENTENCE'` and `--internal 'REASON'` write the file and commit it on K's branch; for a bug the answer of `ticket new` says already that a sentence will be asked for; `changelog show [VERSION]` prints the lines, what is not for users with its reason, and every ticket that landed without a line. The kind `security` stands first on the release page"
bound = false

[[acceptance]]
text = "The word `public-surface` in `[changelog] required_when_changed` stands for the four things of FL27, and `init` writes it; without the setting nothing is asked for a change of files"
bound = false

[[acceptance]]
text = "A bug whose cause (`--caused-by`) is in no release yet is not asked"
bound = false

[[acceptance]]
text = "REL003 stays in `check` for the form of a line and asks nobody for one"
bound = false

[[acceptance]]
text = "`release status` prints the internal ones, `release cut` takes them out. A line for a ticket that has landed may come with any other ticket"
bound = false

[[acceptance]]
text = "`--no-changelog`, `changelog_exempt_types`, `changelog_tests_only_types`, `ticket fragment` and `release notes` are gone; the reasons of the 976 old events become comments"
bound = false

[[acceptance]]
text = "It changes what the ledger stores: the number of FL17 goes up in this change, and the conversion comes with it"
bound = false
+++

REL003 asks nearly every ticket for a line, and of 30 lines drawn by lot 9 were useless to everybody. Then a line is asked for when the change touches what `[changelog] required_when_changed` names, or when it repairs a bug, an incident or a security hole that a release has.

Words: changelog new, changelog show, --internal.

Rules: REL003.

Takes away: `frob release notes`, `frob ticket fragment`, `[pm] changelog_exempt_types, changelog_tests_only_types`.

Decided in FL32 (docs/design/shared/open-points-2026-12/04-frob.md#fl32). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F53.

no-story: the story behind it is the decision page; this ticket builds one part of it.
