+++
id = "01M9NMHFCA6Y0G5QZVSMS2NSS1"
title = "crunk web pack: WEBPERF107 flags the only stylesheet link and WEBPERF106 flags every .png as errors"
type = "bug"
category = "todo"
priority = "low"
points = 2
reporter = "lognd"
created = "2026-12-12T17:24:18Z"
updated = "2026-12-12T17:24:18Z"
+++

Pilot 12g. Every site with one main stylesheet link gets WEBPERF107 render-blocking; every .png gets WEBPERF106 as an error. Both are noise at error severity.
