+++
id = "01MAPTA39ZQTPRP95V9TWAA8BX"
title = "`frob_version`: one exact version judges, at home any version runs"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR67NSPJH9BMN0FYNVP8Y"
reporter = "lognd"
created = "2026-12-25T14:40:04Z"
updated = "2026-12-25T14:40:04Z"
idempotency_key = "open-2026-12-F57"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-config/**", "crates/gob-version/**", "crates/gob-rules/**", "crates/frob/src/update/**", "crates/frob/src/init/**", "crates/frob-land/**", "docs/design/frob/update.md", "docs/guides/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT97G62Z9T07K1FMW164ED"

[[links]]
kind = "blocked-by"
target = "01MAPT9854EX9T5ZMZDRTR9H3Q"

[[acceptance]]
text = "The three outputs of FL33 are tests: a newer program at home names the findings of younger rules and does not count them; `config diff` shows what starts and stops; an older one counts the rules it does not know in `not_judged=`"
bound = false

[[acceptance]]
text = "Every rule says since which version it exists; without that it does not compile"
bound = false

[[acceptance]]
text = "The workflow of `init --with ci` installs exactly the version of the landing branch; one that installs another gets a line in `frob next`. The line without a value is CFG001, its direction is `any`, `init` writes it"
bound = false

[[acceptance]]
text = "Where no workflow judges, `frob land` wants the number of the line, otherwise `E-VERSION` with the command for the way this program was installed (pip, cargo, archive)"
bound = false

[[acceptance]]
text = "A file for another version is answered with both numbers before any `unknown key`"
bound = false

[[acceptance]]
text = "The ticket that moves the line runs both versions over the same code, and the table stands in the packet; what new rules find is repaired or adopted in it. `frob ticket repair` raises the form of the ledger only as far as that version reads"
bound = false

[[acceptance]]
text = "This repository says `X.Y.0-dev`, a test compares it with `Cargo.toml`, and `-dev` sorts before the release (`update/identity.rs`, update.md)"
bound = false

[[acceptance]]
text = "No page tells anybody to install without a version in a workflow (crunk-quickstart.md)"
bound = false
+++

The first line of `frob.toml` names the version that GitHub installs. With no line two people with two versions get two answers, and nobody sees why. `grimble_version` and `crunk_version` stand in the other two files.

Words: frob_version, grimble_version, crunk_version, judged_by.

Rules: E-VERSION.

Decided in FL33 (docs/design/shared/open-points-2026-12/04-frob.md#fl33). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F57.

no-story: the story behind it is the decision page; this ticket builds one part of it.
