//! The file-scope rules still declared with the legacy derive (the `FileRule` framework has no
//! path or side-input access yet); the other rules of this crate live in `src/rules/`.

use gob_rules::Rule;

/// A comment carries an upper-case work marker with no owning ticket.
///
/// The marker words are the four upper-case words to-do, fix-me, triple-x and
/// hack (see the rule table of `docs/design/shared/rules.md`). A marker is owned when
/// a `frob:todo <ulid>` directive sits on the same or the previous line, or
/// when the marker is written with a full ULID in parentheses right after it.
/// Comments of every scanned language count, YAML and TOML included (see
/// `docs/reference/fidelity.md`). File a ticket and add the directive.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "TODO001",
    slug = "bare-work-marker",
    family = "TODO",
    severity = Error,
    tier = Universal,
    scope = File,
    fix = Manual,
    polarity = Pplus,
    needs = Lexical,
    version = 1
)]
pub struct Todo001;

/// A public item has no doc comment.
///
/// A doc comment is `///` or `/** */` directly above the item, or a `#[doc]`
/// attribute. Public items of test files, trait-impl members and file-backed
/// modules are not checked. In Python a public function, class or method
/// needs a docstring; test files and dunder methods are not checked. In C#
/// the doc comment is a `///` XML block (`<summary>`, `<param>`, `<returns>`)
/// directly above the member; `<inheritdoc/>` counts as documenting it, and
/// explicit interface implementations are not checked. This
/// complements the compiler lint `missing_docs` for languages without one.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "DOC001",
    slug = "undocumented-public-item",
    family = "DOC",
    severity = Error,
    tier = Universal,
    scope = File,
    fix = Manual,
    polarity = Pminus,
    version = 3
)]
pub struct Doc001;

/// A markdown link points at a missing path or a missing heading.
///
/// Relative `[text](path)` and `[text](path#anchor)` links must name an
/// existing file or directory (relative to the file, or to the repo root with
/// a leading `/`), and an anchor on a markdown target must match a heading
/// slug. External `http(s)` and `mailto` links, and links inside code, are
/// ignored. Fix the path or the anchor. When `docs/MOVED.toml` lists the old target, the
/// message names its new location and `frob doc remap` rewrites the link.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "DOC002",
    slug = "broken-markdown-link",
    family = "DOC",
    severity = Error,
    tier = Universal,
    scope = File,
    fix = Manual,
    polarity = Pplus,
    version = 1
)]
pub struct Doc002;

/// A `frob:ticket` directive names a ticket that is not in the ledger.
///
/// The full ULID resolves to no ticket. Abbreviated ids never reach this rule:
/// the scanner reports them as DSL002 and keeps no directive. Fix the id or
/// file the ticket. Not evaluated without a ledger.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "REF001",
    slug = "dangling-ticket-ref",
    family = "REF",
    severity = Error,
    tier = Universal,
    scope = File,
    fix = Manual,
    polarity = Pplus,
    must_measure = true,
    version = 1
)]
pub struct Ref001;

/// Hand-written text links to a ticket-branch path instead of the ticket's ULID.
///
/// A ticket file's path (`<epic>/<slug>.md`) changes when the ticket is retitled or reparented, so a link to
/// it rots. This covers a bare path that is a ticket file, a blob or tree URL on the ticket branch, and the
/// old `tickets/<ULID>/ticket.md` form. `frob check --fix` rewrites the link to the ULID. Generated pages
/// (first line carries the generated marker) use relative paths on purpose and are skipped. On a ticket-branch
/// ledger the hand-written files (ticket bodies, `EPIC.md`) are scanned too; those findings name the ledger path
/// and carry no machine fix (edit the ticket so it links the ULID).
// frob:ticket 01M3ZX86MA30ABW915Z943BQYB
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "TICK006",
    slug = "ledger-path-reference",
    family = "TICK",
    severity = Error,
    tier = Universal,
    scope = File,
    fix = Deterministic,
    polarity = Pplus,
    version = 1
)]
pub struct Tick006;

// frob:ticket 01M3Z713C4RW0T6XK1ZB7VH1B4
/// A defer directive's `until` date has passed.
///
/// The defer names a calendar day (`until=YYYY-MM-DD`, UTC) that is before
/// today, so the debt is overdue: the deferred finding stands again and this
/// rule names the expiry. A value that is not a date and holds no `:` is
/// reported here too. Metric targets (`until=ticket-closed:...`) are decided
/// by the product that knows the metric, not here. Pay the debt, or replace
/// the directive with a new defer and a fresh date after review.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "EXC014",
    slug = "defer-expired",
    family = "EXC",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    polarity = Pplus,
    version = 1
)]
pub struct Exc014;

/// An accept directive names a rule at a site where the finding is Unresolved.
///
/// An Unresolved finding means the tool could not examine the site. Accepting
/// it without saying which unknown and where would silence the failure without
/// supplying the declaration that fixes it, so an accept with no `reason=` code
/// (one of the shared unknown codes), an unknown code, or no symbol site does
/// not suppress it and the finding stands. Park it with `frob:accept ...
/// reason=CODE` on the symbol, with `frob:defer` and a ticket, or put it in a
/// baseline.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "EXC016",
    slug = "accept-on-unresolved",
    family = "EXC",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    polarity = Pplus,
    version = 1
)]
pub struct Exc016;

/// A native suppression of a rule bound through a tool stage has no frob exception.
///
/// A `[[check.tool]]` stage maps tool ids to frob rule ids with `id_map`. A
/// native suppression of such an id (`#[allow(..)]`, `#[expect(..)]`,
/// `# zizmor: ignore[..]` or `// eslint-disable ..`) hides a finding from the
/// tool, so frob never sees it. Add a `frob:accept` or `frob:defer` of the
/// mapped rule at the same site so the suppression has a reason and an owner.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "EXC017",
    slug = "native-suppression-without-exception",
    family = "EXC",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    polarity = Pplus,
    version = 3
)]
pub struct Exc017;
