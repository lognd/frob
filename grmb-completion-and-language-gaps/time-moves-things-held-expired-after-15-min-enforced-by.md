+++
id = "01MANDDGXNYCRQSR7HW2A2TJ09"
title = 'Time moves things: `held -> expired after 15 min enforced_by "...";`'
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M7ET180AEP11G148VAGD0PHX"
reporter = "lognd"
created = "2026-12-25T01:35:30Z"
updated = "2026-12-25T01:39:06Z"
idempotency_key = "review-2026-12-N39"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01M9X0DWNQS7BMW42QX50SDGW9"

[[links]]
kind = "blocked-by"
target = "01M9X0DV6F571SXG81GNY6546T"

[[links]]
kind = "blocked-by"
target = "01MAN76YE30BEH4AGCCK66Z981"

[[acceptance]]
text = "Fixture `hold` of D38: without the line for `expired`, the step `sells_seat` is ENT007 and the message names the 15 minutes"
bound = false

[[acceptance]]
text = "`closed -> erasable after 3653 d` makes a delete in `closed` ENT006"
bound = false

[[acceptance]]
text = "Another run that moves the thing while the user is away is now seen; two runs at the same moment stay with RACE009"
bound = false

[[acceptance]]
text = "ENT011: the store `offers retention <=` less than the table needs"
bound = false

[[acceptance]]
text = "`>=` is refused and the message offers the pair of lines"
bound = false

[[acceptance]]
text = "The two scenarios `pay` and `settle` of 04-worked-example.grmb stay clean with the pause"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

A line that no step makes. The walk (N11) also gets the pause: before a step of a person, a device, another system or a timer the set of possible states grows by everything the table can reach from it. Inside our own chain only time counts, and only when the sum of R18 reaches it. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D38). No story: a slice of the language design.
