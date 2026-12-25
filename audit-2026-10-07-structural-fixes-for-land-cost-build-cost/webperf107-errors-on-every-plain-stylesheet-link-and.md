+++
id = "01M9P13HE32P6GTJW36279BWA9"
title = "WEBPERF106 and WEBPERF107 fire on a plain default page"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01M4D6NB00MBEV0PRHN15CXZP8"
reporter = "lognd"
created = "2026-12-12T21:03:53Z"
updated = "2026-12-25T14:41:08Z"
+++

A single normal <link rel=stylesheet href> without media is an error in a default pilot page; index.html with one stylesheet and one logo.png collected 107 and 106. Consider warn severity or a critical-css exemption for the only stylesheet; png is not a legacy format for icons or screenshots.
