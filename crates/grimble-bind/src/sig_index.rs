//! The signature facts of the snapshot and the owner of the types they name (language-v2.md L14).
//!
//! `gob_symbols::file_signatures` reads names, not resolutions. This index reads every Rust and
//! Python file of the walk once, collects the declared types by name, and answers "which node owns
//! this type". A type that cannot be placed is `Unresolved`, never clean: a name no file declares
//! (an external crate, a re-export, a `TypeVar`), a name declared in files of different owners, a
//! file that does not parse, an opaque position (`dyn`, `impl`, a generic parameter, `Any`, a
//! missing annotation).

// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R

use std::collections::BTreeMap;

use gob_symbols::{
    FileSignatures, FnSignature, SigLang, SigType, Symref, TypeDecl, file_signatures,
};

use crate::edges::{End, end_of};
use crate::eval::Cx;

/// Names no declaration is needed for: the standard library's value and wrapper types.
const BUILTIN: &[&str] = &[
    "Self",
    // TypeScript built-ins and utility types.
    "Promise",
    "Array",
    "ReadonlyArray",
    "Map",
    "Record",
    "Partial",
    "Readonly",
    "Required",
    "Pick",
    "Omit",
    "Date",
    "Uint8Array",
    "String",
    "Vec",
    "Option",
    "Result",
    "Box",
    "Arc",
    "Rc",
    "Cow",
    "HashMap",
    "BTreeMap",
    "HashSet",
    "BTreeSet",
    "VecDeque",
    "PathBuf",
    "Path",
    "Duration",
    "Error",
    "Ok",
    "number",
    "string",
    "boolean",
    "bigint",
    "symbol",
    "object",
    "void",
    "undefined",
    "null",
    "never",
    "int",
    "str",
    "bool",
    "float",
    "bytes",
    "bytearray",
    "complex",
    "list",
    "dict",
    "set",
    "frozenset",
    "tuple",
    "type",
    "None",
    "List",
    "Dict",
    "Set",
    "FrozenSet",
    "Tuple",
    "Optional",
    "Union",
    "Sequence",
    "Iterable",
    "Iterator",
    "Mapping",
    "Awaitable",
    "Coroutine",
    "Callable",
    "Literal",
    "Final",
    "ClassVar",
    "Annotated",
    "Generator",
    "AsyncIterator",
    "Path",
    "UUID",
    "datetime",
    "date",
    "Decimal",
    "NoReturn",
    "Never",
    "self",
    "cls",
    "Pin",
];

/// What the owner of one named type is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Res {
    /// A standard type, or one the owner question does not apply to.
    Builtin,
    /// Declared in files that one node owns at Must.
    Owner(String),
    /// Not placed; why.
    Unresolved(String),
}

/// Every readable Rust and Python file's signature facts, and where each type is declared.
#[derive(Debug, Default)]
pub(crate) struct SigIndex {
    files: BTreeMap<String, FileSignatures>,
    /// Type name to the files declaring it.
    decls: BTreeMap<String, Vec<String>>,
}

impl SigIndex {
    /// Read the signature facts of every Rust and Python file of the walk.
    // frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
    pub(crate) fn build(cx: &Cx<'_>) -> Self {
        let mut idx = Self::default();
        for e in &cx.code.walk.files {
            let Some(lang) = SigLang::of_path(&e.path) else {
                continue;
            };
            let sigs = cx
                .code
                .file(&e.path)
                .and_then(super::code::CodeFile::source)
                .and_then(|s| file_signatures(lang, &s));
            let Some(sigs) = sigs else { continue };
            for t in &sigs.types {
                idx.decls
                    .entry(t.name.clone())
                    .or_default()
                    .push(e.path.clone());
            }
            idx.files.insert(e.path.clone(), sigs);
        }
        idx
    }

    /// The facts of one file, `None` when the file is not Rust or Python or did not read.
    pub(crate) fn file(&self, path: &str) -> Option<&FileSignatures> {
        self.files.get(path)
    }

    /// The signature of the unit a symref names.
    // frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
    pub(crate) fn fn_of(&self, to: &Symref) -> Option<&FnSignature> {
        self.files
            .get(to.path())?
            .fns
            .iter()
            .find(|f| f.qual == to.segments())
    }

    /// The declaration of a type name, when exactly one file declares it.
    // frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
    pub(crate) fn decl(&self, name: &str) -> Option<&TypeDecl> {
        let [path] = self.decls.get(name)?.as_slice() else {
            return None;
        };
        self.files.get(path)?.types.iter().find(|t| t.name == name)
    }

    /// The owner of one type a signature names.
    // frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
    pub(crate) fn resolve(&self, cx: &Cx<'_>, t: &SigType) -> Res {
        let name = match t {
            SigType::Opaque(why) => return Res::Unresolved(format!("an opaque type ({why})")),
            SigType::Named(n) => n,
        };
        let Some(paths) = self.decls.get(name) else {
            if BUILTIN.contains(&name.as_str()) {
                return Res::Builtin;
            }
            return Res::Unresolved(format!("`{name}` is declared in no file the index reads"));
        };
        let mut owner: Option<String> = None;
        for p in paths {
            match end_of(cx, &format!("{p}::{name}")) {
                End::Node(n) if owner.as_ref().is_none_or(|o| *o == n) => owner = Some(n),
                _ => {
                    return Res::Unresolved(format!(
                        "`{name}` is declared in files with no single owner"
                    ));
                }
            }
        }
        owner.map_or_else(
            || Res::Unresolved(format!("`{name}` has no owner")),
            Res::Owner,
        )
    }
}
