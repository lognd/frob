//! Error sets of the ledger, declared with `error_set` (decision D22 trial).
//!
//! Small sets group related failures; [`LedgerError`] is their union, and
//! `?` converts a subset into the union for free. Every variant renders its
//! stable `E-*` code first, and [`LedgerError::to_refusal`] maps the
//! caller-fixable ones onto [`Refusal`]s for the CLI.

use error_set::error_set;
use gob_diagnostics::{Refusal, RefusalClass, RemedyCommand};
use gob_git::GitError;

/// A ticket that matched an ambiguous handle, listed in the refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// Full ULID.
    pub id: String,
    /// Title at the time of lookup.
    pub title: String,
}

error_set! {
    /// A ticket document or event file could not be parsed or rendered.
    FormatError := {
        /// TOML or fence syntax is wrong, or a field fails validation.
        #[display("E-TICKET-FORMAT: {path}: {message}")]
        Malformed {
            /// Repo-relative path (or a label such as `<events>`).
            path: String,
            /// What is wrong.
            message: String,
        },
    }

    /// The events of one ticket cannot be folded into a state.
    FoldError := {
        /// No create event, two create events, a bad field value, and so on.
        #[display("E-TICKET-FOLD: ticket {ticket}: {message}")]
        Fold {
            /// Full ULID of the ticket.
            ticket: String,
            /// What is wrong.
            message: String,
        },
    }

    /// The caller asked for something the model forbids.
    InputError := {
        /// A flag or value is invalid (exit 2).
        #[display("E-TICKET-INPUT: {message}")]
        Invalid {
            /// What is wrong.
            message: String,
        },
        /// The text matches a local private-term rule (exit 2); carries the rule label and pattern hash, never the term.
        #[display("E-REDACT-PRIVATE: text matches the private-term rule `{label}` (pattern hash {hash}); nothing was written")]
        Redacted {
            /// The rule's replace label.
            label: String,
            /// Short hash of the rule's pattern.
            hash: String,
        },
        /// A link breaks a topology rule (self link, cycle, second origin, ...).
        #[display("{code}: {message}")]
        LinkRejected {
            /// Stable code, for example `E-LINK-CYCLE`.
            code: &'static str,
            /// What is wrong.
            message: String,
        },
        /// The ticket is already terminal and the request would change it.
        #[display("E-TICKET-TERMINAL: {message}")]
        Terminal {
            /// What is wrong.
            message: String,
        },
        /// A close guard refused.
        #[display("{code}: {message} (remedy: {})", remedy.as_deref().unwrap_or("none"))]
        GuardRefused {
            /// Stable code, for example `E-CLOSE-OUTCOME`.
            code: String,
            /// What is wrong.
            message: String,
            /// The exact command that fixes it.
            remedy: Option<String>,
        },
    }

    /// A ticket reference did not resolve to exactly one ticket.
    LookupError := {
        /// No ticket matches the id, handle or alias.
        #[display("E-TICKET-NOT-FOUND: no ticket matches `{input}`")]
        NotFound {
            /// What the caller typed.
            input: String,
        },
        /// More than one ticket matches the handle or alias.
        #[display("E-TICKET-AMBIGUOUS: `{input}` matches {} tickets", candidates.len())]
        Ambiguous {
            /// What the caller typed.
            input: String,
            /// Every match.
            candidates: Vec<Candidate>,
        },
    }

    /// Git, SQLite or the filesystem failed.
    StoreError := {
        /// A git read or the ledger commit failed.
        #[display("{0}")]
        Git(GitError),
        /// A repository path was refused.
        #[display("{0}")]
        Path(gob_git::PathError),
        /// The SQLite index failed.
        #[display("E-LEDGER-INDEX: {0}")]
        Sql(rusqlite::Error),
        /// A filesystem operation failed.
        #[display("E-LEDGER-IO: {0}")]
        Io(std::io::Error),
        /// The ledger ref does not exist in a repository that has commits.
        #[display("E-LEDGER-REF-MISSING: ledger ref `{ref_name}` does not exist")]
        RefMissing {
            /// The configured ref.
            ref_name: String,
        },
        /// Branch mode needs a checked-out branch.
        #[display("E-LEDGER-DETACHED: ref_mode is `branch` but HEAD is detached")]
        Detached,
    }

    /// Everything the ledger can fail with.
    LedgerError := FormatError || FoldError || InputError || LookupError || StoreError
}

