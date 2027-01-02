//! HIST001 to HIST004: pairs of model nodes that change together in git history against what the model says.
//!
//! The decisions here are pure. The product reads the git window, maps paths to nodes through `owns`, and hands
//! over [`CochangeFacts`]; nothing in this module touches git or the file system. The measures follow
//! `docs/design/shared/smell-litmus-research.md` section 3.0: `s` transactions touching both nodes, `c(A to B) =
//! s / n_A` and lift `L = s * N / (n_A * n_B)`, all compared as integer ratios so no float decides a finding.

// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
// frob:ticket 01MB9EGAQZAWRN1Q6XMPRQCD2E
// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use gob_rules::UnresolvedReason;

use crate::{ArchReport, HIST_BUG, HIST_CLAIM, HIST_HIDDEN, HIST_SHOTGUN, Verdict};

/// A node needs this many transactions before any pair with it is judged (section 5.5: rarely seen nodes are noise).
pub const MIN_NODE_TRANSACTIONS: u64 = 20;

/// Transactions two nodes must share.
pub const MIN_SHARED: u64 = 10;

/// A node with at least this many partners passing the HIST001 measure test is shotgun surgery (HIST003).
pub const SHOTGUN_PARTNERS: usize = 4;

/// A node needs this many transactions before its fix share is judged (HIST004).
pub const BUG_MIN_TRANSACTIONS: u64 = 30;

/// Fewer than this percent of conventional subjects in the window makes HIST004 unresolved (`history-no-convention`).
pub const MIN_CONVENTIONAL_PERCENT: usize = 20;

/// The reason code of a window whose subjects do not follow Conventional Commits.
pub const NO_CONVENTION_REASON: &str = "history-no-convention";

/// One grouped transaction of the window: its key and the nodes it touched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistTx {
    /// The ticket id or commit id that groups the transaction.
    pub key: String,
    /// The model nodes whose `owns` globs cover a changed path.
    pub nodes: BTreeSet<String>,
    /// A commit of the transaction has a bug-fix subject (`fix` type, scope not ignored).
    pub fix: bool,
    /// A commit of the transaction has a Conventional Commits subject.
    pub conventional: bool,
}

/// The window of transactions, or why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum History {
    /// Newest-first transactions.
    Window(Vec<HistTx>),
    /// The history cannot be judged; the stable reason code (`history-shallow`).
    Unresolved(String),
}

/// A `never A depends on B` or `never A flows to B` claim between two nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimPair {
    /// The claim's full name.
    pub claim: String,
    /// The claim as written, for the message (`never grimble depends on frob`).
    pub stated: String,
    /// The node the claim is about.
    pub from: String,
    /// The node it keeps apart from `from`.
    pub to: String,
    /// The model file that holds the claim.
    pub file: String,
}

/// Everything HIST001 and HIST002 read.
#[derive(Debug, Clone)]
pub struct CochangeFacts {
    /// The history window.
    pub history: History,
    /// Model nodes that own files, each with the model file that declares it.
    pub nodes: BTreeMap<String, String>,
    /// Declared directed relations between nodes: flows, `depends on` and code edges (subject to object).
    pub edges: BTreeSet<(String, String)>,
    /// Ordered `(inner, outer)` pairs where every file the inner node owns the outer node owns too (a test node).
    pub contained: BTreeSet<(String, String)>,
    /// The negative claims between two nodes.
    pub claims: Vec<ClaimPair>,
    /// HIST004 is enabled (it is off by default: the project sets a `[rules.HIST004]` severity).
    pub bug_hotspot: bool,
}

/// The counts behind one pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Measure {
    /// Transactions touching both.
    s: u64,
    /// Transactions touching the first.
    na: u64,
    /// Transactions touching the second.
    nb: u64,
    /// Transactions in the window.
    total: u64,
}

impl Measure {
    /// `s >= MIN_SHARED`, both nodes seen enough, the larger confidence at least 0.30, and lift at least `num / den`.
    fn passes(self, (num, den): (u64, u64)) -> bool {
        self.na >= MIN_NODE_TRANSACTIONS
            && self.nb >= MIN_NODE_TRANSACTIONS
            && self.s >= MIN_SHARED
            && self.s * 10 >= 3 * self.na.min(self.nb)
            && self.s * self.total * den >= num * self.na * self.nb
    }

