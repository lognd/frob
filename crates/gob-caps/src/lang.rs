//! [`Lang`]: the closed list of built-in languages and pseudo-languages.

/// A built-in language or pseudo-language; one row of the [`crate::MATRIX`].
///
/// Discriminants are the row indexes of the matrix, so keep declaration order in step with it
/// (a const assertion in `matrix.rs` enforces this).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Lang {
    /// Rust.
    Rust,
    /// Python.
    Python,
    /// C#.
    CSharp,
    /// Go.
    Go,
    /// Java.
    Java,
    /// C and C++, one row: both share the C preprocessor and libc vocabulary.
    C,
    /// Shell scripts (`.sh`, `.bash`).
    Shell,
    /// PowerShell scripts and modules (`.ps1`, `.psm1`).
    PowerShell,
    /// cmd.exe batch scripts (`.bat`, `.cmd`).
    Batch,
    /// TypeScript, covering `.ts`, `.tsx`, `.js` and `.jsx`.
    TypeScript,
    /// CSS.
    Css,
    /// HTML.
    Html,
    /// Markdown.
    Markdown,
    /// YAML.
    Yaml,
    /// TOML.
    Toml,
    /// GitHub Actions workflows (`.github/workflows/*.yml`), a path-selected YAML dialect.
    GithubActions,
    /// Dockerfiles (`Dockerfile`, `Dockerfile.*`, `*.dockerfile`), selected by file name.
    Dockerfile,
    /// Dotenv templates (`.env.example`, `.env.sample`, `.env.template`): `KEY=value` lines and `#` comments.
    Dotenv,
    /// The grimble model language (`.grmb`).
    Grmb,
    /// Pseudo-language: text with no adapter.
    OpaqueText,
    /// Pseudo-language: bytes that are not text (every cell not-applicable).
    Binary,
}

impl Lang {
    /// Every language, in matrix row order.
    pub const ALL: [Self; 21] = [
        Self::Rust,
        Self::Python,
        Self::CSharp,
        Self::Go,
        Self::Java,
        Self::C,
        Self::Shell,
        Self::PowerShell,
        Self::Batch,
        Self::TypeScript,
        Self::Css,
        Self::Html,
        Self::Markdown,
        Self::Yaml,
        Self::Toml,
        Self::GithubActions,
        Self::Dockerfile,
        Self::Dotenv,
        Self::Grmb,
        Self::OpaqueText,
        Self::Binary,
    ];

    /// The canonical lowercase tag (`rust`, `opaque-text`), as GRL `lang` and packs spell it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Python => "python",
            Self::CSharp => "csharp",
            Self::Go => "go",
            Self::Java => "java",
            Self::C => "c",
            Self::Shell => "shell",
            Self::PowerShell => "powershell",
            Self::Batch => "batch",
            Self::TypeScript => "typescript",
            Self::Css => "css",
            Self::Html => "html",
            Self::Markdown => "markdown",
            Self::Yaml => "yaml",
            Self::Toml => "toml",
            Self::GithubActions => "github-actions",
            Self::Dockerfile => "dockerfile",
            Self::Dotenv => "dotenv",
            Self::Grmb => "grmb",
            Self::OpaqueText => "opaque-text",
            Self::Binary => "binary",
        }
    }

    /// Parses a canonical name or a known alias (`opaque`, `tsx`, `jsx`, `javascript`, `cpp`); `None`
    /// for anything else (extension spellings are resolved by the caller's own vocabulary).
    pub fn from_tag(tag: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|l| l.name() == tag)
            .or(match tag {
                "opaque" => Some(Self::OpaqueText),
                "tsx" | "jsx" | "javascript" => Some(Self::TypeScript),
                "cpp" | "c++" | "cxx" => Some(Self::C),
                "sh" | "bash" => Some(Self::Shell),
                "ps1" | "psm1" | "pwsh" => Some(Self::PowerShell),
                "bat" | "cmd" => Some(Self::Batch),
                _ => None,
            })
    }
}
