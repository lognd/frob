//! The frob ticket ledger: ULID tickets, append-only events, fold, SQLite
//! index, merge driver and the ledger rules (design: `tickets.md` sections 2, 3
//! and 8; decisions D23, D24, D33, D34).
//!
//! # Model
//!
//! A ticket is a directory `tickets/<ulid>/` holding `ticket.md` (TOML
//! frontmatter between `+++` fences, then markdown, see [`doc`]) and
//! `events/<ulid>.toml`, one append-only [`event::Event`] per file. The
//! frontmatter is a cache: [`fold::fold`] of the events must equal it
//! (`doctor` and rule `TICK001` check exactly that). Events fold in
//! (ULID time, `at`, id) order; a `field` event carries the previous value so a
//! concurrent conflicting pair is reported, never silently picked.
//!
//! The M1 event kinds are `create`, `field`, `transition`, `comment`, `link`,
//! `exception` and `triage` (the inbox decisions of [`triage`]); every other kind of the design table parses as an
//! uninterpreted event so a newer ledger still folds. The `create` event (not in
//! the design table yet) carries a ticket's initial values; `rev` in each file
//! is the event-format revision ([`event::EVENT_REV`]).
//!
//! # Writes, reads, handles
//!
//! [`Ledger`] resolves the ledger ref (`[tickets] ref`, or the current branch in
//! `ref_mode = "branch"`), reads everything from that ref's tree, and writes
//! through `gob_git::Repo::commit_paths` (compare-and-swap, never an index).
//! Every mutation appends its events and rewrites the frontmatter in one commit
//! `tickets(<verb>): <handle> <title>`. Reads go through [`index::Index`], a
//! SQLite cache under `.frob/tickets.sqlite` keyed by the tickets tree id and
//! rebuilt when it differs. The only persisted id is the full ULID; the human
//! handle is `~` plus the shortest unique suffix of its random part (at least
//! seven characters, [`id::compute_handles`]) and every lookup accepts a full
//! ULID, a `~suffix` or an alias ([`index::Index::resolve`]).
//!
//! # Error handling: `error_set` versus `thiserror` (decision D22 trial)
//!
//! This crate declares its errors with `error_set` ([`error`]): six small sets
//! (format, fold, input, lookup, store, plus their union [`LedgerError`]) in
//! one macro block, where `thiserror` would need one enum per layer and
//! hand-written `From` impls (or a single flat enum). `error_set` derives the
//! `From` conversions between a subset and its union, so `?` composes layers
//! for free, and it names each source type once (`Git(GitError)`,
//! `Sql(rusqlite::Error)`) instead of repeating `#[from]`. Costs met: a
//! variant field that the `display` string does not mention triggers an
//! unused-variable warning in the generated code (worked around by rendering
//! it), generated items are `pub` with no way to narrow visibility, and error
//! messages cannot use `#[error(transparent)]`-style forwarding for fields. The
//! verdict is to keep it here: the union-of-sets shape matches this crate
//! exactly. The other crates keep `thiserror`, which `gob-diagnostics` already
//! needs for `Refusal`.
//!
//! # Hooks for later crates
//!
//! [`guards::CloseGuard`] is the close-guard trait (the evidence guard arrives
//! with `frob-evidence`), [`guards::LeaseCheck`] the lease hook `doable`
//! consults (`frob-lease`). [`rules`] declares `TICK001` to `TICK005` (`TICK004` is [`privacy`], a byte scan of committed ledger files, repaired by [`scrub`]; `TICK005` is the same scan for the local private terms of [`redact`]); [`legacy`] holds `TICK007` to `TICK010`;
//! `frob-check` supplies the ticket ids [`tick::tick002`] checks.

pub mod activity;
pub mod archive; // frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR
pub mod backlog;
pub mod branch;
mod brief;
pub mod claim_agent; // frob:ticket 01M5CW058JVA3D7TKB6T62N4TW
pub mod claim_cover; // frob:ticket 01M5CW05FBNNJEAP2QQJ2S1737
pub mod claim_hold; // frob:ticket 01M5CW0557C2HYG7KZBV3Y6VBJ
pub mod claim_window; // frob:ticket 01M5CW04YABDJW6ZXSWFGTCB9E
pub mod config;
pub mod design; // frob:ticket 01M6BYKR12BCNQ3P3BR3J3AR58
pub mod doc;
pub mod doctor;
pub mod doctor_open;
pub mod error;
pub mod event;
pub mod fold;
pub mod freshness; // frob:ticket 01M713HQC2TF14B5F316HMYVT3
// frob:ticket 01M3ZX868H7TQ34ZDPXY13NRRG
pub mod r#gen;
pub mod github_tree; // frob:ticket 01M4052VK08NTRJS6HZZ9B82RZ
pub mod guards;
pub mod hand_written; // frob:ticket 01M4P8M16T2T3Y311ER1Z77KSE
pub mod host;
pub mod id;
pub mod index;
pub mod integrate; // frob:ticket 01M5D6XDY8HA8A88CR77N9VTV1
pub mod layout;
pub mod ledger;
pub mod legacy;
pub mod links;
pub mod merge;
pub mod migrate;
pub mod mirror_map; // frob:ticket 01M4M85N13CXXPTEE7PYVCV0NS
pub mod misfiled; // frob:ticket 01M3ZX86ZX0SCN2FHTDBQF97FD
pub mod model;
pub mod moves; // frob:ticket 01M3ZX86W1P62F80ZNR17Q0SQ9
pub mod nudge; // frob:ticket 01M4052VF61FCR6FQS2KSS1NJG
pub mod objects;
pub mod ops;
pub mod org;
pub mod path_fn; // frob:ticket 01M3ZX82K7HX9D2VKT25KS4MV2
pub mod privacy;
pub mod proposal;
pub mod redact;
pub mod refresh; // frob:ticket 01M5CW046DKVK5QSJR8TMEN0F2
pub mod reindex; // frob:ticket 01M3ZX85S7ASFGT31GDYMRB5JX
pub mod replay; // frob:ticket 01M3ZX86R5V67MT726K3X7KVWM
pub mod rollup; // frob:ticket 01M4FDAKV07ZFX861ZHJKMRAQ6
pub mod rules;
pub mod schema;
pub mod scrub;
pub mod slug; // frob:ticket 01M3ZX82FBZHFCX6P69NRTFCH7
pub mod sync_policy; // frob:ticket 01M5CW04GHM970H5KR4EV5KK0X
pub mod tick;
pub mod triage;
pub mod update_batch; // frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
pub mod usage;
mod write_gate; // frob:ticket 01M9BVXF3H9J3KGKDS56PJZYQD

pub use error::{Candidate, LedgerError, Result};
pub use host::{LedgerHost, LedgerView, evaluation_failed};
pub use id::{EventId, TicketId};
pub use layout::Layout;
pub use ledger::{Applied, BadEvent, EventReads, Ledger, LedgerConfig, RefMode};
pub use ops::BatchClose;
