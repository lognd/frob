//! Plan format, GRL compiler and executor (docs/design/shared/packs-and-plugins.md section 10).
//!
//! This milestone holds the GRL lexer and parser ([`grl`]), the plan format ([`plan`]), the
//! relation [`catalog`] and the Kleene plan executor ([`exec`]).

pub mod catalog;
pub mod check;
// frob:ticket 01M3ZX7HGX4HXKW1X8VKHW9BKW
pub mod codegen;
pub mod examples;
pub mod exec;
pub mod grl;
pub mod limits;
// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
pub mod lintpack;
pub mod lower;
pub mod plan;
// frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF
pub mod reference;
pub mod verbs;
// frob:ticket 01M71T80ZZPW5Z00CKF3ANQ2X3
pub mod workspace;
// frob:ticket 01M3ZX7H8FPEAY1X1WVW1PNXXN
pub mod why;
