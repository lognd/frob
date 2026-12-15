+++
id = "01M9R5FK7HB2A7F9YNX11RJ712"
title = "git hardening (GIT_HARDENING) does not neutralize repo-local core.sshCommand, core.gitProxy, core.askPass, credential.helper, url.insteadOf"
type = "security"
category = "done"
outcome = "fixed"
priority = "low"
points = 3
reporter = "lognd"
created = "2026-12-13T16:58:51Z"
updated = "2026-12-15T15:32:35Z"
labels = ["no-criteria"]
+++

crates/gob-exec/src/runner.rs GIT_HARDENING sets only core.fsmonitor=false, core.hooksPath=/dev/null, protocol.ext.allow=never. A pre-existing hostile .git/config (e.g. cloned-then-modified or shared worktree) can set core.sshCommand/core.gitProxy/credential.helper/core.askPass/filter.*.process, which run on fetch/ls-remote/push/worktree add spawned by Runner. Needs a hostile .git/config so exploitability is limited; consider -c overrides for these keys or GIT_CONFIG_GLOBAL isolation plus ignoring local config for network ops.
