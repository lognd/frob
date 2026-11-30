//! Finds a start tag that never closes, so a broken scene reports where it broke instead of
//! "no elements".

// frob:ticket 01M8MRHBBA28ZWPCP8D5NQ7YBA

/// The byte offset of the first start tag in `text` that has no closing `>` before the end of the
/// file (`<div data-id="a"` and then nothing), or `None` when every tag closes.
///
/// Comments (`<!-- ... -->`) are skipped, and a `>` inside a quoted attribute value does not close
/// a tag.
pub fn unterminated_tag(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if bytes[i..].starts_with(b"<!--") {
            let end = text[i + 4..].find("-->")?;
            i += 4 + end + 3;
            continue;
        }
        if !bytes.get(i + 1).is_some_and(u8::is_ascii_alphabetic) {
            i += 1;
            continue;
        }
        let mut quote: Option<u8> = None;
        let mut j = i + 1;
        let mut closed = false;
        while j < bytes.len() {
            let c = bytes[j];
            match quote {
                Some(q) if c == q => quote = None,
                None if c == b'"' || c == b'\'' => quote = Some(c),
                None if c == b'>' => {
                    closed = true;
                    break;
                }
                Some(_) | None => {}
            }
            j += 1;
        }
        if !closed {
            return Some(i);
        }
        i = j + 1;
    }
    None
}
