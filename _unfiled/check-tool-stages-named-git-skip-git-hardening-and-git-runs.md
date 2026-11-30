+++
id = "01M8NH6KBFG3AN8Z0H9CADBMFV"
title = "check.tool stages named git skip GIT_HARDENING and git runs under the ambient locale"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T06:10:14Z"
updated = "2026-11-30T10:05:39Z"

[[acceptance]]
text = "A configured command named git is the hardened git program"
bound = true

[[acceptance]]
text = "Git spawns pin LC_ALL=C so their messages can be matched"
bound = true
+++

Program::Tool{git} gets no hardening; land retry matches English git text. Map git to Program::Git, force LC_ALL=C for git spawns.
