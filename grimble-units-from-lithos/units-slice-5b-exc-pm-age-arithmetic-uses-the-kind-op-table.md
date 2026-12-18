+++
id = "01MA3SDV5X7X0FQTZ81G6RDCM1"
title = "units slice 5b: EXC/PM age arithmetic uses the kind_op table"
type = "task"
category = "todo"
priority = "low"
parent = "01MA301RE6MYFGGYAH7Q7Z90ZA"
reporter = "lognd"
created = "2026-12-18T05:19:04Z"
updated = "2026-12-18T05:19:04Z"

[[links]]
kind = "blocked-by"
target = "01MA302HQCVSXD6GHY40646PX3"

[[acceptance]]
text = "EXC/PM age arithmetic that is ad hoc today uses the [[kind_op]] table where it can, with identical findings on the corpus"
bound = false
+++

Split from units slice 5 (01MA302HQCVSXD6GHY40646PX3): commit 0343c6e508 shipped kinds, the date instant kind, the kind_op table and UNIT006 but did not touch the EXC/PM age arithmetic.
