# Language expansion: ranked target set and per-language semantics

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Provenance: research deliverable of ticket ~49P22KK (alias T-1598,
cluster D2). It is the evidence base that later per-language adapter
batches read BEFORE writing any adapter: which languages, in what order,
with what grammar, what comment syntax carries a directive, and what
"public symbol" means in each. Nothing here changes code.

Research date: 2026-11-07. Sources were fetched on that date with
`curl`; every ranking number below is copied from the fetched page and
its URL is in section 9. Claims that were NOT fetched are labelled
`(unverified)` where they appear and are collected in section 8. The
rankings date quickly; a later batch that leans on a number should
re-fetch the page named in section 9.

## Contents

Normative: sections marked normative state the language or its checks; informative sections explain or record. Implementation status is per file (implemented, partial, planned).

| Sections | File | Purpose | Implementation |
|---|---|---|---|
| 4, 5, 6 | [language-expansion-grammars.md](language-expansion-grammars.md) | Tree-sitter availability, directive comment syntax and what public symbol means per language | partial |

## 1. What this document decides

1. The target set (section 3) and the weighting that produced it
   (section 2).
2. The grammar situation per target (section 4).
3. The comment forms that can carry a `frob:` directive, including the
   awkward ones (section 5).
4. The intended "public symbol" rule per language (section 6), stated
   before any adapter exists so adapter authors implement a rule rather
   than invent one.
5. The batch order (section 7), with the five languages the owner named
   (C#, Java, CUDA, Zig, Bash) first.

## 2. Method and where the rankings disagree

Five rankings were requested. What was actually obtained:

| Source | Obtained | Notes |
|---|---|---|
| TIOBE Index, November 2026 | top 50 table, full text | search-engine hit counts; rewards old languages with many pages |
| RedMonk, January 2026 run (published 2026-04-14) | top 20 plus the "watch" languages named in prose | GitHub pull requests plus Stack Overflow tags; RedMonk itself says the Stack Overflow axis and the 2025 H2 pull-request axis are both distorted this run |
| Stack Overflow Developer Survey 2025 | full "most used languages" list (all respondents, professional, learning) | self-reported use among respondents; 2026 edition fetched but its page exposes only the top 10 |
| Stack Overflow Developer Survey 2026 | top 10 only | JavaScript 62.0, SQL 58.4, HTML/CSS 58.2, Python 58.0, Bash/Shell 51.3, TypeScript 43.8, Java 27.6, C# 27.1, PowerShell 24.6, C++ 24.3 |
| GitHub Octoverse 2025 | contributor-growth table (top 5 rows) and prose | growth, not size; rank 1 is the largest absolute contributor gain, not the largest language |
| IEEE Spectrum Top Programming Languages 2025 | prose only | the ranking itself is an interactive widget that did not come through as text; only the narrative (Python first in both the "Spectrum" and "Jobs" rankings, JavaScript fell from third to sixth, SQL called out in Jobs) was read. No per-language IEEE numbers are used below |

The 2026 Octoverse landing page (octoverse.github.com) loaded but
carried no language data in the fetched HTML, so Octoverse 2025 is the
data point used. IEEE's 2026 URL returned 404 (not yet published or a
different slug); 2025 is the latest read.

### 2.1 Disagreements worth knowing

- TypeScript: TIOBE rank 41 (0.26 percent), RedMonk 6, Stack Overflow
  2025 6th (43.6 percent), Octoverse 2025 first by contributor gain
  (about 1.05 million, plus 66.63 percent) and GitHub states TypeScript
  overtook Python and JavaScript as the most used language in August
  2025. TIOBE counts search pages and undercounts it badly.
- Shell: absent from TIOBE's top 50, 14th at RedMonk, 5th in Stack
  Overflow (48.7 percent in 2025, 51.3 percent in 2026) and Octoverse
  calls shell scripts "the fastest riser" (+324 percent in the AI
  projects cohort it analysed). Its true weight for a repo that needs
  obligation tracking is high because every repo has CI and build
  scripts.
- Visual Basic, Delphi, Fortran, MATLAB, Scratch, COBOL, ABAP, SAS,
  PL/SQL and Ada all sit in TIOBE's top 30, but have no or negligible
  presence in RedMonk's top 20, and a few percent or less in Stack
  Overflow (Delphi 2.5, MATLAB 3.9, Fortran 1.4, Ada 1.4, COBOL 1.0
  percent in 2025). TIOBE overweights them relative to what a frob
  user is likely to run.
- R: TIOBE 7 (2.27 percent) but Stack Overflow 2025 4.9 percent and
  RedMonk 13. Statistical users exist; the frob-user overlap is small.
