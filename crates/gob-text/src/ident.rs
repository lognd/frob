//! Identifier-character predicates, one per lexical class, so no crate hand-rolls its own.
//!
//! The classes differ on purpose (a CSS class name allows `-`, a C# or Rust identifier does not),
//! so each has its own named function rather than one `is_ident` with a flag.

/// True for a byte of a CSS-style name: ASCII letter, digit, `-` or `_`.
// frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
#[must_use]
pub const fn is_css_name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-' || b == b'_'
}

/// True for a byte of a code identifier: ASCII letter, digit or `_`.
// frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
#[must_use]
pub const fn is_code_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// True when `s` is non-empty and every character is a CSS-style name character (`[A-Za-z0-9_-]`),
/// with no rule about the first one.
// frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
#[must_use]
pub fn is_css_name(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(is_css_name_byte)
}

/// True when `s` starts with an ASCII letter or `_` and continues with `[A-Za-z0-9_-]`.
// frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
#[must_use]
pub fn is_dashed_ident(s: &str) -> bool {
    let mut bytes = s.bytes();
    bytes
        .next()
        .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(is_css_name_byte)
}

/// True when `s` starts with an ASCII letter and continues with ASCII letters and digits only.
// frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
#[must_use]
pub fn is_alnum_ident(s: &str) -> bool {
    let mut bytes = s.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic())
        && bytes.all(|b| b.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
    // frob:tests crates/gob-text/src/ident.rs::is_css_name_byte
    // frob:tests crates/gob-text/src/ident.rs::is_code_ident_byte
    #[test]
    fn byte_classes_differ_only_on_the_dash() {
        for b in *b"aZ0_" {
            assert!(is_css_name_byte(b) && is_code_ident_byte(b));
        }
        assert!(is_css_name_byte(b'-') && !is_code_ident_byte(b'-'));
        for b in [b' ', b'.', b':', 0x80, 0xff] {
            assert!(!is_css_name_byte(b) && !is_code_ident_byte(b));
        }
    }

    // frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
    // frob:tests crates/gob-text/src/ident.rs::is_css_name
    // frob:tests crates/gob-text/src/ident.rs::is_dashed_ident
    // frob:tests crates/gob-text/src/ident.rs::is_alnum_ident
    #[test]
    fn string_classes_pin_their_first_character_and_empty_rules() {
        assert!(!is_css_name("") && !is_dashed_ident("") && !is_alnum_ident(""));
        // a CSS name may start with a digit or dash, the identifiers may not
        assert!(is_css_name("9a-b") && is_css_name("-x"));
        assert!(!is_dashed_ident("9a") && !is_dashed_ident("-x") && !is_alnum_ident("_x"));
        assert!(is_dashed_ident("_a-b9") && is_dashed_ident("a-b"));
        assert!(!is_alnum_ident("a-b") && !is_alnum_ident("a_b") && is_alnum_ident("Ab9"));
        // non-ASCII letters never count
        assert!(!is_css_name("é") && !is_dashed_ident("aé") && !is_alnum_ident("éa"));
    }
}
