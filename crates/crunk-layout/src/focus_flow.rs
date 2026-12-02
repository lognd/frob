//! The focus graph across scenes: each scene's own [`FocusGraph`] plus the scene-to-scene
//! transitions a flow declares between screens, so reachability and traps can be judged across
//! the whole project and not one scene at a time.
//!
//! A scene is one node of the atlas, and the state variants of one screen (`cart.default`,
//! `cart.empty`) reach one another. Entry scenes are those in a group nothing outside it
//! transitions into, so a flow that loops back to its start (home, listing, cart, home) enters at
//! that start and satisfies both the reachability and the trap rule. A scene with no outgoing
//! transition ends the flow (an exit), which is not a trap; a scene whose transitions only loop
//! among scenes that never lead back to an entry is.

// frob:ticket 01M5HA924E3PTBVH6J8EBXP7XW

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use crate::focus::FocusGraph;

/// One scene of the atlas: its name (the screen id it renders) and its own focus graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtlasScene {
    /// The scene name, which a flow node's screen id is matched against.
    pub name: String,
    /// The focus graph inside this scene.
    pub graph: FocusGraph,
}

/// A transition a flow names whose end is not a scene of the atlas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DanglingTransition {
    /// The screen the transition leaves.
    pub from: String,
    /// The screen the transition enters.
    pub to: String,
}

/// The focus graphs of every scene joined by the flows' scene-to-scene transitions.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FocusAtlas {
    /// The scenes, in the order given.
    pub scenes: Vec<AtlasScene>,
    /// Scene-to-scene moves (indices into [`FocusAtlas::scenes`]), sorted, self moves dropped.
    pub links: Vec<(usize, usize)>,
    /// Transitions that name a screen no scene renders.
    pub dangling: Vec<DanglingTransition>,
}

/// The screen a scene renders: its name up to the first `.` (`cart.empty` is a state of `cart`).
fn screen_key(name: &str) -> &str {
    name.split('.').next().unwrap_or(name)
}

impl FocusAtlas {
    /// Join `scenes` by `transitions`, each a (from screen id, to screen id) pair.
    ///
    /// A transition names a screen, and a screen may render as several scenes (`cart.default`,
    /// `cart.empty`, ...). The transition joins the screen's representative scene: the scene named
    /// exactly like the screen, else its `.default` state, else its first scene. Sibling states of
    /// one screen are alternative renders of it, so they reach one another.
    pub fn new(scenes: Vec<AtlasScene>, transitions: &[(String, String)]) -> Self {
        let mut by_name: HashMap<&str, usize> = HashMap::new();
        let mut by_screen: HashMap<&str, usize> = HashMap::new();
        for (i, scene) in scenes.iter().enumerate() {
            by_name.entry(scene.name.as_str()).or_insert(i);
            by_screen.entry(screen_key(&scene.name)).or_insert(i);
        }
        let index_of = |name: &str| {
            by_name
                .get(name)
                .or_else(|| by_name.get(format!("{name}.default").as_str()))
                .or_else(|| by_screen.get(name))
                .copied()
        };
        let mut links: BTreeSet<(usize, usize)> = BTreeSet::new();
        let mut dangling = Vec::new();
        for (from, to) in transitions {
            match (index_of(from), index_of(to)) {
                (Some(a), Some(b)) if a != b => {
                    links.insert((a, b));
                }
                (Some(_), Some(_)) => {}
                _ => dangling.push(DanglingTransition {
                    from: from.clone(),
                    to: to.clone(),
                }),
            }
        }
        tracing::debug!(
            scenes = scenes.len(),
            links = links.len(),
            dangling = dangling.len(),
            "focus atlas built"
        );
        Self {
            scenes,
            links: links.into_iter().collect(),
            dangling,
        }
    }

    /// The scenes the flow starts in: every state of a screen that no transition enters. When
    /// every screen is entered (the flow loops back to its start: home, listing, cart, home) it
    /// starts at the first scene's screen.
    pub fn entries(&self) -> Vec<usize> {
        let entered: BTreeSet<&str> = self
            .links
            .iter()
            .map(|&(_, to)| screen_key(&self.scenes[to].name))
            .collect();
        let roots: Vec<usize> = (0..self.scenes.len())
            .filter(|&i| !entered.contains(screen_key(&self.scenes[i].name)))
            .collect();
        if !roots.is_empty() || self.scenes.is_empty() {
            return roots;
        }
        let first = screen_key(&self.scenes[0].name);
        (0..self.scenes.len())
            .filter(|&i| screen_key(&self.scenes[i].name) == first)
            .collect()
    }

    /// Scenes with focusable controls that no chain of transitions reaches from an entry scene.
    pub fn unreachable_scenes(&self) -> Vec<usize> {
        let seen = self.flood(&self.entries(), false);
        (0..self.scenes.len())
            .filter(|&i| !seen[i] && !self.scenes[i].graph.nodes.is_empty())
            .collect()
    }

    /// Reachable scenes with focusable controls that do transition onward, yet from which no chain
    /// of transitions returns to an entry scene: the pad circles among scenes with no way out.
    /// A scene with no outgoing transition ends the flow and is not reported.
    pub fn stranded_scenes(&self) -> Vec<usize> {
        let entries = self.entries();
        let forward = self.flood(&entries, false);
        let back = self.flood(&entries, true);
        (0..self.scenes.len())
            .filter(|&i| {
                let g = &self.scenes[i].graph;
                forward[i]
                    && !back[i]
                    && self.links.iter().any(|&(from, _)| {
                        screen_key(&self.scenes[from].name) == screen_key(&self.scenes[i].name)
                    })
                    && g.nodes.len() > g.modal_nodes.len()
            })
            .collect()
    }

    /// Breadth-first reach over scenes from `starts`, along links or (`reverse`) against them,
    /// plus the moves between sibling states of one screen (both ways). Linear in scenes + links:
    /// adjacency is built once, and a screen's states are all reached the first time one is.
    fn flood(&self, starts: &[usize], reverse: bool) -> Vec<bool> {
        let count = self.scenes.len();
        let mut adjacent: Vec<Vec<usize>> = vec![Vec::new(); count];
        for &(a, b) in &self.links {
            let (from, to) = if reverse { (b, a) } else { (a, b) };
            adjacent[from].push(to);
        }
        let mut siblings: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, scene) in self.scenes.iter().enumerate() {
            siblings.entry(screen_key(&scene.name)).or_default().push(i);
        }
        let mut seen = vec![false; count];
        let mut expanded: HashSet<&str> = HashSet::new();
        let mut queue: VecDeque<usize> = VecDeque::new();
        let visit = |n: usize, seen: &mut Vec<bool>, queue: &mut VecDeque<usize>| {
            if !seen[n] {
                seen[n] = true;
                queue.push_back(n);
            }
        };
        for &s in starts {
            visit(s, &mut seen, &mut queue);
        }
        while let Some(n) = queue.pop_front() {
            for &to in &adjacent[n] {
                visit(to, &mut seen, &mut queue);
            }
            let key = screen_key(&self.scenes[n].name);
            if expanded.insert(key) {
                for &to in &siblings[key] {
                    visit(to, &mut seen, &mut queue);
                }
            }
        }
        seen
    }
}
