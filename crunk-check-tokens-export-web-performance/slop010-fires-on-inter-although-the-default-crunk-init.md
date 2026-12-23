+++
id = "01M9P13GX9NAEMRB4C0Y84J9PT"
title = "SLOP010 fires on Inter although the default crunk init preset declares Inter; message prints it lowercased"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01M963JGH7Y2B8R40XTJFW5WA9"
reporter = "lognd"
created = "2026-12-12T21:03:53Z"
updated = "2026-12-23T02:23:21Z"
+++

crunk init then a stylesheet using font-family Inter: SLOP010 'font inter is a default nobody chose', TYPE002 prints stack [inter, sans-serif] vs declared [Inter, system-ui, sans-serif]. The init preset contradicts its own slop rule and the lowercase name hides the match. Also TYPE002 requires the full declared stack prefix, which a plain 'Inter, sans-serif' fails.
