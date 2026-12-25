# The rule language on one page

> **Status:** draft | **Owner:** grimble | **Decisions:** D13 to D17, D49 to D57 | **Audience:** contributor | **Implementation:** planned

What somebody needs who writes a rule. `frob explain rules` prints this page once the language is built; the lists of words and messages are then generated.
It describes the language after the decisions of this review; [03-language.md](03-language.md) says why it is so.
A small test reader made from the grammar at the end reads every rule on this page. Three agents who saw only an earlier version of this page wrote 27 rules, and 24 loaded at the first try.

A rule names one kind of thing, says what must or must not hold for it, and reports the thing when that fails.

```grl
catalog 1                                                          # first line of every file: the word list it was written for
use "lib/money.grl"                                                # brings `let` and `table` from another file, never rules

let is_test(f: File) = f.path ~ "**/tests/**"                      # a condition with a name; stands beside the rules

rule PAY014 "charge-inside-a-loop" {
  lang python, typescript                                          # leave the line out for all languages
  knob most: number = 3 "how many charges one function may make"   # the project can set another value
  for c: Call where c.function = "paynet.charge" and not is_test(c.file)
  forbid exists l: Loop where c inside l
      or count(o: Call where o.function = c.function and o.unit = c.unit) > knob.most
  report c "{c.function} runs once per row: collect the rows and charge once"
  example fire python """
import paynet
for row in rows: paynet.charge(row)            #~ error
"""
  example clean python """
import paynet
paynet.charge(sum(rows))
"""
}

rule PAY015 "money-is-not-a-float" {
  for c: Call where c matches python`float($x)`, typescript`parseFloat($x)`     # one of these; $x is a name from here on
  forbid is_amount(x.text)
  report c "money must not become a float: {x.text}"
  fix safe replace c with python`Decimal(str($x))` when exists i: Import where i.file = c.file and i.target = "decimal.Decimal"
}
```

**A list from the project, and a rule about the model.** `config`, `file` and `model` give an example its surroundings.

```grl
catalog 1
table layer(name: text, files: glob, may_import: module*) from config        # the project fills it: [[tables.layer]]

rule SHOP001 "imports-follow-the-layers" {
  for i: Import where i.own and exists l: layer where i.file.path ~ l.files          # `own`: it leads to a file of this repository
  require exists l: layer where i.file.path ~ l.files and i.target ~ l.may_import
  report i "{i.file.path} may not import {i.target}"
  example fire {
    config """
[[tables.layer]]
name = "web"
files = "shop/web/**"
may_import = ["shop.web"]
"""
    file "shop/db.py" """
def orders(): ...
"""
    file "shop/web/cart.py" """
import shop.db                                 #~ error
"""
  }
}

rule SHOP002 "nothing-goes-around-the-queue" {
  for a: Node where a.name = "api"
  forbid exists b: Node where b.name = "bank" and a reaches b via depends+ avoiding q: Node where q.kind = "queue"
  report a "{a.name} gets to {b.name} without passing a queue"
  example fire {
    model """
node api   : trusted { owns "shop/**"; }       //~ error
node bank  : foreign { kind external; }
flow f_pay : api calls bank { sends Internal; returns Internal; }
"""
  }
}
```

**What code does outside, and where it is started.** An `Effect` is a call that does something outside, an `Entry` a place where somebody outside starts our code.

```grl
catalog 1
table env(name: text, why: text) from config

rule SHOP010 "variable-nobody-listed" {
  for u: Effect where u.name = "env.read"                          # os.getenv("A"), os.environ["A"], process.env.A: all three
  require exists v: env where v.name = u.key
  report u "{u.key} stands in no `[[tables.env]]`: add it and say why, so that whoever deploys knows it"
}

rule ROUTE110 "admin-route-without-check" {
  for e: Entry where e.kind = "api" and e.key ~ /^[A-Z]+ \/(admin|internal)\b/
  require exists c: Effect where c.name = "verify" and e.unit reaches c.unit via calls*           # `verify`: a call that refuses
  report e "{e.key} answers everybody who can reach the server"
}
```

## How to read it

