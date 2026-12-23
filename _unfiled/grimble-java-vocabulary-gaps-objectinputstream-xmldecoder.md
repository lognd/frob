+++
id = "01M9P03T9HA458ENKAF6TX132B"
title = "grimble: Java vocabulary gaps (ObjectInputStream, XMLDecoder, Scanner(System.in), DriverManager, OkHttp, HttpClients, ClassLoader.loadClass, ServiceLoader, native, reflection invoke)"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T20:46:34Z"
updated = "2026-12-23T07:14:04Z"
labels = ["grimble", "redteam"]

[[acceptance]]
text = "ObjectInputStream.readObject and XMLDecoder.readObject are code.eval; Scanner(System.in) is stdio.read; DriverManager.getConnection, OkHttpClient.newCall.execute and HttpClients.createDefault().execute are net.connect"
bound = false

[[acceptance]]
text = "ClassLoader.loadClass, ServiceLoader.load, native method declarations and getMethod(..).invoke are code.eval, ffi or unresolved"
bound = false
+++

Measured 12h B03 B17 B20-B22 B24 B26 B27 B29 B30 B32 B34-B36 (B03 and B24 only partially). System.out/err and Random/currentTimeMillis not detected either.
