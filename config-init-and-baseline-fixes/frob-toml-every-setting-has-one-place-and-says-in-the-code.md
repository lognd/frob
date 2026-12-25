+++
id = "01MAPT9662FNWWQSKVB2GE981V"
title = "`frob.toml`: every setting has one place and says in the code which way is looser"
type = "story"
category = "todo"
priority = "high"
points = 8
parent = "01MAGAR67NSPJH9BMN0FYNVP8Y"
reporter = "lognd"
created = "2026-12-25T14:39:34Z"
updated = "2026-12-25T14:40:47Z"
idempotency_key = "open-2026-12-F46"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-config/**", "crates/frob-check/**", "crates/grimble-check/src/config.rs", "crates/crunk-spec/**", "crates/frob/src/init/**", "crates/frob/src/config_cmd.rs", "frob.toml", "docs/reference/config/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = "Every row of 08-commands.md that says where a setting moves is done, the family tables `[neat]`, `[log]`, `[coh]` are gone, and this repository's own file is converted"
bound = false

[[acceptance]]
text = "An old or unknown key is `E-CONFIG` with the new place. It stops `check` and nothing else: every other command says so in one line and goes on"
bound = false

[[acceptance]]
text = "A setting without a direction (`more`, `less`, `added`, `removed`, `any`, `free`, or its words from strict to loose) does not compile"
bound = false

[[acceptance]]
text = "`frob init` writes every setting that has a direction, with its value (a value that is empty is written as empty); `config sync` of all three programs adds those of a new version; one that is missing is CFG001, reported by `check`; a `free` one never is"
bound = false

[[acceptance]]
text = "`0` and `[]` are taken at their word, and the file does not load where a rule makes no sense with them. Off is `enabled = false`"
bound = false

[[acceptance]]
text = "Rows have a name (`def` with `dir`, `scope`, place with rule): the same name twice does not load, and their order means nothing"
bound = false

[[acceptance]]
text = "`[land] branch` is a plain name, read from the default branch of `origin` by all three programs; the file on that branch must name the same branch, otherwise `E-LAND-BASE-REDIRECT`; without a remote `work` and `land` stop with `E-LAND-NO-BRANCH`"
bound = false

[[acceptance]]
text = "`config show` prints every value and where it comes from"
bound = false

[[acceptance]]
text = "`[check.frob]`, `[check.grimble]` and `[check.crunk]` are refused; the program whose name the settings file bears starts the tools of `[[check.tool]]`, and the others do not mention them"
bound = false

[[acceptance]]
text = "`emails` of the listed person holds the address that the commits on `dev-next` carry; today's list holds another one, so a yes from that person would not be recognised as coming from the author"
bound = false

[[acceptance]]
text = 'Where a missing value means "everything", the direction is `any`; a test names for every `free` setting what it changes and that it stops nothing'
bound = false

[[acceptance]]
text = "`[check.NAME] exclude_also` stays; `[[budget]]` with `command` and `budget_ms` or `budget_bytes` is a table of every repository; `regression_types` holds `security` too; `[release] registry_setup` goes"
bound = false

[[acceptance]]
text = "The names of tables that nothing reads (`[neat]`, `[vet]` and `[ci]` of grimble) are refused"
bound = false
+++

Of the 225 settings of today 74 stay and 42 move under the rule or the table that reads them. These move in this one change, because each move makes the file unreadable for the pinned checker. The 109 that go leave with the ticket that takes their feature away; 08-commands.md names it. What a looser value needs is F15 (~MW164ED).

Rules: CFG001.

Takes away: `[tickets] ref`, `[check] base`, `[land] train_max`, `[evidence] attesters, reviewer_agents`, `[review] reviewer, runner, timeout_secs`, `[lease] generated_files`, `[check] setup`, `[lease] shared_files`, `[check] size_cap`, `[check] process_spawners`, `[check] output_presenters`, `[coh] trivial, min_slice_statements`, `[coh] effect_calls`, `[coh] max_level_spread`, `[coh] vocab_min_cluster_words, vocab_stop_words`, `[coverage] threshold`, `[testing] threshold`, `[invariants] forbid_imports`, `[invariants] external_citations`, `[log] modules`, `[log] extra_crates`, `[log] exempt`, `[path] allowed`, `[perf] budget_ms, enforce`, `[grimble] accept_max_days`, `[grimble] dup_min_tokens, dup_min_occurrences`, `[grimble] dup_scan`, `[grimble] dup_owners, dup_min_fn_tokens`, `[grimble] large_lines`, `[grimble] modeled`, `[evidence] nextest_profile, timeout_secs`, `[evidence.dotnet] path`, `[evidence.unity] editor`, `[release] registry_setup`.

Decided in FL31 (docs/design/shared/open-points-2026-12/04-frob.md#fl31). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F46.

no-story: the story behind it is the decision page; this ticket builds one part of it.
