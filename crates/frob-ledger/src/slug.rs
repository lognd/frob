//! The ticket slug function (tickets.md 11.1): a title as a file name stem.
// frob:ticket 01M3ZX82FBZHFCX6P69NRTFCH7

/// Longest slug, in characters, before it is cut on a word boundary.
pub const SLUG_MAX_LEN: usize = 60;

/// Map one non-ASCII letter to its ASCII spelling, or `None` when it has none.
fn transliterate(c: char) -> Option<&'static str> {
    Some(match c {
        'À'..='Å' | 'à'..='å' | 'Ā'..='ą' => "a",
        'Ç' | 'ç' | 'Ć'..='č' => "c",
        'Ď'..='đ' | 'Ð' | 'ð' => "d",
        'È'..='Ë' | 'è'..='ë' | 'Ē'..='ě' => "e",
        'Ĝ'..='ģ' => "g",
        'Ì'..='Ï' | 'ì'..='ï' | 'Ĩ'..='ı' => "i",
        'Ķ' | 'ķ' => "k",
        'Ĺ'..='ł' => "l",
        'Ñ' | 'ñ' | 'Ń'..='ň' => "n",
        'Ò'..='Ö' | 'Ø' | 'ò'..='ö' | 'ø' | 'Ō'..='ő' => "o",
        'Ŕ'..='ř' => "r",
        'Ś'..='š' => "s",
        'Ţ'..='ŧ' => "t",
        'Ù'..='Ü' | 'ù'..='ü' | 'Ũ'..='ų' => "u",
        'Ý' | 'ý' | 'ÿ' | 'Ŷ'..='Ÿ' => "y",
        'Ź'..='ž' => "z",
        'ß' => "ss",
        'Æ' | 'æ' => "ae",
        'Œ' | 'œ' => "oe",
        'Þ' | 'þ' => "th",
        _ => return None,
    })
}

/// The file-name slug of `title`; an empty result becomes `handle` without its `~`.
///
/// The title is transliterated to ASCII and lowercased, every run of other
/// characters becomes one `-`, the ends are trimmed, and the result is cut
/// at [`SLUG_MAX_LEN`] characters on a word boundary.
pub fn slugify(title: &str, handle: &str) -> String {
    let mut out = String::with_capacity(title.len());
    let mut pending_dash = false;
    let push = |out: &mut String, text: &str| {
        for c in text.chars() {
            out.push(c.to_ascii_lowercase());
        }
    };
    for c in title.chars() {
        let mapped = if c.is_ascii_alphanumeric() {
            None
        } else {
            transliterate(c)
        };
        if c.is_ascii_alphanumeric() || mapped.is_some() {
            if pending_dash && !out.is_empty() {
                out.push('-');
            }
            pending_dash = false;
            match mapped {
                Some(text) => push(&mut out, text),
                None => out.push(c.to_ascii_lowercase()),
            }
        } else {
            pending_dash = true;
        }
    }
    let slug = cut_on_word(&out, SLUG_MAX_LEN);
    let stem = if slug.is_empty() {
        handle.trim_start_matches('~')
    } else {
        slug
    };
    if is_reserved_device_name(stem) {
        format!("{stem}-ticket")
    } else {
        stem.to_owned()
    }
}

/// Whether `stem` cannot be a whole file or directory name: a name Windows reserves for a device
/// (`con`, `nul`, `com1`, ...), with or without an extension, or `epic`, which on a
/// case-insensitive checkout is the same file as a top epic's `EPIC.md`.
// frob:ticket 01M915H6CY44QKD7SNHKGXXGWM
fn is_reserved_device_name(stem: &str) -> bool {
    let lower = stem.to_ascii_lowercase();
    let base = lower.split('.').next().unwrap_or_default();
    match base {
        "con" | "prn" | "aux" | "nul" | "conin$" | "conout$" | "epic" | "index" | "readme"
        | "indexes" => true,
        _ => {
            base.len() == 4
                && (base.starts_with("com") || base.starts_with("lpt"))
                && base.as_bytes()[3].is_ascii_digit()
                && base.as_bytes()[3] != b'0'
        }
    }
}

