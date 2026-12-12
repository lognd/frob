//! Finding every unknown key of `crunk.toml` in one pass: the typed deserializer stops at the
//! first, so each found key is removed from a copy of the document and the copy read again.

// frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588

use toml_edit::{Document, Item, TableLike};

use crate::validate::{Seg, nearest};

/// Unknown keys reported in one run; a file with more is mostly wrong in a way one list explains.
pub(crate) const MAX_REPORTED: usize = 20;

/// The key an "unknown field" serde message names, with the nearest valid key.
pub(crate) fn unknown_field(message: &str) -> Option<(String, Option<String>)> {
    let rest = message.strip_prefix("unknown field `")?;
    let (unknown, tail) = rest.split_once('`').unwrap_or((rest, ""));
    let candidates = tail
        .split('`')
        .enumerate()
        .filter_map(|(i, s)| (i % 2 == 1).then_some(s));
    Some((unknown.to_owned(), nearest(unknown, candidates)))
}

/// The path of the key whose written name covers byte `offset` of `text`.
pub(crate) fn key_path_in(text: &str, offset: usize) -> Option<Vec<Seg>> {
    let doc = Document::parse(text.to_owned()).ok()?;
    let mut path = Vec::new();
    descend(doc.as_table(), offset, &mut path).then_some(path)
}

fn descend(table: &dyn TableLike, offset: usize, path: &mut Vec<Seg>) -> bool {
    for (key, child) in table.iter() {
        let hit = table
            .get_key_value(key)
            .and_then(|(k, _)| k.span())
            .is_some_and(|s| s.contains(&offset));
        path.push(Seg::Key(key.to_owned()));
        if hit {
            return true;
        }
        match child {
            Item::ArrayOfTables(tables) => {
                for (i, inner) in tables.iter().enumerate() {
                    path.push(Seg::Idx(i));
                    if descend(inner, offset, path) {
                        return true;
                    }
                    path.pop();
                }
            }
            other => {
                if let Some(inner) = other.as_table_like()
                    && descend(inner, offset, path)
                {
                    return true;
                }
            }
        }
        path.pop();
    }
    false
}

/// `text` with the key at `path` removed, `None` when the path does not lead to a key.
pub(crate) fn without_key(text: &str, path: &[Seg]) -> Option<String> {
    let mut doc = Document::parse(text.to_owned()).ok()?.into_mut();
    remove(doc.as_item_mut(), path).then(|| doc.to_string())
}

fn remove(item: &mut Item, path: &[Seg]) -> bool {
    match path {
        [] => false,
        [Seg::Key(key)] => item
            .as_table_like_mut()
            .is_some_and(|t| t.remove(key).is_some()),
        [first, rest @ ..] => {
            let next = match first {
                Seg::Key(key) => item.as_table_like_mut().and_then(|t| t.get_mut(key)),
                Seg::Idx(n) => item.get_mut(*n),
            };
            next.is_some_and(|n| remove(n, rest))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/crunk-spec/src/unknown_keys.rs::unknown_field
    #[test]
    fn the_unknown_field_message_names_the_key_and_its_nearest_neighbour() {
        let got = unknown_field("unknown field `colour`, expected one of `color`, `size`");
        assert_eq!(got, Some(("colour".to_owned(), Some("color".to_owned()))));
        assert_eq!(unknown_field("invalid type: integer"), None);
    }

    // frob:tests crates/crunk-spec/src/unknown_keys.rs::key_path_in
    // frob:tests crates/crunk-spec/src/unknown_keys.rs::without_key
    #[test]
    fn a_key_is_found_by_offset_and_removed_alone() {
        let text = "[a]\nx = 1\n[b.c]\ny = 2\nz = 3\n";
        let path = key_path_in(text, text.find('y').expect("y")).expect("path");
        assert_eq!(
            path,
            vec![
                Seg::Key("b".to_owned()),
                Seg::Key("c".to_owned()),
                Seg::Key("y".to_owned())
            ]
        );
        assert_eq!(
            without_key(text, &path).as_deref(),
            Some("[a]\nx = 1\n[b.c]\nz = 3\n")
        );
    }

    // frob:tests crates/crunk-spec/src/unknown_keys.rs::key_path_in
    #[test]
    fn a_key_inside_an_array_of_tables_is_addressed_by_index() {
        let text = "[[s]]\na = 1\n[[s]]\nb = 2\n";
        let path = key_path_in(text, text.find('b').expect("b")).expect("path");
        assert_eq!(
            path,
            vec![
                Seg::Key("s".to_owned()),
                Seg::Idx(1),
                Seg::Key("b".to_owned())
            ]
        );
        assert_eq!(
            without_key(text, &path).as_deref(),
            Some("[[s]]\na = 1\n[[s]]\n")
        );
    }
}
