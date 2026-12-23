+++
id = "01MAF11MTW7KYTHK9ZEX4Y02DJ"
title = "Add C and C++ test detection for gtest, Catch2, doctest, CTest, Unity and cmocka"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-22T14:03:52Z"
updated = "2026-12-23T04:29:23Z"

[[acceptance]]
text = "is_test_path recognizes C/C++ conventions and gtest TEST/TEST_F, Catch2 TEST_CASE, doctest, Unity and cmocka are detected as frob:tests roles; testq_pass no longer reports C/C++ as 'language without test roles'; a fixture repo proves it"
bound = false
+++