- Kotlin: TIOBE 33, RedMonk 14, Stack Overflow 15 (10.8 percent).
- Rust: TIOBE 11, Stack Overflow 14 (14.8 percent), RedMonk 20 (and
  RedMonk notes Dart passed it this run).
- Zig: Stack Overflow 2025 33rd (2.1 percent); RedMonk 82, but RedMonk
  notes that on GitHub alone it is 58 while the Stack Overflow axis is
  83, so the Stack Overflow decline understates it. Not in TIOBE's top
  50.
- CUDA: appears in none of the fetched rankings as its own row (it is
  counted as C++ or CUDA is not tracked). Its inclusion rests on the
  owner's request and on GPU/ML repos, not on a ranking.
- COBOL: TIOBE 24 (0.67 percent), Stack Overflow 1.0 percent; Octoverse
  2025 notes COBOL appeared with nearly 3,000 active developers,
  "likely driven by" AI-assisted tutorial repositories, i.e. not
  production mainframe code. Ranked low here.

### 2.2 Weighting

Rank is by a judgement, not a formula, in three passes:

1. Count of independent sources placing the language in the top 20
   (TIOBE, RedMonk, Stack Overflow 2025, Octoverse 2025 notable).
2. A frob-relevance adjustment: up for languages that sit in repos with
   CI, build files and public APIs worth obligation-tracking (shell,
   PowerShell, build and infra languages, GPU kernels); down for
   languages dominated by single-file analysis, notebooks, spreadsheets
   or legacy-only estates (VBA, MATLAB, COBOL, ABAP, SAS, Scratch,
   LabVIEW, Ladder Logic).
3. A cost adjustment (section 4): a language with no usable grammar is
   not dropped but is placed after those with one, because the cost
   differs by an order of magnitude.

Languages already carried by this repo are ranked too, for context, and
marked `supported`.

## 3. Ranked target list

Columns: **T** TIOBE Nov 2026 rank; **RM** RedMonk Jan 2026 rank (ties
share a number; "-" outside the top 20 shown; Zig quoted from prose);
**SO** Stack Overflow 2025 all-respondent rank and percent; **Tier** is
section 7's batch (S = supported already, 1 to 5 = batch). A dash means
the fetched page did not list it (TIOBE: not in the top 50 table I
read, which is not proof it is lower than 50).

| # | Language | T | RM | SO 2025 | Other | Tier |
|---|---|---|---|---|---|---|
| 1 | Python | 1 | 2 | 4 (57.9) | Octoverse #2 growth | S |
| 2 | TypeScript | 41 | 6 | 6 (43.6) | Octoverse #1 growth, GitHub #1 by usage Aug 2025 | S |
| 3 | JavaScript | 6 | 1 | 1 (66.0) | Octoverse #3 growth | S |
| 4 | Java | 3 | 3 | 7 (29.4) | Octoverse #4 growth | S (adapter), 1 (gap audit) |
| 5 | C# | 5 | 4 (tie) | 8 (27.8) | Octoverse #5 growth | S (adapter), 1 (gap audit) |
| 6 | C++ | 4 | 7 (tie) | 9 (23.5) | Octoverse: C++ >7,800 AI repos, +11 percent | S |
| 7 | C | 2 | 10 | 11 (22.0) | | S |
| 8 | Bash / Shell | - | 14 (tie) | 5 (48.7) | Octoverse: shell +324 percent | S (adapter), 1 (gap audit) |
| 9 | Go | 10 | 12 | 13 (16.4) | | S |
| 10 | Rust | 11 | 20 | 14 (14.8) | | S |
| 11 | SQL | 8 | - | 3 (58.6) | dialect problem, section 4 | 3 |
| 12 | PowerShell | - | 17 | 10 (23.2) | | 2 |
| 13 | PHP | 12 | 4 (tie) | 12 (18.9) | | 2 |
| 14 | Kotlin | 33 | 14 (tie) | 15 (10.8) | | 2 |
| 15 | Swift | 18 | 11 | 20 (5.4) | | 2 |
| 16 | Ruby | 30 | 9 | 18 (6.4) | | 2 |
| 17 | CUDA | - | - | - | owner request; GPU/ML repos | 1 |
| 18 | Zig | - | 82 (GitHub-only 58) | 33 (2.1) | owner request; RedMonk "watching" set | 1 |
| 19 | Scala | 38 | 14 (tie) | 29 (2.6) | | 3 |
| 20 | Dart | 20 | 18 (tie) | 19 (5.9) | | 3 |
| 21 | Lua | 32 | - | 16 (9.2) | Luau (Roblox) is Octoverse fastest-growing small language: >3,600 devs, >194 percent | 3 |
| 22 | Objective-C | 29 | 18 (tie) | - | RedMonk expects it to leave the top 20 | 4 |
| 23 | R | 7 | 13 | 21 (4.9) | | 4 |
| 24 | Terraform / HCL | - | - | - | infra; not in any fetched ranking | 2 |
| 25 | Dockerfile | - | - | - | infra; not in any fetched ranking | 2 |
| 26 | Makefile / CMake | - | - | - | build; not in any fetched ranking | 2 |
| 27 | Groovy (also Gradle) | - | - | 22 (4.8) | build scripts | 3 |
| 28 | Elixir | - | - | 28 (2.7) | | 4 |
| 29 | Haskell | 39 | - | - | | 4 |
| 30 | F# | - | - | 37 (1.3) | | 4 |
| 31 | OCaml | 34 | - | 38 (1.2) | | 4 |
| 32 | Julia | 23 | - | - | | 4 |
| 33 | Perl | 15 | - | 26 (3.8) | | 4 |
| 34 | Visual Basic .NET | 9 (listed "Visual Basic") | - | 23 (4.4) | | 4 (grammar is weak) |
| 35 | GDScript | - | - | 27 (3.3) | Godot | 4 |
| 36 | Fortran | 13 | - | 35 (1.4) | | 5 |
| 37 | Ada | 28 | - | 36 (1.4) | | 5 |
| 38 | Delphi / Object Pascal | 19 | - | 30 (2.5) | | 5 |
| 39 | Erlang | - | - | 34 (1.5) | | 5 |
| 40 | Nix | - | - | - | infra | 5 |
| 41 | Solidity | 49 | - | - | | 5 |
| 42 | Assembly | 17 | - | 17 (7.1) | no single syntax, section 5 | 5 |
| 43 | MATLAB | 16 | - | 25 (3.9) | | 5 |
| 44 | COBOL | 24 | - | 41 (1.0) | Octoverse: about 3,000 devs, tutorial-driven | 5 |

