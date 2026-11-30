+++
id = "01M8NH6KBFG3AN8Z0H9CADBMFV"
title = "check.tool stages named git skip GIT_HARDENING and git runs under the ambient locale"
type = "bug"
category = "todo"
priority = "medium"
reporter = "lognd"
created = "2026-11-30T06:10:14Z"
updated = "2026-11-30T06:10:14Z"
+++

Program::Tool{git} gets no hardening; land retry matches English git text. Map git to Program::Git, force LC_ALL=C for git spawns.
