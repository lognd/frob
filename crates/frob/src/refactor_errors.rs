//! The `E-REFACTOR-*`, `E-MOVE-*`, `E-RENAME-*` and `E-REKEY-*` codes of `frob refactor`, registered so `frob explain <CODE>` prints
//! what each means and the command to run next (docs/design/shared/discoverability.md section 6).

// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW
// frob:ticket 01MAKA8ZH3PHQ28AT7H05E6Z64

use gob_cli::ErrorDoc;

/// One `frob` error doc whose next step is `frob refactor move`.
const fn doc(code: &'static str, summary: &'static str) -> ErrorDoc {
    ErrorDoc {
        code,
        product: Some("frob"),
        summary,
        next: "refactor move",
        topic: "refactor",
    }
}

/// One `frob` error doc whose next step is `frob refactor rename`.
const fn rename_doc(code: &'static str, summary: &'static str) -> ErrorDoc {
    ErrorDoc {
        code,
        product: Some("frob"),
        summary,
        next: "refactor rename",
        topic: "refactor",
    }
}

const NOT_LEASED: ErrorDoc = ErrorDoc {
    code: "E-REFACTOR-NOT-LEASED",
    product: Some("frob"),
    summary: "`--apply` writes files, so the worktree must hold a live lease whose scope covers every moved or renamed path (none leased here, or a path outside the lease); `frob work <ticket> --here` leases a ticket for this checkout, `frob lease widen` widens the scope. The plan without `--apply` needs no lease.",
    next: "work <ticket> --here",
    topic: "refactor",
};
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
    topic: "refactor",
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

const RENAME_MISSING: ErrorDoc = rename_doc(
    "E-RENAME-MISSING",
    "The symbol to rename does not resolve (or, with --source-done, the old name is gone but the new one is missing); spell it as path::name, check with `frob refactor list PATH`, then run `frob refactor rename path::name NEW`.",
);
const RENAME_EXISTS: ErrorDoc = rename_doc(
    "E-RENAME-EXISTS",
    "A symbol already has the new name in that scope, so nothing was planned; pick a free name and run `frob refactor rename path::name NEW` again.",
);
const RENAME_NAME: ErrorDoc = rename_doc(
    "E-RENAME-NAME",
    "NEW must be a bare identifier (letters, digits and underscores, not starting with a digit, no path or dot) different from the current name; run `frob refactor rename path::name NEW`.",
);
const RENAME_SOURCE: ErrorDoc = rename_doc(
    "E-RENAME-SOURCE",
    "--source-done says the code is already renamed, but the old symbol still resolves or the new one does not; rename it in your editor first, or drop --source-done, then run `frob refactor rename path::name NEW`.",
);
const RENAME_AMBIGUOUS: ErrorDoc = rename_doc(
    "E-RENAME-AMBIGUOUS",
    "The symbol spelling matches several symbols and frob will not guess; spell the full symref of the one to rename and run `frob refactor rename path::name NEW`.",
);

gob_cli::error_docs!(
    NOT_LEASED,
    TARGET,
    PLAN_STALE,
    HISTORY,
    MOVE_MISSING,
    MOVE_EXISTS,
    REKEY_DIGEST,
    REKEY_FAILED,
    RENAME_MISSING,
    RENAME_EXISTS,
    RENAME_NAME,
    RENAME_SOURCE,
    RENAME_AMBIGUOUS
);
