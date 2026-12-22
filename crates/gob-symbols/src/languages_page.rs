//! The generated languages page `docs/reference/languages.md`: every adapter extension with its
//! fidelity and capability-matrix cells (docs/design/shared/code-model.md section 3, docs/design/shared/code-model.md section 13.5).

// frob:ticket 01M47QKW1R6KY7K1H6N4M1BX5H

use std::fmt::Write as _;

use gob_caps::{Lang, gap_ticket};

use crate::registry::fidelity_report;

// frob:ticket 01M9GMH3YGY83QZM9W7QB2P78J
/// What frob can do per language beyond reading it: test selection (`frob test run --base`), evidence providers and coverage.
const SUPPORT_MATRIX: &str = "
## Support matrix

What `frob test run`, ticket evidence and `--coverage` do per language. `Selection` means `frob test run --base <ref>` maps a change to the tests it reaches.

| Language | Test selection | Evidence provider | Coverage |
|---|---|---|---|
| Rust | yes | `nextest` | `cargo-llvm-cov` |
| Python | yes | `pytest` | `coverage` through `pytest-cov` |
| TypeScript, JavaScript | yes | `vitest`, `jest` | `node` with the runner's own coverage |
| C# | yes | `dotnet`, `unity` | `dotnet` with `coverlet.collector` (no Unity editor coverage) |
| Go, Java, C, C++ | no | `command` only, with the test tool listed in `[evidence] allowed_tools` | none (`command` refuses `--coverage`) |

A language marked `no` is still parsed at its fidelity below and checked by the rules its cells allow; `frob test run --base` reports that it cannot select tests for it instead of running any.
";

// frob:ticket 01M9GMH3YGY83QZM9W7QB2P78J
/// Renders the languages page body (no generated marker; `cargo dev gen languages` adds it): an extension table, the support matrix, then one capability table per adapter.
pub fn languages_page() -> String {
    let report = fidelity_report();
    let mut out = String::from(
        "# Languages\n\nCells: `Implemented` (with its precision), `NotApplicable` (the language has no such concept) or `Gap` (not provided yet; the answer is Unknown; `Gap (~ID)` names the ticket that fills it).\n",
    );
    out.push_str("\n## Extensions\n\n| Extension | Language | Fidelity |\n|---|---|---|\n");
    let mut by_ext: Vec<(&str, &str, String)> = report
        .iter()
        .flat_map(|r| {
            r.extensions
                .iter()
                .map(move |e| (*e, r.language, r.fidelity.to_string()))
        })
        .collect();
    by_ext.sort();
    for (ext, lang, fid) in &by_ext {
        writeln!(out, "| `.{ext}` | {lang} | {fid} |").ok();
    }
    out.push_str(SUPPORT_MATRIX);
    for r in &report {
        write!(out, "\n## {}\n\nFidelity {}", r.language, r.fidelity).ok();
        if !r.extensions.is_empty() {
            let exts: Vec<String> = r.extensions.iter().map(|e| format!("`.{e}`")).collect();
            write!(out, "; extensions {}", exts.join(", ")).ok();
        }
        out.push_str(".\n\n| Capability | Cell | Precision |\n|---|---|---|\n");
        for (c, p) in &r.capabilities {
            let ticket = Lang::from_tag(r.language).and_then(|l| gap_ticket(l, *c));
            writeln!(
                out,
                "| {} | {} | {} |",
                c.name(),
                p.cell_with_ticket(ticket),
                p.label()
            )
            .ok();
        }
    }
    tracing::debug!(
        adapters = report.len(),
        extensions = by_ext.len(),
        "languages page rendered"
    );
    out
}
