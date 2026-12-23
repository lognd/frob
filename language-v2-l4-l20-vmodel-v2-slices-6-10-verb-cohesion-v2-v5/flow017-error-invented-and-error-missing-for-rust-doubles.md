+++
id = "01MADXQHEJQ4AMQBT10SFK80PM"
title = "FLOW017 error-invented and error-missing for Rust doubles"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-22T03:46:41Z"
updated = "2026-12-23T17:42:08Z"
labels = ["standalone"]

[[acceptance]]
text = "A Rust fake returning Err of a constructor the real closed body never returns fires error-invented; a fake omitting a real Err fires error-missing; open bodies stay silent"
bound = false
+++

Standalone: L18 FLOW017 error-invented and error-missing exist for Python and TypeScript doubles only; a Rust double is not compared for the errors it returns