    /// The counts as the message prints them: shared of the smaller node's transactions, percent, and lift to one decimal.
    fn describe(self) -> String {
        let small = self.na.min(self.nb).max(1);
        let pct = self.s * 100 / small;
        let lift10 = self.s * self.total * 10 / (self.na * self.nb).max(1);
        format!(
            "{} of {} transactions of the smaller node ({pct} percent; {}.{} times chance)",
            self.s,
            small,
            lift10 / 10,
            lift10 % 10
        )
    }
}

/// Per-node and per-pair transaction counts of a window.
struct Counts<'a> {
    window: &'a [HistTx],
    node: BTreeMap<&'a str, u64>,
    pair: BTreeMap<(&'a str, &'a str), u64>,
}

impl<'a> Counts<'a> {
    /// Count every node once per transaction and every unordered pair once per transaction.
    fn of(window: &'a [HistTx]) -> Self {
        let mut node: BTreeMap<&str, u64> = BTreeMap::new();
        let mut pair: BTreeMap<(&str, &str), u64> = BTreeMap::new();
        for tx in window {
            let ns: Vec<&str> = tx.nodes.iter().map(String::as_str).collect();
            for (i, a) in ns.iter().enumerate() {
                *node.entry(a).or_default() += 1;
                for b in &ns[i + 1..] {
                    *pair.entry((a, b)).or_default() += 1;
                }
            }
        }
        Self { window, node, pair }
    }

    /// The measure of the unordered pair `(a, b)`.
    fn measure(&self, a: &str, b: &str) -> Measure {
        let key = if a <= b { (a, b) } else { (b, a) };
        Measure {
            s: self.pair.get(&key).copied().unwrap_or(0),
            na: self.node.get(a).copied().unwrap_or(0),
            nb: self.node.get(b).copied().unwrap_or(0),
            total: self.window.len() as u64,
        }
    }

    /// The keys of the newest `n` transactions that touched both nodes.
    fn recent(&self, a: &str, b: &str, n: usize) -> Vec<&'a str> {
        self.window
            .iter()
            .filter(|t| t.nodes.contains(a) && t.nodes.contains(b))
            .take(n)
            .map(|t| t.key.as_str())
            .collect()
    }
}

