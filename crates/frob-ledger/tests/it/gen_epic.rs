//! The front door and epic pages group tickets and GEN001 catches a missing one (`documentation.md` 3.1, 3.3).
// frob:ticket 01M3ZX860YGPCJE6ETPJADMNFE

use std::collections::BTreeMap;

use frob_ledger::doc;
use frob_ledger::r#gen::{GENERATORS, epic, readme};
use frob_ledger::id::TicketId;
use frob_ledger::model::{Category, Class, Frontmatter, Priority, Stamp, Ticket, TicketType};
use frob_ledger::reindex::{GenInput, ReindexOptions, Tree, reindex};

fn put(tree: &mut Tree, title: &str, ty: TicketType, parent: Option<TicketId>) -> TicketId {
    let id = TicketId::mint();
    let front = Frontmatter {
        id,
        title: title.into(),
        ty,
        flavour: None,
        category: Category::Todo,
        outcome: None,
        priority: Priority::Medium,
        class: Class::Standard,
        due: None,
        points: None,
        claim_idle_days: None,
        parent,
        reporter: "t".into(),
        assignee: None,
        created: Stamp::from_unix(1_790_000_000),
        updated: Stamp::from_unix(1_790_000_000),
        persona: None,
        capability: None,
        outcome_text: None,
        idempotency_key: None,
        aliases: vec![],
        implements: vec![],
        labels: vec![],
        scope: vec![],
        links: vec![],
        acceptance: vec![],
    };
    let text = doc::render(&Ticket {
        front,
        body: "b".into(),
    })
    .expect("render");
    tree.insert(format!("raw/{id}.md"), text.into_bytes());
    id
}

fn reindexed() -> Tree {
    let mut tree = Tree::new();
    let top = put(&mut tree, "Parser rewrite", TicketType::Epic, None);
    let sub = put(&mut tree, "Lexer", TicketType::Epic, Some(top));
    put(&mut tree, "Token spans", TicketType::Task, Some(sub));
    put(&mut tree, "Loose end", TicketType::Task, None);
    let opts = ReindexOptions {
        version: "9.9.9",
        handle_min_len: 26,
        generators: GENERATORS,
        tour: &frob_ledger::r#gen::tour::NO_TOUR,
    };
    reindex(&tree, &opts).expect("reindex").tree
}

fn text(tree: &Tree, path: &str) -> String {
    String::from_utf8(
        tree.get(path)
            .unwrap_or_else(|| panic!("no {path}"))
            .clone(),
    )
    .expect("utf8")
}

// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
#[test]
fn readme_is_a_dashboard_with_collapsed_open_lists_and_the_epic_page_groups_the_sub_epic() {
    let tree = reindexed();
    let front = text(&tree, "README.md");
    let order = [
        "## Summary",
        "## Epics",
        "## Open tickets by epic",
        "## Unfiled",
        "## Completed",
        "## Browse",
    ];
    let at: Vec<usize> = order
        .iter()
        .map(|h| front.find(h).unwrap_or_else(|| panic!("{h}: {front}")))
        .collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{front}");
    assert!(
        front.contains("[Parser rewrite](parser-rewrite/README.md)"),
        "{front}"
    );
    assert!(
        front.contains("<details>\n<summary><b>Parser rewrite</b>"),
        "{front}"
    );
    assert!(
        front.contains("</summary>\n\n| Ticket |"),
        "blank line after summary: {front}"
    );
    assert!(front.contains("**1 open ticket has no epic.**"), "{front}");
    assert!(front.contains("frob ticket doctor"), "{front}");
    assert!(front.contains("n/a"), "no velocity data: {front}");
    let page = text(&tree, "parser-rewrite/README.md");
    let sub = page.find("## Lexer (").expect("sub-epic group");
    assert!(
        page[sub..].contains("[parser-rewrite/token-spans.md](token-spans.md)"),
        "{page}"
    );
    assert!(page.contains("### todo (1)"), "{page}");
}

// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
#[test]
fn closed_unfiled_tickets_are_counts_only_and_open_ones_have_their_own_page() {
    let tree = reindexed();
    let unfiled = text(&tree, "indexes/unfiled.md");
    assert!(unfiled.contains("## todo (1)"), "{unfiled}");
    assert!(
        unfiled.contains("](../_unfiled/loose-end.md) |"),
        "{unfiled}"
    );
    assert!(text(&tree, "indexes/README.md").contains("[unfiled](unfiled.md)"));
}

// frob:tests crates/frob-ledger/src/gen/epic.rs::CoverageDrift.rule
#[test]
fn a_ticket_missing_from_every_epic_page_is_reported_as_gen001() {
    let tree = reindexed();
    let paths: BTreeMap<TicketId, String> = tree
        .keys()
        .filter_map(|p| {
            let t = doc::parse(p, std::str::from_utf8(&tree[p]).ok()?).ok()?;
            Some((t.front.id, p.clone()))
        })
        .collect();
    let input = GenInput {
        tree: &tree,
        version: "9.9.9",
        handle_min_len: 26,
        as_of: None,
        paths: &paths,
        tour: &frob_ledger::r#gen::tour::NO_TOUR,
        rows: frob_ledger::reindex::RowCache::default(),
    };
    let mut pages = epic::render(&input);
    pages.extend(readme::render(&input));
    assert!(epic::check(&input, &pages).is_empty());
    for (p, b) in &mut pages {
        if p == "parser-rewrite/README.md" {
            let all = String::from_utf8_lossy(b);
            let kept: Vec<&str> = all
                .lines()
                .filter(|l| !l.contains("](token-spans.md)"))
                .collect();
            *b = kept.join("\n").into_bytes();
        }
    }
    let drift = epic::check(&input, &pages);
    assert_eq!(drift.len(), 1, "{drift:?}");
    assert_eq!(drift[0].rule(), "GEN001");
    assert!(
        drift[0].to_string().contains("token-spans.md"),
        "{}",
        drift[0]
    );
}