Explicitly out of scope for this round, all of which appear in a
fetched ranking: VBA (SO 24th, 4.2 percent; no grammar in the pack),
Scratch (TIOBE 14, visual), VBScript and Classic Visual Basic (TIOBE 21
and 22, legacy), ABAP (TIOBE 25, no grammar), SAS (TIOBE 26, grammar
exists but proprietary estate), PL/SQL (TIOBE 27, folded into SQL),
Ladder Logic (TIOBE 37, graphical), LabVIEW (TIOBE 48, graphical), GML,
Xojo, FoxPro, XSLT, Mojo (SO 0.4 percent), Gleam, Prolog, Lisp
family, Clojure (TIOBE 50), D, Nim, Odin, Crystal, V. Each can be added
by the same recipe; none earns a slot against the 44 above.

## 7. Recommended batch order

Constraint: the owner named C#, Java, CUDA, Zig and Bash first. State
as of this writing: C#, Java and Bash have grammars and symbol adapters
on main; CUDA and Zig have grammars in the unlanded ~233F9ZV and no
adapters at all. So batch 1 is a mix of "finish what exists" and "build
what is missing".

| Batch | Languages | Why | Work |
|---|---|---|---|
| 1 | C#, Java, Bash (audit) ; Zig, CUDA (build) | owner request; the first three already ship adapters | Audit C#, Java and Bash against section 6 and 5 (record the gaps rather than silently change behaviour); land ~233F9ZV; write Zig and CUDA symbol adapters (`Lang::Zig`, `Lang::Cuda` rows replacing `OpaqueText`); write the C/C++ header-to-implementation binding rule since CUDA depends on it and it is a gap in `c.rs` today |
| 2 | PowerShell, PHP, Kotlin, Swift, Ruby, Terraform/HCL, Dockerfile, Makefile and CMake | highest cross-ranking presence among unsupported languages (PowerShell SO 10th; PHP, Kotlin, Swift, Ruby in RedMonk's top 20) plus the infra files every repo has | Standalone crates exist for all except Make and CMake (confirm). Kotlin needs a choice between `tree-sitter-kotlin` and `tree-sitter-kotlin-ng` |
| 3 | SQL, Scala, Dart, Lua, Groovy | next tier in at least two rankings | SQL gets one adapter with explicit dialect awareness or a deliberate "objects only" scope |
| 4 | Objective-C, R, Elixir, Haskell, F#, OCaml, Julia, Perl, VB.NET, GDScript | present in at least one ranking but weaker or with weaker grammars | Each needs a corpus test before commit; VB.NET and F# may stay `OpaqueText` |
| 5 | Fortran, Ada, Delphi, Erlang, Nix, Solidity, Assembly, MATLAB, COBOL | legacy or niche estates; some overweighted by TIOBE | Assembly and COBOL are lexical-only unless a customer asks |

Each batch is a set of independent tickets, one per language, so they
parallelise (language adapters touch disjoint files). Shared edits
(`Language` enum, `gob-caps::Lang` rows, grammar pins, the symbol
coverage allowlist) serialize and should land first as a scaffold
ticket per batch, or each language ticket must rebase around them.

The adapter checklist per language, so batches stay uniform: add the
feature and exact-pinned crate; extend `Language` and `detect`; extend
`comment_spans` (section 5); add the `Lang` row and adapter (section 6);
add a corpus test in the language's real idiom; add the language to
`docs/design/grimble/output-atoms.md` if it has an output surface.

## 8. What was not verified

- IEEE Spectrum 2025 per-language ranks: the page's ranking is an
  interactive widget; only prose was read. IEEE 2026 was not published
  at the URL tried.
- GitHub Octoverse 2025: only the five-row growth table and prose; the
  full language leaderboard (and any Octoverse 2026 data) was not read.
  The 2026 Octoverse landing page returned no language data.
- Stack Overflow 2026: top 10 only; the full 2025 list is used for
  breadth.
- TIOBE: only the top 50 table was parsed; "-" means "not in the top 50
  I read".
- Grammar quality: only recency of the last crates.io release was
  measured. Whether a grammar parses real code, recovers from errors, or
  ships an up-to-date node-types is unmeasured; the adapter ticket owns
  that test. Makefile, CMake, F#, VB.NET, GDScript, Nix and Solidity
  were not queried on crates.io.
- Section 5 comment syntax and section 6 visibility rules for languages
  without an adapter in this repo are the author's knowledge of the
  language specifications, not a fetched text. They are the first draft
  for adapter authors to confirm, not a citation. The Java, C#, Go, C
  and shell remarks come from reading the adapters in this tree;
  Rust, Python and TypeScript adapters were not read in detail.
- The pack README states 371 languages and ABI 14; it does not state
  parse quality per language.
- No source examines how many `frob` users run each language; the
  relevance adjustment in 2.2 is judgement.

## 9. Sources (all fetched 2026-11-07)

1. TIOBE Programming Community index for November 2026:
   https://www.tiobe.com/tiobe-index/ (top 50 table, all TIOBE ranks above).
2. RedMonk Programming Language Rankings, January 2026 (published
   2026-04-14): https://redmonk.com/sogrady/2026/04/14/language-rankings-1-26/
   and the category listing https://redmonk.com/sogrady/category/programming-languages/.
3. Stack Overflow Developer Survey 2025, Technology:
   https://survey.stackoverflow.co/2025/technology (programming,
   scripting and markup languages: all respondents, professional
   developers, learning to code).