/// True when a directed path of declared relations leads from `from` to `to`.
fn reaches(edges: &BTreeSet<(String, String)>, from: &str, to: &str) -> bool {
    let mut seen: BTreeSet<&str> = BTreeSet::from([from]);
    let mut queue = VecDeque::from([from]);
    while let Some(n) = queue.pop_front() {
        for (_, next) in edges.iter().filter(|(a, _)| a == n) {
            if next == to {
                return true;
            }
            if seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    false
}

/// The unordered key of a pair of node names.
fn unordered<'a>(a: &'a str, b: &'a str) -> (&'a str, &'a str) {
    if a <= b { (a, b) } else { (b, a) }
}

/// True when one node of the pair is contained in the other.
fn is_contained(facts: &CochangeFacts, a: &str, b: &str) -> bool {
    facts.contained.contains(&(a.to_owned(), b.to_owned()))
        || facts.contained.contains(&(b.to_owned(), a.to_owned()))
}

/// The fetch-depth remedy text of the shallow Unresolved.
fn shallow_message(reason: &str) -> String {
    format!(
        "the git history cannot be judged ({reason}): this is a shallow clone with fewer transactions than the window; fetch full history (`fetch-depth: 0` in CI, or `git fetch --unshallow`) and history findings return"
    )
}

/// The Unresolved reason code of a fired history finding (the shallow clone has its own, `history-shallow`).
pub const COCHANGE_REASON: &str = "history-cochange";

/// A fired history finding: a non-required Unresolved, reported for a developer to read and never gating CI.
///
/// History is a fact about the past, so it may never fail the check (smell-litmus-research.md): the developer either
/// fixes the structure or accepts the pair with a reason.
// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
fn reported(rule: &'static str, file: &str, message: String, anchor: String) -> Verdict {
    Verdict::unresolved(
        rule,
        UnresolvedReason::Opaque(COCHANGE_REASON.to_owned()),
        (file, (0, 0)),
        message,
        anchor,
    )
}

/// The `HIST001` findings: pairs that change together with no declared path, claim or containment between them.
fn hidden(facts: &CochangeFacts, counts: &Counts<'_>) -> (Vec<Verdict>, usize) {
    let claimed: BTreeSet<(&str, &str)> = facts
        .claims
        .iter()
        .map(|c| unordered(&c.from, &c.to))
        .collect();
    let mut out = Vec::new();
    let mut seen = 0;
    for &(a, b) in counts.pair.keys() {
        if !facts.nodes.contains_key(a) || !facts.nodes.contains_key(b) {
            continue;
        }
        seen += 1;
        let m = counts.measure(a, b);
        if !m.passes((2, 1))
            || claimed.contains(&(a, b))
            || is_contained(facts, a, b)
            || reaches(&facts.edges, a, b)
            || reaches(&facts.edges, b, a)
        {
            continue;
        }
        let shared = counts.recent(a, b, 5).join(", ");
        out.push(reported(
            HIST_HIDDEN,
            &facts.nodes[a],
            format!(
                "`{a}` and `{b}` changed together in {} and the model declares no relation between them; last shared: {shared}. Reported, never gating: fix the structure, declare the relation or accept the pair with a reason",
                m.describe()
            ),
            format!("hist/{a}~{b}"),
        ));
    }
    (out, seen)
}

/// The `HIST002` findings: pairs under a negative claim that change together anyway.
fn against_claim(facts: &CochangeFacts, counts: &Counts<'_>) -> Vec<Verdict> {
    let mut out = Vec::new();
    for c in &facts.claims {
        let m = counts.measure(&c.from, &c.to);
        if !m.passes((3, 2)) || is_contained(facts, &c.from, &c.to) {
            continue;
        }
        let shared = counts.recent(&c.from, &c.to, 5).join(", ");
        out.push(reported(
            HIST_CLAIM,
            &c.file,
            format!(
                "the claim `{}` says `{}`, yet `{}` and `{}` changed together in {}. The code respects the claim; the changes do not. Look for knowledge both sides encode; last shared: {shared}. Reported, never gating: fix the structure or accept the pair with a reason",
                c.claim,
                c.stated,
                c.from,
                c.to,
                m.describe()
            ),
            format!("hist/{}", c.claim),
        ));
    }
    out
}

/// The `HIST003` findings: nodes whose changes co-change with `SHOTGUN_PARTNERS` or more partners.
///
/// A partner passes the HIST001 measure test (lift 2.0) whether or not a relation is declared: declared fan-out does not
/// excuse change fan-out. A pair where one node lies inside the other (a test node) is not a partner.
// frob:ticket 01MB9EGAQZAWRN1Q6XMPRQCD2E
fn shotgun(facts: &CochangeFacts, counts: &Counts<'_>) -> Vec<Verdict> {
    let mut partners: BTreeMap<&str, Vec<(&str, Measure)>> = BTreeMap::new();
    for &(a, b) in counts.pair.keys() {
        if !facts.nodes.contains_key(a) || !facts.nodes.contains_key(b) || is_contained(facts, a, b)
        {
            continue;
        }
        let m = counts.measure(a, b);
        if m.passes((2, 1)) {
            partners.entry(a).or_default().push((b, m));
            partners.entry(b).or_default().push((a, m));
        }
    }
    partners
        .into_iter()
        .filter(|(_, ps)| ps.len() >= SHOTGUN_PARTNERS)
        .map(|(node, ps)| {
            let listed: Vec<String> = ps
                .iter()
                .map(|(p, m)| format!("`{p}` ({})", m.describe()))
                .collect();
            reported(
                HIST_SHOTGUN,
                &facts.nodes[node],
                format!(
                    "`{node}` changed together with {} partners: {}. Every feature touching it drags these along. Reported, never gating: split what the partners need from it, or accept the node with a reason (a prelude or facade every feature touches by design)",
                    ps.len(),
                    listed.join("; ")
                ),
                format!("hist/shotgun/{node}"),
            )
        })
        .collect()
}

/// The transactions touching each node and how many of them are fixes.
// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
fn fix_counts(window: &[HistTx]) -> BTreeMap<&str, (u64, u64)> {
    let mut out: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
    for tx in window {
        for n in &tx.nodes {
            let e = out.entry(n).or_default();
            e.0 += 1;
            e.1 += u64::from(tx.fix);
        }
    }
    out
}

/// `fixes / n` as an exact fraction `(num, den)`, and the median of such fractions (the mean of the two middle ones).
fn median_share(shares: &[(u64, u64)]) -> (u128, u128) {
    let mut sorted: Vec<(u128, u128)> = shares
        .iter()
        .map(|&(f, n)| (u128::from(f), u128::from(n)))
        .collect();
    sorted.sort_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)));
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        sorted[mid]
    } else {
        let (a, b) = (sorted[mid - 1], sorted[mid]);
        (a.0 * b.1 + b.0 * a.1, 2 * a.1 * b.1)
    }
}

