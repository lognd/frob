+++
id = "01MAF117JHYC828NMK561294W2"
title = "Add c and cpp detector rows to the core-effects pack so no C/C++ capability cell is unknown"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-22T14:03:38Z"
updated = "2026-12-23T04:29:28Z"

[[acceptance]]
text = "atoms.toml has [[detector]] rows for lang c and cpp covering process.spawn, fs.read, fs.write, net.connect, net.listen, env.read and ffi; a test mirroring nodet_typescript_and_csharp_declare_detectors passes; the capability matrix for a C file using system() shows an Exact cell for process.spawn instead of unknown, and binding-capability-matrix.md no longer says C has no grammar"
bound = false
+++
