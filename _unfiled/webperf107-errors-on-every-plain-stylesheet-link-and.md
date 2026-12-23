+++
id = "01M9P13HE32P6GTJW36279BWA9"
title = "WEBPERF107 errors on every plain stylesheet link and WEBPERF106 on every png; default severity too noisy"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01M4D6NB00MBEV0PRHN15CXZP8"
reporter = "lognd"
created = "2026-12-12T21:03:53Z"
updated = "2026-12-23T09:15:41Z"
+++

A single normal <link rel=stylesheet href> without media is an error in a default pilot page; index.html with one stylesheet and one logo.png collected 107 and 106. Consider warn severity or a critical-css exemption for the only stylesheet; png is not a legacy format for icons or screenshots.