/// The `HIST004` findings: nodes with at least `BUG_MIN_TRANSACTIONS` transactions whose fix share is at least 1.5
/// times the median share of such nodes.
///
/// A window where fewer than `MIN_CONVENTIONAL_PERCENT` percent of transactions have a Conventional Commits subject
/// cannot be judged and is a non-required Unresolved (`history-no-convention`).
// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
fn bug_hotspots(facts: &CochangeFacts, window: &[HistTx], report: &mut ArchReport) {
    if let Some(file) = facts.nodes.values().next() {
        judge_window(file, facts, window, report);
    }
}

/// `bug_hotspots` once the model has a node to anchor a finding on.
// frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
fn judge_window(file: &str, facts: &CochangeFacts, window: &[HistTx], report: &mut ArchReport) {
    match convention_gate(file, window) {
        Some(unjudgeable) => report.findings.push(unjudgeable),
        None => judge_nodes(facts, window, report),
    }
}

/// The no-convention Unresolved when too few of `window`'s subjects are Conventional Commits, else `None`.
// frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
fn convention_gate(file: &str, window: &[HistTx]) -> Option<Verdict> {
    let conventional = window.iter().filter(|t| t.conventional).count();
    (conventional * 100 < MIN_CONVENTIONAL_PERCENT * window.len())
        .then(|| no_convention(file, conventional, window.len()))
}

/// Record the judged-node subject count and report the hotspots among them.
// frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
fn judge_nodes(facts: &CochangeFacts, window: &[HistTx], report: &mut ArchReport) {
    let judged = judged_nodes(facts, window);
    report.subjects.insert(HIST_BUG, judged.len());
    if judged.len() >= 2 {
        hotspot_findings(facts, judged, report);
    }
}

/// The non-required Unresolved for a window too few of whose subjects are Conventional Commits.
// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
fn no_convention(file: &str, conventional: usize, total: usize) -> Verdict {
    Verdict::unresolved(
        HIST_BUG,
        UnresolvedReason::Opaque(NO_CONVENTION_REASON.to_owned()),
        (file, (0, 0)),
        format!(
            "only {conventional} of {total} transactions have a Conventional Commits subject, so a fix share cannot be judged; use `type(scope): subject` subjects or leave HIST004 off"
        ),
        "hist/bug/convention".to_owned(),
    )
}

/// The `(node, transactions, fixes)` of every model node with at least `BUG_MIN_TRANSACTIONS` transactions.
// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
fn judged_nodes<'w>(facts: &CochangeFacts, window: &'w [HistTx]) -> Vec<(&'w str, u64, u64)> {
    fix_counts(window)
        .into_iter()
        .filter(|(n, (seen, _))| *seen >= BUG_MIN_TRANSACTIONS && facts.nodes.contains_key(*n))
        .map(|(n, (seen, fixes))| (n, seen, fixes))
        .collect()
}

/// One finding per judged node whose fix share is at least 1.5 times the median share.
// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
fn hotspot_findings(facts: &CochangeFacts, judged: Vec<(&str, u64, u64)>, report: &mut ArchReport) {
    let shares: Vec<(u64, u64)> = judged.iter().map(|&(_, n, f)| (f, n)).collect();
    let (mnum, mden) = median_share(&shares);
    for (node, n, fixes) in judged {
        // fixes / n >= 3/2 * mnum / mden, and a node with no fix is never a hotspot.
        if fixes > 0 && u128::from(fixes) * 2 * mden >= 3 * mnum * u128::from(n) {
            let pct = fixes * 100 / n;
            let median_pct = mnum * 100 / mden;
            report.findings.push(reported(
                HIST_BUG,
                &facts.nodes[node],
                format!(
                    "`{node}` has {fixes} bug-fix transactions of {n} ({pct} percent), at least 1.5 times the workspace median of {median_pct} percent. Reported, never gating: a node that keeps needing fixes is worth a look; accept it with a reason when the history is not about defects"
                ),
                format!("hist/bug/{node}"),
            ));
        }
    }
}

