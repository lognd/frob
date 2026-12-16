//! The evidence judge: one pure `judge(Facts) -> Verdict` (evidence-foundations.md 8.1, 8.4).
//!
//! This is the **slice-6 seam**: nothing calls it yet. The walk will one day produce [`Facts`]; until
//! then the module is exercised only by its own tests, so it changes no behaviour. It does no I/O and
//! reads no graph. Every input shape below is the minimal plain-data reading of a symbol in the 8.1
//! rule block; each doc comment names the section it comes from. Where the docs are silent the code
//! fails closed (unknown or absent is not met, an assumed premise never reaches `proven`, a lapsed
//! assumption is a derived sorry `assumption-expired`); every such choice is listed in
//! `docs/design/grimble/evidence-judge-notes.md`.
#![allow(dead_code)]

// frob:ticket 01M9YXZFT4MPNQEPDNBBTBFKBV

use std::collections::{BTreeMap, BTreeSet};

/// Three-valued defeater check `d(i,p,O)` (8.1, "Facts").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tri {
    No,
    Yes,
    Unknown,
}

/// `skip(i)` (8.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Skip {
    None,
    Const,
    Cond,
}

/// `ran(i)`, the frob event for this commit (8.1, A4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ran {
    Pass,
    Fail,
    Skipped,
    None,
}

/// `kind(i)` (8.1, evidence-strength.md 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    Test,
    Property,
    Static,
    Differential,
}

/// `tier(O)` (evidence-strength.md 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tier {
    Normal,
    Critical,
}

/// One candidate path `p : i ~> A` (8.1 "Paths"). The walk fills it in.
#[derive(Clone, Debug, Default)]
pub(crate) struct Path {
    /// `direct(p,O)` (8.1; evidence-foundations.md 5). `false` is transit, which never counts.
    pub direct: bool,
    /// Named defeater checks, `d(i,p,O)`. The walk must list every catalogued defeater;
    /// one it leaves out is simply not asked (open question 1 in evidence-judge-notes.md).
    pub checks: Vec<(String, Tri)>,
    /// The path crosses a Gap edge (8.1 SORRY-D / UNDECIDED).
    pub gap: bool,
    /// The link that bridges that gap, when one is declared and valid (8.1 `L`; section 4). It joins `asm(p)`.
    pub link: Option<String>,
    /// Assumed doubles the path runs on (`asm(p)`, 8.1).
    pub assumed_doubles: BTreeSet<String>,
    /// Declared doubles, verified or assumed (`dbl(p)`, 8.1).
    pub doubles: BTreeSet<String>,
    /// The state is hand-inserted (evidence-foundations.md 6.2, `seed: inserted`); MET-C needs one item that is not.
    pub hand_seeded: bool,
}

/// One evidence item `i` (8.1 "Facts").
#[derive(Clone, Debug)]
pub(crate) struct Item {
    /// The test selector `file::name`, the item's identity and the site of a derived sorry (section 7).
    pub id: String,
    pub kind: Kind,
    pub skip: Skip,
    pub ran: Ran,
    /// The marker's reason text for a derived sorry (section 7); empty means the marker's name.
    pub skip_reason: String,
    /// A static item carries a proof certificate (decision 5; code-proofs.md 3).
    pub certificate: bool,
    pub paths: Vec<Path>,
}

/// The obligation `O` (8.1 "Facts"), reduced to what the judgement reads. Anchors are consumed by the walk.
#[derive(Clone, Debug)]
pub(crate) struct Obligation {
    pub tier: Tier,
    /// A written `verified_by sorry` on O (section 3).
    pub written_sorry: bool,
    /// A code check refutes O (8.1 REFUTED).
    pub refuted: bool,
}

