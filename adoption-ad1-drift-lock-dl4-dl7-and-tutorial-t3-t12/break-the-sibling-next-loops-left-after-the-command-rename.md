+++
id = "01MA6MKY2K9KAAY2KNWZQ0BD9E"
title = "Break the sibling Next: loops left after the command rename"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-19T07:52:44Z"
updated = "2026-12-25T14:49:11Z"
labels = ["standalone"]

[[links]]
kind = "blocked-by"
target = "01MAPT923V2XA985AHVHQNBX4F"

[[links]]
kind = "blocked-by"
target = "01MAPT94NACX556J58XTQ11TP4"

[[links]]
kind = "blocked-by"
target = "01MAPTB5J1V0VJTTPERCPFSV1Y"

[[acceptance]]
text = "No sibling-loop line is left in walk-allowlist.txt and the walk tests pass"
bound = false
+++

After the renaming (F20 (~HQNBX4F), F41 (~TQ11TP4), C25 (~CPFSV1Y)), point the loops that are left (`config show` and `config sync`, `vet` and its list, `rule test`) at `check` or `next`.

Why this text is new: After the renaming fewer commands are left. Decided in FL23,FL30 (docs/design/shared/open-points-2026-12/04-frob.md#fl23, #fl30). The old text stands in the history of this ticket.
