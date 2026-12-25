+++
id = "01M44YR0QRN65R7RNDQ35YNWMZ"
title = "Prove the unity provider on the Windows editor through goway"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M44YQS4CNZM54P067GJVPDC0"
reporter = "lognd"
created = "2026-10-05T02:37:04Z"
updated = "2026-12-25T14:42:08Z"
idempotency_key = "d94-goway"
scope = ["docs/guides/unity.md"]

[[acceptance]]
text = "Given a Windows host with the Unity editor, when the unity provider runs an EditMode and a PlayMode fixture test through goway, then docs/guides/unity.md holds both results and is this ticket's evidence"
bound = false

[[acceptance]]
text = "Given a failure in either run, when the proof ends, then a bug ticket exists naming the failing step"
bound = false
+++

Manual proof task, no product code: with a Unity 6000.0.43f1 editor installed on the owner's Windows side, run the unity provider against a Unity fixture project once through goway (one run at a time, per the goway-offload and disk-guard constraints) for one EditMode and one PlayMode test, and write the result into docs/guides/unity.md (transcript with redacted paths) and add that file as this ticket's evidence. Failures become bug tickets against the unity provider story.

Why this text is new: 'Bound evidence' and 'a measured record ... attached' are the old evidence forms. Under FL29 and page 08 a manual proof is a file that somebody saw. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
