//! The `E-REFACTOR-*`, `E-MOVE-*`, `E-RENAME-*` and `E-REKEY-*` codes of `frob refactor`, registered so `frob explain <CODE>` prints
//! what each means and the command to run next (docs/design/shared/discoverability.md section 6).

// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW
// frob:ticket 01MAKA8ZH3PHQ28AT7H05E6Z64
// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN
// frob:ticket 01MAKA8XFT1P2AZ8DTBFRZVS3D
// frob:ticket 01MAKA8Z01HSP32JCKCXQ7T7YH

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
    summary: "`frob refactor list --cochange` or `--hotspots` could not read git history (not a repository, or no commits); run it inside a git repository, or pass a TARGET to list pins instead.",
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

const RENAME_SOURCE_UNSUPPORTED: ErrorDoc = rename_doc(
    "E-RENAME-SOURCE-UNSUPPORTED",
    "--source renames only a Rust function or method that is not part of a trait or trait impl, and only when its definition is found exactly once; anything else is renamed in your editor. Then run `frob refactor rename path::name NEW --apply --source-done` to carry the pins.",
);

const RENAME_QUALIFIED: ErrorDoc = rename_doc(
    "E-RENAME-QUALIFIED",
    "A symref with `[` names a member of a trait impl (`path::Type[Trait].method`) and renames by its pins only when the new spelling is certain; an impl block, a `[dupN]` copy, a member that is not a function or method, and a new name that collides with a sibling of the same type are refused because renaming would respell other symbols. Rename it in your editor, then run `frob refactor rename path::Type[Trait].method NEW --apply --source-done`.",
);

const MOVE_SYMBOL_QUALIFIED: ErrorDoc = doc(
    "E-MOVE-SYMBOL-QUALIFIED",
    "A bracketed symref moves only as a whole impl block (`path::Type[Trait]` or `path::Type[impl]`, which carries every member), and only when no other impl block of the file has the same spelling, no member is itself qualified or a `[dupN]` copy, and the destination file defines no member of that type; a single member of a trait impl, a `[dupN]` copy and an impl block with a twin are refused because moving them would respell other symbols. Move the whole impl block, or move in your editor and run `frob refactor move path::Type[Trait] TO_FILE --apply --source-done`.",
);
const MOVE_SYMBOL_TARGET: ErrorDoc = doc(
    "E-MOVE-SYMBOL-TARGET",
    "A symbol move needs plain `path::name` or `path::Type.method` symbols (one or several, never the same symbol twice or a symbol with one of its own members) and a different destination file (not a directory, a symbol or the source file); an impl block (`path::Type[Trait]`) is the one bracketed form that moves (`E-MOVE-SYMBOL-QUALIFIED`). Run `frob refactor move path::name [path::name...] TO_FILE`.",
);
const MOVE_SYMBOL_MEMBER: ErrorDoc = doc(
    "E-MOVE-SYMBOL-MEMBER",
    "Only a method of an inherent impl (`path::Type.method`, with no generics or trait in its symref) moves by itself; a trait or trait-impl member, an enum variant, a field and a member of a module cannot be told apart from its owner with certainty. Move the owning type instead, or run `frob refactor move path::Type.method TO_FILE` for an inherent method.",
);
const MOVE_SYMBOL_MISSING: ErrorDoc = doc(
    "E-MOVE-SYMBOL-MISSING",
    "The symbol to move does not resolve; spell it as path::name, check with `frob refactor list PATH`, then run `frob refactor move path::name TO_FILE`.",
);
const MOVE_SYMBOL_EXISTS: ErrorDoc = doc(
    "E-MOVE-SYMBOL-EXISTS",
    "The destination file already defines a symbol with that name, so nothing was planned; rename one of them with `frob refactor rename`, then run `frob refactor move path::name TO_FILE` again.",
);
const MOVE_SYMBOL_SOURCE: ErrorDoc = doc(
    "E-MOVE-SYMBOL-SOURCE",
    "--source-done says the code is already moved, but the old symbol still resolves or the new one does not; move it in your editor first, or drop --source-done, then run `frob refactor move path::name TO_FILE`.",
);
const MOVE_SYMBOL_AMBIGUOUS: ErrorDoc = doc(
    "E-MOVE-SYMBOL-AMBIGUOUS",
    "The symbol spelling matches several symbols and frob will not guess; spell the full symref of the one to move and run `frob refactor move path::name TO_FILE`.",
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
    RENAME_AMBIGUOUS,
    RENAME_SOURCE_UNSUPPORTED,
    RENAME_QUALIFIED,
    MOVE_SYMBOL_TARGET,
    MOVE_SYMBOL_MEMBER,
    MOVE_SYMBOL_MISSING,
    MOVE_SYMBOL_EXISTS,
    MOVE_SYMBOL_SOURCE,
    MOVE_SYMBOL_AMBIGUOUS,
    MOVE_SYMBOL_QUALIFIED
);
