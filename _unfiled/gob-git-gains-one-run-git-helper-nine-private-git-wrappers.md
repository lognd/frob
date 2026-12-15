+++
id = "01M9NBRZHGB4SMA1XS42T3QTGX"
title = "gob-git gains one run-git helper; nine private git() wrappers go"
type = "chore"
category = "done"
outcome = "fixed"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-12T14:51:07Z"
updated = "2026-12-15T15:32:56Z"
persona = "maintainer"
capability = "run a local git command through one audited helper"
outcome_text = "Every product spawns local git via gob-git with one timeout, env, lock-backoff and error shape"
labels = ["no-criteria"]

[[acceptance]]
text = "Given a held index.lock When any product runs a local git command through gob-git Then it retries with backoff before failing"
bound = false

[[acceptance]]
text = "Given the workspace When grepping for gob_git::git_spec outside gob-git Then no caller builds its own spec"
bound = false
+++

Private wrappers over gob_git::git_spec + Runner: frob-land git.rs:52 git (with index.lock backoff, the only one that retries); frob-worktree gc/git.rs:19 git, evict.rs:305 git_out, work.rs:980 git_out, claim_park.rs:67 git_text (wraps gc::git); frob init.rs:523 git; gob-dev ecosystem/run.rs:56 git (sets GIT_TERMINAL_PROMPT=0), profile/fixture.rs:42 git; crunk-check review.rs:51 git (hand-built Spec with Program::Git, own Runner::new per call). gob-git already has private Repo::run_git at fallback.rs:28 returning (code,text), and Repo::rev_parse / tracked_files_at / diff_names that callers bypass with raw rev-parse (frob-land candidate.rs:425), ls-files -z (frob-worktree work.rs:948) and diff --name-only -z (frob-land hunk_presence.rs:197). Proposal: promote run_git to pub Repo::git(cwd,args,GitOpts{timeout,env,lock_retry}) returning GitOut, and move frob-land's lock-collision backoff into it so every caller gets the Windows index.lock retry. Risk medium: timeouts differ (30/60/300s) and error types map differently.