/// All facts for one obligation.
#[derive(Clone, Debug)]
pub(crate) struct Facts {
    pub obligation: Obligation,
    pub items: Vec<Item>,
    /// Names of lapsed (expired, stale or unapproved) links and assumed doubles. `L` holds only valid
    /// links, so a path whose assumption is listed here no longer carries evidence (section 4).
    pub lapsed: BTreeSet<String>,
    /// Item ids with a live `accept VMOD022` (`accepted(VMOD022, O, i)`; liveness, i.e. the independent
    /// approval at the strict tier, is decided by the caller).
    pub accepted: BTreeSet<String>,
    /// The release profile (decision 6): MET also requires `ran(i) = pass`.
    pub release: bool,
}

/// Why an item does not count and is not a sorry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ItemVerdict {
    /// COUNT: the item counts with `kind` and the assumptions `asm`, and `dbl`.
    Counts {
        kind: Kind,
        asm: BTreeSet<String>,
        dbl: BTreeSet<String>,
        hand_seeded: bool,
    },
    /// SORRY-D, with a reason (`skipped`, `xfail`-like marker text, `assumption-expired`).
    DerivedSorry { reason: String },
    /// UNDECIDED: the first `?` or gap is the reason.
    Undecided { reason: String },
    /// DEFEATED: the defeaters that are `yes`, sorted.
    Defeated { reasons: Vec<String> },
}

impl ItemVerdict {
    pub(crate) fn counts(&self) -> bool {
        matches!(self, ItemVerdict::Counts { .. })
    }
}

/// The obligation's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    /// MET-N or MET-C, or STATIC with a certificate.
    Met,
    /// REFUTED overrides everything.
    Refuted,
    /// SORRY-W: a written sorry stands in and no MET rule applies.
    Planned,
    /// No MET rule applies and some item is undecided.
    Undecided,
    /// No MET rule applies.
    NotMet,
}

/// One entry of the `sorry` counter (8.3 item 8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SorryEntry {
    /// `None` for a written sorry; the item selector for a derived one.
    pub site: Option<String>,
    pub reason: String,
    /// The derived item ids a written entry names (section 7: reported once).
    pub also: Vec<String>,
}

/// The verdict for one obligation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Verdict {
    pub status: Status,
    /// `assumptions(O)` (MET-N, MET-C); empty unless `Met`.
    pub assumptions: BTreeSet<String>,
    /// Live accepts the verdict used (8.3 item 3: every live accept appears in the output).
    pub accepts_used: BTreeSet<String>,
    /// TAINT: an item cited is a sorry or a written sorry stands.
    pub tainted: bool,
    pub sorries: Vec<SorryEntry>,
    pub items: BTreeMap<String, ItemVerdict>,
}

impl Verdict {
    /// `met` with no assumption and no taint. An assumed premise never reaches this.
    pub(crate) fn proven(&self) -> bool {
        self.status == Status::Met && self.assumptions.is_empty() && !self.tainted
    }
}

/// The number of distinct counting kinds the tier needs (evidence-strength.md 5). A function of the tier
/// alone: anchors never change it (8.3 item 5).
pub(crate) fn required_kinds(tier: Tier) -> usize {
    match tier {
        Tier::Normal => 1,
        Tier::Critical => 2,
    }
}

enum PathOutcome {
    Counts(BTreeSet<String>, BTreeSet<String>, bool),
    Undecided(String),
    Defeated(Vec<String>),
}

/// The reasons a path that is not a direct call, or that carries a checked yes, defeats its item.
fn path_defeat(p: &Path) -> Option<Vec<String>> {
    if !p.direct {
        return Some(vec!["transit".to_string()]);
    }
    let mut yes: Vec<String> = p
        .checks
        .iter()
        .filter(|(_, t)| *t == Tri::Yes)
        .map(|(n, _)| n.clone())
        .collect();
    if yes.is_empty() {
        return None;
    }
    yes.sort();
    yes.dedup();
    Some(yes)
}