/// Run `HIST001` to `HIST004` over `facts`, recording subjects and what does not apply into `report`.
///
/// A shallow clone (or any history that cannot be judged) gives one non-required Unresolved per applicable rule.
// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
// frob:ticket 01MB9EGAQZAWRN1Q6XMPRQCD2E
// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
pub fn analyze_history(facts: &CochangeFacts, report: &mut ArchReport) {
    let pairs_apply = facts.nodes.len() >= 2;
    if !pairs_apply {
        for rule in [HIST_HIDDEN, HIST_SHOTGUN] {
            report.not_applicable.insert(
                rule,
                "the model declares fewer than two nodes that own files".to_owned(),
            );
        }
    }
    if !facts.bug_hotspot {
        report.not_applicable.insert(
            HIST_BUG,
            "off by default; enable it with `[rules.HIST004] severity = \"error\"` in grimble.toml"
                .to_owned(),
        );
    } else if !pairs_apply {
        report.not_applicable.insert(
            HIST_BUG,
            "the model declares fewer than two nodes that own files".to_owned(),
        );
    }
    if facts.claims.is_empty() {
        report.not_applicable.insert(
            HIST_CLAIM,
            "the model states no `never A depends on B` or `never A flows to B` claim between two nodes"
                .to_owned(),
        );
    }
    let window = match &facts.history {
        History::Window(w) => w,
        History::Unresolved(reason) => {
            let unresolved = |rule, file: &str| {
                Verdict::unresolved(
                    rule,
                    UnresolvedReason::Opaque(reason.clone()),
                    (file, (0, 0)),
                    shallow_message(reason),
                    "hist/history".to_owned(),
                )
            };
            if pairs_apply && let Some(file) = facts.nodes.values().next() {
                for rule in [HIST_HIDDEN, HIST_SHOTGUN] {
                    report.findings.push(unresolved(rule, file));
                }
            }
            if facts.bug_hotspot
                && pairs_apply
                && let Some(file) = facts.nodes.values().next()
            {
                report.findings.push(unresolved(HIST_BUG, file));
            }
            if let Some(c) = facts.claims.first() {
                report.findings.push(unresolved(HIST_CLAIM, &c.file));
            }
            return;
        }
    };
    let counts = Counts::of(window);
    let (found, seen) = hidden(facts, &counts);
    if pairs_apply {
        report.subjects.insert(HIST_HIDDEN, seen);
        report.findings.extend(found);
        report.subjects.insert(HIST_SHOTGUN, facts.nodes.len());
        report.findings.extend(shotgun(facts, &counts));
    }
    if facts.bug_hotspot && pairs_apply {
        bug_hotspots(facts, window, report);
    }
    if !facts.claims.is_empty() {
        report.subjects.insert(HIST_CLAIM, facts.claims.len());
        report.findings.extend(against_claim(facts, &counts));
    }
    tracing::debug!(
        window = window.len(),
        findings = report.findings.len(),
        "HIST001 to HIST004 evaluated"
    );
}

