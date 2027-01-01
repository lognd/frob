//! The rule pages every product's `explain` answers: the `ADOPT` gaps and `LADDER001`, which
//! `grimble next` and `crunk next` print as well as `frob next` (docs/design/shared/adoption.md,
//! docs/design/shared/discoverability.md slice DS9).
//!
//! The pages are frob's generated `docs/reference/rules/<ID>.md`, mirrored under this crate's
//! `embedded/` by `cargo dev gen embedded`, so grimble and crunk read the same text frob does.
// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7

use gob_cli::Page;

/// The shared adoption rule pages, embedded at build time.
pub static SHARED_PAGES: &[Page] = gob_cli::rule_pages![
    "ADOPT000",
    "ADOPT001",
    "ADOPT002",
    "ADOPT003",
    "ADOPT004",
    "ADOPT005",
    "ADOPT006",
    "ADOPT007",
    "ADOPT008",
    "ADOPT009",
    "ADOPT010",
    "LADDER001",
];

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-product/src/shared_pages.rs::SHARED_PAGES
    #[test]
    fn the_table_holds_every_adopt_and_ladder_page() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference/rules");
        let mut on_disk: Vec<String> = gob_fs::dir_entries(&dir)
            .expect("rules dir")
            .into_iter()
            .filter_map(|e| {
                let name = e.file_name();
                gob_path::exact_text(&name)?
                    .strip_suffix(".md")
                    .map(str::to_owned)
            })
            .filter(|id| id.starts_with("ADOPT") || id.starts_with("LADDER"))
            .collect();
        on_disk.sort();
        let mut embedded: Vec<&str> = SHARED_PAGES.iter().map(|(id, _)| *id).collect();
        embedded.sort_unstable();
        assert_eq!(on_disk, embedded, "list the new page in shared_pages.rs");
    }
}