/// Why a path cannot be decided: an unknown check, or a gap with no linking edge.
fn path_undecided(p: &Path) -> Option<String> {
    if let Some((n, _)) = p.checks.iter().find(|(_, t)| *t == Tri::Unknown) {
        return Some(n.clone());
    }
    (p.gap && p.link.is_none()).then(|| "no-edge".to_string())
}

fn judge_path(p: &Path) -> PathOutcome {
    if let Some(reasons) = path_defeat(p) {
        return PathOutcome::Defeated(reasons);
    }
    if let Some(reason) = path_undecided(p) {
        return PathOutcome::Undecided(reason);
    }
    let mut asm = p.assumed_doubles.clone();
    if p.gap {
        asm.extend(p.link.clone());
    }
    PathOutcome::Counts(asm, p.doubles.clone(), p.hand_seeded)
}

fn skip_reason(i: &Item) -> String {
    let marker = if i.skip == Skip::Cond {
        "skipped(conditional)"
    } else {
        "skipped"
    };
    if i.skip_reason.is_empty() {
        marker.to_string()
    } else {
        i.skip_reason.clone()
    }
}

/// The verdict an item gets before any path is read: skipped, failed, or not passing in a release.
fn run_gate(i: &Item, f: &Facts) -> Option<ItemVerdict> {
    let live = i.skip == Skip::None || (i.skip == Skip::Cond && i.ran == Ran::Pass);
    if !live {
        return Some(ItemVerdict::DerivedSorry {
            reason: skip_reason(i),
        });
    }
    if matches!(i.ran, Ran::Fail | Ran::Skipped) {
        return Some(ItemVerdict::Defeated {
            reasons: vec![format!("run-{:?}", i.ran).to_lowercase()],
        });
    }
    if f.release && i.ran != Ran::Pass {
        return Some(ItemVerdict::Defeated {
            reasons: vec!["no-passing-run".to_string()],
        });
    }
    None
}

/// COUNT, SORRY-D, UNDECIDED and DEFEATED for one item (8.1).
fn judge_item(i: &Item, f: &Facts) -> ItemVerdict {
    if let Some(gated) = run_gate(i, f) {
        return gated;
    }
    let mut best: Option<(BTreeSet<String>, BTreeSet<String>, bool)> = None;
    let mut lapsed_count = false;
    let mut undecided: Option<String> = None;
    let mut reasons: Vec<String> = Vec::new();
    for p in &i.paths {
        match judge_path(p) {
            PathOutcome::Counts(asm, dbl, hs) => {
                if asm.iter().any(|a| f.lapsed.contains(a)) {
                    lapsed_count = true;
                } else if best
                    .as_ref()
                    .is_none_or(|b| (&asm, &dbl, hs) < (&b.0, &b.1, b.2))
                {
                    best = Some((asm, dbl, hs));
                }
            }
            PathOutcome::Undecided(r) => {
                if undecided.as_ref().is_none_or(|u| &r < u) {
                    undecided = Some(r);
                }
            }
            PathOutcome::Defeated(rs) => reasons.extend(rs),
        }
    }
    if let Some((asm, dbl, hand_seeded)) = best {
        return ItemVerdict::Counts {
            kind: i.kind,
            asm,
            dbl,
            hand_seeded,
        };
    }
    if lapsed_count {
        return ItemVerdict::DerivedSorry {
            reason: "assumption-expired".to_string(),
        };
    }
    if let Some(reason) = undecided {
        return ItemVerdict::Undecided { reason };
    }
    if reasons.is_empty() {
        reasons.push("no-path".to_string());
    }
    reasons.sort();
    reasons.dedup();
    ItemVerdict::Defeated { reasons }
}

type Counting<'a> = (
    &'a str,
    &'a BTreeSet<String>,
    &'a BTreeSet<String>,
    bool,
    Kind,
);
type Admit = (BTreeSet<String>, BTreeSet<String>);

