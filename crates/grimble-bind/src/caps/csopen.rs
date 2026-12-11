//! What the `FileMode` / `FileAccess` arguments of a C# `File.Open` / `new FileStream` say, read from
//! the parse tree (ticket 01M6607PNADTX05EN95DD646KD).

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

use super::OpenMode;

/// The expression of an `argument` node (its last named child, after any `name:` label).
// frob:ticket 01M6607PNADTX05EN95DD646KD
fn value_of(arg: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = arg.walk();
    arg.named_children(&mut cursor).last()
}

/// The enum member an argument names (`FileMode.Append` and `System.IO.FileMode.Append` both give
/// `("FileMode", "Append")`); `None` for any other expression.
// frob:ticket 01M6607PNADTX05EN95DD646KD
fn enum_member<'s>(src: &'s str, arg: Node<'_>) -> Option<(&'s str, &'s str)> {
    let expr = value_of(arg)?;
    if expr.kind() != "member_access_expression" {
        return None;
    }
    let name = expr.child_by_field_name("name")?;
    let owner = expr.child_by_field_name("expression")?;
    let owner_tail = match owner.kind() {
        "member_access_expression" => owner.child_by_field_name("name")?,
        _ => owner,
    };
    Some((
        src.get(owner_tail.byte_range())?,
        src.get(name.byte_range())?,
    ))
}

/// Whether the argument is a numeric or boolean literal (a buffer size, `useAsync`), which never
/// changes whether the file is written.
// frob:ticket 01M6607PNADTX05EN95DD646KD
fn is_plain_value(arg: Node<'_>) -> bool {
    value_of(arg).is_some_and(|e| matches!(e.kind(), "integer_literal" | "boolean_literal"))
}

/// The call or construction that starts the open at `offset`.
// frob:ticket 01M6607PNADTX05EN95DD646KD
fn open_site(root: Node<'_>, offset: usize) -> Option<Node<'_>> {
    let mut cur = root.descendant_for_byte_range(offset, offset)?;
    loop {
        if matches!(
            cur.kind(),
            "invocation_expression" | "object_creation_expression"
        ) {
            return Some(cur);
        }
        cur = cur.parent()?;
    }
}

/// Combine the `FileMode` and `FileAccess` members of an open into what it does to the file.
// frob:ticket 01M6607PNADTX05EN95DD646KD
fn fold(mode: Option<&str>, access: Option<&str>) -> OpenMode {
    match (mode, access) {
        (_, Some("Read")) => OpenMode::Read,
        (_, Some("Write")) => OpenMode::Write { reads: false },
        (_, Some("ReadWrite")) => OpenMode::Write { reads: true },
        (Some("Append"), None) => OpenMode::Write { reads: false },
        (Some(_), None) => OpenMode::Write { reads: true },
        _ => OpenMode::Unknown,
    }
}

/// How the `File.Open` / `new FileStream` call at byte `offset` of C# `src` opens its file;
/// `Unknown` when the call is not found or an argument is not a plain `FileMode` / `FileAccess` member.
// frob:ticket 01M6607PNADTX05EN95DD646KD
pub(super) fn open_mode(src: &str, offset: usize) -> OpenMode {
    let ParseResult::Parsed(tree) = parse(Language::CSharp, src, &ParseLimits::default()) else {
        tracing::debug!("C# source did not parse: no open-mode analysis");
        return OpenMode::Unknown;
    };
    let Some(site) = open_site(tree.root(), offset) else {
        return OpenMode::Unknown;
    };
    let Some(list) = site.child_by_field_name("arguments") else {
        return OpenMode::Unknown;
    };
    let mut cursor = list.walk();
    let (mut mode, mut access) = (None, None);
    for arg in list.named_children(&mut cursor).skip(1) {
        match enum_member(src, arg) {
            Some(("FileMode", m)) => mode = Some(m),
            Some(("FileAccess", a)) => access = Some(a),
            Some(_) => {}
            None if is_plain_value(arg) => {}
            None => return OpenMode::Unknown,
        }
    }
    fold(mode, access)
}
