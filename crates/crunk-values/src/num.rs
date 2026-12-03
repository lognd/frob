//! The CSS number grammar shared by the color and length parsers.

/// Byte length of the leading `[-+]?(\d+\.\d+|\d+\.|\.\d+|\d+)` in `text`, if any.
pub(crate) fn number_prefix(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut idx = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let int_start = idx;
    while bytes.get(idx).is_some_and(u8::is_ascii_digit) {
        idx += 1;
    }
    let int_digits = idx - int_start;
    let mut frac_digits = 0;
    if bytes.get(idx) == Some(&b'.') {
        idx += 1;
        let frac_start = idx;
        while bytes.get(idx).is_some_and(u8::is_ascii_digit) {
            idx += 1;
        }
        frac_digits = idx - frac_start;
    }
    (int_digits + frac_digits > 0).then_some(idx)
}

/// Parses `text` as exactly one CSS number (the whole string), or `None`.
pub(crate) fn parse_number(text: &str) -> Option<f64> {
    if number_prefix(text)? != text.len() {
        return None;
    }
    text.parse().ok().filter(|v: &f64| v.is_finite())
}

/// Splits `text` into a number and the remaining suffix, or `None` if it has no number prefix.
pub(crate) fn split_number(text: &str) -> Option<(f64, &str)> {
    let end = number_prefix(text)?;
    let value: f64 = text[..end].parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    Some((value, &text[end..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/crunk-values/src/num.rs::parse_number
    #[test]
    fn a_number_too_long_to_fit_a_double_is_refused() {
        let huge = "9".repeat(400);
        assert_eq!(parse_number(&huge), None);
        assert_eq!(parse_number("12.5"), Some(12.5));
    }

    // frob:tests crates/crunk-values/src/num.rs::split_number
    #[test]
    fn a_suffixed_number_too_long_to_fit_a_double_is_refused() {
        let huge = format!("{}px", "9".repeat(400));
        assert_eq!(split_number(&huge), None);
        assert_eq!(split_number("4px"), Some((4.0, "px")));
    }
}
