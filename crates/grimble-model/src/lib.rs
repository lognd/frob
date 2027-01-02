//! The `.grmb` language: lexer, parser, formatter, U adapter (F4) and the MDL rules
//! (`docs/design/grmb-spec.md`, ticket G08).
//!
//! # Overview
//!
//! - [`lex`] and [`parse`]: a hand-written lexer and recursive-descent parser producing the
//!   typed AST of [`ast`] for every item and clause of grmb-spec 4. It is hand-written rather
//!   than tree-sitter because a syntax error must become a `hole` that resynchronizes at the next
//!   `;` or at the `}` closing the current block, with exact byte spans, and the rest of the file
//!   must still parse; the grammar is small and LL(1).
//! - [`model`]: a model is the set of files reachable from a root through `include` (cycles are
//!   refused as MDL003), with one namespace per model and the nearest-first resolution of
//!   grmb-spec 5. No I/O happens here: the caller hands over bytes in [`ModelFiles`].
//! - [`fold`]: the U encoding of grmb-spec 9, one [`gob_ir::Term`] and scope graph per file;
//!   selectors are parsed by `gob-walk` and become `apply(kind=select)`, exceptions become
//!   `attr`, and directives in comments become `attr` nodes bound to their item.
//!   [`adapter`] implements the gob-symbols adapter trait at F4 on top of it.
//! - [`fmt`]: `grimble fmt`, the alpha-normal printer; `parse(fmt(m))` equals `m` in U.
//! - [`rules`]: `MDL000`-`MDL031`, one module per rule, and [`check::check_model`], the entry point of the
//!   `grimble check` verb for the model itself.
//! - [`binding`]: the model-side inputs of the binding relation (`owns` selectors and
//!   `grimble:binds` directives); G10 joins them with code terms.
//!
//! # Conformance
//!
//! `tests/corpus` holds the grmb-spec 12 corpus; see its `README.md`.

// frob:ticket 01M3Z713VGKF4Z0JJ3263XJMC3

pub mod adapter;
pub mod args;
pub mod ast;
pub mod binding;
pub mod bound;
pub mod channels;
pub mod check;
pub mod claim;
pub mod completeness;
pub mod directive;
pub mod dump;
pub mod explain_view;
mod expr;
mod expr_arith;
mod family;
pub mod fmt;
pub mod fold;
mod func;
pub mod host;
pub mod kernel;
pub mod keywords;
pub mod lex;
pub mod load_time;
pub mod model;
pub mod parse;
pub mod plan;
pub mod plan_check;
pub mod plan_index;
pub mod proof;
pub mod quantity_check;
pub mod refspec;
mod removed_members;
pub mod rules;
pub mod span;
pub mod text;
pub mod unit_alias;
pub mod unit_expr;
pub mod units;
mod where_claim;
pub use family::family_members;
pub use removed_members::{RemovedMember, judge_removed};
pub use where_claim::{
    AcceptTarget, accept_member_anchor, accept_target, member_pairs, member_parent,
};
pub mod work_plan;

mod atoms;

pub use adapter::GrmbAdapter;
pub use check::{PropFacts, check_model, check_model_facts, file_table};
pub use fmt::{FmtError, format_file};
pub use fold::{FoldedFile, fold_file};
pub use model::{ModelFiles, PackDetector, PackDetectorKind, PackPin, Unknowns, pack_arg_kind};
pub use parse::parse_file;
pub use span::{Diagnostic, Span};
