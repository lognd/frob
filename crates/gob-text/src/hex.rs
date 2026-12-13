//! Lowercase hex encoding of bytes, the one copy every crate shares.

use std::fmt::Write as _;

/// Lowercase hex of `bytes`, two digits per byte.
// frob:ticket 01M9PY4HN4ZR3XNS7K08P8497P
#[must_use]
pub fn hex_lower(bytes: &[u8]) -> String {
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut acc, b| {
            write!(acc, "{b:02x}").ok();
            acc
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9PY4HN4ZR3XNS7K08P8497P
    // frob:tests crates/gob-text/src/hex.rs::hex_lower
    #[test]
    fn hex_lower_pads_each_byte_to_two_lowercase_digits() {
        assert_eq!(hex_lower(&[0x00, 0x0a, 0xab, 0xff]), "000aabff");
        assert_eq!(hex_lower(&[]), "");
    }
}
