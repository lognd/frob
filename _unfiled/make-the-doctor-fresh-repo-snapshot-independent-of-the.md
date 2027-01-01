+++
id = "01MB81KPFPA8547RW54AH6S87B"
title = "Make the doctor_fresh_repo snapshot independent of the workspace version"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T07:14:44Z"
updated = "2027-01-01T08:38:23Z"
labels = ["standalone", "no-story"]
scope = ["crates/frob/tests/it/cli.rs", "crates/frob/tests/it/snapshots/*.snap"]

[[acceptance]]
text = "Given a workspace version bump, When the frob-cli cli tests run, Then doctor_fresh_repo still matches because the grimble-model adapter version is redacted"
bound = false
+++

## Start here
crates/frob/tests/it/cli.rs doctor_piped_is_json_envelope_even_with_cfg001: the snapshot embeds grimble-model@<workspace version> in the grimble adapter id, so every release bump broke it. Redact that version in the snapshot.

Standalone: standalone test hardening