/// MET-N, MET-C and STATIC: the cheapest admission, as (assumptions, accepts used), or none.
fn admit(f: &Facts, verdicts: &BTreeMap<String, ItemVerdict>) -> Option<Admit> {
    let items: BTreeMap<&str, &Item> = f.items.iter().map(|i| (i.id.as_str(), i)).collect();
    let mut counting: Vec<Counting<'_>> = Vec::new();
    for (id, v) in verdicts {
        if let ItemVerdict::Counts {
            kind,
            asm,
            dbl,
            hand_seeded,
        } = v
        {
            counting.push((id.as_str(), asm, dbl, *hand_seeded, *kind));
        }
    }
    let passed = |id: &str| items.get(id).is_some_and(|i| i.ran == Ran::Pass);
    let mut best: Option<Admit> = None;
    let mut consider = |cand: Admit| {
        if best.as_ref().is_none_or(|b| cand < *b) {
            best = Some(cand);
        }
    };
    for (id, asm, _, _, kind) in &counting {
        let certified = *kind == Kind::Static
            && asm.is_empty()
            && passed(id)
            && items.get(id).is_some_and(|i| i.certificate);
        if certified || f.obligation.tier == Tier::Normal {
            consider(((*asm).clone(), BTreeSet::new()));
        }
    }
    if f.obligation.tier == Tier::Critical {
        for (a, (id1, asm1, dbl1, hs1, k1)) in counting.iter().enumerate() {
            for (id2, asm2, dbl2, hs2, k2) in &counting[a + 1..] {
                let (ok_kind, ok_run) = (k1 != k2, passed(id1) && passed(id2));
                let asm: BTreeSet<String> = asm1.union(asm2).cloned().collect();
                let used: BTreeSet<String> = [(id1, asm1), (id2, asm2)]
                    .into_iter()
                    .filter(|(_, s)| !s.is_empty())
                    .map(|(id, _)| (*id).to_string())
                    .collect();
                let accepted = used.iter().all(|u| f.accepted.contains(u));
                let free = (dbl1.is_empty() && !hs1) || (dbl2.is_empty() && !hs2);
                if ok_kind && ok_run && accepted && free {
                    consider((asm, used));
                }
            }
        }
    }
    best
}

/// The sorry counter (8.3 item 8): written and derived on one obligation are one entry.
fn sorries(f: &Facts, verdicts: &BTreeMap<String, ItemVerdict>) -> Vec<SorryEntry> {
    let derived: Vec<SorryEntry> = verdicts
        .iter()
        .filter_map(|(id, v)| match v {
            ItemVerdict::DerivedSorry { reason } => Some(SorryEntry {
                site: Some(id.clone()),
                reason: reason.clone(),
                also: Vec::new(),
            }),
            _ => None,
        })
        .collect();
    if f.obligation.written_sorry {
        let also = derived.iter().filter_map(|d| d.site.clone()).collect();
        return vec![SorryEntry {
            site: None,
            reason: "written".to_string(),
            also,
        }];
    }
    derived
}

