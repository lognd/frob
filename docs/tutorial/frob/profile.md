---
id: profile
title: Choose how many hints you get
status: built
next: land | Land the work
defs: 5abe67c81c8f842c
---

The profile command records who is reading frob's output: a newcomer or an experienced reader. It changes presentation only, never what a check decides and never a gate. A newcomer gets a one-line next step after each verb and full rule teaching; an experienced reader gets neither. Until you choose, the profile is newcomer.

`frob profile show` prints the profile and whether you chose it. `frob profile set experienced` records the choice in `.frob/profile.toml`, a local file that is safe to delete. After you have closed three tickets in a repository, frob shows a one-time note suggesting the switch:

```sh
frob init
frob profile show --text
frob profile set experienced --text
frob profile show --text
```

Setting the profile it already has changes nothing. Setting it back to newcomer brings the hints back. Next, land the work.