/// Record that no git history can be read here, so the history rules are not applicable.
// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
// frob:ticket 01MB9EGAQZAWRN1Q6XMPRQCD2E
// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
pub fn history_unavailable(why: &str, report: &mut ArchReport) {
    for rule in [HIST_HIDDEN, HIST_CLAIM, HIST_SHOTGUN, HIST_BUG] {
        report.not_applicable.insert(rule, why.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use gob_rules::Severity;

    use super::*;

    fn tx(i: usize, nodes: &[&str]) -> HistTx {
        HistTx {
            key: format!("T{i}"),
            nodes: nodes.iter().map(|n| (*n).to_owned()).collect(),
            fix: false,
            conventional: true,
        }
    }

    /// 12 shared transactions of `a` and `b`, 10 more of each alone, 200 of `z` alone: s 12, n 22 each, N 222.
    fn window() -> Vec<HistTx> {
        let mut w = Vec::new();
        for i in 0..12 {
            w.push(tx(i, &["a", "b"]));
        }
        for i in 12..22 {
            w.push(tx(i, &["a"]));
            w.push(tx(i + 100, &["b"]));
        }
        for i in 0..200 {
            w.push(tx(i + 200, &["z"]));
        }
        w
    }

    fn facts(history: History) -> CochangeFacts {
        CochangeFacts {
            history,
            nodes: ["a", "b", "z"]
                .iter()
                .map(|n| ((*n).to_owned(), "m.grmb".to_owned()))
                .collect(),
            edges: BTreeSet::new(),
            contained: BTreeSet::new(),
            claims: Vec::new(),
            bug_hotspot: false,
        }
    }

    fn run(f: &CochangeFacts) -> ArchReport {
        let mut r = ArchReport::default();
        analyze_history(f, &mut r);
        r
    }

    /// A fired history finding is a non-required Unresolved (never gating) with the cochange reason.
    // frob:tests crates/grimble-arch/src/cochange.rs::reported
    fn assert_reported(v: &Verdict) {
        assert_eq!(v.severity, Severity::Unresolved, "{v:?}");
        assert_eq!(
            v.reason,
            Some(UnresolvedReason::Opaque(COCHANGE_REASON.to_owned()))
        );
    }

    // frob:tests crates/grimble-arch/src/cochange.rs::analyze_history
    #[test]
    fn a_hidden_pair_reports_hist001_hist001_with_counts_and_recent_transactions() {
        let r = run(&facts(History::Window(window())));
        let hits: Vec<_> = r
            .findings
            .iter()
            .filter(|v| v.rule == HIST_HIDDEN)
            .collect();
        assert_eq!(hits.len(), 1, "{:?}", r.findings);
        assert_eq!(hits[0].anchor, "hist/a~b");
        assert!(hits[0].message.contains("12 of 22"), "{}", hits[0].message);
        assert!(hits[0].message.contains("T0, T1"), "{}", hits[0].message);
        assert_reported(hits[0]);
    }

    // frob:tests crates/grimble-arch/src/cochange.rs::hidden
    #[test]
    fn a_declared_path_in_either_direction_keeps_hist001_silent() {
        let mut f = facts(History::Window(window()));
        f.edges.insert(("b".into(), "z".into()));
        f.edges.insert(("z".into(), "a".into()));
        assert!(run(&f).findings.is_empty(), "transitive path is ripple");
    }

    // frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
    // frob:tests crates/grimble-arch/src/cochange.rs::history_unavailable
    #[test]
    fn unavailable_history_makes_all_three_history_rules_not_applicable() {
        let mut r = ArchReport::default();
        history_unavailable("no git here", &mut r);
        for rule in [HIST_HIDDEN, HIST_CLAIM, HIST_SHOTGUN, HIST_BUG] {
            assert_eq!(
                r.not_applicable.get(&rule).map(String::as_str),
                Some("no git here")
            );
        }
        assert!(r.findings.is_empty());
    }

    // frob:tests crates/grimble-arch/src/cochange.rs::is_contained
    #[test]
    fn a_contained_test_node_is_not_a_hidden_pair() {
        let mut f = facts(History::Window(window()));
        f.contained.insert(("b".into(), "a".into()));
        assert!(run(&f).findings.is_empty());
    }

    // frob:tests crates/grimble-arch/src/cochange.rs::against_claim
    #[test]
    fn a_claim_pair_reports_hist002_and_not_hist001() {
        let mut f = facts(History::Window(window()));
        f.claims.push(ClaimPair {
            claim: "a_apart_from_b".into(),
            stated: "never a depends on b".into(),
            from: "a".into(),
            to: "b".into(),
            file: "claims.grmb".into(),
        });
        let r = run(&f);
        assert_eq!(r.findings.len(), 1, "{:?}", r.findings);
        assert_eq!(r.findings[0].rule, HIST_CLAIM);
        assert_eq!(r.findings[0].file, "claims.grmb");
        assert_reported(&r.findings[0]);
    }

    // frob:tests crates/grimble-arch/src/cochange.rs::Measure.passes
    #[test]
    fn few_shared_or_low_lift_pairs_are_silent() {
        // 9 shared is under the support floor.
        let m = Measure {
            s: 9,
            na: 22,
            nb: 22,
            total: 222,
        };
        assert!(!m.passes((2, 1)));
        // Lift 1.2 (a hub pair): 30 shared of 50 and 50 in a window of 100 is 1.2 times chance.
        let hub = Measure {
            s: 30,
            na: 50,
            nb: 50,
            total: 100,
        };
        assert!(!hub.passes((2, 1)));
        assert!(hub.passes((1, 1)));
        // HIST002's looser lift 1.5 lets a 1.6 pair through that HIST001 refuses.
        let mid = Measure {
            s: 16,
            na: 50,
            nb: 50,
            total: 250,
        };
        assert!(mid.passes((3, 2)) && !mid.passes((2, 1)));
    }

    // frob:tests crates/grimble-arch/src/cochange.rs::analyze_history
    #[test]
    fn a_shallow_history_is_unresolved_with_the_remedy() {
        let mut f = facts(History::Unresolved("history-shallow".into()));
        f.claims.push(ClaimPair {
            claim: "c".into(),
            stated: "never a depends on b".into(),
            from: "a".into(),
            to: "b".into(),
            file: "m.grmb".into(),
        });
        let r = run(&f);
        assert_eq!(r.findings.len(), 3);
        for v in &r.findings {
            assert_eq!(v.severity, Severity::Unresolved);
            assert!(v.message.contains("fetch-depth: 0"), "{}", v.message);
        }
    }

    // frob:tests crates/grimble-arch/src/cochange.rs::analyze_history
    #[test]
    fn a_model_without_pairs_or_claims_makes_the_rules_not_applicable() {
        let mut f = facts(History::Window(Vec::new()));
        f.nodes.retain(|n, _| n == "a");
        let r = run(&f);
        assert!(r.not_applicable.contains_key(HIST_HIDDEN));
        assert!(r.not_applicable.contains_key(HIST_CLAIM));
    }

    // frob:tests crates/grimble-arch/src/cochange.rs::analyze_history
    #[test]
    fn one_model_fires_hidden_and_claim_pairs_and_spares_the_test_node() {
        let mut w = Vec::new();
        for (i, pair) in [["a", "b"], ["c", "d"], ["e", "f"]].iter().enumerate() {
            for k in 0..12 {
                w.push(tx(i * 1000 + k, pair));
            }
            for k in 12..22 {
                w.push(tx(i * 1000 + k, &[pair[0]]));
                w.push(tx(i * 1000 + k + 500, &[pair[1]]));
            }
        }
        for i in 0..200 {
            w.push(tx(9000 + i, &["z"]));
        }
        let mut f = facts(History::Window(w));
        f.nodes = ["a", "b", "c", "d", "e", "f"]
            .iter()
            .map(|n| ((*n).to_owned(), "m.grmb".to_owned()))
            .collect();
        f.contained.insert(("f".into(), "e".into()));
        f.claims.push(ClaimPair {
            claim: "c_apart_d".into(),
            stated: "never c depends on d".into(),
            from: "c".into(),
            to: "d".into(),
            file: "m.grmb".into(),
        });
        let r = run(&f);
        let anchors: Vec<_> = r.findings.iter().map(|v| v.anchor.as_str()).collect();
        assert_eq!(anchors, ["hist/a~b", "hist/c_apart_d"], "{:?}", r.findings);
    }

    /// A hub `h` with `k` partners of 12 shared transactions each, 10 more alone each, and 200 of `z` alone.
    fn hub_window(k: usize) -> Vec<HistTx> {
        let mut w = Vec::new();
        for p in 0..k {
            let name = format!("p{p}");
            for i in 0..12 {
                w.push(tx(p * 1000 + i, &["h", &name]));
            }
            for i in 12..22 {
                w.push(tx(p * 1000 + i, &[&name]));
            }
        }
        for i in 0..10 {
            w.push(tx(90_000 + i, &["h"]));
        }
        for i in 0..200 {
            w.push(tx(95_000 + i, &["z"]));
        }
        w
    }

    fn hub_facts(k: usize) -> CochangeFacts {
        let mut f = facts(History::Window(hub_window(k)));
        f.nodes = std::iter::once("h".to_owned())
            .chain((0..k).map(|p| format!("p{p}")))
            .chain(["z".to_owned()])
            .map(|n| (n, "m.grmb".to_owned()))
            .collect();
        f
    }

    // frob:tests crates/grimble-arch/src/cochange.rs::shotgun
    #[test]
    fn a_node_with_four_passing_partners_reports_hist003_listing_them() {
        let r = run(&hub_facts(4));
        let hits: Vec<_> = r
            .findings
            .iter()
            .filter(|v| v.rule == HIST_SHOTGUN)
            .collect();
        assert_eq!(hits.len(), 1, "{:?}", r.findings);
        assert_eq!(hits[0].anchor, "hist/shotgun/h");
        for p in ["p0", "p1", "p2", "p3"] {
            assert!(
                hits[0].message.contains(&format!("`{p}`")),
                "{}",
                hits[0].message
            );
        }
        assert!(
            hits[0].message.contains("4 partners"),
            "{}",
            hits[0].message
        );
        assert_reported(hits[0]);
    }

    // frob:tests crates/grimble-arch/src/cochange.rs::shotgun
    #[test]
    fn a_node_with_three_partners_is_silent_for_hist003() {
        let r = run(&hub_facts(3));
        assert!(
            r.findings.iter().all(|v| v.rule != HIST_SHOTGUN),
            "{:?}",
            r.findings
        );
    }

    // frob:tests crates/grimble-arch/src/cochange.rs::shotgun
    #[test]
    fn declared_flows_do_not_excuse_shotgun_surgery() {
        let mut f = hub_facts(4);
        for p in 0..4 {
            f.edges.insert(("h".into(), format!("p{p}")));
        }
        let r = run(&f);
        assert!(r.findings.iter().any(|v| v.rule == HIST_SHOTGUN));
    }

    // frob:tests crates/grimble-arch/src/cochange.rs::shotgun
    #[test]
    fn contained_partners_do_not_count() {
        let mut f = hub_facts(4);
        f.contained.insert(("p0".into(), "h".into()));
        let r = run(&f);
        assert!(r.findings.iter().all(|v| v.rule != HIST_SHOTGUN));
    }

    /// Nodes `n0` to `n3` each in 40 transactions alone; the first `fixes[i]` of node `i` are fixes.
    fn fix_window(fixes: &[usize], conventional: bool) -> Vec<HistTx> {
        let mut w = Vec::new();
        for (i, f) in fixes.iter().enumerate() {
            for k in 0..40 {
                let mut t = tx(i * 100 + k, &[&format!("n{i}")]);
                t.fix = k < *f;
                t.conventional = conventional;
                w.push(t);
            }
        }
        w
    }

    fn fix_facts(fixes: &[usize], conventional: bool) -> CochangeFacts {
        let mut f = facts(History::Window(fix_window(fixes, conventional)));
        f.nodes = (0..fixes.len())
            .map(|i| (format!("n{i}"), "m.grmb".to_owned()))
            .collect();
        f.bug_hotspot = true;
        f
    }

    // frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
    // frob:tests crates/grimble-arch/src/cochange.rs::bug_hotspots
    #[test]
    fn a_node_far_above_the_median_fix_share_reports_hist004() {
        // Shares 10, 12, 14 and 30 of 40: the median is 13, and 30 is over 1.5 times it.
        let r = run(&fix_facts(&[10, 12, 14, 30], true));
        let hits: Vec<_> = r.findings.iter().filter(|v| v.rule == HIST_BUG).collect();
        assert_eq!(hits.len(), 1, "{:?}", r.findings);
        assert_eq!(hits[0].anchor, "hist/bug/n3");
        assert!(
            hits[0].message.contains("30 bug-fix"),
            "{}",
            hits[0].message
        );
        assert_reported(hits[0]);
        assert_eq!(r.subjects.get(HIST_BUG), Some(&4));
    }

    // frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
    // frob:tests crates/grimble-arch/src/cochange.rs::bug_hotspots
    #[test]
    fn near_the_median_or_no_fix_at_all_is_silent() {
        assert!(run(&fix_facts(&[10, 12, 14, 16], true)).findings.is_empty());
        assert!(run(&fix_facts(&[0, 0, 0, 0], true)).findings.is_empty());
        // One judged node has no median to exceed.
        assert!(run(&fix_facts(&[30], true)).findings.is_empty());
    }

    // frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
    // frob:tests crates/grimble-arch/src/cochange.rs::analyze_history
    #[test]
    fn hist004_is_not_applicable_unless_enabled() {
        let mut f = fix_facts(&[10, 12, 14, 30], true);
        f.bug_hotspot = false;
        let r = run(&f);
        assert!(r.findings.is_empty());
        assert!(r.not_applicable.contains_key(HIST_BUG));
    }

    // frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
    // frob:tests crates/grimble-arch/src/cochange.rs::bug_hotspots
    #[test]
    fn subjects_without_a_convention_are_unresolved_not_clean() {
        let r = run(&fix_facts(&[10, 12, 14, 30], false));
        assert_eq!(r.findings.len(), 1, "{:?}", r.findings);
        assert_eq!(r.findings[0].severity, Severity::Unresolved);
        assert_eq!(
            r.findings[0].reason,
            Some(UnresolvedReason::Opaque(NO_CONVENTION_REASON.to_owned()))
        );
    }

    // frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
    // frob:tests crates/grimble-arch/src/cochange.rs::median_share
    #[test]
    fn the_median_of_an_even_count_is_the_mean_of_the_middle_two() {
        assert_eq!(median_share(&[(1, 2), (1, 4), (3, 4)]), (1, 2));
        let (n, d) = median_share(&[(1, 4), (1, 2), (3, 4), (1, 1)]);
        assert_eq!(n * 8, d * 5, "(1/2 + 3/4) / 2 = 5/8");
    }
}
