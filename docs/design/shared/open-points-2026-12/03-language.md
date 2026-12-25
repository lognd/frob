# Rules, packs and laws: the design

> **Status:** draft | **Owner:** grimble | **Decisions:** D49 to D65, 25 December 2026 | **Audience:** contributor | **Implementation:** planned

Seventeen decisions the grimble review had left open: the form of the rule language, what a rule can see, what a project's own rules and packs may do, how a law gets in,
and what happens where a promise goes, where the tool knows nothing, and where it cannot tell.
The numbers go on after D48. Two agents argued opposite sides of each question; people who had never seen the project (blind readers and writers) tested the words and the grammar.
The counts and the sources stand in [06-evidence.md](06-evidence.md), the language itself on one page in [07-rule-language.md](07-rule-language.md).

Every rule text on this page was read by a small test reader that is built from that grammar: each one loads and has exactly one reading. No rule was run against code.
Rule numbers, tickets, names and dates in the examples are made up. **[E]** marks an estimate.

| | Decision | In short |
|---|---|---|
| [D49](#d49) | One form for a rule | one `for`, one `forbid` or `require`, one `report`; 46 words instead of about 90 |
| [D50](#d50) | Missing and unreadable | what is not there equals nothing; what cannot be read is Unresolved |
| [D51](#d51) | The word list | every file says which list it was written for; a new word needs two rules, a supplier and three examples |
| [D52](#d52) | What a rule sees of code | ways in (`Entry`), effects (`Effect`), where a result goes (`feeds`), and keys of more files |
| [D53](#d53) | Stores, caches, queues | the client library says which product it is; nobody types it into the model |
| [D54](#d54) | A guess | is a `hint` and stops nothing; a pack cannot report one |
| [D55](#d55) | Who checks at the door | the tool finds the function; the model names it only when there are several or none |
| [D56](#d56) | A project's own rules | run once, see the whole repository, have one switch, and that needs a reason |
| [D57](#d57) | Packs | a folder; its name stands in front of all it brings; one switch, one pin |
| [D58](#d58) | Small permissions | no levels; one `policy` says what is normal here |
| [D59](#d59) | SQL | one reader for statements in code, two known tools for `.sql` files |
| [D60](#d60) | Laws | countries and four facts in the config, duties as rows, five words in the report, never "compliant" |
| [D61](#d61) | Taking a promise back | a goal, claim or invariant that goes or says less needs a yes; until then the old one is judged |
| [D62](#d62) | What nobody has a row for | an unknown package is one question, a command is code wherever it stands, an action is vetted like a package |
| [D63](#d63) | Files | a database in a file is a file, a computed import is "cannot tell", one form for all paths |
| [D64](#d64) | How a rule knows | every shipped rule names a page somebody read, or shows the damage |
| [D65](#d65) | "Cannot tell" | each rule says once whether such a place stops, is owed at a release, or is only counted |
| [Small points](#small) | Twenty more questions | a table |

**Words**

| Word | Means |
|---|---|
| thing | what a rule looks at: a call, a file, a node, a step. The finding stands on it |
| kind | a sort of things, with a capital: `Call`, `Node`, `Entry` |
| supplier | the reader that fills a kind: a language adapter, the model, a row of a pack |
| Unresolved | the tool could not tell, in a rule that has to know. It stands at its cause and counts like an Error |
| cause | why it could not tell, one word from a closed list: `opaque-value`, `unknown-dep`, `unresolved-edge` |
| not judged | a place that a rule could not judge and only counts ([D65](#d65)) |
| owed | what a release still waits for; it stops no ticket |
| hint | a guess. A line in `frob next`, no result |
| row | one line of data in a pack: "this library call is a `db.exec`" |
| duty | one row of the list of laws: who asks what of whom, from which day |

**The whole way of a rule**

```
 words.toml  ---- kinds, fields, who supplies them ----+
                                                       v
 rules/*.grl      the project's own     --->   does it load?      no: Error, with the line to write
 packs/NAME/      from outside or shared --->  every word known?  no: Error; that rule does not run, the others do
 shipped rules    part of the program                  |
                                                       v
                                      which program supplies all its kinds?
                grimble: code, files, model            |            crunk: what a measured page shows
                                                       v
                  can it ever look at anything?  own rule that cannot: Unresolved.  Else: Error | cannot tell: Unresolved, owed or counted | a guess: hint
                                                       |
                             repair it  |  accept, with an owner and an end  |  old debt: baseline
```

---

<a id="d49"></a>

## D49. One form for a rule

**Question.** Two drafts describe the rule language. Together they have about 90 words and often two spellings for one thing: `find` and `for`, `def` and `let`,
`==` and `=`, `f is public` and `f.public`, `a has B` and `B inside a`. Which one is the language?

**For one small form.** The rule files that stay and 40 requests from the design pages use only about half of the 90 words. Every form that goes has a twin that stays.
`find` also hides mistakes: with a misspelt name it prints "checked 4,812 calls, 0 findings", and `for` with `where` prints "checked 0 calls".

**Against.** 66 of the 70 shipped rules use `find`, and everybody types `==` first. Each new author pays for one failed load until the message has taught the form.

**Decided: one form.** All 70 files are rewritten anyway, because the line `severity` goes (D17). If the short form stayed, everybody would copy it, and it is the one that hides a dead rule.
Four things come from the other side: `!=` stays, `reaches ... via ... avoiding ...` is written small, a number out of a text is made with `number(...)`, and
`explain PLACE --rule ID` shows step by
step why a rule did or did not fire.

```grl
catalog 1
use "lib/money.grl"                                             # brings `let` and `table`, never rules

let answers_people(f: Function) = exists e: Entry where e.unit = f and e.kind = "api"

rule PAY014 "charge-inside-a-loop" {
  lang python, typescript
  knob most: number = 3 "how many charges one function may make"
  for c: Call where c.function = "paynet.charge" and answers_people(c.unit)
  forbid exists l: Loop where c inside l
      or count(o: Call where o.function = c.function and o.unit = c.unit) > knob.most
  report c "{c.unit.name} charges once per row: collect the rows and charge once"
  example fire {
    file "shop/pay.py" """
import paynet
from fastapi import FastAPI
app = FastAPI()
@app.post("/pay")
def pay(rows):
    for row in rows: paynet.charge(row)            #~ error
"""
  }
  example clean python """
import paynet
def nightly(rows): paynet.charge(sum(rows))
"""
}

rule PAY015 "money-is-not-a-float" {
  for c: Call where c matches python`float($x)`, typescript`parseFloat($x)`
  forbid is_amount(x.text)
  report c "money must not become a float: {x.text}"
  fix safe replace c with python`Decimal(str($x))` when exists i: Import where i.file = c.file and i.target = "decimal.Decimal"
}
```

**Tested.** Four readers who got no description answered 14 of 15 questions about such rules correctly, all four of them.
Three writers got the one-page description and wrote 27 rules: 24 loaded at the
first try, 25 after one small change to the grammar. All 70 shipped rule files and 53 rules that agents had written earlier were turned into the new form:
each has exactly one reading. Five of the agents' files are now refused by GRL021 (below), and rightly. Four of the 70 go:
SCOPE001 ([small point 17](04-frob.md#small)), and GRL101, GRL102 and GRL104, because the loader asks the same by itself (GRL011, GRL020).

**Exact rules**

- One rule has one `for`, one `forbid` or `require` and one `report` or `hint`, and it reports the `for` thing. A second check or a report on another thing is **GRL020**:
  "make it a second rule".
  Why so strict: `accept` names a rule and a place. A second check under the same id would be hidden by it, and nobody would ever see it.
- The most natural slip is to stop after `where`. A rule without `forbid` or `require` is GRL020 as well, and the message moves the condition:
  `for c: Call forbid c.name = "eval"`. Then the run also says "checked 4,812 calls".
- `where` after `exists`, `no` and `avoiding` takes every `and` that follows and ends at `or`. A part that says nothing about the new name is **GRL021** and belongs in
  front, or in parentheses.
- **Each new name hangs on something** (also GRL021): on the `for` thing, on a row of a table, or on a place that the rule names (`k.file.path ~ "deploy/**"`).
  `exists i: Import where i.target ~ "redis*"` asks whether *any* file of the repository imports redis, and "this file" was meant.
  Five of the 39 rule files that agents had written made this slip, none of the shipped ones.
  Only a rule about one file or one node (`f.path = "README.md"`) may ask about the whole repository without a tie.
- `=` takes one value, `in` a list, `~` a glob or a regular expression, `matches` one or more code patterns.
  A `$x` that has a value already must be the same code in a later pattern (blanks do not count; in SQL capitals neither).
  `!=` is the exact opposite of `=`, so it is also true when the field is missing. A `*` after `=`, `!=` or `in` is **GRL107**, because these compare letter by letter; `\*` is a star.
- `==`, `find`, `def`, `has`, `is`, `scope`, `severity`, `certainly`, `possibly`, `within` on a path and every other form that went are **GRL019**, and the message prints the line to write.
- `a reaches b via calls+` takes one step or more, `calls*` also none. Without the sign it does not load (**GRL035**), and a path has one kind of step. A path has no length limit;
  the budget of the rule ends a long search (D56).
- `let` stands beside the rules and has typed parameters; a knob or a name of the rule inside it is **GRL003**.
  Two with one name are **GRL004**, a circle is **GRL009**, an unused one is **GRL013**.
- `use "x.grl"` starts at the folder of the file, `use "/lib/x.grl"` at the root of the pack or the repository. A pack cannot use files of another pack;
  it writes the full name `acme::is_test`.
- The only sum is `count(...)`. `sum` comes with the first two rules that need it, in the form `sum(t.points for t: Ticket where ...)`.
  `min`, `max` and `by` are `exists` written backwards and never come.
- `fix safe` is written by `--fix`, `fix review` is only shown. It replaces; an empty pattern deletes.
  If its `when` is not true the finding stays and says why no edit is offered (**GRL015**, **GRL029**).
- Quantities have units, as in the model (`30 s`, `100 req/s`), with the same four messages UNIT001 to UNIT004. A text from a config file gets its unit by hand: `number(k.value) * 1 s`.
- A message prints fields and knobs, `{c.unit.name}`. Of several things that `exists` found it prints the first by file and line, "and 3 more".
  `{count(o)}` prints how many `o` the `count` of the condition found, and `5 to 7` when two of them could not be read.
  When one comparison of a number is the whole condition (`count(...) > knob.most`, `f.lines > 60`), the number on its left is the `value` that the baseline keeps
  ([FL22](04-frob.md#fl22)).
  A `$x` out of the pattern of a `require` cannot stand there (**GRL003**): the pattern did not fit, so it has no value.
- A rule needs one example that fires and one that is clean, and `example fixed` when it has a `fix`. One clean example must hold a thing that the rule looks at;
  others may show what the `where` leaves out. What is missing is **GRL011**, printed by `check` and by `grimble rule test`; the rule is loaded and runs all the same.
  `example notapplicable` goes: 59 of the 70 shipped files carried the same empty one. On these pages most examples are left out to keep the snippets short.
- **Where an example stands.** Without a `file` line it is the only file of an empty repository, `example.py`, `example.ts` and so on at the top;
  a rule about paths writes `file "cli/main.py"`.
  The mark stands on the line of the thing. For a function or a type that is any line from its first decorator to its name, for a whole file the first line.
  `example fixed` holds what `--fix` makes of the `example fire` in front of it.
  A rule file that does not load is an Error in every program (**GRL016**); its other rules run.

Codes that go: GRL007, 010, 014, 017, 023 (now GRL003), 024 (now GRL009), 026, 027, 031 (now GRL011), 033, 034, 101, 102, 104.

---

<a id="d50"></a>

## D50. Missing and unreadable

**Question.** A rule asks for `c.kw.secure = "True"`, and the call has no `secure` at all. Is that "no", or "cannot tell"? Today there are three answers:
false in one page, unknown in the other, true in the program.

**For "unknown".** It is careful. A bare `set_cookie("sid", token)`, where the unsafe default applies, would never pass unseen.

**Against.** It says "cannot tell" although the tool can tell: the word is not there. Every ordinary call without `verify=` would be Unresolved and stop a release.
People would type `exists` by reflex,
and the real Unresolved lines would drown.

**Decided: missing is an answer, unreadable is not.**

| In the code | `c.kw.secure = "True"` | `exists c.kw.secure` |
|---|---|---|
| `set_cookie("sid", t, secure=True)` | yes | yes |
| `set_cookie("sid", t)` | no | no |
| `set_cookie("sid", t, secure=None)` | no | no: a written `None`, `null` or `undefined` is missing too |
| `set_cookie("sid", t, None, None, "/", None, True)` | yes | yes: the library's row names the parameters in their order |
| `set_cookie("sid", t, secure=FLAG)` | cannot tell | yes |
| `set_cookie("sid", t, **options)` | cannot tell | cannot tell |

```grl
catalog 1
rule SEC102 "cookie-without-protection" {
  lang python
  for c: Call where c.function = "flask.Response.set_cookie"
  require c.kw.secure = "True" and c.kw.httponly = "True"           # a bare call is a finding: missing equals nothing
  report c "cookie without protection: secure {c.kw.secure}, httponly {c.kw.httponly}"
  example fire python """
from flask import Response
def login(resp: Response, token): resp.set_cookie("sid", token)     #~ error
"""
  example cannot_tell python """
from flask import Response
def login(resp: Response, token, **options): resp.set_cookie("sid", token, **options)       #~ cannot_tell
"""
  example clean python """
from flask import Response
def login(resp: Response, token): resp.set_cookie("sid", token, secure=True, httponly=True)
"""
}
rule NET001 "waits-too-long" {
  for u: Effect where u.name = "net.connect"
  forbid no u.timeout or u.timeout > 30 s                           # `u.timeout > 30 s` alone does not load: it may be missing
  report u "`{u.function}` may wait {u.timeout} for an answer"
}
```

```text
error       shop/app.py:12   SEC102  cookie without protection: secure (none), httponly (none)
unresolved  shop/app.py:40   opaque-value  `**options` is put together at run time (shop/app.py:38), and SEC102 cannot tell. Write the names out
```

**Exact rules**

- A field the thing does not have is missing. A field that is there but cannot be read (a variable, `**options`, a template, a file that does not parse) is unreadable. The
  word list marks every field that may be missing.
- **An argument given by position** is filed under the name of its parameter. For code of the repository the function says it, for a library its row
  (`params = ["key", "value", "max_age", ...]`). Where the rule names the function (`c.function = "requests.get"`) and no row knows its parameters, a positional argument
  makes `c.kw.x` "cannot tell", cause
  `no-params`, once per function and not per call. Where the rule names none, an argument that nobody can place counts as missing. Otherwise a rule about `verify=` would stop
  at every `json.loads(body)`; so SEC101 names the functions it means, those of requests and httpx.
  Such a row may stand in every pack: `[[signature]]` with `lang`, `names`, `params` and `defaults`. It has no class and says nothing about effects.
- **What is compared.** `c.arg0`, `c.kw.NAME`, `k.value` and `e.attr.NAME` are values: a text without its quotes, anything else as it is written (`True`, `5`).
  A name that gets its value once in the same function stands for this value. `.text` is what stands in the file, quotes included, as for every other thing.
  `c.arg0.shape` says how a text is written: `literal`, `fstring` (with a value inside it, in every language), `percent`, `format`, `concat`, `other`.
- **Half a text.** Of `f"SELECT * FROM {table}"` the beginning is known. A pattern that fits whatever may follow fits, one that can no longer fit does not, and everything
  else is undecided: there `~ /^select \*/i` is yes, `~ "INSERT *"` is no and `~ /where/i` cannot tell.
- **A default** that a library sets itself stands in its row (`defaults = { timeout = "5 s" }` for httpx; requests has none). For a function of the repository its own head says it.
  An argument left out takes it.
  A written `None` switches it off, so it is missing.
- With a missing value `=`, `in` and `~` are false and `!=` is true. Two missing values are not equal. In a message it prints `(none)`.
- `<`, `>`, `+`, `-` and `*` on a field that may be missing do not load (**GRL030**) until `exists x.f and` or `no x.f or` stands before them. The message prints both lines.
- A rule that compares such a field needs one example that leaves it out (**GRL011**). This would have shown the hole in today's SEC102, which looks for `secure=False` and
  is silent about a bare call.
- An unreadable value makes the comparison undecided. If the whole condition stays undecided, the rule cannot tell, and the message says **what** could not be read, and
  where. What follows from it, each rule says itself ([D65](#d65)). All four readers had expected a plain
  finding at `**options`, so the sentence matters.
- A claim nobody has verified (a comment that says "calls api.send") never makes an Error. If the rule is broken only with it, the rule cannot tell, cause
  `assumed`; if it is fine only with it, it is clean in the daily check, printed as "holds, assuming ...", and owed at a release (D121).
- One certain violation is an Error, even when other candidates are undecided.
- **Undecided members.** `count` over things of which some are undecided is a range, and a comparison holds only when it holds at both ends:
  3 certain and 2 undecided calls are not "more than 3", and not "at most 3" either. A thing whose `where` is undecided is looked at and can never become an Error.
  `no` over a list that is open (`{ secure: true, ...opts }`, a YAML `<<: *base`) is undecided when nothing certain was found.
- A file that does not parse is one Unresolved, cause `parse-error`, for all rules together.
- Code at the top of a file belongs to the file: there `unit` is the file itself, so it is never missing.
- `exists e.attr.defer` asks whether the attribute is written, with or without a value; `alt=""` is written.

---

<a id="d51"></a>

## D51. The word list

**Question.** Kinds and fields come from one list, `words.toml` (D13), and the list will move with nearly every release: 27 of 40 requests need a word that is not in it.
What happens to a rule that was written for an older list?
And how does a word get in?

**For refusing every older file.** Simple and safe. **Against.** Every pack from outside would turn red with each release, though not one of its words changed.
**For loading everything.** Quiet. **Against.** A word that stayed and means something else is the worst case: the rule loads, finds nothing and looks clean.
This review does it itself: `~ "TODO"` was a regular expression and is a glob now.

**Decided: `catalog N` is the first line of every rule file, and only the words a file uses are compared.**

```toml
# words.toml, after some releases. The first list that ships is number 1
[[word]]
word       = "path"
rule_field = { kind = "Key", field = "path", type = "text", since = 1 }
by         = "grimble"                             # who supplies it
says       = "where a key stands in its file; list items count: /jobs/build/steps/0"
changed    = { at = 8, was = "list items did not count: /jobs/build/steps", write = "/* for the item" }
[[word]]
word       = "serialized"
rule_field = { kind = "Step", field = "serialized_per", type = "text", since = 1 }
by         = "grimble"
replaces   = ["exclusive_per"]                     # names this field had before. The message prints the new one
guesses    = ["mutex", "lock"]                     # what people type first. Answered the same way, never accepted
```
```text
GRL028 packs/load/rules/busy.grl:1   written for word list 7, this is 9. 2 of its 14 rules did not run
         line 6  `Key.path`        changed in 8: list items count now. Write `/*` for the item
         line 4  `s.exclusive_per` is gone. Write `s.serialized_per`
       then write `catalog 9`
GRL028 rules/shop.grl:1              no `catalog` line. Write `catalog 9` first
GRL028 packs/new/rules/a.grl:1       written for word list 10, this program knows 9. Nothing of this file was read: update the program
```

**Exact rules**

- A used word that is gone or changed after N, or came after N, keeps its rule from running. The others run.
  Of a file whose number is higher than the list in the program nothing is read. All of it is **GRL028**, an Error.
- There is one grammar and one list. N never selects an old meaning; it only tells the author what to look at again. `atoms.toml` of a pack carries the same number.
- **The number goes up by one** with the first change after a release that adds, changes or removes a word; the changes after that one, up to the next release, keep it.
  A file that uses a newer word names the newer number. Of a file without a `catalog` line nothing runs.
- Each release writes a copy of its list into the repository, and a test compares with that copy: a word whose type or `says` text differs without a `changed` line makes the build red.
  `reworded = 10` says that only the sentence got clearer; it stops nothing.
- **A new word needs** two rules that ask for it, a named supplier, `since`, and three examples (fire, clean, cannot tell). A rule that uses a word without a supplier does not load.
- An adjective that no file shows (high volume, bursty, hot, production service) never becomes a word.
  The idea is rewritten to what a file shows, becomes a number in the model (`rate`, `limit`), becomes a hint, or closes with `no fact: high volume`.
- **Numbers of rules.** A ticket names its rule by family and slug, "STORE redis-set-without-ttl". The number comes when the file is written:
  `grimble rule new STORE redis-set-without-ttl` takes the highest number ever used in the family plus one (`cargo dev new-rule` does the same for a rule in Rust).
  The file name is the reservation: two branches with one number do not merge. 67 open titles with invented numbers are rewritten once, and the old number stays in the text
  as `was STORE103`. This is a habit of this repository, no feature of frob.

---

<a id="d52"></a>

## D52. What a rule sees of code

**Question.** Which facts about code does a rule need that it cannot see today: "request handler", "in a loop over the result", "the timeout of this call", "caught"?
And who says them, the code or the model?

**For the model.** A step says what a place is for. Whoever wrote it knows the intent, and one source is enough.
**Against.** On the first day there is no model, and an agent that forgets a line silences the best rules.
Frameworks, client libraries and manifests state most of these facts already.

**Decided: code and model both supply such facts, and a rule sees them as one kind.** Four new words and two wider ones answer 17 of the 27 requests.
Seven come later with a reader for more files, three never come because no file shows them.

| Word | | What it is | Filled by |
|---|---|---|---|
| `Entry` | new | a place where somebody outside can start our code. Fields `kind` (api, cli, topic, job, schedule, ui, library), `key` (`"GET /orders/:id"`), `unit`, `framework`, `step` | rows per framework and manifests. The model starts nothing: it only fills `step`. A step that no way in reaches stays PLAN046 (D32) |
| `Effect` | new | a library call that does something outside. `name` (`"db.exec"`), `function` (`"redis.Redis.set"`), and what the row fills in: `engine`, `table`, `op`, `key`, `ttl`, `host` | rows per library call |
| `c.function` | new | the full name a call resolves to. `c.name` is only the last word, and a rule that rests on it is a guess (D54) | language adapter |
| `feeds` | new | the result of a call, or a parameter, ends in an argument of that call, in the thing it is called on, or in the list of that loop | language adapter, inside one function; through other calls: cannot tell |
| `Key` | wider | also keys of object literals, of named arguments and of every document in a YAML file | language adapter |
| `Branch` with the role `catch` | wider | the part that runs after an error | language adapter |

```grl
catalog 1
let serves_a_request(f: Function) = exists e: Entry where e.kind = "api" and (e.unit = f or e.unit reaches f via calls+)

rule SQL110 "one-query-per-row" {
  for u: Effect where u.name = "db.query" and serves_a_request(u.unit)
  forbid exists l: Loop, q: Effect where u inside l and q.name = "db.query" and q feeds l
  report u "one query for every row of the one before: join them, or ask for all ids at once"
}
rule ROUTE110 "admin-route-without-check" {
  for e: Entry where e.kind = "api" and e.key ~ /^[A-Z]+ \/(admin|internal)\b/
  require exists c: Effect where c.name = "verify" and e.unit reaches c.unit via calls*
  report e "{e.key} answers everybody who can reach the server"
}
```
```text
error       shop/report.py:5       SQL110    one query for every row of the one before (line 4)
unresolved  legacy/pyproject.toml::django  no-route-table   no row reads its routes: 9 rules did not look at 43 files
read: 41 ways in (38 fastapi, 3 commands), 212 statements in 31 files
```

**Exact rules**

- A request handler is the `unit` of an `Entry` of kind `api`; code is on a request path when that unit reaches it.
  This stands once, as `serves_a_request` in the shipped library. "Hot path" means this and nothing more.
- **The full name of a call.** When the type of the thing in front is known, `c.function` is its full name (`redis.Redis.set`).
  When it is not known, but the last word fits and the file imports the library, the call cannot be told, cause `unresolved-edge`.
  In every other case it is not that function: `prices.keys()` in a file without redis is nothing. So it is today for effects (`capabilities.md` 3.5.2), and now it holds
  for rules too. Examples therefore need an import and a typed receiver; those of STORE101, SQL101 and others get both when they are rewritten.
  What a language brings along stands under its module: `builtins.open`, `builtins.eval`; in JavaScript `globalThis.fetch`.
  What a factory gives back stands in its row, `names = ["sqlite3.connect"]` with `gives = "sqlite3.Connection"`, or in the written return type of our own function. Any other
  factory is `unresolved-edge`.
- **One `Effect` is one call, one operation and one table,** as CAP001 counts them: `INSERT INTO archive SELECT * FROM users` is a `db.exec` on `archive` and a `db.query` on
  `users`. Several findings of one rule at one call are one finding.
- **`feeds` follows a value inside one run of a function.** A value made at the top of a file is made once and shared by all runs, so it feeds nothing inside a function:
  the answer is no, not "cannot tell". `new Redis()` is a `Call` like `Redis()` in Python, and its `function` is the full name of the class.
- **The fields of an `Effect`** are the slots of its row, under their names (`capabilities.md` 3): `path` and `ops` for files, `host` and `port` for the network, `bin` and `shell` for a
  process, `table` for a store. One name differs: the variable that `env.read` reads is its `key`, because `name` is the name of the effect.
- **A variable is read by a call, an index or a property.** `os.getenv("A")`, `os.environ["A"]`, `process.env.A` and `import.meta.env.A` are each one `env.read` with the key `A`.
  Who takes all of them (`dict(os.environ)`) has no key that can be read. The rule below holds for all four.
- What a framework runs before the function (middleware, decorators, `Depends`) counts as called by the entry.
- Production code is code that an entry reaches and that is no test. There is no other list.
- **One cause, one finding.** A framework in a manifest without rows, or a port that is opened where no way in was read, is one `no-route-table` per package.
  It says how many rules and files wait. The same for `unknown-dep` (a package that our code imports and no row knows, D62;
  the word exists) and `opaque-value` (a statement put together at run time). New besides `no-route-table` is only `no-start`: a node without any way in.
- Ways out, in this order: a row in the project's own pack, a `link` in the model with the list of ways in, or
  `accept no-route-table at "legacy/pyproject.toml::django" owner= until= because=`. `accept` takes what the finding prints: its place, and its name (a rule or a cause;
  only `arbitrary-execution` can never be accepted).
- `read: N ways in` is printed in every run, also when N is 0.
- Terraform, proxy and mesh files come later as `Key`s of their files (`/resource/aws_lb/web`), never as kinds of their own. Later too: `is optional` for TypeScript, metrics.
- Wrong guesses in the word list: Route, Handler, Endpoint, Entrance, EffectUse, Use, Item, Catch.

```grl
catalog 1
table env(name: text, why: text) from config                        # [[tables.env]] in frob.toml, one row per variable
rule SHOP010 "variable-nobody-listed" {
  for u: Effect where u.name = "env.read"
  require exists v: env where v.name = u.key
  report u "{u.key} stands in no `[[tables.env]]`: add it and say why, so that whoever deploys knows it"
  example fire {
    config """
[[tables.env]]
name = "SHOP_KEY"
why = "signs the receipts"
"""
    file "shop/keys.py" """
import os
KEY = os.environ["SHOP_KEY"]
DEBUG = os.environ["SHOP_DEBUG"]               #~ error
"""
  }
}
```

---

<a id="d53"></a>

## D53. Stores, caches and queues

**Question.** Is it Redis or Postgres, may a call be repeated, does the cache entry end? Fourteen old tickets ask for words such as `engine`, `shards`, `write_volume` or
`store-redis`. Which of them come?

**For an attribute `engine` on the node.** One line, readable, and a rule needs no code to answer.
**Against.** The client library says it already, so the line would be typed a second time and could be wrong.

**Decided: no new word in the model.** The row of the client library says the product. Copies, zones, pools and sizes stand in the files that `config` names.

| The flow says | It allows, on the entities held there | For a cache | For a queue |
|---|---|---|---|
| `api reads S` | `db.query` | `cache.read` | `queue.receive` |
| `api writes S` | `db.exec` | `cache.write` | `queue.send` |
| (only a `may` with a reason) | `db.ddl`, `db.admin` | | |

The four `db.*` names exist. The four with `cache.` and `queue.` came out of the poll: all four readers expected `cache.` and `queue.` for these calls, and two of them called the cache "a
database" when it said `db.exec`.

```toml
[[engine]]                          # one row per product, in the shipped library
name         = "redis"
keeps        = "keys"               # rows | documents | keys | messages | points
transactions = "MULTI"              # left out: there are none, and `atomic` over two writes is refused
[[vocab]]
lang  = "python"
class = "cache.write"
names = ["redis.Redis.set"]
params = ["name", "value", "ex", "px"]              # so `r.set(k, v, 60)` has a `ttl` as well
slots = { engine = "=redis", op = "=set", key = "kw:name", ttl = "kw:ex|kw:px" }
```
```grl
catalog 1
rule STORE106 "cache-write-without-end" {
  for u: Effect where u.name = "cache.write" and u.op = "set"
  require exists u.ttl
  report u "`{u.key}` never ends: give it a time"
}
rule GUAR016 "more-connections-than-the-store-takes" {
  for p: Effect where p.name = "db.pool" and exists p.size
  forbid exists f: Flow, n: Key, m: Key where f.from = p.node and f.to.kind = "store"
     and n.file.path = f.from.config and n.name = "maxReplicas" and exists n.value
     and m.file.path = f.to.config and m.name = "max_connections" and exists m.value
     and p.size * number(n.value) > number(m.value)
  report p "{p.size} connections x {n.value} copies ({n.file.path}:{n.line}) is more than {m.value} ({m.file.path}:{m.line})"
}
```
```text
shop/db.py:7   GUAR016  Error   25 connections x 10 copies (deploy/api.yaml:31) is more than 200 (deploy/postgres.yaml:14)
```

**Exact rules**

- `op` is a closed list, read from the statement or from the row: get, scan; insert, update, upsert, delete, set, incr, append; begin, commit, rollback, lock.
  `idempotent` and `atomic` read it: a `set` may be repeated, an `incr` may not.
  A `scan` asks for no certain row: in SQL a SELECT without `=` or `IN` in its WHERE and without `count`, `sum` and their like. For other stores the row says it.
- **Which store a call means.** First the node that holds the entity of its table (`code_name`, else the entity's own name).
  A call that names no table (a queue, a cache, a log, `SELECT 1`) means the node or `link` that its client is bound to;
  without one, the only node of that kind to which a flow of this node leads. Several candidates are Unresolved, and the message prints the line to write. None is CAP001.
- `begin`, `commit`, `rollback`, `SET` and opening a pool belong to the connection: whoever has any flow to that store may do it.
  The first four are the effect `db.transaction`, and `op` says
  which one it is, also when it is a statement (`execute("BEGIN")`). The pool is the effect `db.pool`, with its `size`.
- **A transaction lasts.** `h inside t`, with a `t` that begins one, asks whether `h` stands where it is open: in the block of `with conn.transaction():`, in the function that
  `prisma.$transaction(...)` gets, under `@transaction.atomic`, else between the call and the next `commit` or `rollback` of the same function.
  `atomic` on a step reads the same stretch of code. What a called function does in there is not followed.
- In files that the store node owns (its migrations) CAP001 asks for no `db.*` at all. Everywhere else `db.ddl` needs a `may` with a reason. A `may` that only repeats a flow is CAP002.
- A cache is a node of `kind cache`, or a product that can only be one. A name with `cache` in it is a hint at most.
- A client library that our code imports and no row knows is one `unknown-dep` (D62).
- `store.read`, `store.write`, `store-redis`, `attr engine`, `db.tx` and `db.begin` go into the word list as wrong guesses.
- **A message must not get lost.** A step that changes a row and then sends to a queue loses the message when it stops in between.
  PLAN060 asks about it, now also where the thing has a state table.
  Two ways out: the message is a row of the same commit, and a step of its own sends it; or the loss is accepted, `f_put fails => ok because=... verified_by ...;`.
- Whoever stores the message and forgets the one that passes it on gets the first rule below (pack `sysdesign`). When somebody else sends to the same queue, that rule is
  content. So a second one asks for a flow that reads each entity whose contract also travels through a queue (SYSDESIGN `stored-message-nobody-sends`).
  A relay outside of the repository is a node of `kind external` with the trust of the queue, because it only passes our own rows on.
- **A table that the code uses and no entity names** belongs to the store its client is bound to, and a flow to that store allows it. Its states, writers and labels are not
  known, so no `only` and no `states` can hold there. The last line of a check counts such tables (`14 tables, 3 without an entity`), and `next` prints the finished `entity` line.
- No word for priority: two queues, each with its own `taken within`. "Take the next job" without an order is an Error (second rule), because PostgreSQL then gives any of the rows.

```grl
catalog 1
rule SYSDESIGN105 "queue-with-one-end" {
  for q: Node where q.kind = "queue"
  require exists w: Flow, r: Flow where w.to = q and w.verb = "writes" and r.to = q and r.verb = "reads"
  report q "`{q.name}` has one end: say who puts messages in and who takes them out"
}
rule SQL114 "next-job-without-an-order" {
  for u: Effect where u.name = "db.query"
  forbid u.statement matches sql`SELECT $$$cols FROM $jobs WHERE $cond LIMIT $n FOR UPDATE SKIP LOCKED`
  report u "takes any waiting row of `{jobs.text}`: say which one is next, for example ORDER BY created_at"
}
rule SQL115 "somebody-else-is-asked-while-rows-are-locked" {
  for h: Effect where h.name = "net.connect"
  forbid exists t: Effect where t.name = "db.transaction" and h inside t
  hint h "the rows stay locked until `{h.function}` answers, and a rollback does not take it back: call before or after"
}
```

---

<a id="d54"></a>

## D54. A guess only hints

**Question.** Many rules guess: from a name, from the shape of a function, from a number nobody here chose. What may such a rule do?

**For an Error with an easy way out.** A hint is ignored. **Against.** A wrong Error costs a waiver, and waivers teach people to waive. Decision AD-2 says already that a guess never fails.

**Decided: `hint` stands where `report` would stand.** One word replaces the settings `severity`, `nature` and `waivable_by`.
And the loader decides what a guess is, not the name of the family.

```grl
catalog 1
rule SEC131 "part-of-a-host-compared" {                       # in a pack. `host` is only a name, so this is a guess
  lang python
  for b: Branch
  forbid b matches python`if $needle in $hay: $$$body` and hay.text ~ /(^|[._])(host|origin)$/
  hint b "`in` also finds `bank.example.evil.com`: compare the whole value"
}
rule STORE101 "redis-keys-command" {                          # exact: a row knows the client
  for c: Call
  forbid c.function in "redis.Redis.keys", "ioredis.Redis.keys"
  report c "KEYS walks the whole database while everybody else waits: use SCAN"
  cannot_tell only counts because "slow, but nothing is lost"              # D65
  example fire python """
import redis
r = redis.Redis()
r.keys("session:*")                                           #~ error
"""
  example clean python """
prices = {}
prices.keys()
"""
}
```
```text
$ frob next
  hint SEC131   7 places   `in` also finds `bank.example.evil.com`: compare the whole value     shop/hooks.py:14, shop/cors.py:9 ...
                                quiet below 14 places:      [rules.SEC131] quiet_below = 14   with a `because`, in frob.toml
with `report` in place of `hint` the pack does not load:
PACK005 packs/acme/rules/SEC131.grl:6   `report` rests on a name (`hay.text ~ ...`): write `hint`, or ask for a fact (`Effect`, `Entry`, `Key`)
```

**Exact rules**

- In a **pack**, `report` may not rest on a pattern over a name or over code text, nor on the bare name of a call (**PACK005**).
  Text that is itself the subject (a comment, a heading) is fine.
- A **project** may report on its own names, because it chooses them.
- A hint is one line per rule in `frob next` with the number of places. It has no exit code, is never Unresolved, and needs no waiver.
  Its examples carry the same marks: `~ error` says where the rule speaks, not how loud.
  `[rules.ID] quiet_below = 14` with `because` keeps it quiet as long as it has fewer than 14 places; `next` prints the line with the doubled number.
  Nobody has to agree to that, because a hint stops nothing.
- In one step the rules that rest on a likeness or on names become hints: COH004, NEAT031, DUP002, DUP004 to DUP006, TIME003 (a fixed date in a test beside a clock), the
  convention items of LAUNCH, and what looks for personal data by the names of fields: PII101 to PII103 and COMPLY101, which is called PII104 from then on.
  COH001 to COH003 and DUP001 stay as they are, because they prove what they say (the owner agreed to that for COH001 in FL12).
  Those of crunk were sorted in [02-crunk-rules.md](02-crunk-rules.md). Every other shipped rule that rests on a bare name or on code text (STORE, SQL, SEC, ROUTE) is rewritten to
  `function`, `Effect` or `Entry` in the change that brings these words, so none of them is weaker for a day. What no such fact answers becomes a hint.
- A hint becomes a report when at most 2 of 40 places drawn at random are wrong (small point 9).
  In a pack the result stands in `judged.toml` (the 40 places, who judged them, how many were wrong), and PACK005 steps back for that rule.

---

<a id="d55"></a>

## D55. Who checks at the door

**Question.** A boundary says that nobody gets in without a token. Which function checks it? Today the model names it with `via`. Can the tool find it?

**For writing it down.** The model is the promise, and a name in it can be reviewed. **Against.** In most services exactly one function does it, every way in passes it, and
the line only repeats the code.

**Decided: `boundaries.md` 4 stays. The tool finds the function and prints it; `via` is written when there are several candidates or none.** Three things are new:
a row says how a library function refuses, an argument can switch a check off, and a function that a `limit` or an `only` names is no candidate.

```toml
[[vocab]]                                    # the table that effects use
lang    = "python"
class   = "verify"
names   = ["jwt.decode", "argon2.PasswordHasher.verify"]
refuses = "raises"                           # raises | returns | status | never
off     = ["jwt.decode[options~=verify_signature.*False]"]       # with this argument it checks nothing
[[vocab]]
lang    = "typescript"
class   = "verify"
names   = ["jsonwebtoken.decode"]
refuses = "never"                            # it unpacks a token and checks nothing
```
```text
$ grimble explain b_session
b_session   checked by shop/auth.py::session (jwt.decode, raises), on 14 of 14 ways in
            not chosen: shop/limits.py::throttle (named by `limit`)
web/auth.ts:8   FLOW005   via-cannot-refuse: `jsonwebtoken.decode` unpacks a token and checks nothing. `jsonwebtoken.verify` checks
```

**Exact rules**

- **Sections 3 and 4 of `boundaries.md` hold.** So a session check and a parser on every way in are not "several": the one with a `verify` call is taken.
  One way in that the function does not cover is **FLOW004** for that way in. Two functions that share the ways in are never guessed.
  For `declassify` the function must be able to change the value, and it stands at the sending end.
- A function can refuse when it raises, or when it returns the answer of a `verify` call and a branch leaves on it.
  `@login_required` and `passport.authenticate("jwt")` count through their rows, like a function of the project.
- The one that is taken is printed by `explain` and covered by the yes to `boundary:b_session`. Several, or none, is **FLOW005**, and the message prints the finished `via` line for each.
- **What is no check:** a call that never refuses, one whose argument fits `off`, one whose answer no branch reads.
  For a rule it is no `verify` either, so ROUTE110 is not content with `jsonwebtoken.decode`. Its row feeds one rule, SEC "token-unpacked-not-checked".
  With an argument that cannot be read it is undecided, and that is Unresolved.
- `verify` and `entry.api` say what a call *is*. They are no permissions, and nobody writes a `may` for them.
- About 20 library functions are shipped. A new `verify` row can silence findings, so it needs a yes from somebody else, whether it comes with the project's own pack or
  with one from outside. The review shows which ways in count as guarded because of it.
- The negative test still says whether the function really checks: it sends a bad token and expects the refusal.

---

<a id="d56"></a>

## D56. A project's own rules

**Question.** A project writes `rules/shop.grl`. Who runs it, what does it see, how is it switched off, where do its numbers and lists stand, what happens when it looks at
nothing or runs too long?

**For letting every program run them.** Each has facts of its own, and no other program must be started. **Against.** The two runners of today judge differently:
frob opens ten languages, grimble five.
A rule over workflow files fires in one and is silently skipped in the other.

**Decided.** Seven answers, one principle: a project's rule is as strict as a shipped one, and it can never be quietly idle.

| Question | Answer |
|---|---|
| Who runs it | the program that supplies its kinds. That is grimble for code, files, the model and design values, and crunk for what a measured page shows. Words of both in one rule: **GRL108**, split it |
| What does it see | always the whole repository. There is no `scope` line; the program works file by file where the answer is the same, and `explain ID` prints which |
| How is it switched off | `[rules.ID] enabled = false` with `because`, the same for shipped rules, packs and own rules. A few cannot be switched off (below) |
| Where do numbers stand | for an own rule in its text; for all others in `[rules.ID]`, under the name of the knob. That is their only address: the tables `[neat]` and `[coh]` go |
| Where do lists stand | in the rule's text; in a file the code reads too; or as rows `[[tables.NAME]]` in the config |
| It looks at nothing | If it can never look at anything (there is no such thing here, its table has no row, or a path or full name in quotes is known to no file and no row), an own rule is Unresolved, cause `vacuous`. If it looked and nothing fitted, all is well: "checked 0 of 4,812 calls". A shipped rule passes, and the last line says how many had nothing to look at. If a line of the model names it (`enforced_by SQL104`), it is VMOD024. A hint is never Unresolved |
| It runs too long | each rule may take 20 million steps in one run. Then it stops: what it found stands, the rest is one Unresolved, cause `budget` |

```grl
# rules/shop.grl
catalog 1
table layer(name: text, files: glob, may_import: module*) from config

rule SHOP001 "imports-follow-the-layers" {
  for i: Import where i.own and exists l: layer where i.file.path ~ l.files          # `own`: it leads to a file of this repository
  require exists l: layer where i.file.path ~ l.files and i.target ~ l.may_import
  report i "{i.file.path} may not import {i.target}"
}
# frob:accept vacuous owner=mira ticket=M4V7Q2D because="the first migration comes with the orders table"
rule SHOP007 "migrations-can-be-undone" {
  lang python
  for m: File where m.path ~ "migrations/*.py"
  require exists f: Function inside m where f.name = "downgrade"
  report m "{m.path} has no way back"
}
```
```toml
# frob.toml
[[tables.layer]]
name = "web"
files = "shop/web/**"
may_import = ["shop.web", "shop.api"]       # a module with everything in it: also shop.web.forms, not shop.website

[[tables.forbidden_import]]                  # read by the shipped rule INV002
package = "requests"
files   = ["shop/**"]
except  = ["shop/http/**"]
because = "one client with one timeout: shop/http"

[rules.CI002]
enabled = false
because = "our pipeline tool writes the workflow files and has this check itself"
[rules.NEAT001]
max_lines = 60
exclude = ["shop/vendor/**"]                 # not judged, but its functions still count as callers
because = "vendored code; our own report pages are long tables"
```
```text
# what the reviewer sees: the same code, judged with the rules of the base and of this change
GATE001  CI002    off                                  9 workflows no longer judged    0 findings stop   needs a yes
GATE001  NEAT001  max_lines 40 -> 60        looser                                     3 findings stop   needs a yes
GATE001  SHOP001  gone from rules/shop.grl             96 imports no longer judged     0 findings stop   needs a yes
GATE001  PAY014   condition changed                    the same calls, the same result                   needs a yes
         NEAT002  max_params 5 -> 4         stricter                                   4 new findings    no yes needed
next: frob approve config:rules.CI002 config:rules.NEAT001 rule:SHOP001 rule:PAY014 --review
```

**Exact rules**

- frob starts grimble in every repository that has a file in a language grimble reads. Without a model it runs the rules that need none.
  `frob init` writes the tables of the shipped packs that fit the files it finds, so the rules on code run from the first day; later `next` names a shipped pack that fits files
  here and has no table. There is one settings file, at the top ([FL34](04-frob.md#fl34)); it is called `grimble.toml` only where frob is not used.
  frob's own runner, the table `[grl]` and `rules/*.grl.toml` go.
  If grimble is missing, late or another version, its rules did not run: `not_run=grimble` ([D65](#d65)). An answer of grimble that arrives and cannot be read is SIB001.
- A rule sees code, files and the model, never tickets and never what a change touched. "Whoever changes this must look at that" is a tie with a look (`frob ack`).
  `Ticket`, `Lease`, `ChangedPath` and the example lines `diff` and `lease` go. A rule about the model in a repository without one is one Unresolved at its own line.
- `[rules.ID]` knows `enabled`, `exclude`, `budget`, for a hint `quiet_below`, the knobs of that rule, and `because`.
  An unknown id, knob or type is **GRL032** at that line, with the nearest name.
  `enabled = true` switches on a rule that ships switched off. Two groups cannot be switched off:
  the rules that stand for WCAG level A and AA ([CK8](01-crunk.md#ck8), rule 4), where one place can have an exception;
  and the rules that guard the checks themselves, each of which names its own way out: GATE001, GRL016, GRL028, LAW001, CFG002 and the families EXC, BASE, PACK and SIB.
- **What needs a yes from somebody else** (**GATE001**). A new rule needs none. Every change to a rule that exists needs one:
  its condition, a library it uses, a row of its tables, an old example, `exclude`, `enabled`, a rule or a pack taken out.
  Free are only a better `report` text or `explain`, a new example, and a number that got stricter.
  Which way is looser the loader reads from the condition (`> knob.most` under `forbid` gets looser when the number grows); where it cannot tell, every change asks.
- The program judges the same code with the rules of the base and of the change and prints what starts and what stops.
  **That table is for the reviewer. It does not decide whether somebody is asked:** a rule can be hollowed out in one ticket without a single finding stopping, and the next
  ticket walks through the hole.
- A file that the base judged and that a ticket moves under an `exclude` is still judged in that ticket.
- For a rule inside the program the base's program judges the base (FL3). What the new one no longer finds stands in the same table, also when a project installs a new
  version. Its examples are its text here: one that goes or changes needs a yes.
- Without a list of reviewers nothing waits, and every run prints "2 rules off, none reviewed".
- One finding is parked with `accept`, one place for good with `exempt`, a folder with `exclude`.
- **A forbidden library** is a row for the shipped rule INV002, which runs without a model too. All four columns are written; everywhere is `files = ["**"]`.
  A row whose `files` fit no file is Unresolved, `vacuous`; a `package` that nobody imports is fine, because that is what the ban is for.
  In a blind test all twelve readers said rightly what such a row lets through and what not, `requests_mock` and `requests.auth` among the questions.
- Rows of the project are added to the rows a pack ships; nothing drops a shipped row. A column that is missing or of the wrong type is GRL032. A table without a row is `vacuous`.
- One step is one condition tried once for one choice of things, or one edge followed in a walk. It does not depend on the machine. More steps:
  `knob budget: number = 60 "why"` in an own rule, `[rules.ID] budget = 60` for others. The number always counts millions. More steps cost only time and need no yes.
- An id has one owner. An own rule in a family that the program owns is **PACK004**, and the shipped rule goes on running. A family of a pack from outside may be used
  again, because its rules are called `acme::TXN001`.

---

<a id="d57"></a>

## D57. Packs

**Question.** What is a pack, what may it bring, how is it switched on, and what happens when it changes?

**For much freedom and much machinery** (levels, signatures, a download command, code). It would be ready when strangers come. **Against.** No pack from outside exists.
One owner maintains everything, and each door must be guarded for years.

**Decided: a folder of text files, its name in front of all it brings, one table that switches it on, one digest that pins it.** This also closes a hole that is open today:
a pack with an effect called `process` makes `may own::process` cover every `process.spawn`, although `may process` alone is refused.

```toml
# packs/acme/pack.toml
name        = "acme"
version     = "2.5.0"
description = "Rules for the ledger client"
licence     = "MIT"
# packs/acme/atoms.toml
catalog = 1
atom  = [ { name = "ledger.post", args = "name" } ]                    # outside this folder: acme::ledger.post
vocab = [ { lang = "python", class = "ledger.post", names = ["acme_ledger.post"] },
          { lang = "python", class = "net.connect", names = ["acme_http.send"] } ]     # a known effect: only rows that find MORE
# frob.toml: the table is the switch
[packs.acme]
from  = "https://git.example.com/acme/rules"                           # where its next version is found. Printed, never fetched
paths = ["billing/**", "jobs/**"]
# frob.lock, written by the update
[pack.acme]
version = "2.5.0"
digest  = "blake3:91ce..."
```
```grmb
node billing : trusted { owns "billing/**";  clearance Internal;
  may acme::ledger.post("eu") because="the daily close";
  may acme::ledger.pots("eu") because="typing slip"; }                 // MDL016: nearest name `acme::ledger.post`
artifact r_close : requirement { documented_by "docs/req.md#close";  enforced_by acme::TXN001; }
```
```text
$ git clone -q --branch v2.5.0 https://git.example.com/acme/rules ../acme-new
$ grimble pack update acme ../acme-new --dry-run
acme 2.4.0 -> 2.5.0    9 files
  ~ acme::TXN001   no longer looks at `executemany`      3 findings would stop, first: billing/close.py:41
  + acme::TXN009   "a-refund-has-its-own-transaction"    2 new findings
  + row            acme_http.send is `net.connect`       4 calls, first: jobs/close.py:12
nothing written. Then: frob approve pack:acme --review
```

**Exact rules**

- A pack is `packs/NAME/` with `pack.toml`, `atoms.toml`, `rules/**/*.grl`, `lib/**/*.grl`, `shown/` ([D64](#d64)), `README.md`, `LICENSE`. NAME is `[a-z][a-z0-9_]*`. One loader reads it;
  the single-file form and the second loader go.
- Outside its folder every name is written in full, `acme::TXN001`, `acme::ledger.post`; as a key in TOML it is quoted, `[rules."acme::TXN001"]`.
  A bare name belongs to the program or to the project.
  Effects are compared by full name, and every check on a bare effect also runs on a full one.
  Every place that names an effect, also `never web uses X`, looks it up through one function; an unknown one is **MDL016** with the nearest name.
- A pack may bring rules, `let`s, effects, rows that find effects or fill the program's closed classes (`verify`, `entry.api`), and duties (D60).
  **PACK005:** anything else, and every row that could take away a finding about an effect it does not own (an `off`, a `never`, a second row for the same call). **PACK004:** a name twice.
- **A pack from outside needs a yes when it comes and with every update** (`pack:NAME`). Its new and changed rows stand in the table above:
  a row that calls `acme_http.send` a `clock` would let it through every `use small`, and nothing would stop on the day it comes.
- **A rule that ships switched off** stands in `pack.toml`, `off = { SEC141 = "only where the browser asks the database itself" }`. `rule list` shows it with this reason, and
  `[rules.SEC141] enabled = true` switches it on. `next` proposes that where a file imports a library the rule was written for.
- `[packs.NAME]` has `from` and `paths` and nothing more. On means it must run: whatever of it does not run is **PACK006**, once, with the rules and the reason.
  A folder without a table is PACK006 too, because it looks like a guard and is none.
- `paths` narrows what is judged, never what is seen. An entry that matches no file is an Error.
- `grimble pack update NAME DIR` copies from a folder on disk, shows what starts and what stops, and writes the digest over all files (CRLF counts as LF).
  grimble opens no connection. A folder that differs from its pin is **PACK001**; to make it your own, delete `from`, and git is the pin.
- To replace a shipped rule, the project switches it off with a reason and switches the pack on.
  The review lists the findings that stop and says whether another rule reports the same place. `replaces` in packs goes.
- **Shipped packs** are called `web`, `websec`, `sysdesign` and `unity` (today `crunk-web`, `grimble-websec`, `grimble-sysdesign`, and rules in Rust) and lie inside the
  crate that carries them (`crates/gob-packs/shipped/NAME/`), not under `packs/`. What is always on is no pack: `std`, `core-effects` and `crunk-core` become part of the program.
  `[packs.websec]` switches one on. It has no `from` and no digest, because its pin is the version of the program. Where the program sees files that fit a shipped pack, in whatever
  folder, `next` prints the finished table with its `paths`. Only `web` needs no table: it is on wherever crunk is set up, whichever program runs it, because it
  holds rules that nobody can switch off ([CK8](01-crunk.md#ck8), rule 4).
  `packs/` is what a repository uses. Today each file exists twice, once for the repository and once inside a crate.
- **The model's item `pack` goes.** The config switches and the lock pins; a third place for the same version could only be wrong.
- Gone as well: `[packs] enabled`, `[[packs.enable]]`, `[[packs.external]]`, `severity`, `required`, `require_signed`, `families`, `needs`, `replaces`, PACK003, PACK008, PACK010.
- **Code in packs** stays allowed with any effect the project grants it, as the owner decided on 4 October (`packs-and-plugins.md` 9).
  It gets built with the first pack that needs it; until then such a pack is PACK006. The first version of the interface, written down below, needs no grant:
  it gets a file and gives back rows. A granted effect (`[packs.acme] may = ["net.connect(host=...)"]`, with a yes) comes with the first pack that asks for one.
  Code supplies facts, and the text of a rule decides; a program with findings of its own is bound as `[[check.tool]]`.

```
package grimble:facts@1.0.0;                      // the package number is the version of the interface
interface supplier {                              // a function from one file to rows. This version imports nothing
  record node   { kind: u16, field: u16, parent: u32, start: u32, end: u32 }
  record file   { path: string, lang: string, source: string, names: list<string>, nodes: list<node> }
  variant value { text(string), number(s64), flag(bool), place(u32), unknown(string) }      // unknown("why") makes the rule Unresolved there
  record fact   { word: string, at: u32, fields: list<tuple<string, value>> }
  facts: func(f: file) -> result<list<fact>, string>;
}
```

---

<a id="d58"></a>

## D58. Small permissions

**Question.** Every service reads the clock and writes to the log. Must it ask for that? Today such effects have the level `warn`, so a missing permission is printed and nothing happens.

**For levels.** Nobody wants forty lines of `may clock`. **Against.** A line that stops nothing is read by nobody, and the next effect gets the level `warn` as well.
And a function that must give the same price every hour reads the clock unseen.

**Decided: no levels. What is normal here is said once, in a `policy`.**

```grmb
policy small { may clock, rng, exit, stdio.read, stdio.write because="every service here logs and reads the time"; }

node api    : trusted { owns "shop/**";     clearance Secret;    use small;  may env.read("SHOP_DB_URL") because="where the database is"; }
node prices : trusted { owns "pricing/**";  clearance Internal; }                       // no `use small`: the same input must give the same price
```
```text
pricing/rules.py:12   CAP001   Error   `prices` reads the clock and may not: hand the time in, or write `use small;`
```

**Exact rules**

- An effect in the code that no `may` allows is CAP001. A `may` that no code needs is CAP002. Both are Errors for every effect of every pack.
  The closed classes `verify` and `entry.api` are no effects (D55).
- A line that comes from a policy is unused only when no node that takes the policy needs it. The finding stands at the policy.
- **A policy is no way around a promise.** `prices` above may not read the clock. A new `use small;` there is the question `node:prices`, and a new line in the policy is
  `policy:small`, with the list of nodes that get it ([FL21](04-frob.md#fl21)).
- `grimble init` writes the policy from what the code really uses. In a repository that has a model already, the commit that brings this form writes the policy too;
  what is still open goes into the baseline under one ticket (`grimble baseline adopt`, [FL22](04-frob.md#fl22)).
- The key `severity` goes from effects, rows and the lock, and with it `[packs.severity]`, the softer values of `[grimble] unknowns` and the column `sev` of the output calls.

---

<a id="d59"></a>

## D59. SQL

**Question.** Who reads SQL: our rules, or tools that know it well (sqlfluff, squawk)? And who reads the schema, and other query languages?
**For the tools.** They have hundreds of checks. **Against.** They see a file, not the loop around the statement or the store it goes to.
A plug-in in Python would be a second language for rules.
**For reading the schema.** The same `NOT IN` finds two rows or none, depending on whether a column may be empty; an insert that leaves out a required column fails.
**Against.** That is three dialects and then every ORM, and PostgreSQL's own manual knows no general way to say which index is missing.

**Decided: one reader inside the program for statements, in code and in `.sql` files; the two tools for the style and the dangers of a migration.
A rule sees statements, never the schema: what needs the schema asks a migrated database. Other query languages get hints.**

```grl
catalog 1
use "/lib/entries.grl"                                        # brings serves_a_request
rule SQL111 "left-join-undone" {
  for u: Effect where u.name = "db.query"
  forbid u.statement matches sql`SELECT $$$cols FROM $a LEFT JOIN $b AS $short ON $on WHERE $short.$field = $value AND $$$more $$$rest`
  report u "the WHERE throws away the rows that the LEFT JOIN on {b.text} kept: move this condition into ON"
}
rule SEC141 "table-open-to-everybody" {                       # in the pack `websec`, switched off: only for PostgreSQL that a browser asks directly
  for u: Effect where u.statement matches sql`CREATE TABLE $t ($$$cols) $$$rest`
  require exists r: Effect where u before r and r.statement matches sql`ALTER TABLE $t ENABLE ROW LEVEL SECURITY`      # the same $t
      and no d: Effect where r before d and d.statement matches sql`ALTER TABLE $t DISABLE ROW LEVEL SECURITY`
  report u "whoever has the public key reads and writes `{t.text}`: enable row level security and write its policies"
}
rule SQL112 "search-text-starts-with-a-wildcard" {
  for u: Effect where u.name = "db.query" and u.text ~ /\bi?like\b/i
  forbid u.text ~ /["'`]%/
  hint u "reads every row, unless a trigram index helps: run EXPLAIN on real data"
}
rule SQL108 "an-answer-without-an-end" {
  for u: Effect where u.name = "db.query" and u.op = "scan" and serves_a_request(u.unit)
  forbid no u.limit and no o: Call where u feeds o and o.name in "fetchone", "fetchval", "first"
  hint u "reads as many rows as there are, and next year there are more: say how many at most"
}
```

**Exact rules**

- A literal statement in a driver call opens one piece of language `sql`, in the dialect of the driver's row. Permissions, STORE rules and SQL rules all read this one piece.
- A statement that is put together at run time is one `opaque-value` and speaks for all SQL rules. A value pasted into it is an Error (SQL101 to SQL104), and then no
  `opaque-value` stands beside it.
- **A pattern for SQL names every clause.** One that is not named must not be there, so SQL114 is silent as soon as there is an ORDER BY. `$$$rest` at the end stands for all
  others, `AND $$$more` for more conditions in any order, or none. `IF NOT EXISTS`, `IF EXISTS`, `ONLY`, `AS`, quotation marks around names, the default schema and capital letters do
  not count: `create table orders` and `ALTER TABLE ONLY public."orders"` speak of the same table.
- Each statement of a `.sql` file is an `Effect` too; its `engine` is that of the store node that owns the file, else of the only one.
  Where nothing says which engine it is, every dialect that can parse the text has to agree on what it does, as today; if they do not, it is `opaque-value`.
  So a rule can ask for a statement that is missing. **Of a folder of migrations only what runs forwards counts:** no `*.down.sql`, nothing behind `-- +goose Down` or
  `-- migrate:down`. The order is that of the numbers, so 10 comes after 2, and `before` means this order: a later statement, in the same file or in a later one of the same folder.
- sqlfluff and squawk run on `.sql` files only, pinned like every tool. No rule repeats what they say (a new required column, a dropped or renamed one). No plug-in is written.
- **The schema.** Whether an index is missing or a column may be empty, a migrated database answers: a test of the project, or the database's own linter.
  For `NOT IN (SELECT ...)` no rule can know whether the column may be empty, so it is a hint with the advice `NOT EXISTS`. A written list, `NOT IN ('a', 'b')`, is never meant.
  Kinds for columns and indexes come with two shipped rules that ask for them and are wrong in at most 2 of 40 places; sqlc shows how (the files in the order of their names).
- **A later migration can undo a proof.** `enforced_by "migrations/001.sql::one_charge"` leads nowhere (VMOD024) as soon as a later file of the same folder drops or renames
  this constraint or index, its column or its table.
- **Other query languages.** SQL is the only one with a reader. What a Cypher text or a search body says, a shipped rule may only hint at:
  a path without a longest length (`[*]`), a search that begins with a wildcard.
  `$where` in MongoDB stays an Error (STORE105), because its name alone is wrong. A project may report such things in its own `rules/`.
  The row of such a client says which words write, `writes_when = ["CREATE", "MERGE", "SET", "DELETE", "REMOVE", "FOREACH", "LOAD", "CALL"]`:
  without one of them the text only reads, and a text put together at run time counts as both.
- Calls of an ORM are `Effect`s through its rows. An ORM without rows is one `unknown-dep`.
- **How many rows at most** (SQL108) is a hint, because most tables stay small. `limit` is what the statement says (LIMIT, FETCH FIRST, TOP), or a call on the result that the row of
  the client names, `limit_by = "limit"` for `find().limit(20)`. It takes the place of WEBPERF202, WEBPERF203 and the old wish STORE302, which found the same mistake three times.
- Ticket 6M7AGD4 has ten ideas. One becomes a rule, a WHERE that undoes a LEFT JOIN. Two become hints: no LIMIT in a request, and `NOT IN (SELECT ...)`.
  One goes, the function around an indexed column, because no file says which column has an index.
  Two are asked already where the model says `within` (no time limit for a statement) and `atomic` (a long transaction).
  Four need a query plan, which is evidence of the kind `measured`: OR across columns, a nested query in place of a join, DISTINCT that hides doubled rows, COUNT in place of EXISTS.

---

<a id="d60"></a>

## D60. Laws

**Question.** An online shop in the EU needs the right words on its order button, and since 19 June 2026 a way to withdraw online.
Can the tools help without playing lawyer? Old tickets plan a crate, a pack that asks the network, and a level "compliant".

**For strict rules.** A missing button costs money: with an unclear label no contract is made (BGB 312j(4)).
**Against.** Whether a law applies depends on facts no file shows, and a green line would be read as "lawful".

**Decided: the tool asks, the project answers, and the report says only what was looked at.** Countries and four facts stand in one table;
duties are rows with a source and the day somebody read it; a duty is answered by pointing at the thing that meets it.

```toml
# frob.toml, read by grimble and by crunk
[market]
countries   = ["DE", "US-CA"]                 # where you sell or address people. DE brings the EU's rows too
buyers      = "consumers"                     # consumers | businesses | both | nobody
run_by      = "company"                       # company | micro_company | public_body | private_person
renews      = { is = false, because = "single orders only" }                        # takes duties away: somebody else says yes to it
shares_data = { sorry = "asked the owner", owner = "mira", until = 2027-02-01 }     # not known yet: work lands, a release stops
"law.eu.withdraw" = { sorry = "comes with 2.4", owner = "mira", until = 2027-03-01 }

# one row of the list that ships with the programs
[[duty]]
id     = "eu.order_button"
when   = { market = "EU", buyers = ["consumers", "both"] }
asks   = "crunk"                              # words, buttons, what is ticked: crunk. What is stored, sent or reachable: grimble. Or both
says   = "The button that places a paid order says only that the order costs money."
source = "Directive 2011/83/EU Art. 8(2); BGB 312j(3)"
url    = "https://eur-lex.europa.eu/eli/dir/2011/83/oj"
read   = 2026-12-25                           # the day somebody opened the source. A row without it does not load
words  = { en = ["order with obligation to pay"], de = ["zahlungspflichtig bestellen"] }      # only words printed in the law
```
```html
<button data-id="buy" data-copy="checkout.buy" data-satisfies="law.eu.order_button">Jetzt bestellen</button>
```
```text
$ frob status --view law
Germany, California.  Commit 4be1c09.  Sources last read 25 December 2026, California on a mirror.
Questions that laws ask of this shop, and what we found. Not legal advice.
  cannot tell     eu.order_button   de  "Jetzt bestellen" is not printed in the law, and nobody has read it yet
                                    next: frob approve law:eu.order_button@de --review
  untested        eu.withdraw           sorry: comes with 2.4 (mira, until 1 March 2027). A release stops here
  untested        us_ca.optout          shares_data is not answered
  passed          eu.banner_refuse      2 layers looked at: each has a button to refuse
  not applicable  de.cancel_button      renews = false (mira, read by rev-a)
  ... 14 more
19 duties: 9 passed, 1 cannot tell, 4 untested, 5 not applicable
```

**Exact rules**

- `countries` is the only switch. As soon as the repository has a page (a page file of crunk, or an `Entry` of kind `ui`), a missing table is one Error (**CFG002**),
  printed by the program that runs the check (frob, where it is used);
  `countries = []` with a reason ends it.
  A repository without pages is never asked. A fact is asked only when a row of a declared country reads it.
- An answer that takes duties away (`false`, `businesses`, `nobody`, `micro_company`, `countries = []`, a country removed) needs a reason and a yes from somebody else
  (GATE001). So does the first `[market]` table: a shop in Berlin that writes `["US-CA"]` on the first day removes nothing and still says something false.
  `micro_company` also needs `until`, at most a year ahead, because a company grows without a change in the repository.
- A country without rows of its own prints `cannot tell: no rows of its own for FR`, also a member state that has only the EU's. Silence would look like "nothing to do there".
  This line stops nothing. `cannot tell` in this report is no finding and stops no landing; a text that still needs its yes is owed (FL14).
- **Who answers whom.** What stands on the screen is crunk's half: the answer is `data-satisfies="law.ID"` on the control. Where the control is not our HTML
  (a screen of a game, the banner of a service), the page file answers in the view: `satisfies = { buy = "law.eu.order_button" }`, and the shot names the box.
  What is stored, sent or reachable is grimble's half: the answer is `satisfies law.ID` on a requirement, claim or scenario.
  A row that asks both wants both answers, and one does not count for the other, because crunk never reads the model (CK1).
  So nobody gets around CONSENT004 with a line in the model. No answer is **LAW001**, an Error, printed by each program for its half.
  A row that asks a program which is not set up is `untested`, and the line names the command, for example `crunk init`.
  It stops the change that brings it (a new country, a new version of the list, a new page) and no other (FL8).
- What the shop has not built yet gets a `sorry` line in `[market]`, or a requirement with `verified_by sorry`. Work lands, a release stops.
- **Words.** The law's own printed words pass. All others are `cannot tell` until `frob approve law:ID@LANG --review`.
  The yes holds for this text, this language, this row. Compared is all the control shows and its spoken name; one more word makes it unequal, because the law says "only".
- Before `from` a duty is listed with the days left and stops nothing.
- **Five words**: passed, failed, cannot tell, untested, not applicable. Zero places looked at is never `passed`. An exception never turns `failed` into `passed`.
  No score. The words "compliant", "conformant" and "certified" stand in no message; one test over all texts holds that.
- The rows ship with the programs, like rules, and a new version brings new ones. A row nobody has read again for 12 months is an Error in the slow lane of this repository.
  A pack may bring rows for a country the list does not know.
- crunk checks four rows on the running page: CONSENT004 (a button to refuse on every layer), CONSENT005 (no optional consent ticked), TRUST002 (no paid extra ticked)
  and TRUST003 (a countdown that starts again; needs `controls`). They judge only what carries a `data-satisfies` or stands under `satisfies`.
- grimble checks "nothing before the yes" from the model: `claim quiet { system.loads_stats only after customer.says_yes; }` (ORD001), plus one test of the first visit.
- **Not built:** the crate crunk-supply, `--pack supply`, the level T5, `--net`, DEP001 to DEP003, THIRD001, CARBON001, the families COMPLY, LEGAL and crunk's SEC.
  COMPLY101, the one rule of them that ships, looks for words like `password` in a log call: it becomes the hint PII104. Where a field carries a label, the exact answer is D36.
  Dependencies are `grimble vet`; secrets and headers are grimble's SEC; a script from another host needs `may net.connect ... because=`.

**The first rows.** Each source was opened on 25 December 2026. Two ids in one line are two rows.

| Row | Asks | What | Source |
|---|---|---|---|
| `eu.order_button` | crunk | the order button says only that the order costs money | [2011/83/EU Art. 8(2)](https://eur-lex.europa.eu/eli/dir/2011/83/oj), [BGB 312j](https://www.gesetze-im-internet.de/bgb/__312j.html) |
| `eu.withdraw`, `eu.withdraw_label` | both | a way to withdraw online, as long as the right lasts; its label | [Art. 11a, by 2023/2673](https://eur-lex.europa.eu/eli/dir/2023/2673/oj), from 19 June 2026 |
| `eu.withdraw_confirm` | both | name, contract, address; then one button "confirm withdrawal" | same, Art. 11a(2) and (3) |
| `eu.banner_refuse` | crunk, CONSENT004 | whoever can say yes on a layer of the banner can say no there | [EDPB cookie banner report](https://www.edpb.europa.eu/system/files/2023-01/edpb_20230118_report_cookie_banner_taskforce_en.pdf), para. 8: most authorities, not all |
| `eu.consent_first` | grimble | nothing optional is stored or loaded before the yes | [2002/58/EC Art. 5(3)](https://eur-lex.europa.eu/eli/dir/2002/58/oj) |
| `eu.consent_ticked` | crunk, CONSENT005 | no optional consent is ticked beforehand | [C-673/17 Planet49](https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:62017CJ0673) |
| `eu.consent_back` | crunk | the yes can be taken back as easily as it was given. No program can see that: `cannot tell` until `approve law:eu.consent_back@LANG` | [GDPR Art. 7(3)](https://eur-lex.europa.eu/eli/reg/2016/679/oj) |
| `eu.extra_ticked` | crunk, TRUST002 | no paid extra is chosen beforehand | 2011/83/EU Art. 22 |
| `eu.provider` | grimble | name, address and email are reachable from every page that somebody outside can open | [2000/31/EC Art. 5(1)](https://eur-lex.europa.eu/eli/dir/2000/31/oj) |
| `eu.false_time_limit` | crunk, TRUST003 | a countdown does not start again after a reload | [2005/29/EC Annex I no. 7](https://eur-lex.europa.eu/eli/dir/2005/29/oj) |
| `eu.a11y_statement` | grimble | public bodies publish a statement on accessibility | [2016/2102 Art. 7(1)](https://eur-lex.europa.eu/eli/dir/2016/2102/oj) |
| `eu.a11y_info` | grimble | covered services say how they meet the accessibility requirements | [2019/882 Art. 13(2)](https://eur-lex.europa.eu/eli/dir/2019/882/oj), since 28 June 2025 |
| `de.cancel_button`, `de.cancel_page` | both | a button to cancel running contracts, and the page behind it | [BGB 312k](https://www.gesetze-im-internet.de/bgb/__312k.html) |
| `us_ca.privacy_link` | grimble | a link with the word "privacy" on the first page | [B&P 22577](https://california.public.law/codes/business_and_professions_code_section_22577), on a mirror |
| `us_ca.cancel`, `us_ca.click_cancel` | both | an online renewal can be ended online; offers to stay come with a way to cancel | [B&P 17602](https://california.public.law/codes/business_and_professions_code_section_17602), on a mirror |
| `us_ca.optout` | both | a link "Do Not Sell or Share My Personal Information" | [Civ. Code 1798.135](https://california.public.law/codes/civil_code_section_1798.135), on a mirror |

---

<a id="d61"></a>

## D61. Taking a promise back

**Question.** An agent makes a red check green by deleting the goal, the harm or the invariant that the check rests on. Does somebody else have to agree?

**For a yes.** A deleted rule, exception or test asks already (D56, FL22, FL28), so the promise would be the cheap way past all of them.
And 56% of the tickets close without a reviewer (FL6): nobody is sure to see the diff.
**Against.** Goals here are names. In 24 commits nobody deleted or loosened one of the 34. A question that comes with every edit gets a yes without being read,
and a scenario can be hollowed out without touching the goal above it.

**Decided: a statement that goes, or says less than before, needs a yes under its own word and name. New or stricter asks nothing.
Until the yes the statement of the base is judged.** For `survives` this is built; now it holds for every promise.

```diff
  // ticket H2J9TQE turns green with three edits
- goal customer { buys { bound latency <= 10 s monitored_by "ops/alerts.yml::buying_is_slow"; }  closes_account; }
+ goal customer { buys { bound latency <= 30 s monitored_by "ops/alerts.yml::buying_is_slow"; }  closes_account; }
- goal crook    { buys_on_others_account;  gets_two_for_one; }
+ goal crook    { buys_on_others_account; }
  entity order { in node db;  holds order_row;  code_name "orders";  key order_id;  only api writes;
-   invariant charged_once "an order is charged at most once"
-     enforced_by "migrations/001.sql::one_charge"  verified_by "tests/prop.py::one_charge", "tests/test_pay.py::twice";
  }
```
```text
$ frob check
design/shop.grmb:33   GATE001  goal:customer.buys             latency 10 s -> 30 s is looser. 10 s is still judged, and one way through takes 14 s
design/shop.grmb:36   GATE001  goal:crook.gets_two_for_one    is gone. It still counts: THR001, no scenario blocks it
design/shop.grmb:61   GATE001  invariant:order.charged_once   is gone. It still counts
$ frob approve goal:customer.buys --review
rev-a   rejected   goal:customer.buys   "the ticket asks for a faster checkout, not for a slower promise"
```

**Exact rules**

- **The name of the question** is the word that stands in the model, and the name behind it: `claim:c1`, `goal:customer.buys` (harms too), `invariant:order.charged_once`,
  `entity:order`; for `artifact r_close : requirement` it is `requirement:r_close`. In a blind test all five writers wrote the first three this way without having seen them.
- **It asks when** the statement is gone, when its `bound` is looser or gone, when a name has left its `requires` or `survives`, when a goal becomes a `non_goal`,
  and whenever the program cannot show that the new form is at least as strict.
- **What belongs to a statement:** its sentence, `bound`, `requires`, `survives`, `evidence`, `enforced_by` and `monitored_by`. A place that has only moved is the same (FL21).
  For a requirement the section that it names with `documented_by` belongs to it, so "at most once" cannot become "at most twice" on the page unseen.
  `verified_by` is left to the tests (FL28).
- **It asks nothing** for a new or a stricter statement, for its `///` text, another order, another file, or another name with the same content.
  Only claims, invariants and requirements may change their names like this. For goals and harms the name is the promise: under another one they count as gone.
- **A line that allows more asks as well,** under the item it stands in: a new move in `states` and a second name in `only` are new, and still they take a promise back.
  Each clause says in the word list which way is looser, with the words of FL19. One that does not say it does not compile.

  | Looser is | In these clauses |
  |---|---|
  | `more` | `bound`, `within`, `limit`, `age`, `taken within`, `retention`; a later `until` |
  | `added` | a move in `states`; a name in `only`, `fails only with`, `calls only`, `reads only`, `via`. The whole clause gone counts too, and a state that is no longer `final` |
  | `removed` | `never uses`, `requires`, `survives`, `erases`, `enforced_by`, `monitored_by`, `evidence`, `idempotent`, `serialized`, `atomic`, `compensate`; another key behind `per` |
  | higher, lower | higher trust or `clearance` of a node; a lower label on a contract or one of its fields |
  | `any` | `owns`, `code_name`, `holds`: another file, table or contract is neither more nor less, so each change asks |
  | `free` | `rate`, `attr`, and all texts |

  `may`, `accept`, `exempt` and an assumed connection have questions of their own. A permission is old when the same node had it on the base
  ([FL21](04-frob.md#fl21)); that another node has it says nothing.
- An entity, an actor or a whole file that goes is one question (`entity:order`, `model:design/shop.grmb`), with the list of what goes with it.
- When the statement of the base names something that is gone as well, it can no longer be judged. Then only the yes ends the finding.
- **An assumed connection** is `link:mail_job`. It counts for nothing until the yes (VMOD023, built). Other ends are a new question.
  Once the tool finds the connection in the code by itself, the line is not needed and is reported.
- If the base lists no reviewer, nothing waits (FL21): the statement goes, and the run of that change prints how many go unseen.
- **Not closed by this:** a weaker answer or a weaker test one line below the goal. A test that goes, or holds fewer assertions, asks by itself (FL28);
  a changed scenario is seen only by whoever reads the diff.
- **Look again** after three months. If nearly every question got a yes without a remark, or one comes every week, only deletions go on asking.

---

<a id="d62"></a>

## D62. What nobody has a row for

**Question.** A package that no row knows, a command in `package.json`, an action in a workflow: each can reach the network or start a program.
Today the tool is silent about the first two (Rust packages excepted) and wants 86 lines about the third. What should it say?

| | For asking | Against | Decided |
|---|---|---|---|
| package without a row | silence is the worst answer: `duct::cmd("rm", ..).run()` gave no finding, and `never probe uses process.spawn` passed | this repository locks 463 outside packages: hundreds of questions on the first day | one question for each package **our own code imports** (here 80, of which 29 have no row), in every language |
| command in a file | the same `rm -rf` needs a permission in `clean.sh` and none in `package.json`; npm runs `postinstall` on every developer's machine | a script line is what a person types, and a `may` for `vite build` helps nobody | a command is code wherever it stands; a program without a row is counted, not asked about |
| action (`uses:`) | its name in the model is the one thing a reviewer needs | 86 lines for 11 actions, all of them `net.connect("*")`; 27 name a wrong line by now, and nobody noticed | no line in the model; `vet` reads `uses:` like a lock file |

```grmb
node tools : trusted { owns "package.json", "Makefile", "bin/**";  clearance Internal;
  may fs.write("dist/**") at "package.json::scripts.clean" because="throws the last build away";
  may net.connect("deploy.example.com") at "Makefile::deploy" because="uploads the build"; }
exempt unknown-dep at "package.json::clsx" owner=mira because="read it: no network, no files, no environment, no process";      // harmless: somebody else says yes
exempt unknown-dep at "package.json::execa" owner=mira because="besides `execa` we call only its error class";                  // the rest of a package that has a row
```
```toml
# packs/own/atoms.toml: it does something. The row speaks for the functions it names and for no other. `pack:own` needs a yes, because a row can also make a call look harmless
vocab  = [ { lang = "typescript", class = "process.spawn", names = ["execa.execa", "execa.execaCommand"] } ]
action = [ { name = "acme/deploy", does = ["net.connect", "env.read"] } ]

# frob-baseline.toml, written once by `grimble init`
[grimble.unknown-dep.M4V7Q2D]
because  = "packages from before the model; nobody has said yet what they do"
findings = [
  "package.json::got = 3 calls",
  "package.json::zx = 14 calls",            # and 15 more
]
```
```text
$ frob check
web/build.ts:31               unknown-dep  Unresolved  zx: 15 calls, 14 are old. No row says what it does
package.json:12               CAP001       Error       scripts.setup: `curl https://get.example/i.sh | sh` runs whatever arrives (code.eval); node tools may not
.github/workflows/ci.yml:41   VET001       Error       acme/deploy@9f2c1e7 is new here; the comment says v2.3.0. It can read the secrets of this repository and use the job's token
                                                       read it, then: frob approve vet:acme/deploy@9f2c1e7 --review
design/shop.grmb:12           CLAIM003     Unresolved  `never tools uses net.listen`: nobody has said what `playwright` does (package.json::scripts.e2e)
read: 43 packages used, 18 unknown (17 old); 31 commands, 4 programs without a row (vite, eslint, tsc, playwright)
```

**Exact rules: packages**

- One `unknown-dep` for each outside package that our own code imports and no row knows. Its place is `MANIFEST::PACKAGE`, its value the number of calls.
  One call more than the baseline allows is a finding at that call; otherwise an old unknown package would be the way around every permission.
  (That a number alone decides holds for sizes and times, never for counted calls.)
- A package that only comes along with another one is not asked about, unless it runs something when it is installed (npm's install scripts, `build.rs`, a `setup.py`): then it asks
  like one of our own. `vet` reads every lock file that git tracks, and a lock file that does not fit its manifest is VET003.
  One that our code imports and no manifest names is reported at its first import;
  for Python a row says which package an import belongs to (`yaml` is PyYAML). A macro belongs to its package.
- **Three answers.** It does something: a row in the project's own pack, with the yes `pack:own`.
  The packet shows which calls the row answers for and which findings fall silent. It is harmless, or its rest is: `exempt unknown-dep at "package.json::NAME" owner= because=`, with a yes.
  Nobody has looked yet: `accept unknown-dep at ... until=`.
- **A row answers only for the functions it names.** Calls of other functions of the same package stay one `unknown-dep`, which lists them. Today a single row silences a whole
  package: `gix` has 13, and every other call of it passes without a word. A shipped package needs the same line for its rest; in a pack that line needs a yes.
- The yes for harmless is given together with `vet:NAME@VERSION`. A new version asks for that one again, and the reviewer then sees the `exempt` line beside it.
- `grimble init` writes the packages of the first day into the baseline, one line each, under one ticket.
- The 31 rows `[[pure_dependency]]` that ship today say "harmless as built in this workspace". They become `exempt` lines of this repository.
  A harmless line ships once two projects have written it.

**Exact rules: commands**

- Where commands stand is a list of rows, and a project's pack may add places. A row names the object, and its `command` and `args` are read together:

  | Files | At |
  |---|---|
  | `**/package.json` | `/scripts/*` |
  | `**/.vscode/tasks.json` | `/tasks/*`, and its `windows`, `osx`, `linux` |
  | `**/.claude/settings.json` | `/hooks/**`, `/statusLine`, `/apiKeyHelper` |
  | `**/.mcp.json`, `**/.cursor/mcp.json` | `/mcpServers/*` |
  | `**/.cursor/hooks.json`, `**/.devcontainer/devcontainer.json` | `/hooks/**`; each `*Command` |
  | `.husky/*`, `.envrc`, `.pre-commit-config.yaml` | the whole file, a shell script; each `entry` |
  | `Makefile`, `.gitlab-ci.yml` | each target, each job |

  (The npm worm of August 2026 wrote its start commands into files of the second and the third kind.)
- **Some of these start without anybody typing them:** hooks, tasks that run when a folder opens, install scripts, `.envrc`, `.devcontainer`, `.husky`. There a program without a row is a
  finding, not only counted. A change to such a file is the question `config:FILE`, like a change to a workflow ([FL19](04-frob.md#fl19)).
- A place is `FILE::NAME`: `package.json::scripts.clean`, `Makefile::deploy`. The node that owns the file needs the permission.
- A file that begins with `#!` is code of that language, with or without an ending.
- npm's `preinstall`, `install`, `postinstall` and `prepare` run at every plain `npm install`, on every computer. A finding there says so.
- A download that goes straight into a shell is `code.eval` everywhere, also in a workflow and a Dockerfile, and so it needs two yeses.
- **Text handed to an interpreter** (`node -e`, `python -c`, `perl -e`, `deno eval`) is code of that language and is read like a file of it, wherever the command stands: in a script, a
  workflow, a Dockerfile, or in a call of our own code. What cannot be read is `code.eval`.
- **A starter that fetches what it runs** (`npx`, `uvx`, `pipx run`, `go run X@V`, `docker run`) asks like a package, `vet:NAME@VERSION`. Without a version nobody can say yes to it.
- A command that is put together at run time is one `opaque-value` per place, and the message shows the command. Another one at the same place is a new finding.
  Mistakes in the shell code itself are found by shellcheck, bound like every tool (FL20).
- It is quiet: of 297 scripts in eight large JavaScript projects, three use a word that needs a permission.

**Exact rules: actions**

- A new `owner/action@sha`, also a new sha of a known action, is VET001 once for the whole repository. The yes is `vet:owner/action@sha`. What stands on the base asks nothing.
- The yes holds all 40 digits; 7 are only shown. The version behind it is what a comment says, and the author of the change wrote that comment.
  The packet asks first: does this commit belong to a tag of acme/deploy itself, or only to a fork? GitHub runs both under the same name.
- Without a sha it is CI001, and nobody can say yes to it. A called workflow of another repository counts as an action; `docker://` needs a digest; `./` is our own code.
- **What an action does** is a row, `name = "acme/deploy"` with `does = [...]`, in the project's own pack or shipped for well-known ones. The yes covers the row.
- `gha.action` leaves the rows of `process.spawn` and `net.connect`, and the 86 lines leave `design/model.grmb`.

**Exact rules: no ban passes in silence**

- `never NODE uses ...` is Unresolved as long as the node uses something nobody has answered for: a package (also one in the baseline or under `accept`), a program without a row,
  an action. The message names it. The three answers for packages hold for programs too, but only a `never` asks for them.
  This one stands at the line of the claim, and only an `accept` that names the node and the effect covers it.
- For an action `never` reads its row: an effect named there breaks the claim, for any other it prints `holds, assuming vet:actions/checkout@...` (all readers of a test
  understood this line). Without a yes, also for an action that was there before, the message prints the `frob approve vet:... --review` that ends it.
- **Look again** when 40 `exempt unknown-dep` lines drawn by lot hold more than 2 packages that do something. Then the tool has to read the source of the package.

---

<a id="d63"></a>

## D63. Files: databases, imports, paths

**Question.** Is a SQLite file a database or a file? What is an import whose name is put together at run time? And when do two spellings mean the same file?

| | For | Against | Decided |
|---|---|---|---|
| a database in a file | `db.exec` on the table `links` says more than "writes links.db": it tells SELECT from DROP TABLE | whoever wrote the first such model wrote `may fs.write("links.db")` by instinct, and Deno asks for exactly that; a tool with one file needs no store, no flow and no entity | opening it is `fs.read` and `fs.write` on the path; SQL rules and `never` still see each statement |
| `import(name)` | the front of the path is often known, and a path outside of what ships breaks in production | only the bundler knows what ends up in the bundle | a fixed text, or a fixed folder and ending, is an import; everything else is "cannot tell"; a known front is compared with the image |
| paths | comparing only the text gives one answer on all machines | `config\app.toml`, `Config/app.toml` and a link are three ways past a `never` today, and all three are silent | one function brings each path into one form; it asks git, never the disk |

```grmb
node links : trusted { owns "links/**";  clearance Internal;                       // a tool with one SQLite file: this is its whole model
  may fs.read("data/links.db"), fs.write("data/links.db") because="keeps the links"; }
claim quiet { never links uses fs.write("config/**"); }
```
```text
links/store.py:8    sqlite3.connect("data/links.db")                fine: the line above allows it
links/store.py:9    sqlite3.connect("file:data/links.db?mode=ro", uri=True)     fine: this is only fs.read
links/store.py:31   cur.execute("DROP TABLE links")                 fine: the file's permission covers it. `never links uses db.ddl` would still find it
links/save.py:12    open(r"config\app.toml", "w")                   Error: breaks `quiet`                                         today: silence
links/save.py:20    open("Config/app.toml", "w")                    Unresolved: breaks `quiet` if git's config/app.toml is meant   today: silence
links/save.py:24    open("c:/data/a.csv")                             CAP001: outside, also for `may fs.read("**")`                  today: allowed
web/i18n.ts:14      import(path)                                    Unresolved, opaque-value: which file?
web/i18n.ts:20      import(`./lang/${code}.ts`)                     fine: an import of all 6 files that fit
web/plugins.ts:9    import("/src/plugins/" + name)                  GUAR011: the image holds only dist/ (Dockerfile:14)
```

**Exact rules: databases in a file**

- `connect(PATH)` and its like are `fs.read` and `fs.write` on PATH; `:memory:` is nothing. The files `-journal`, `-wal` and `-shm` beside it belong to it.
  Whether a call only reads, the library's row says: `?mode=ro` together with `uri=True` in Python (without `uri=True` the text is a file name), `{ readonly: true }` in
  better-sqlite3, `{ readOnly: true }` in `node:sqlite`. A path that is put together at run time is Unresolved, with the line to write.
- **A statement that names another file is an effect on that file:** `ATTACH`, `VACUUM INTO`, and in DuckDB `COPY ... TO`, `EXPORT DATABASE` and `read_csv('x')`.
  With a web address it is `net.connect`. Loading an extension is `ffi`.
- Rows for Python's `sqlite3`, `aiosqlite`, `apsw`, `shelve` and `dbm`, for `node:sqlite` and `better-sqlite3`, for Go, `jdbc:sqlite:`, DuckDB and LMDB. For Rust they exist.
- The statements stay `Effect`s (`db.query`, `db.exec`, `db.ddl`) for rules and for `never`, but ask no permission of their own. `db.admin` keeps its own, here too.
- **This short form holds only for tables that no entity of the model names.** Once an entity names the table, D53 decides, whether this node has a flow or not: without one the
  call is CAP001, and a permission on the file does not cover it. Otherwise whoever leaves the flow out would have it easier, and no label would be checked.
  With the flow, opening belongs to that connection, and the file lines are CAP002. So there are never two lines for one thing. Today this repository has both for its own index.
- `code.interact` in Python is `code.eval`.

**Exact rules: imports**

- `import(x)`, `require(x)` and `importlib.import_module(x)` with anything but a fixed text are one Unresolved, `opaque-value`. It is no longer a certain `code.eval`:
  that word is for text that is run as code. The same holds for everything that loads a file as code: `runpy`, `spec_from_file_location`, `Worker`, `fork`.
- A name that begins with `data:`, `blob:`, `http:` or `https:` is `code.eval`, also as a fixed text.
- A fixed text that leads to no file that git tracks and to no package of a manifest is Unresolved: something else puts that file there.
- A template with a fixed folder and a fixed ending counts as an import of every file that fits, as bundlers read it. If none fits, it is Unresolved.
- Ways out: a list of fixed imports, `import.meta.glob("./lang/*.ts")`, a `link` of kind `plugin` when the files come from outside, or `accept opaque-value`.
- GUAR011 also compares a known front with what the image holds. Without an image the files that `[crunk] built` names count as what ships.
- A package that fetches a file while it runs (`pyodide`, `onnxruntime-web`) is a row like any other: `net.connect` with its host.

**Exact rules: paths**

- One function serves `may`, `never`, `owns` and `at`. `\` becomes `/`; `.` and `..` are worked out; a path that leaves the repository fits no relative permission;
  `c:/x` and `//server/x` are absolute.
- **A relative path counts from where the code runs:** a script from the folder of its `package.json`, everything else from the root, moved by `cd`, `cwd=`, `working-directory`
  and `WORKDIR`. If that folder cannot be read, the path is Unresolved.
- A path that differs from git's spelling only in small and capital letters is CAP001 under `may`, with the right spelling, and Unresolved under `never`.
  For a path that git does not know (`.env`), the spelling in the permission or in the `never` counts.
- Links that git tracks are followed, by git's own text. One that leads outside fits nothing; a circle is Unresolved.
  The function that asks the disk (`judge_resolved`) has no caller and goes.
- A permission itself holds neither `..` nor `\`.
- `clearance` stays required, and a node without it counts as `Public` (MDL008, built). `LANGUAGE.md:59` still says "default `Secret`" in the same row; the half sentence goes.

---

<a id="d64"></a>

## D64. How a shipped rule knows what it says

**Question.** "This is slow", "this is unsafe": how does a reader find out that it is true?

**For a source in every rule.** For nine old wishes somebody opened the pages now, and none stood as written. A list call on S3 is no slower without a prefix.
An object's metadata can be asked for with SQL. AWS advises few tables, often one, and the rule wanted to forbid just that.
**Against.** A page does not make a rule true about our code. Error Prone and Clippy ask for examples, not for sources, and some true things nobody wrote down.

**Decided: both, each for its half. The source shows that the thing is bad; the 40 places (D54) show that the rule finds it.**

```grl
catalog 1
use "/lib/entries.grl"                                     # brings serves_a_request

rule STORE107 "blocking-pop-in-a-request" {
  lang typescript
  for c: Call where c.function in "ioredis.Redis.blpop", "ioredis.Redis.brpop" and serves_a_request(c.unit)
  require exists d: Call where d.function in "ioredis.Redis", "ioredis.Redis.duplicate" and d feeds c    # `c` is called on a client made in here
  report c "every other command on this connection waits until something arrives, and so does the next request: make a client for this call and close it"
  example fire typescript """
import express from "express";
import { Redis } from "ioredis";
const app = express();
const redis: Redis = new Redis();
app.get("/next", async (q, res) => res.json(await redis.blpop("jobs", 30)));      //~ error
"""
  example clean typescript """
import express from "express";
import { Redis } from "ioredis";
const app = express();
const redis: Redis = new Redis();
app.get("/next", async (q, res) => {
  const own = redis.duplicate();
  try { res.json(await own.blpop("jobs", 30)); } finally { own.disconnect(); }
});
"""
  explain """
One client of ioredis is one connection, so a `get` waits behind a `blpop`.
A client with a pool, such as redis-py, shows no damage, and this rule does not name it.
## Source
https://redis.io/docs/latest/develop/clients/pools-and-muxing/#multiplexing "these would stall the connection for all callers", read 2026-12-25
shown by shown/blocking_pop.mjs
"""
}
```
```text
$ grimble rule test
PACK011  crates/gob-packs/shipped/sysdesign/rules/STORE113.grl:2   no `## Source`: name the page and the day you read it, or a program here that shows the damage
$ grimble explain STORE107
STORE107  blocking-pop-in-a-request                                 grimble, family STORE
finds     every other command on this connection waits until something arrives, and so does the next request: make a client for this call ...
why       One client of ioredis is one connection, so a `get` waits behind a `blpop`. ...
way out   the clean example above
source    redis.io/docs/latest/develop/clients/pools-and-muxing/#multiplexing (read 2026-12-25);  shown by shown/blocking_pop.mjs
judged    not judged yet
```

**Exact rules**

- In the program and in every pack, `explain` ends with `## Source`, one line or more, each in one of three forms:
  `URL#SECTION "the sentence the rule rests on", read 2026-12-25`; `shown by PATH`, a test that shows the damage;
  `two files disagree`, for a rule that compares two files and where the difference itself is the damage.
  Without it the rule does not load (**PACK011**).
- The program checks that the line is there. Whether the page says it, the reviewer checks, who has to agree to every new text of a shipped rule anyway.
- `shown by` holds when that test passed in the last complete list (FL28). A pack brings the test along in `shown/`, and only the repository the pack comes from runs it.
- Where the source calls the thing fine in the usual case, there is no rule, not even a hint. Where it advises against it and names exceptions, the rule is a hint.
- A project's own `rules/` need no source. Nobody reads the pages again each year; for laws somebody does (D60).
- The 66 rule files that stay name no source yet, and neither do the 374 rules written in Rust. Both stand in a list that can only get shorter; PACK011 asks the files, and a
  test reads the pages of the others. One ticket takes the files, another one the families of the program, one after the other.
- **The page of a rule** is generated and has: id, name, family, program, what it finds, what it does when it cannot tell ([D65](#d65)), why, the way out, the examples,
  the source, and `judged` out of `judged.toml`.
  Gone are the fields on which nobody acts: `tier` (the same word on all 440 pages), `since` (2.0.0 on 68 pages of a program at 0.533), `severity`, `polarity`,
  `must_measure`, `scope`, `version`.
  Gone too is "never Unresolved", typed by hand on seven pages and false on the one of LARGE001.
- The page for authors gets one sentence: "Name the cheapest edit that makes the finding go away. If it makes the code worse, the rule asks the wrong question."

---

<a id="d65"></a>

## D65. What "cannot tell" does

**Question.** The pages say that an Unresolved stops a release like an Error. In the newest full run the program let 454 of 456 pass. What should one do?

**For stopping always.** A promise that skips what it cannot read is none: one call through a variable, and `may` holds nobody back. Rust refuses what it cannot prove.
**Against.** 225 of the 456 say that a rule about the form of code does not know whether `remove` changes something. It asked for the answer once. That gave a list of 1,982 names,
and 225 places are still open. Google switches a check off when one remark in ten is called useless.
**For a mark at each place** (`required`, as today). The code there knows best. **Against.** Nobody can read on a rule's page what its silence means, and most gaps pass unseen.

**Decided: each rule says once what a place does that it cannot judge: it *stops*, it is *owed*, or it is *counted*. What stops counts like an Error everywhere.
No setting changes that.**

| Such a place | When | Rules |
|---|---|---|
| **stops**: a finding, Unresolved | a wrong "all is well" would hand out a right, lose or leak data, or count as proof | every rule that stands in neither row below, so also each new one: CAP, CLAIM, FLOW, SYS, GUAR, PLAN, VMOD, TESTQ, TOOL, INV, VET, CI, PACK, ERR, SYSDESIGN, SQL, SEC, ROUTE, STORE and the others; and every rule with a `cannot_tell when` of its own |
| is **owed**: no finding, but a release waits | a later step, set up here, will tell. Where that step is not set up, the place is counted | COV004 with a threshold; A11Y, CONTRAST and LAYOUT where the tests take shots; the words of a law ([D60](#d60)); what is fine only with an unproven comment (`assumed`, [D50](#d50)) |
| is **counted**: no finding, a number in the last line | the rule speaks of form, order or speed | COH, NEAT, DUP, DEAD, LARGE, NAME, CYCLE, VIS, COV001, RES, PAIR, PATH, TIME, TYPING, LOG, DOC, UNITY; COLOR, SPACE, RADIUS, SIZE, TYPE, TW, TOKEN, COMP; WEBPERF, SEO, STORE101, STORE103 |

```text
$ frob check --ticket H2J9TQE
unresolved[unresolved-edge] shop/pay.py:40   `client.send()` may be MailClient.send or SmsClient.send. SmsClient.send is new in this change (shop/sms.py:12)     7c19e2a4
      CAP001, CLAIM001 and FLOW018 wait for it.  Say which one:   client: MailClient = make_client()
unresolved[no-detector]     node jobs        3 files of code in ruby, and nothing here reads ruby: what this node may do cannot be checked                       03fe11b8
not judged on your lines: COH002 3
result: check no errors=0 unresolved=2 old=37 not_judged=296 not_run=1(cargo-deny) rules=412
  the 2 unresolved stop this ticket, as an error would.  not_judged: 296 places in rules that only count them
next: frob explain 7c19e2a4
```
```text
# design/shop.grmb: the way out, for one function and one effect. `charge` has two such calls today; a third one is a new finding
accept unresolved-edge on api for net.connect at "shop/pay.py::charge" count=2 owner=payments until=2027-02-01
  because="the bank's library picks the client by the country of the card";
```
```python
# frob:accept unresolved-edge for net.connect count=2 owner=payments until=2027-02-01 because="the bank's library picks the client by the country of the card"
def charge(order): ...                                         # the same in a repository without a model: above the function
```
```grl
catalog 1
rule STORE101 "redis-keys-command" {                          # the rule of D54: its last line says what a gap does
  for c: Call
  forbid c.function in "redis.Redis.keys", "ioredis.Redis.keys"
  report c "KEYS walks the whole database while everybody else waits: use SCAN"
  cannot_tell only counts because "slow, but nothing is lost"      # without types every `x.keys()` beside redis would stop a ticket
}
```

**Exact rules**

- **Stops** means the same as for an Error: `check` ends with exit 1, a new one stops the ticket that brings it (FL8), `baseline adopt` can take old ones over under a
  ticket, and a release needs none that is neither accepted nor in the baseline. The last lines say so.
- **It stands once, at its cause, under the name of the cause** ([D52](#d52)), however many rules wait for it. If a stopping rule and a counting one wait, it stops.
  So `accept` names a rule (for an Error) or a cause (for an Unresolved), and the baseline has the table `[grimble.unresolved-edge.K]`. `reason=` goes.
  For a permission the line also names the effect. `arbitrary-execution` can stand in neither.
- **How far an accepted gap reaches.** Its place is the one that the finding prints. For a call that is a function, never a file or a folder, and `count=N` says how many such
  calls it covers; without it that is one. One more is new, at its own line, and the message names both numbers. One less is EXC013, with the smaller number to write.
  For `budget` and `vacuous` it is the rule, for `no-route-table` and `unknown-dep` the package (`MANIFEST::PACKAGE`), for `no-start` and `no-detector` the node, for
  `parse-error` the file, all without `count=`.
  It ends like every `accept`. `exempt` is there only for `unknown-dep` ([D62](#d62)); a call that is open by design gets a `link` or a bound `callback` in the model.
  The reviewer reads which rules do not judge this place and which effects the call could have.
- **A `never` takes no accepted gap for an answer.** As long as a package or a program is only accepted or old, the claim itself is Unresolved, at its own line ([D62](#d62)).
- **New because of a line elsewhere.** A second method `run` can make thirteen functions in other files undecided. That is one finding, at the call, and it names the new method.
  The ticket writes the type down at the call, or takes another name.
- **An old error that becomes undecided still counts as that error.** For new code `check --ticket` prints "not judged on your lines", and so does the reviewer's packet.
  It stops nothing, but to hide a call behind a common name no longer goes unseen.
- **Languages.** A rule with a `lang` line is not asked about others; `rule list` shows which it reads. A rule without one speaks for all code, and a language that nothing
  reads is one Unresolved per node, cause `no-detector`, as CAP001 has it today. A `never` over that node is undecided too.
  Without a model it is one line, `not judged: 214 files in ruby`. What counts as code says one list; files that only hold data are never counted.
- **A check that did not run is no finding.** A tool or a sister program is missing or has the wrong version, the ledger or the network is out of reach, the time was over:
  frob tries twice, then the last line says `not_run=1(cargo-deny)`. Nobody can accept that. With such a name in the run of the base or of the ticket there is no mark and no
  release. On a computer at home `check` still ends well where `[ci] quick` names a workflow.
  What the repository itself does wrong is an Unresolved like any other: a file nobody can parse, a rule of its own that looks at nothing, a tool that misses its planted mistake.
- **What no change here can mend is no result of `check`.** TICK007 is asked once, for the commits that a landing brings. TICK011 runs in the slow lane, which has a token.
  A fault of the program ends the command with `broken`.
- A rule in the program names its side in its head (`cannot_tell = Stops | Owed | Counts`, in place of `must_measure`) and does not compile without it. In GRL `report` stops;
  the line `cannot_tell only counts because "..."` changes that, and to add it to a rule that exists needs a yes like every other change ([D56](#d56)).
  One word stands for the case everywhere in the language: `cannot_tell when COND because "..."` names a case that the rule itself cannot judge, and an example of such a place
  is `example cannot_tell` with the mark `~ cannot_tell`, whatever follows from it. A `hint` has no such line, because it never stops anything.
  No rule uses Unresolved as a mild warning any more (REL004, DRIFT006, PM040).
- **When a rule is too blind to ship.** The slow lane of frob's own repository divides, for each rule, the places not judged by the places looked at, here and in the
  example projects, and uploads the list.
  More than 1 in 10 for one rule: a repair ticket that names the five most frequent causes, and a new rule waits. That ticket holds up no release.
  That limit is a first guess **[E]**, to be looked at after a month.
  COH002 is the first: 225 places not judged, not one error, and its first repair is one row, the methods of `Vec` and `String`.
- **Look again** when more than 10 of the first 100 Unresolved in other projects end in an `accept` without a change to the code. Then that rule only counts them.
- Gone: the mark `required`, `[check] fail_on_unresolved` and `fail_on`, `[grimble] unknowns`, `must_measure`, `[compute]` with its digest, `callee_trivial`.

The 456 of today: 7 stop, 3 would be owed if a threshold were set, 130 are hints ([D54](#d54)), 296 are counted, 14 are questions to a rule about a language that is not its own,
and 6 go: four repeat one unreadable example, two are rules that no longer exist in this form.

---

<a id="small"></a>

## Small points

Each was proposed by one agent and attacked by a second one. Points 1 to 10 held, some with the changes the second one asked for; for 11 to 18 two agents argued opposite sides;
19 and 20 came up when fresh readers checked the whole design.

| | Question | Decided |
|---|---|---|
| 1 | A command that proposes tests from the model (`test-policy`)? | No. PLAN and VMOD findings name the missing test already |
| 2 | One command for "why may this function do that"? | `grimble explain PLACE`, also with a node's name. It prints the permission, the file and line of every `use`, and the policy it came through |
| 3 | An `attr` key that nobody reads? | **MDL008**. Known keys are listed with who reads them; `delay` is said with `taken within` |
| 4 | Reasons that say nothing (`TODO`, `n/a`, `for now`)? | Refused when nothing is left after taking the closed list of empty words out. The list gets longer: tbd, wip, n/a, state why, because, for now, fix later, soon, temporary |
| 5 | More pictures of the model? A progress picture ("hill")? | No. A picture needs a reader first. The page says instead: "These counts say what is written and what is proved. There is no percentage; how far the work is stands in the ledger." |
| 6 | Words for purity, fuel and capacity? | No. A pure function is one in a node without permissions plus `never uses fs, net, env, stdio, db, process, clock, rng`. Capacity is a requirement with a measured result and `monitored_by` |
| 7 | May one scenario run steps of two systems? | One scenario, one system: `include`, `repeat`, `retry` and `compensate` belong to the system that names them. The other system is an actor. **MDL039** offers a step of this system or the actor |
| 8 | Texts in the rows of a pack? | No. A row names a call and its effect. Sentences stand in the rule that uses it |
| 9 | When is a rule that guesses good enough to report? | 40 places drawn at random, before exceptions and baseline, at most 2 wrong. The table prints the odds. Rules that rest on a likeness, a shape or a number nobody here chose are marked "not judged yet"; COH comes first |
| 10 | A rule that ships switched off: how is it tried once? | `--only ID` runs it. It never switches a pack on. `[rules.ID] enabled = true` switches it on for good |
| 11 | A flow carries `Pii`, and the mesh file lets plain text in. Who notices? | **GUAR017**, the rule below. Without such a document in the file: silent. A document without `mode`, or a template: cannot tell, because then the mesh decides. Way out: `STRICT`, or an `exempt` when the network below encrypts. "zero-trust" and "tier-1" stay outside, because no file shows them; that a name has one DNS record is normal, and an outage it must outlive is `survives` |
| 12 | May a pack guess who owns a file (`attr infer`)? | No. Who owns a file stands in the model and nowhere else. No model uses it, nothing reads its rules, and it turns an `owns` line that fits nothing from an Error into "cannot tell". `grimble init` writes one node with its `owns` for each package or assembly; a new folder is SYS001 |
| 13 | An adapter leaves out a method that its interface marks with `?` | Nothing ships. Without the `?`, or with `implements Required<Port>`, the type checker names it in the editor. Methods that only make sense together are an interface of their own |
| 14 | Memory faults: use after free, writing past the end | No rules of our own, they would only guess. Where: `may unsafe at "PLACE"`. Reading: clippy, and a shipped description of clang-tidy whose planted mistake is a use after free (FL20). Running: the slow lane runs native tests under AddressSanitizer or Miri. One table on the page about tools says which finds what |
| 15 | Files that only grow (`caps.rs`: 4,512 to 5,769 lines of code in two weeks) | A hint, **LARGE002**: more than 1,000 lines that hold code, outside of tests and generated files. An agent gets about 25,000 tokens in one read, and from about 1,500 lines on it sees only a part. It prints how often the file changed in 30 days. An Error only when changes in such files are named as the cause of a bug (FL28), or break the full run, twice as often as others |
| 16 | Does `fmt` put `ok` first? | No. It aligns the arrows and never moves an outcome line (D31). Today it sorts them by their text |
| 17 | Which words of the language cannot be names? | Any word is a name behind a word that opens an item (`node tests`), behind a dot, in a reference, and in front of a colon (a field). Where a name opens a line, a word that can open a line there is written `r#only`. Never names: `may`, `offers`, `never`, `accept`, `exempt`. They give rights or take them, and a search has to find each one. A field of the code that is called so is written `r#offers` in its contract |
| 18 | Five more checks that one consumer asked for | None ships (small point 2 of [04-frob.md](04-frob.md)); each is one line there. A build without network: `claim closed_build { never build uses net; }`; it is "cannot tell" until somebody has said what each program does that the build starts (D62). Refused input in our own form: one test over the app's list of routes. An entry for each error code: `satisfies Record<Code, ...>`. A secret in a log's `extra=`: FLOW025. Commands in a runbook: GUAR012 reads the `sh`, `bash` and `console` blocks of a page |
| 19 | `ON DELETE CASCADE`: who deletes the rows of the child table? | Whoever deletes the row of the parent. So `only night_job deletes` on the child is judged for that node too, and the message names the constraint |
| 20 | A list behind `only after` or `leads to`: one of them, or all? | Outcomes of one step: one of them is enough, because a step has only one. Several steps: all of them. `claim c5 { system.charges_card only after system.places_order.ok, already; }` lets both answers through. All four blind readers read both cases this way. `or` and `and` do not load, and the message prints the line |

```grl
catalog 1
rule GUAR017 "secret-over-a-plain-line" {
  for f: Flow where f.label in "Pii", "Secret" and exists f.to.config
  forbid exists k: Key where k.file.path = f.to.config and k.value in "PERMISSIVE", "DISABLE"
      and (k.path = "/spec/mtls/mode" or k.path ~ "/spec/portLevelMtls/*/mode")
  report f "{f.from.name} sends {f.label} to {f.to.name}, and {f.to.config} also lets it in unencrypted"
  cannot_tell when (exists p: Key where p.file.path = f.to.config and p.path = "/kind" and p.value = "PeerAuthentication")
      and no m: Key where m.file.path = f.to.config and m.path = "/spec/mtls/mode" and m.value != "UNSET"
    because "without a mode the mesh decides, and a mesh without one lets plain text in"
}
```

---

## What this changes in decisions that exist

| Decision | Change |
|---|---|
| D01 | a new move, a second writer or a state that is no longer final asks as `entity:NAME` (D61). It said "needs `review`" without a word for the question |
| D06 | a list on the right: one of the outcomes of the same step, all of several steps (small point 20) |
| D09 | a place in a migration counts only as long as no later file of the folder takes it back (D59) |
| D13 | a word also says who supplies it (`by`) and how its meaning changed (`changed`); `catalog N` stands in every rule file, not only in packs |
| D15 | `reaches`, `via`, `avoiding` are written small; `find` and `scope repo` go; a library is used by the files of its own root only |
| D17 | point 4: `allow_width N because=` stays. Point 5: `reason=` goes, and `accept` names the cause itself (`accept budget ...`, D65); `arbitrary-execution` stays out |
| D19 | `explain` takes a word, a place, a node, a rule or the fingerprint of a finding. `why` and `policy why` go |
| D19 | the 86 lines for actions go: an action is vetted, not permitted (D62). The two `curl` lines and the release steps stay |
| D21 | where the thing has a state table, PLAN060 still asks about a message that is sent after the commit (D53); everything else is left to the table |
| D32 | its three causes get names: `no-route-table`, `no-start`, `unresolved-edge`. Its list of ways in is the kind `Entry` |
| `grmb-selectors-exceptions.md` 7.1 | the closed list of causes gets `no-route-table`, `no-start`, `no-params`, `opaque-value`, `parse-error`, `vacuous`, `budget` and `assumed` |
| D43 | "what the tool cannot follow has to be said" now covers packages, programs and actions that nobody has answered for (D62) |
| D45 | the item `pack` goes (D57); `chain` stays cut |
| D47 | "no words for bursty, hot, high volume" joins the list of what stays outside, and so do `tier-1`, `zero-trust` and `priority`. GUAR011 also looks at computed imports, GUAR012 at the commands on pages |
| D121 | stays: what is fine only with an unverified comment is clean by day and owed at a release (D50, D65) |
| "Error, or Unresolved. Both stop a release" (the review's first page on results) | stays for every rule that has to know. A rule may say instead that its gaps are only counted, with its reason (D65) |
| `must_measure`, `required`, `fail_on_unresolved`, `callee_trivial` | go (D65) |
| FL12 | stays: COH001 is no guess (D54) |
| FL3, FL19 | the pinned checker judges the base; a change to the text of a rule always asks (D56) |
| `design-guarantees.md`, `l9-l12.md` | the yes that `survives` needs today holds for every statement (D61) |
| `binding-sources.md` 2.3, `packs-and-plugins.md` | the rules that infer an owner go |
| D105 | nothing yet. The clause on `frob-live` is a question for the owner, see [00-START-HERE.md](00-START-HERE.md) |

Pages to rewrite from this one: `grl-v2/*` and `grl-spec.md` become one page with [07-rule-language.md](07-rule-language.md) as its core;
`packs-and-plugins.md` sections 4 to 8 and 10 to 12 (section 9, the owner's decision on code, stays); `rules.md` 6.1.4;
`config-consolidation.md` 4.1 and `rule-families-neat.md` 1.3 (limits); `capabilities.md` where it speaks of levels. `boundaries.md` 4 stays and gets the three additions of D55.

## What could go wrong

- **Too strict to be used.** If writing a rule costs more than a few minutes, agents put the wish into a comment. Watch:
  how many own rules exist after the first ten projects, and how many failed loads each took.
- **Rows never end.** A wrong or missing row makes real code look like "no way in here", and that looks clean. The nets:
  one Unresolved per unknown framework, a port without a way in, the printed count of ways in, and PLAN057 from the side of the model.
- **A pack hollowed out by many small settings**, each with a good reason. A review line by line does not see the sum, so `explain` prints how many settings loosen a pack.
- **A false green on laws.** The list covers a small part of the law, and one wrong answer in the table switches much of it off.
  The head of the report names version, countries and the day the sources were read, and says that it is no legal advice.
- **Gaps that are only a number.** 296 places are counted today and nobody has to act. If the number grows, nobody may notice.
  So the slow lane watches the share, and the reviewer of a ticket sees the ones on its own lines (D65).
- **"Harmless", signed without looking.** One wrong `exempt unknown-dep` clears a whole package. The draw of 40 in D62 shows it.
- **Starting grimble only for rules.** If that adds more than about 5 seconds to a check in a repository without a model, the runner moves to where the code is read
  already. It stays one runner.

## Looked at and left alone

- `sum`, `min`, `max`, `by`; an edit that inserts; a length limit on paths. Each comes back with two real rules that need it.
- Signatures for packs, a download command, archives. git moves folders well enough.
- A second form for rules that judge the whole repository at once. The condition stands in `forbid` and names nothing of the `for` thing.
- A switch for a yes/no knob. A second rule that ships switched off says it better.
- Reading units out of config texts (`500m`): it is half a processor in one file and 500 minutes in another.
- A rule that every script of another host carries `integrity=`. A script that its maker changes cannot have a fixed sum, and a fixed file can lie in the repository.
  Who may be loaded at all asks `may net.connect "HOST" because=`, and somebody else says yes to it.
- Readers for Cypher and for search bodies, kinds for columns and indexes, `owns unity::assembly(...)`, a list on each rule page of what does not help.
  Each has a line above that says what would bring it back.
