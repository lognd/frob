+++
id = "01M9NBVN0RCRTJ023458R0Q72V"
title = "Capped byte readers in grimble, frob-evidence and crunk query use gob-fs"
type = "chore"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T14:52:34Z"
updated = "2026-12-15T15:33:42Z"
persona = "frob maintainer"
capability = "read capped bytes through gob-fs"
outcome_text = "Capped reads in grimble, frob-evidence and crunk query use gob-fs read_regular_capped_bytes."
labels = ["no-criteria"]

[[acceptance]]
text = "Given a file over the cap When grimble, evidence or crunk query reads it Then gob-fs reports the oversize the same way"
bound = false
+++

Copies: grimble/src/workspace.rs:45 model_bytes (take(cap+1).read_to_end; used by doctor.rs:106, fmt_cmd.rs:115); frob-evidence provider.rs:330-343 (metadata then take read); crunk/src/query.rs:430-445. gob-fs has read_regular_capped(_bytes) at ensure.rs:59/72. Extends the capped-reader ticket 01M9KWY4ATNJ00GRCENFFVXEHR.
