//! Seeded generator of small call-graph worlds for the parity corpus tier T4
//! (`docs/design/shared/grl-v2/06-parity.md`): a handful of functions and `calls` / `tests` edges whose
//! status is Must (`Yes`) or May (`Unknown`). The same seed gives the same world, so a failing property
//! replays. Only the graph shape family exists today; FLOW, VMOD, UNIT and MDL generators need the S3
//! catalog relations and come with the port wave that uses them.

// frob:ticket 01MADZH38CVSBJXGPXVFR662YD

use gob_ir::{Model, NodeId, NodeSpec, Operator, Relation, Truth};
use gob_plan::exec::relations::Relations;

use crate::support::Doc;

/// The seed CI runs with; the nightly lane sets `FROB_PARITY_SEED` to rotate it.
pub const DEFAULT_SEED: u64 = 0x5EED_0010;

/// The seed for this run: `FROB_PARITY_SEED` when it parses, else [`DEFAULT_SEED`].
// frob:ticket 01MADZH38CVSBJXGPXVFR662YD
pub fn seed() -> u64 {
    std::env::var("FROB_PARITY_SEED")
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(DEFAULT_SEED)
}

/// How many worlds a property runs over: `FROB_PARITY_ROUNDS` or 200.
// frob:ticket 01MADZH38CVSBJXGPXVFR662YD
pub fn rounds() -> usize {
    std::env::var("FROB_PARITY_ROUNDS")
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(200)
}

/// A splitmix64 stream.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    // frob:ticket 01MADZH38CVSBJXGPXVFR662YD
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value below `n` (`n` > 0).
    // frob:ticket 01MADZH38CVSBJXGPXVFR662YD
    pub fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
    }
}

/// One edge of a world: a verb between two functions, by index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edge {
    pub verb: &'static str,
    pub from: usize,
    pub to: usize,
    pub truth: Truth,
}

/// A generated model and the edges the engine is given alongside it.
#[derive(Debug, Clone)]
pub struct World {
    pub model: Model,
    pub fns: Vec<NodeId>,
    pub edges: Vec<Edge>,
}

/// A world of 2 to 5 functions; each ordered pair gets no edge, a Must edge or a May edge per verb.
// frob:ticket 01MADZH38CVSBJXGPXVFR662YD
pub fn generate(rng: &mut Rng) -> World {
    let n = 2 + rng.below(4);
    let mut d = Doc::new("a.rs", "rust");
    let fns: Vec<NodeId> = (0..n)
        .map(|i| {
            let start = 100 + 10 * u32::try_from(i).unwrap_or(0);
            d.at_range(
                |loc| {
                    NodeSpec::new(Operator::unit("function", "impl"), loc).named(&format!("f{i}"))
                },
                start,
                start + 5,
                &[],
            )
        })
        .collect();
    let (model, _) = d.root(&fns);
    let mut edges = Vec::new();
    for verb in ["calls", "tests"] {
        for from in 0..n {
            for to in (0..n).filter(|t| *t != from) {
                let truth = match rng.below(6) {
                    0 | 1 => Truth::Yes,
                    2 => Truth::Unknown,
                    _ => continue,
                };
                edges.push(Edge {
                    verb,
                    from,
                    to,
                    truth,
                });
            }
        }
    }
    World { model, fns, edges }
}

/// The engine relations of `world`'s edges.
// frob:ticket 01MADZH38CVSBJXGPXVFR662YD
pub fn relations(world: &World) -> Relations {
    let mut rels = Relations::new();
    for verb in ["calls", "tests"] {
        let mut r = Relation::new();
        for e in world.edges.iter().filter(|e| e.verb == verb) {
            r.insert(world.fns[e.from], world.fns[e.to], e.truth);
        }
        rels = rels.with_edges(verb, r);
    }
    rels
}

/// `world` with edge `at` learned: its status becomes `to` (`Yes` keeps it as a Must edge, `No` drops it).
// frob:ticket 01MADZH38CVSBJXGPXVFR662YD
pub fn refine(world: &World, at: usize, to: Truth) -> World {
    let mut w = world.clone();
    if to == Truth::No {
        w.edges.remove(at);
    } else {
        w.edges[at].truth = to;
    }
    w
}