- `for` names the thing that is looked at. The finding is always reported on that thing, once. One rule has one `for`, one `forbid` or `require`, one `report`.
- `forbid C`: a finding when C holds. `require C`: a finding when C does not hold.
- `hint` in place of `report`: a guess. It is shown in `frob next` and never stops anything.
- `exists x: Kind where ...` there is one. `no x: Kind where ...` there is none. The `where` takes every `and` that follows and ends at `or`.
  Each part must speak about the new name; a part that does not belongs in front of `exists`, or in parentheses.
  Inside `for` and `count( )` an `or` belongs to the `where`, because there is nothing after it.
- **A new name must hang on something:** on the `for` thing (`i.file = c.file`), on a row of a table, or on a place the rule names (`k.file.path ~ "deploy/**"`). Otherwise
  it means "anywhere in the repository", which is hardly ever meant.
- `Kind(path = "/permissions") inside w` is short for a thing with one or two fixed fields. The names in the brackets are fields of that kind; nothing new gets a name there.
- `exists b.limit` the field has a value. `no b.limit` it has none.
- `=` the same, letter by letter; `!=` not the same. `~` fits a pattern: `"src/**/*.ts"` is a glob, `/^set[A-Z]/` a regular expression. `in "a", "b"` one of these.
- **Missing** equals nothing: `=`, `in` and `~` are false, `!=` is true. `<`, `>` and `+ - *` on a field that can be missing need `exists x.f and` or `no x.f or` in front.
- **Unreadable** (a variable, `**options`, a file that does not parse) is neither yes nor no: the finding says "cannot tell" and names the place. A `count` over things of
  which some are unreadable is a range, and a comparison holds only when it holds at both ends.
- **Things and texts.** `f.from`, `f.to`, `c.unit`, `w.entity`, `x.file` are things: compare them with things (`f.to = s`) or go on (`f.to.name = "bank"`).
- **Values.** `c.arg0`, `c.kw.NAME`, `k.value`, `e.attr.NAME` are compared without quotes: `c.arg0 = "SHOP_KEY"`, `c.kw.secure = "True"`. `.text` is what stands in the file, quotes included.
  Of `f"SELECT * FROM {table}"` only the beginning is known: `c.arg0 ~ /^select \*/i` is yes, `c.arg0 ~ /where/i` cannot tell. How a text is written says `c.arg0.shape`:
  `literal`, `fstring` (with a value inside it), `percent`, `format`, `concat`, `other`.
- **Closed lists.** `kind`, `trust`, `verb` have fixed values. The verbs of a flow are `calls`, `reads`, `writes`, not `write`.
- `a reaches b via calls+` one step or more. `calls*` also when a is b. `avoiding q: Node where ...` only ways that touch no such thing. A path has one kind of step.
- `{c.name}` in a message prints a field, `{count(c)}` how many the `count` found. Of several things found by `exists` it prints the first and "and 3 more".
  A `$x` out of the pattern of a `require` has no value there, because the pattern did not fit.
- `count(x: Kind where ...)` how many. `+ - *` calculate. Numbers carry units as in the model: `30 s`, `100 req/s`, `60%`. `number(k.value) * 1 s` makes a time out of a text.
- `table NAME(column: type, ...) from config`: rows that the project fills in; use it like a kind. `from "FILE"`: a file the code reads too.
  `from rows { ("a", "b"), ("c", "d") }`: rows that stand here.