/// The one pure judgement (8.1). Deterministic: the result depends on the facts, never on their order.
pub(crate) fn judge(f: &Facts) -> Verdict {
    let items: BTreeMap<String, ItemVerdict> = f
        .items
        .iter()
        .map(|i| (i.id.clone(), judge_item(i, f)))
        .collect();
    let sorries = sorries(f, &items);
    let tainted = !sorries.is_empty();
    let mut v = Verdict {
        status: Status::NotMet,
        assumptions: BTreeSet::new(),
        accepts_used: BTreeSet::new(),
        tainted,
        sorries,
        items,
    };
    if f.obligation.refuted {
        v.status = Status::Refuted;
        return v;
    }
    if let Some((asm, used)) = admit(f, &v.items) {
        v.status = Status::Met;
        v.assumptions = asm;
        v.accepts_used = used;
    } else if f.obligation.written_sorry {
        v.status = Status::Planned;
    } else if v
        .items
        .values()
        .any(|x| matches!(x, ItemVerdict::Undecided { .. }))
    {
        v.status = Status::Undecided;
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path() -> Path {
        Path {
            direct: true,
            checks: vec![("mocked".into(), Tri::No)],
            ..Path::default()
        }
    }

    fn item(id: &str, kind: Kind) -> Item {
        Item {
            id: id.into(),
            kind,
            skip: Skip::None,
            ran: Ran::Pass,
            skip_reason: String::new(),
            certificate: false,
            paths: vec![path()],
        }
    }

    fn facts(tier: Tier, items: Vec<Item>) -> Facts {
        Facts {
            obligation: Obligation {
                tier,
                written_sorry: false,
                refuted: false,
            },
            items,
            lapsed: BTreeSet::new(),
            accepted: BTreeSet::new(),
            release: false,
        }
    }

    /// Deterministic xorshift generator; the property tests enumerate with it (no proptest in this crate).
    struct Rng(u64);

    impl Rng {
        fn next(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            usize::try_from(self.0 % u64::try_from(n).unwrap()).unwrap()
        }
    }

    fn rand_path(r: &mut Rng) -> Path {
        let tri = |r: &mut Rng| [Tri::No, Tri::No, Tri::No, Tri::Unknown, Tri::Yes][r.next(5)];
        let names = ["mocked", "self-oracle", "dead-call"];
        let mut p = Path {
            direct: r.next(6) != 0,
            checks: names.iter().map(|n| ((*n).to_string(), tri(r))).collect(),
            gap: r.next(4) == 0,
            link: None,
            ..Path::default()
        };
        if p.gap && r.next(2) == 0 {
            p.link = Some(format!("l{}", r.next(2)));
        }
        if r.next(4) == 0 {
            p.assumed_doubles.insert(format!("d{}", r.next(2)));
        }
        if r.next(3) == 0 {
            p.doubles.insert(format!("d{}", r.next(2)));
        }
        p.hand_seeded = r.next(4) == 0;
        p
    }

    fn rand_facts(r: &mut Rng) -> Facts {
        let kinds = [Kind::Test, Kind::Property, Kind::Static, Kind::Differential];
        let items = (0..=r.next(4))
            .map(|n| Item {
                id: format!("t{n}"),
                kind: kinds[r.next(4)],
                skip: [Skip::None, Skip::None, Skip::Cond, Skip::Const][r.next(4)],
                ran: [Ran::Pass, Ran::Pass, Ran::None, Ran::Fail, Ran::Skipped][r.next(5)],
                skip_reason: String::new(),
                certificate: r.next(2) == 0,
                paths: (0..=r.next(3)).map(|_| rand_path(r)).collect(),
            })
            .collect();
        let mut f = facts(
            if r.next(2) == 0 {
                Tier::Normal
            } else {
                Tier::Critical
            },
            items,
        );
        f.obligation.written_sorry = r.next(5) == 0;
        f.release = r.next(4) == 0;
        for n in 0..2 {
            if r.next(5) == 0 {
                f.lapsed.insert(format!("l{n}"));
            }
            if r.next(5) == 0 {
                f.lapsed.insert(format!("d{n}"));
            }
        }
        for it in &f.items {
            if r.next(2) == 0 {
                f.accepted.insert(it.id.clone());
            }
        }
        f
    }

    fn counting(v: &Verdict) -> BTreeSet<String> {
        v.items
            .iter()
            .filter(|(_, x)| x.counts())
            .map(|(k, _)| k.clone())
            .collect()
    }

    fn each(mut check: impl FnMut(&Facts)) {
        let mut r = Rng(0x9E37_79B9_7F4A_7C15);
        for _ in 0..3000 {
            check(&rand_facts(&mut r));
        }
    }

    // frob:ticket 01M9YXZFT4MPNQEPDNBBTBFKBV
    #[test]
    fn defeat_is_monotone() {
        let mut r = Rng(7);
        each(|f| {
            let before = counting(&judge(f));
            let mut g = f.clone();
            let n = g.items.len();
            let it = &mut g.items[r.next(n)];
            match r.next(5) {
                0 => it
                    .paths
                    .iter_mut()
                    .for_each(|p| p.checks.iter_mut().for_each(|c| c.1 = Tri::Unknown)),
                1 => it
                    .paths
                    .iter_mut()
                    .for_each(|p| p.checks.push(("extra".into(), Tri::Yes))),
                2 => it.paths.clear(),
                3 => it.paths.iter_mut().for_each(|p| p.gap = true),
                _ => it.skip = Skip::Const,
            }
            assert!(counting(&judge(&g)).is_subset(&before), "{f:?}");
        });
    }

    // frob:ticket 01M9YXZFT4MPNQEPDNBBTBFKBV
    #[test]
    fn adding_a_link_only_resolves_a_gap() {
        each(|f| {
            let before = judge(f);
            let mut g = f.clone();
            for it in &mut g.items {
                for p in it.paths.iter_mut().filter(|p| p.gap && p.link.is_none()) {
                    p.link = Some("new".into());
                }
            }
            let after = judge(&g);
            for it in &f.items {
                let (b, a) = (&before.items[&it.id], &after.items[&it.id]);
                if !it.paths.iter().any(|p| p.gap && p.link.is_none()) {
                    assert_eq!(b, a, "an item with no unbridged gap is unchanged");
                } else if b.counts() {
                    assert!(a.counts());
                } else if let ItemVerdict::Counts { asm, .. } = a {
                    assert!(
                        asm.contains("new") || it.paths.iter().any(|p| !p.gap),
                        "{f:?}"
                    );
                }
            }
        });
    }

    // frob:ticket 01M9YXZFT4MPNQEPDNBBTBFKBV
    #[test]
    fn accept_never_upgrades() {
        each(|f| {
            let with = judge(f);
            let mut g = f.clone();
            g.accepted.clear();
            let without = judge(&g);
            assert_eq!(with.items, without.items);
            if f.obligation.tier == Tier::Normal {
                assert_eq!(with, without);
            }
            if without.status == Status::Met {
                assert_eq!(with.status, Status::Met);
            }
            assert!(with.accepts_used.iter().all(|a| f.accepted.contains(a)));
            assert!(with.assumptions.iter().all(|a| !a.is_empty()));
        });
    }

    // frob:ticket 01M9YXZFT4MPNQEPDNBBTBFKBV
    #[test]
    fn unknown_never_passes() {
        each(|f| {
            let v = judge(f);
            for it in &f.items {
                let all_q = !it.paths.is_empty()
                    && it
                        .paths
                        .iter()
                        .all(|p| p.checks.iter().any(|c| c.1 == Tri::Unknown) || !p.direct);
                let live = it.skip == Skip::None || (it.skip == Skip::Cond && it.ran == Ran::Pass);
                if all_q && live {
                    assert!(!v.items[&it.id].counts());
                }
            }
            if v.status == Status::Met && !f.obligation.refuted {
                assert!(v.items.values().any(ItemVerdict::counts));
            }
            if v.items.values().all(|x| !x.counts()) {
                assert_ne!(v.status, Status::Met);
            }
            // An assumed premise never reaches proven.
            if v.items
                .values()
                .any(|x| matches!(x, ItemVerdict::Counts { asm, .. } if !asm.is_empty()))
                && v.status == Status::Met
                && !v.assumptions.is_empty()
            {
                assert!(!v.proven());
            }
        });
    }

    // frob:ticket 01M9YXZFT4MPNQEPDNBBTBFKBV
    #[test]
    fn tier_and_anchors_are_orthogonal() {
        each(|f| {
            let mut g = f.clone();
            g.obligation.tier = if f.obligation.tier == Tier::Normal {
                Tier::Critical
            } else {
                Tier::Normal
            };
            assert_eq!(judge(f).items, judge(&g).items);
        });
        assert_eq!(required_kinds(Tier::Normal), 1);
        assert_eq!(required_kinds(Tier::Critical), 2);
    }

    // frob:ticket 01M9YXZFT4MPNQEPDNBBTBFKBV
    #[test]
    fn more_evidence_never_unmeets() {
        let mut r = Rng(11);
        each(|f| {
            let before = judge(f);
            let mut g = f.clone();
            let mut extra = rand_facts(&mut r).items.remove(0);
            extra.id = "extra".into();
            g.items.push(extra);
            let after = judge(&g);
            if before.status == Status::Met {
                assert_eq!(after.status, Status::Met, "{f:?}");
            }
        });
    }

    // frob:ticket 01M9YXZFT4MPNQEPDNBBTBFKBV
    #[test]
    fn accept_is_local() {
        each(|f| {
            let v = judge(f);
            for id in &f.accepted {
                if !v.accepts_used.contains(id) {
                    let mut g = f.clone();
                    g.accepted.remove(id);
                    assert_eq!(judge(&g), v);
                }
            }
        });
    }

    // frob:ticket 01M9YXZFT4MPNQEPDNBBTBFKBV
    #[test]
    fn sorry_conservation() {
        each(|f| {
            let v = judge(f);
            let derived = v
                .items
                .values()
                .filter(|x| matches!(x, ItemVerdict::DerivedSorry { .. }))
                .count();
            let expect = if f.obligation.written_sorry {
                1
            } else {
                derived
            };
            assert_eq!(v.sorries.len(), expect);
            assert_eq!(v.tainted, expect > 0);
            // Unskipping removes the derived sorry with no other edit.
            for it in f.items.iter().filter(|i| i.skip != Skip::None) {
                let mut g = f.clone();
                let t = g.items.iter_mut().find(|x| x.id == it.id).unwrap();
                t.skip = Skip::None;
                let after = judge(&g);
                assert!(
                    !matches!(after.items[&it.id], ItemVerdict::DerivedSorry { ref reason } if reason != "assumption-expired")
                );
            }
        });
    }

    // frob:ticket 01M9YXZFT4MPNQEPDNBBTBFKBV
    #[test]
    fn determinism_ignores_order() {
        each(|f| {
            let mut g = f.clone();
            g.items.reverse();
            g.items.iter_mut().for_each(|i| i.paths.reverse());
            assert_eq!(judge(f), judge(&g));
        });
    }

    // frob:ticket 01M9YXZFT4MPNQEPDNBBTBFKBV
    #[test]
    fn refuted_overrides_and_critical_needs_two_kinds() {
        let mut f = facts(Tier::Critical, vec![item("a", Kind::Test)]);
        assert_eq!(judge(&f).status, Status::NotMet);
        f.items.push(item("b", Kind::Property));
        assert_eq!(judge(&f).status, Status::Met);
        assert!(judge(&f).proven());
        f.obligation.refuted = true;
        assert_eq!(judge(&f).status, Status::Refuted);
    }

    // frob:ticket 01M9YXZFT4MPNQEPDNBBTBFKBV
    #[test]
    fn lapsed_assumption_is_a_sorry_and_a_link_needs_an_accept_when_critical() {
        let mut p = path();
        p.gap = true;
        p.link = Some("q".into());
        let mut crossing = item("a", Kind::Test);
        crossing.paths = vec![p];
        let mut f = facts(Tier::Critical, vec![crossing, item("b", Kind::Property)]);
        assert_eq!(judge(&f).status, Status::NotMet);
        f.accepted.insert("a".into());
        let v = judge(&f);
        assert_eq!((v.status, v.proven()), (Status::Met, false));
        f.lapsed.insert("q".into());
        let v = judge(&f);
        assert_eq!(
            v.items["a"],
            ItemVerdict::DerivedSorry {
                reason: "assumption-expired".into()
            }
        );
        assert_eq!(
            v.status,
            Status::NotMet,
            "a derived sorry suppresses nothing"
        );
    }
}
