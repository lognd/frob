+++
id = "01M9R5G30KN973CGFQ0YDS7365"
title = "grimble vet hook parser (hook.rs) is bypassed by xargs, eval, command substitution, variables, env -S"
type = "security"
category = "done"
outcome = "fixed"
priority = "low"
points = 5
reporter = "lognd"
created = "2026-12-13T16:59:08Z"
updated = "2026-12-15T15:36:44Z"
labels = ["no-criteria"]
+++

crates/grimble-vet/src/hook.rs parse_simple/cargo_installs only recognise a leading program of cargo after WRAPPERS (env sudo time command nohup exec nice) or sh -c scripts. By static reading these yield no InstallRequest, so vet_command reports clean: 'xargs cargo add evil', 'eval "cargo add evil"', 'cargo $(echo add) evil', 'c=cargo; $c add evil', 'env -S "cargo add evil"', 'echo evil | xargs -n1 cargo add'. Also any '--git'/'--path' install is skipped by design (non_registry) so a git-sourced crate is never vetted, and shell_c_flag treats any short flag containing c as -c. Impact limited: the hook is an agent guard, not a sandbox, but an adversarial prompt or ticket text can steer an agent to a bypass shape. Fix idea: fail closed on unparseable install-ish commands (any token sequence containing cargo then add/install after eval/xargs/substitution), and treat git/path installs as needing explicit approval.