/// Cut an all-ASCII dashed `slug` to at most `max` characters at a dash.
fn cut_on_word(slug: &str, max: usize) -> &str {
    if slug.len() <= max {
        return slug;
    }
    // A dash right after the first `max` characters ends a whole word.
    let head = &slug[..max];
    if slug.as_bytes()[max] == b'-' {
        return head;
    }
    match head.rfind('-') {
        Some(at) => &head[..at],
        // One word longer than the limit: nothing to break on, cut hard.
        None => head,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M3ZX82FBZHFCX6P69NRTFCH7
    #[test]
    fn punctuation_title_slugs_to_dashed_words() {
        assert_eq!(
            slugify("Parser rewrite: faster, safer (v2)!", "~NRTFCH7"),
            "parser-rewrite-faster-safer-v2"
        );
    }

    // frob:ticket 01M915H6CY44QKD7SNHKGXXGWM
    #[test]
    fn a_windows_device_name_never_becomes_a_whole_slug() {
        assert_eq!(slugify("CON", "abc1234"), "con-ticket");
        assert_eq!(slugify("Aux", "abc1234"), "aux-ticket");
        assert_eq!(slugify("com1", "abc1234"), "com1-ticket");
        assert_eq!(slugify("LPT9", "abc1234"), "lpt9-ticket");
        assert_eq!(slugify("!!!", "~nul"), "nul-ticket");
        assert_eq!(slugify("console", "abc1234"), "console");
        assert_eq!(slugify("com10", "abc1234"), "com10");
        assert_eq!(slugify("con x", "abc1234"), "con-x");
        assert_eq!(slugify("Epic", "abc1234"), "epic-ticket");
    }

    // frob:ticket 01M93KVTTXBF18PF13KK3KJH81
    // frob:tests crates/frob-ledger/src/slug.rs::is_reserved_device_name
    #[test]
    fn titles_the_scan_reads_as_generated_pages_get_a_suffix() {
        assert_eq!(slugify("Index", "abc1234"), "index-ticket");
        assert_eq!(slugify("README", "abc1234"), "readme-ticket");
        assert_eq!(slugify("Indexes", "abc1234"), "indexes-ticket");
        assert_eq!(slugify("index page", "abc1234"), "index-page");
    }

    // frob:ticket 01MB84DPK76WE6SG9PZVXFQQHM
    // frob:tests crates/frob-ledger/src/slug.rs::slugify
    #[test]
    fn a_long_title_is_cut_at_a_word_boundary_within_the_limit() {
        let title = "alpha ".repeat(20);
        let slug = slugify(&title, "~ABC1234");
        assert!(slug.len() <= SLUG_MAX_LEN);
        assert!(slug.ends_with("alpha"), "{slug}");
        assert_eq!(slugify("Caf\u{e9} au lait", "~ABC1234"), "cafe-au-lait");
    }

    // frob:ticket 01M3ZX82FBZHFCX6P69NRTFCH7
    #[test]
    fn symbol_only_title_yields_handle_without_tilde() {
        assert_eq!(slugify("!?*** ---", "~NRTFCH7"), "NRTFCH7");
        assert_eq!(slugify("", "NRTFCH7"), "NRTFCH7");
    }

    // frob:ticket 01M3ZX82FBZHFCX6P69NRTFCH7
    #[test]
    fn long_title_is_cut_on_a_word_boundary_within_sixty() {
        let title = "alpha bravo charlie delta echo foxtrot golf hotel india juliet kilo lima mike";
        assert!(title.len() >= 76);
        let slug = slugify(title, "H");
        assert!(slug.len() <= SLUG_MAX_LEN);
        assert_eq!(
            slug,
            "alpha-bravo-charlie-delta-echo-foxtrot-golf-hotel-india"
        );
    }

    // frob:ticket 01M3ZX82FBZHFCX6P69NRTFCH7
    #[test]
    fn long_title_is_cut_on_a_word_boundary_within_sixty_part_2() {
        // Words of exactly 90 characters total, with a break at the limit.
        let ninety = format!("{} {}", "a".repeat(59), "b".repeat(30));
        assert_eq!(slugify(&ninety, "H"), "a".repeat(59));
    }

    // frob:ticket 01M3ZX82FBZHFCX6P69NRTFCH7
    #[test]
    fn long_title_is_cut_on_a_word_boundary_within_sixty_part_3() {
        let exact = format!("{} {}", "a".repeat(60), "b".repeat(29));
        assert_eq!(slugify(&exact, "H"), "a".repeat(60));
    }

    // frob:ticket 01M3ZX82FBZHFCX6P69NRTFCH7
    #[test]
    fn accents_are_transliterated_and_one_huge_word_is_cut_hard() {
        assert_eq!(
            slugify("Caf\u{e9} \u{dc}ber  na\u{ef}ve", "H"),
            "cafe-uber-naive"
        );
        assert_eq!(slugify(&"x".repeat(90), "H"), "x".repeat(60));
    }
}