impl LedgerError {
    /// The CLI refusal for a caller-fixable error, or `None` for a bug or an environment fault.
    // frob:ticket 01MA5ZTM234TCAC1N8BX56M9XB
    // frob:ticket 01M9TRY860TJQJKAC5XCFM7989
    pub fn to_refusal(&self) -> Option<Refusal> {
        use RefusalClass::{GuardNeedsAction, GuardRetryByWaiting, UsageError};
        let r = match self {
            Self::Invalid { message } => Refusal::new("E-TICKET-INPUT", UsageError, message),
            Self::Redacted { label, hash } => Refusal::new(
                "E-REDACT-PRIVATE",
                UsageError,
                format!("text matches the private-term rule `{label}` (pattern hash {hash}); nothing was written"),
            )
            .with_remedy("reword the text without the private term (rules live only in local privacy.toml files)"),
            Self::LinkRejected { code, message } => Refusal::new(*code, GuardNeedsAction, message),
            Self::Terminal { message } => {
                Refusal::new("E-TICKET-TERMINAL", GuardNeedsAction, message)
                    .with_command(
                        RemedyCommand::new("frob", "ticket reopen")
                            .arg("<ticket>")
                            .flag("reason", "<why>"),
                    )
            }
            Self::GuardRefused {
                code,
                message,
                remedy,
            } => {
                let r = Refusal::new(code, GuardNeedsAction, message);
                match remedy {
                    Some(c) => r.with_remedy(c),
                    None => r,
                }
            }
            Self::NotFound { input } => Refusal::new(
                "E-TICKET-NOT-FOUND",
                GuardNeedsAction,
                format!("no ticket matches `{input}`"),
            )
            .with_command(RemedyCommand::new("frob", "ticket list")),
            Self::Ambiguous { input, candidates } => {
                let listed = candidates
                    .iter()
                    .map(|c| format!("{} {}", c.id, c.title))
                    .collect::<Vec<_>>()
                    .join("; ");
                Refusal::new(
                    "E-TICKET-AMBIGUOUS",
                    GuardNeedsAction,
                    format!("`{input}` matches {} tickets: {listed}", candidates.len()),
                )
                .with_command(RemedyCommand::new("frob", "ticket show").arg(
                    candidates.first().map_or("<full-ulid>", |c| c.id.as_str()),
                ))
            }
            Self::RefMissing { ref_name } => Refusal::new(
                "E-LEDGER-REF-MISSING",
                GuardNeedsAction,
                format!("ledger ref `{ref_name}` does not exist"),
            )
            .with_remedy(
                "set [tickets] ref in frob.toml to an existing branch, create the branch, or for ref_mode = \"orphan\" (the default) run `frob ticket branch init`; if this repository keeps its tickets/ directory on the code branch, add ref_mode = \"trunk\" under [tickets] in frob.toml; only if you cloned a repository whose ticket branch already exists on origin, run `git checkout <branch>` once and then switch back to your own branch, so you have a local copy of it (`git branch -a` lists the remote ones)",
            ),
            Self::Detached => Refusal::new(
                "E-LEDGER-DETACHED",
                GuardNeedsAction,
                "ref_mode is `branch` but HEAD is detached",
            )
            .with_remedy("git switch <branch>"),
            Self::Git(g) => match g {
                GitError::CasExhausted { .. } => {
                    Refusal::new("E-LEDGER-CAS", GuardRetryByWaiting, g.to_string())
                }
                GitError::LocalEdits { path } => {
                    Refusal::new(g.code(), GuardNeedsAction, g.to_string()).with_remedy(format!(
                        "git diff -- {path}, then commit it or `git restore --source=HEAD --staged --worktree -- {path}`, and retry"
                    ))
                }
                GitError::NoIdentity => Self::identity_refusal(),
                _ => return None,
            },
            Self::Malformed { .. } | Self::Fold { .. } | Self::Sql(_) | Self::Io(_) | Self::Path(_) => return None,
        };
        Some(r)
    }

    /// The refusal for a git write with no author: the exact `git config` commands that fix it.
    // frob:ticket 01M963JBEE5DG72PB4B6SF4XPN
    pub fn identity_refusal() -> Refusal {
        Refusal::new(
            GitError::NoIdentity.code(),
            RefusalClass::GuardNeedsAction,
            GitError::NoIdentity.to_string(),
        )
        .with_remedy(
            "run: git config user.name \"Your Name\"  and  git config user.email \"you@example.com\"  (add --global to set them for every repository), then rerun",
        )
    }

    /// Shorthand for [`LedgerError::Invalid`].
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid {
            message: message.into(),
        }
    }

    /// Shorthand for [`LedgerError::Malformed`].
    pub fn malformed(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Malformed {
            path: path.into(),
            message: message.into(),
        }
    }

    /// Shorthand for [`LedgerError::Fold`].
    pub fn fold(ticket: impl std::fmt::Display, message: impl Into<String>) -> Self {
        Self::Fold {
            ticket: ticket.to_string(),
            message: message.into(),
        }
    }
}

/// Result alias used across the crate.
pub type Result<T, E = LedgerError> = std::result::Result<T, E>;

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-ledger/src/error.rs::LedgerError.identity_refusal
    // frob:ticket 01M963JBEE5DG72PB4B6SF4XPN
    #[test]
    fn identity_refusal_names_the_config_commands() {
        let r = LedgerError::Git(GitError::NoIdentity)
            .to_refusal()
            .expect("refusal");
        assert_eq!(r.code, "E-GIT-IDENTITY");
        let remedy = r.remedy.expect("remedy");
        assert!(remedy.contains("user.name") && remedy.contains("user.email"));
    }

    // frob:tests LedgerError.to_refusal
    /// Given a not-found and a terminal error, when refused, then each carries a structured command.
    #[test]
    fn remedies_are_structured_commands() {
        let nf = LedgerError::NotFound {
            input: "~X".to_owned(),
        }
        .to_refusal()
        .expect("refusal");
        assert_eq!(nf.next_command.expect("command").verb_path(), "ticket list");
    }

    #[test]
    fn remedies_are_structured_commands_part_2() {
        let t = LedgerError::Terminal {
            message: "done".to_owned(),
        }
        .to_refusal()
        .expect("refusal");
        let c = t.next_command.expect("command");
        assert_eq!(c.verb_path(), "ticket reopen");
        assert_eq!(
            t.remedy.as_deref(),
            Some("frob ticket reopen <ticket> --reason <why>")
        );
    }
}
