+++
id = "01M9R5HCWYJK9JJ9MT9XAARQWP"
title = "frob doctor reports 'pytest not found' and Rust/Python toolchains for a Java+TypeScript project and never mentions JDK, node, maven or vitest"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T16:59:50Z"
updated = "2026-12-15T15:36:31Z"
labels = ["no-story", "no-criteria"]
+++

Pilot21 (no Python or Rust sources). frob doctor --text: Toolchain lists rustc, cargo, python, 'pytest - (not found; install it into the interpreter...)' while the project is Java+TSX. Nothing probes node, java/javac, mvn/gradle, dotnet. A newcomer cannot tell from doctor which language stages would run. Expected: toolchain rows driven by languages detected in the repository (and node/npx/jdk for those), pytest only when .py files exist.