- `fix safe` is written by `--fix`, `fix review` is only shown. An empty pattern deletes.
- `cannot_tell when C because "why"`: a case that the rule itself cannot judge.
- **A pack can bring a rule switched off:** its `pack.toml` says `off = { SEC141 = "why" }`, and `[rules.SEC141] enabled = true` in the settings switches it on.
- **A place that cannot be judged stops a change like an error,** and the finding is called Unresolved. With `cannot_tell only counts because "why"` such places are only
  counted (`not_judged=`). That is for a rule whose silence does no harm ([D65](03-language.md#d65)).
- `allow_width 9 because "..."`: a check that needs more data than others. Without the line a wide rule is refused; hardly any rule needs it.
- `explain """..."""` holds the longer text: why the rule exists and what to do. `grimble explain ID` prints it.
  In a rule that ships it ends with `## Source` (PACK011), one line or more, each in one of three forms: `URL#SECTION "the sentence it rests on", read 2026-12-25`;
  `shown by shown/blocking_pop.mjs`, a test that shows the damage; or `two files disagree`.
- `#~ error` (or `//~ error`, `<!--~ error -->`) marks the line where the rule speaks, for a `hint` as well; `~ cannot_tell` the line that it must not be able to judge.
  For a function or a type that is any line from its first decorator to its name, for a whole file the first line.
  A file without comments (JSON) gets a line of its own: `expect "line 3: error"`.
- An example without `file` is the only file of an empty repository: `example.py`, `example.ts` and so on, at the top. A rule about paths writes `file "cli/main.py"`.
- **Examples.** One that fires and one that is clean are needed. The clean one must hold a thing that the rule looks at; others may show what the `where` leaves out.
  Also needed: `fixed` when there is a `fix` (what it makes of the `fire` in front of it), one that leaves a field out when the rule compares a field that can be missing.
  The program runs each once more with comment lines put in.

## Characters

- **Names** are letters, digits and `_`, and begin with a small letter. Kinds begin with a capital. A rule is named `SHOP001`, and one of a pack is `acme::TXN001` outside its folder.
  `grimble rule new SHOP money-is-not-a-float` takes the next free number. A family that the program owns is refused (PACK004), and the message lists them.
- **Texts** stand in `"..."` on one line, with `\"`, `\\` and `\n`. In a message `{c.name}` is a field; `\{` and `\}` are the braces themselves.
- **Blocks** stand in `"""..."""`, or in '''...''' when the example itself holds `"""`. The first line break and the common indentation are taken away.
- **Globs:** `*` inside one folder or one part of a name, `**` across them, `\*` a star. At the end `**` also fits nothing more: `requests.**` fits `requests` and
  `requests.auth`, not `requests_mock`. A `*` after `=`, `!=` or `in` does not load, because these compare letter by letter (GRL107).
- **Regular expressions** stand in `/.../` on one line. They look anywhere in the text; `^` and `$` tie them to its ends. Small and capital letters differ, unless an `i` follows: `/todo/i`.
  A mark such as `(?i)` inside the slashes does not load (GRL019).
- **Patterns** are code between backticks, with the language in front: `$x` is one expression, `$$$xs` any number of them, `$_` one that needs no name, `$$` a dollar sign.
  When the code holds a backtick, use two on each side.
  A `$x` that has a value already must be the same code in a later pattern; blanks do not count.
- **A pattern for SQL** names every clause: what it does not name must not be there. `$$$rest` at the end stands for all other clauses, `AND $$$more` for more conditions or none, in
  any order. Capitals, `IF EXISTS`, `IF NOT EXISTS`, `ONLY`, `AS`, quotation marks around names and the default schema do not count ([D59](03-language.md#d59)).
- **Numbers** may have a minus sign and a unit: `ns us ms s min h d`, `B KiB MiB GiB`, `req/s req/min msg/s`, `%`.
- **Types** of a parameter, a knob or a column: a kind, `text`, `number`, `glob`, `regex`, `module`, `time`, `size`, `rate`, `ratio`. A `*` behind it makes a list.
  A `module` is a full name with everything in it, whatever sign the language puts between its parts (`.`, `::`, `/`): `shop.web` fits `shop.web.cart`, not `shop.website`.
- **Functions:** `number(text)`, `lower(text)`, `slug(text)`, `is_integer(number)`, `resolve(path)`, `cidr_within(a, b)`.

## Words: kinds and their fields

Part of the list. The whole one is `words.toml`; `grimble explain Effect` prints a word with its fields and an example. A `?` marks a field that can be missing.

| Kind | Fields |
|---|---|
| everything in a file | `file`, `line`, `text`, `unit` (the function or class around it) |
| `File` | `path`, `tracked` |
| `Function`, `Type`, `Param`, `Test` | `name`, `public`, `doc?` (the text that documents it: a docstring, `///`, `/** */`), `parent?`, `decorators` |
| `Call` (also `new Redis()`) | `function` (full name), `name` (last word: a guess), `arg0?`, `arg1?`, `kw.NAME?` |
| `Import`, `Comment`, `Directive`, `Literal` | `target`, `own` (leads to a file of this repository); `doc` (yes when it documents something); `name`, `args?`; `value` |
| `Loop`, `Branch` | `role` of a branch: `then`, `else`, `catch` |
| `Entry` (a way in) | `kind` (api, cli, topic, job, schedule, ui, library), `key` (`"GET /orders/:id"`), `unit`, `framework?`, `step?` |
| `Effect` (a call that does something outside, and each statement of a `.sql` file) | `name` (list below), `function`, `unit`, `node?` (the node of the model that owns the file), `statement?` (the SQL, as code), and what its row fills in: `engine?`, `table?`, `op?`, `limit?`, `key?`, `ttl?`, `path?`, `bin?`, `host?`, `timeout?`, `size?` |
| `Key` (YAML, JSON, TOML, object literals, named arguments) | `path` (`"/jobs/build/steps"`), `name`, `value?`, `parent?` |
| `Element`, `Declaration` (CSS) | `tag`, `attr.NAME?`, `parent?`; `property`, `value` |
| `Heading`, `Link`, `Fence` (pages) | `level`, `slug`; `target`; `lang?` |
| `Node`, `Flow`, `Boundary` (model) | `name`, `kind`, `trust`, `config?`; `from`, `to`, `verb`, `rate?`, `label?`; `flow`, `from`, `to`, `limit?` |
| `Step`, `Outcome`, `Entity`, `State`, `Contract`, `Grant` (model) | `name`, `within?`, `idempotent_per?`, `serialized_per?`, `node?`; `step`; `node`, `code_name?`; `entity`, `final`; `version?`; `atom`, `args?` |

**Names of an `Effect`:** `fs.read`, `fs.write`, `net.connect`, `net.listen`, `env.read`, `env.write`, `db.query` (reads rows), `db.exec` (changes rows), `db.ddl`,
`db.admin`, `db.transaction`,
`db.pool`, `cache.read`, `cache.write`, `queue.send`, `queue.receive`, `process.spawn`, `code.eval`, `clock`, `rng`, `exit`, and `verify`: a call that refuses whoever may not (`jwt.decode`).
They are the names that permissions use. One `Effect` is one call, one operation and one table; a statement that reads two tables is two, and a rule that speaks twice about one
call makes one finding. A function of the project gets a row in the project's own pack:
`{ lang = "python", class = "verify", names = ["shop.auth.may_refund"], refuses = "raises" }`.

Between two things: `inside` (also inside a transaction: from the `db.transaction` that begins it to its end), `adjoins` (stands right above), `before` (between statements
of `.sql` files the order of the migrations), `uses`, `sends`,
`feeds` (what it gives back ends in an argument of this one, in the list of this loop, or this one is called on it; only inside one run of a function). Ways for `via`:
`calls`, `depends`, `imports`, `extends`, `flows`, and `moves` between the states of an entity.

## The slips that happen, and what the program says

| Typed | Answer |
|---|---|
| `for c: Call where c.name = "eval"` and then `report` | GRL020: no `forbid` or `require`. Write `for c: Call forbid c.name = "eval"` |
| `c.name == "eval"`, `find c: Call`, `def`, `severity`, `scope repo`, `notapplicable` | GRL019, with the line to write |
| `forbid exists k: Key and k.path = "/x"` | GRL019: after `exists k: Key` comes `where`. Write `exists k: Key where k.path = "/x"` |
| `exists l: Loop where c inside l and c.name = "charge"` | GRL021: `c.name = "charge"` says nothing about `l`. Put it in front of `exists` |
| `u.timeout > 30 s` | GRL030: `timeout` can be missing. `exists u.timeout and ...` or `no u.timeout or ...` |
| `exists i: Import where i.target ~ "redis*"` | GRL021: `i` hangs on nothing, so this asks about the whole repository. This file: `i.file = c.file` |
| `c.name = "get*"` | GRL107: `=` compares letter by letter. Write `c.name ~ "get*"` |
| `f.to = "bank"` | GRL005: `f.to` is a Node. Write `f.to.name = "bank"` |
| `f.verb = "write"` | GRL106: the verbs are calls, reads, writes |
| `reaches b via calls` | GRL035: `calls+` (one step or more) or `calls*` (also none) |
| a word the list does not have | GRL001, with the nearest three; GRL028 when an older or newer list has it |
| no `catalog` line | GRL028: write `catalog 1` first |
| words of code and of a measured page in one rule | GRL108: split it, grimble runs one half and crunk the other |

## The grammar

The names in capitals (KIND, REL, EDGE, FUNCTION) and every field after a dot come from the word list.

```text
file    = "catalog" INT { use } { let | table | rule } ;
use     = "use" STRING ;                                            (* brings `let` and `table` from another file, never a rule *)
let     = "let" NAME "(" param { "," param } ")" "=" cond ;         (* a condition with a name; stands beside the rules *)
param   = NAME ":" ( KIND | TYPE ) ;
table   = "table" NAME "(" column { "," column } ")"
          "from" ( "config" | STRING | "rows" "{" row { "," row } "}" ) ;
column  = WORD ":" TYPE [ "*" ] ;                                   (* glob* is a list of globs *)
row     = "(" value { "," value } ")" ;

rule    = "rule" RULE_ID STRING "{" { header }
          "for" NAME ":" source [ "where" cond ]                    (* the thing that is looked at, and reported *)
          ( "forbid" | "require" ) cond
          ( "report" | "hint" ) NAME STRING                         (* {s.name} in the text prints a field *)
          [ "cannot_tell" "when" cond "because" STRING ]            (* a case that the rule itself cannot judge *)
          [ "cannot_tell" "only" "counts" "because" STRING ]        (* else a place that nobody can judge stops, like an error *)
          [ "fix" ( "safe" | "review" ) "replace" NAME "with" PATTERN [ "when" cond ] ]
          { example } [ "explain" BLOCK ] "}" ;
header  = "lang" LANG { "," LANG }
        | "knob" NAME ":" TYPE [ "*" ] "=" value { "," value } [ STRING ]
        | "allow_width" INT "because" STRING ;

cond    = chain { "or" chain } ;
chain   = { one "and" } ( one | [ "not" ] last ) ;
last    = ( "exists" | "no" ) bind { "," bind } "where" chain         (* is there such a thing? *)
        | term "reaches" term "via" EDGE ( "+" | "*" ) "avoiding" bind "where" chain ;
                                                                    (* so a `where` takes every `and` behind it, and ends at `or` *)
one     = "not" one | "(" cond ")" | atom
        | ( "exists" | "no" ) ( bind { "," bind } | path ) ;        (* exists b.limit: has the field a value? *)
bind    = ( NAME ":" source | KIND ) [ "(" part { "," part } ")" ]  (* u: Effect inside s *)
          [ REL term ] ;                                            (* no Key(path = "/permissions") inside w *)
part    = WORD ( "=" | "~" ) value ;
source  = KIND { "|" KIND } | NAME ;                                (* a kind, or a table *)
atom    = term [ ( "=" | "!=" | "<" | "<=" | ">" | ">=" ) term      (* a term alone is a yes/no field or a `let` *)
               | "in" ( value { "," value } | path )
               | "~" ( value | path )
               | "matches" PATTERN { "," PATTERN }                  (* `$x` is a name from here on *)
               | REL term
               | "reaches" term "via" EDGE ( "+" | "*" ) [ "avoiding" bind ] ] ;
term    = product { ( "+" | "-" ) product } ;
product = prim { "*" prim } ;
prim    = "count" "(" bind [ "where" cond ] ")"
        | ( LETNAME | FUNCTION ) "(" term { "," term } ")"
        | path | value ;
path    = ( NAME | "knob" ) { "." ( WORD | STRING ) } ;             (* e.attr."aria-label", as in TOML *)
value   = STRING | REGEX | [ "-" ] NUMBER [ UNIT ] ;                (* 30 s, 100 req/s, -1: as in a model *)

example = "example" ( "fire" | "clean" | "cannot_tell" | "fixed" )
          ( LANG BLOCK | "{" { input } "}" ) ;
input   = "file" STRING BLOCK | "config" BLOCK | "model" BLOCK
        | "expect" STRING ;                                         (* the finding, where a file has no comments: "line 3: error" *)
```
