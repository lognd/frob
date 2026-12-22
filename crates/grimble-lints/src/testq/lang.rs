//! The languages TESTQ has a test vocabulary for.

// frob:ticket 01M5HJNEBY5YBCJB06D5ZSH4H5

use gob_languages::Language;

/// A language family whose tests TESTQ001 can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lang {
    /// Rust.
    Rust,
    /// Python.
    Python,
    /// TypeScript, TSX, JavaScript and JSX: one test vocabulary (jest, vitest, mocha, node:test).
    Script,
    /// `C#` (`xUnit`, `NUnit`, `MSTest`).
    CSharp,
    /// C and C++ (`GoogleTest`, Catch2, doctest, Boost.Test, Unity, cmocka).
    C,
}

impl Lang {
    /// The test-vocabulary family of `language`, or `None` when TESTQ has none for it.
    pub(crate) fn from_testq(language: Language) -> Option<Self> {
        match language {
            Language::Rust => Some(Self::Rust),
            Language::Python => Some(Self::Python),
            Language::TypeScript | Language::Tsx | Language::JavaScript | Language::Jsx => {
                Some(Self::Script)
            }
            Language::CSharp => Some(Self::CSharp),
            Language::C | Language::Cpp => Some(Self::C),
            _ => None,
        }
    }
}
