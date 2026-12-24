//! The `E-REFACTOR-*`, `E-MOVE-*` and `E-REKEY-*` codes of `frob refactor`, registered so `frob explain <CODE>` prints
//! what each means and the command to run next (docs/design/shared/discoverability.md section 6).

// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW

use gob_cli::ErrorDoc;

/// One `frob` error doc whose next step is `frob refactor move`.
const fn doc(code: &'static str, summary: &'static str) -> ErrorDoc {
    ErrorDoc {
        code,
        product: Some("frob"),
        summary,
        next: "refactor move",
        topic: "menu",
    }
}

const TARGET: ErrorDoc = doc(
    "E-REFACTOR-TARGET",
    "A refactor argument is empty or not a repo-relative path; pass paths inside the repository (`frob refactor move OLD NEW`).",
);
const PLAN_STALE: ErrorDoc = doc(
    "E-REFACTOR-PLAN-STALE",
    "A file the plan was built from changed since it was printed, so nothing was written; run `frob refactor move OLD NEW` again and pass its new `--plan-digest`.",
);
const HISTORY: ErrorDoc = ErrorDoc {
    code: "E-REFACTOR-HISTORY",
    product: Some("frob"),
    summary: "`frob refactor list --cochange` could not read git history (not a repository, or no commits); run it inside a git repository, or pass a TARGET to list pins instead.",
    next: "refactor list",
    topic: "menu",
};
const MOVE_MISSING: ErrorDoc = doc(
    "E-MOVE-MISSING",
    "The path to move does not exist; check the spelling with `frob refactor list PATH`, then run `frob refactor move OLD NEW`.",
);
const MOVE_EXISTS: ErrorDoc = doc(
    "E-MOVE-EXISTS",
    "The destination already exists or lies inside the source; pick a free path and run `frob refactor move OLD NEW` again.",
);
const REKEY_DIGEST: ErrorDoc = doc(
    "E-REKEY-DIGEST",
    "Moving would change the digest of a lock row, grimble.lock row or approved file; the move was undone and no lock hash was rewritten. Use a plain `git mv`, then re-attest with `frob ack`.",
);
const REKEY_FAILED: ErrorDoc = doc(
    "E-REKEY-FAILED",
    "The lock, approval or baseline rekey could not be written; the move and the text edits were undone. Run `frob refactor move OLD NEW` again and read the cause.",
);

gob_cli::error_docs!(
    TARGET,
    PLAN_STALE,
    HISTORY,
    MOVE_MISSING,
    MOVE_EXISTS,
    REKEY_DIGEST,
    REKEY_FAILED
);