4. Stack Overflow Developer Survey 2026, Technology:
   https://survey.stackoverflow.co/2026/technology (top 10).
5. GitHub Octoverse 2025, "A new developer joins GitHub every second as AI
   leads TypeScript to #1" (2025-10-28, updated 2026-02-28):
   https://github.blog/news-insights/octoverse/octoverse-a-new-developer-joins-github-every-second-as-ai-leads-typescript-to-1/
6. IEEE Spectrum, "The Top Programming Languages 2025" (2025-09-23):
   https://spectrum.ieee.org/top-programming-languages-2025 (prose only).
7. tree-sitter-language-pack README (371 languages, upstream repository
   per language): https://github.com/xberg-io/tree-sitter-language-pack,
   read from the kreuzberg-dev path
   https://raw.githubusercontent.com/kreuzberg-dev/tree-sitter-language-pack/main/README.md
   (the crates.io metadata gives the xberg-io path as the current
   repository).
8. crates.io API, one query per `tree-sitter-*` crate named in
   section 4.2: https://crates.io/api/v1/crates/<name>.
9. In-repo: `crates/gob-languages/Cargo.toml`, `language.rs`,
   `comments.rs`, `hash.rs`; `crates/gob-symbols/src/{lang,csharp,java,go,c,shell}.rs`;
   and, for the unlanded Zig/CUDA state, worktree
   `/home/logan/projects/frob-wt/233F9ZV` (branch `ticket/233F9ZV`).

## Section map

Each numbered section below lives in the file named under it; the numbers are the citation numbers of this document ("language-expansion.md section N").

## 4 Tree-sitter grammar availability and maturity
In [language-expansion-grammars.md](language-expansion-grammars.md#4-tree-sitter-grammar-availability-and-maturity).

## 5 Comment syntax for the directive DSL
In [language-expansion-grammars.md](language-expansion-grammars.md#5-comment-syntax-for-the-directive-dsl).

## 6 What "public symbol" means, per language
In [language-expansion-grammars.md](language-expansion-grammars.md#6-what-public-symbol-means-per-language).
