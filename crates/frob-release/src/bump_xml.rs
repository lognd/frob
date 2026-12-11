//! XML text edits for `frob release bump`: set the text of an element named by its path, nothing else.
//!
//! `pom.xml` and the `MSBuild` project files are parsed by `quick-xml`; the byte span of the element's text
//! is replaced in the original text, so declarations, comments, indentation and namespaces are kept.

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP

use std::ops::Range;

use quick_xml::events::Event;
use quick_xml::reader::Reader;

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// The byte spans of the text of every element at `path` (names from the root down, namespaces ignored).
///
/// A value that holds a property reference (`${revision}`, `$(Version)`) is not a literal and is left out.
///
/// # Errors
/// The parser's message when the text is not well-formed XML.
pub(crate) fn spans(text: &str, path: &[&str]) -> Result<Vec<Range<usize>>, String> {
    let mut reader = Reader::from_str(text);
    let mut stack: Vec<String> = Vec::new();
    let mut found = Vec::new();
    loop {
        let before = to_index(reader.buffer_position());
        let event = reader.read_event().map_err(|e| e.to_string())?;
        let after = to_index(reader.buffer_position());
        match event {
            Event::Start(e) => stack.push(local(e.local_name().as_ref())),
            Event::End(_) => {
                stack.pop();
            }
            Event::Text(_) if stack.iter().map(String::as_str).eq(path.iter().copied()) => {
                if !text[before..after].contains('$') {
                    found.push(before..after);
                }
            }
            Event::Eof => return Ok(found),
            _ => {}
        }
    }
}

/// A parser offset as an index.
fn to_index(pos: u64) -> usize {
    usize::try_from(pos).unwrap_or(usize::MAX)
}

/// An element name as text.
fn local(name: &[u8]) -> String {
    String::from_utf8_lossy(name).into_owned()
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// The literal text of the first element at `path`, trimmed.
///
/// # Errors
/// The parser's message when the text is not well-formed XML.
pub(crate) fn first(text: &str, path: &[&str]) -> Result<Option<String>, String> {
    Ok(spans(text, path)?
        .into_iter()
        .next()
        .map(|r| text[r].trim().to_owned()))
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// `text` with the literal text of every element at `path` that `keep` accepts replaced by `new`.
///
/// # Errors
/// The parser's message when the text is not well-formed XML.
pub(crate) fn set_where(
    text: &str,
    path: &[&str],
    keep: impl Fn(&str) -> bool,
    new: &str,
) -> Result<String, String> {
    let mut out = text.to_owned();
    for range in spans(text, path)?.into_iter().rev() {
        let old = &text[range.clone()];
        if keep(old.trim()) && old.trim() != new {
            let lead = old.len() - old.trim_start().len();
            let end = range.start + lead + old.trim().len();
            out.replace_range(range.start + lead..end, new);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const POM: &str = "<?xml version=\"1.0\"?>\n<!-- <version>9</version> -->\n<project xmlns=\"http://maven.apache.org/POM/4.0.0\">\n  <parent>\n    <version>1.0.0</version>\n  </parent>\n  <version>1.0.0</version>\n  <dependencies><dependency><version>2.0.0</version></dependency></dependencies>\n</project>\n";

    // frob:tests crates/frob-release/src/bump_xml.rs::spans
    #[test]
    fn only_the_element_at_the_exact_path_is_found_past_comments_and_namespaces() {
        let found = spans(POM, &["project", "version"]).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(&POM[found[0].clone()], "1.0.0");
        assert!(spans(POM, &["project", "nope"]).unwrap().is_empty());
    }

    // frob:tests crates/frob-release/src/bump_xml.rs::spans
    #[test]
    fn a_property_reference_is_not_a_literal_and_malformed_xml_is_an_error() {
        let props = "<Project><PropertyGroup><Version>$(V)</Version></PropertyGroup></Project>";
        assert!(
            spans(props, &["Project", "PropertyGroup", "Version"])
                .unwrap()
                .is_empty()
        );
        assert!(spans("<a><b></a>", &["a"]).is_err());
    }

    // frob:tests crates/frob-release/src/bump_xml.rs::set_where
    #[test]
    fn setting_replaces_only_the_selected_text() {
        let out = set_where(POM, &["project", "parent", "version"], |_| true, "2.0.0").unwrap();
        assert_eq!(out, POM.replacen("<version>1.0.0", "<version>2.0.0", 1));
    }

    // frob:tests crates/frob-release/src/bump_xml.rs::set_where
    #[test]
    fn a_rejected_value_leaves_the_text_unchanged() {
        let skipped = set_where(POM, &["project", "version"], |v| v == "9", "2.0.0").unwrap();
        assert_eq!(skipped, POM);
    }

    // frob:tests crates/frob-release/src/bump_xml.rs::first
    #[test]
    fn the_first_literal_is_trimmed() {
        let text = "<p><version>\n 3.1.0 </version></p>";
        assert_eq!(
            first(text, &["p", "version"]).unwrap().as_deref(),
            Some("3.1.0")
        );
    }
}
