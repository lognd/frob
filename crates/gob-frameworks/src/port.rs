//! The `Port` fact of docs/design/grimble/links.md section 3.1 (slice K0), for the one mechanism that has
//! adapters today: `http`. A port is one end of a potential cross-unit link: a client call (out) or a
//! route registration (in). Every port is reported with an outcome; none is dropped, and a port whose key
//! cannot be resolved is `Unresolved`, never `Matched`.

// frob:ticket 01M9Y64C82PA46E8JYE5NKAF8V
// frob:ticket 01M9YEPEVY77Z6RCKHSP366Z05

use crate::http::{ClientCall, HttpEdge, link};
use crate::types::{Route, Status};

/// The mechanism a port belongs to. Only `http` has adapters in this slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mechanism {
    /// Client call to route registration, keyed by method and path template.
    Http,
}

/// Which end of a link a port is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Direction {
    /// A call site (a client request).
    Out,
    /// A registration (a server route).
    In,
}

/// How the key value was obtained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Provenance {
    /// Spelled out at the site (`Must`).
    Literal,
    /// Built from parts or conditional (`May`): usable only as a May key.
    Dynamic,
}

/// A port's key: the mechanism's key slot, or the reason it could not be read.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Key {
    /// A resolved value, written `METHOD pattern`, with how it was obtained.
    Known {
        /// The key text.
        value: String,
        /// Where the value came from.
        provenance: Provenance,
    },
    /// The key could not be resolved (an opaque path).
    Unresolved {
        /// The reason code.
        reason: &'static str,
    },
}

/// Why a port with a known key has no counterpart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Unmatched {
    /// The key is known but no port of the other direction carries a matching key.
    NoCounterpart,
}

impl Unmatched {
    /// The reason code shown to users.
    pub fn code(self) -> &'static str {
        match self {
            Self::NoCounterpart => "no-counterpart",
        }
    }
}

/// What became of a port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Outcome {
    /// Paired with `count` ports of the other direction; `status` is the weakest edge, and at most `May`
    /// when one out port reaches several routes (ambiguity).
    Matched {
        /// How many counterpart ports it pairs with.
        count: usize,
        /// The weakest status among the pairings.
        status: Status,
    },
    /// The key is known and nothing matches it.
    Unmatched(Unmatched),
    /// The key could not be resolved, so no match is claimed in either direction.
    Unresolved,
}

/// One port: `(unit, site, mechanism, direction, key)` plus what became of it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Port {
    /// The symref of the enclosing unit, when there is one.
    pub unit: Option<String>,
    /// Repo-relative path of the site's file.
    pub file: String,
    /// One-based line of the site.
    pub line: u32,
    /// The mechanism.
    pub mechanism: Mechanism,
    /// Out (call) or in (registration).
    pub direction: Direction,
    /// The key.
    pub key: Key,
    /// The outcome of matching.
    pub outcome: Outcome,
}

fn key_of(method: &str, pattern: Option<&str>, status: Status) -> Key {
    match (pattern, status) {
        (Some(p), Status::Must) => Key::Known {
            value: format!("{method} {p}"),
            provenance: Provenance::Literal,
        },
        (Some(p), Status::May) => Key::Known {
            value: format!("{method} {p}"),
            provenance: Provenance::Dynamic,
        },
        // A pattern with `Unknown` status is not trusted as a key.
        _ => Key::Unresolved {
            reason: "path-opaque",
        },
    }
}

fn outcome(key: &Key, edges: &[&HttpEdge], out: bool) -> Outcome {
    if matches!(key, Key::Unresolved { .. }) {
        return Outcome::Unresolved;
    }
    if edges.is_empty() {
        return Outcome::Unmatched(Unmatched::NoCounterpart);
    }
    let mut status = edges.iter().fold(Status::Must, |s, e| s.meet(e.status));
    if out && edges.len() > 1 {
        status = status.meet(Status::May);
    }
    Outcome::Matched {
        count: edges.len(),
        status,
    }
}

/// Re-expresses the HTTP layer as ports: exactly one out port per client call and one in port per route.
/// Routes that are not HTTP endpoints (client pages, component routes) are `Unresolved`.
/// Sorted and deterministic; the edges of [`link`] are unchanged.
pub fn http_ports(calls: &[ClientCall], routes: &[Route]) -> Vec<Port> {
    let edges = link(calls, routes);
    let mut ports = Vec::new();
    for call in calls {
        let key = key_of(call.method.as_str(), call.pattern.as_deref(), call.status);
        let mine: Vec<&HttpEdge> = edges.iter().filter(|e| e.call == *call).collect();
        ports.push(Port {
            unit: call.caller.clone(),
            file: call.file.clone(),
            line: call.line,
            mechanism: Mechanism::Http,
            direction: Direction::Out,
            outcome: outcome(&key, &mine, true),
            key,
        });
    }
    for route in routes {
        // A client-side page or a component-backed route is not an HTTP endpoint ([`link`] never pairs it),
        // but it is still a route the scanner saw: it is reported `Unresolved`, never silently dropped.
        if route.client || route.component.is_some() {
            ports.push(Port {
                unit: route.handler.clone(),
                file: route.file.clone(),
                line: route.line,
                mechanism: Mechanism::Http,
                direction: Direction::In,
                key: Key::Unresolved {
                    reason: "not-http-endpoint",
                },
                outcome: Outcome::Unresolved,
            });
            continue;
        }
        let key = key_of(
            route.method.as_str(),
            route.pattern.as_deref(),
            route.status,
        );
        let mine: Vec<&HttpEdge> = edges.iter().filter(|e| e.route == *route).collect();
        ports.push(Port {
            unit: route.handler.clone(),
            file: route.file.clone(),
            line: route.line,
            mechanism: Mechanism::Http,
            direction: Direction::In,
            outcome: outcome(&key, &mine, false),
            key,
        });
    }
    ports.sort();
    ports
}

fn status_word(s: Status) -> &'static str {
    match s {
        Status::Must => "must",
        Status::May => "may",
        Status::Unknown => "unknown",
    }
}

/// The `grimble explain links` view of `ports` (links.md section 4.4, slice K0): one line per port
/// (direction, key, provenance, outcome, unit and site) sorted by direction, key and site, then one
/// count line per outcome (printed even at zero) so nothing is hidden. Read-only; derives no findings.
///
/// Assumption: links.md shows only the one-link detail form, so this list is the minimal flat table.
pub fn render_ports(ports: &[Port]) -> Vec<String> {
    let mut sorted: Vec<&Port> = ports.iter().collect();
    sorted.sort_by(|a, b| {
        (a.direction, &a.key, &a.file, a.line).cmp(&(b.direction, &b.key, &b.file, b.line))
    });
    let mut lines = Vec::with_capacity(sorted.len() + 4);
    let (mut matched, mut unmatched, mut unresolved) = (0usize, 0usize, 0usize);
    for p in sorted {
        let dir = match p.direction {
            Direction::Out => "out",
            Direction::In => "in",
        };
        let (key, prov) = match &p.key {
            Key::Known { value, provenance } => (
                value.clone(),
                match provenance {
                    Provenance::Literal => "literal",
                    Provenance::Dynamic => "dynamic",
                },
            ),
            Key::Unresolved { reason } => (format!("unresolved ({reason})"), "-"),
        };
        let outcome = match p.outcome {
            Outcome::Matched { count, status } => {
                matched += 1;
                format!("matched x{count} {}", status_word(status))
            }
            Outcome::Unmatched(why) => {
                unmatched += 1;
                format!("unmatched ({})", why.code())
            }
            Outcome::Unresolved => {
                unresolved += 1;
                "unresolved".to_owned()
            }
        };
        let unit = p.unit.as_deref().unwrap_or("-");
        lines.push(format!(
            "{dir:<3} {key}  {prov}  {outcome}  {unit}  {}:{}",
            p.file, p.line
        ));
    }
    lines.push(format!("http ports: {}", ports.len()));
    lines.push(format!("matched: {matched}"));
    lines.push(format!("unmatched: {unmatched}"));
    lines.push(format!("unresolved: {unresolved}"));
    lines
}

#[cfg(test)]
mod tests {
    #[test]
    fn render_lists_every_port_and_counts_each_outcome() {
        use super::*;
        use crate::http::Library;
        use crate::types::Method;
        let mk = |method, pattern: Option<&str>, status, line| ClientCall {
            library: Library::Fetch,
            method,
            pattern: pattern.map(str::to_owned),
            status,
            open_prefix: false,
            caller: Some("web::submit".into()),
            file: "web/a.ts".into(),
            line,
        };
        let c = [
            mk(Method::Post, Some("/pay"), Status::Must, 1),
            mk(Method::Get, Some("/nope"), Status::Must, 2),
            mk(Method::Get, None, Status::Unknown, 3),
        ];
        let r = [Route {
            framework: "fastapi",
            member: String::new(),
            pattern: Some("/pay".into()),
            method: Method::Post,
            handler: Some("api::h".into()),
            component: None,
            layouts: Vec::new(),
            status: Status::Must,
            file: "api/r.py".into(),
            line: 3,
            client: false,
        }];
        let lines = render_ports(&http_ports(&c, &r));
        assert_eq!(lines.len(), 8, "{lines:#?}");
        assert!(lines[0].starts_with("out"), "{lines:#?}");
        assert!(
            lines
                .iter()
                .any(|l| l.contains("unmatched (no-counterpart)"))
        );
        assert!(lines.iter().any(|l| l.contains("unresolved (path-opaque)")));
        assert_eq!(
            &lines[4..],
            [
                "http ports: 4",
                "matched: 2",
                "unmatched: 1",
                "unresolved: 1"
            ]
        );
    }

    use super::*;
    use crate::http::Library;
    use crate::types::Method;

    fn call(method: Method, pattern: Option<&str>, status: Status, line: u32) -> ClientCall {
        ClientCall {
            library: Library::Fetch,
            method,
            pattern: pattern.map(str::to_owned),
            status,
            open_prefix: false,
            caller: Some("web::submit".into()),
            file: "web/a.ts".into(),
            line,
        }
    }

    fn route(method: Method, pattern: Option<&str>, status: Status) -> Route {
        Route {
            framework: "fastapi",
            member: String::new(),
            pattern: pattern.map(str::to_owned),
            method,
            handler: Some("api::h".into()),
            component: None,
            layouts: Vec::new(),
            status,
            file: "api/r.py".into(),
            line: 3,
            client: false,
        }
    }

    fn out(ports: &[Port]) -> Vec<&Port> {
        ports
            .iter()
            .filter(|p| p.direction == Direction::Out)
            .collect()
    }

    #[test]
    fn exact_match_is_matched_must_on_both_ends() {
        let c = [call(Method::Post, Some("/pay"), Status::Must, 1)];
        let r = [route(Method::Post, Some("/pay"), Status::Must)];
        let ports = http_ports(&c, &r);
        assert_eq!(ports.len(), 2);
        for p in &ports {
            assert_eq!(
                p.outcome,
                Outcome::Matched {
                    count: 1,
                    status: Status::Must
                }
            );
        }
    }

    #[test]
    fn unmatched_out_port_is_listed_with_a_reason() {
        let c = [call(Method::Get, Some("/nope"), Status::Must, 2)];
        let r = [route(Method::Post, Some("/pay"), Status::Must)];
        let ports = http_ports(&c, &r);
        assert_eq!(ports.len(), 2);
        assert_eq!(
            out(&ports)[0].outcome,
            Outcome::Unmatched(Unmatched::NoCounterpart)
        );
        assert_eq!(Unmatched::NoCounterpart.code(), "no-counterpart");
    }

    #[test]
    fn opaque_path_is_unresolved_never_matched() {
        let c = [call(Method::Any, None, Status::Unknown, 3)];
        let r = [route(Method::Any, None, Status::Unknown)];
        let ports = http_ports(&c, &r);
        assert_eq!(ports.len(), 2);
        assert!(ports.iter().all(|p| p.outcome == Outcome::Unresolved));
        assert!(
            ports
                .iter()
                .all(|p| matches!(p.key, Key::Unresolved { .. }))
        );
    }

    #[test]
    fn two_routes_for_one_call_is_ambiguity_capped_at_may() {
        let c = [call(Method::Get, Some("/a"), Status::Must, 4)];
        let r = [
            route(Method::Get, Some("/a"), Status::Must),
            route(Method::Get, Some("/:x"), Status::Must),
        ];
        let ports = http_ports(&c, &r);
        assert_eq!(
            out(&ports)[0].outcome,
            Outcome::Matched {
                count: 2,
                status: Status::May
            }
        );
    }

    #[test]
    fn dynamic_path_has_dynamic_provenance_and_may_status() {
        let c = [call(Method::Get, Some("/a/:id"), Status::May, 5)];
        let r = [route(Method::Get, Some("/a/:id"), Status::Must)];
        let ports = http_ports(&c, &r);
        let o = out(&ports)[0];
        assert!(matches!(
            o.key,
            Key::Known {
                provenance: Provenance::Dynamic,
                ..
            }
        ));
        assert_eq!(
            o.outcome,
            Outcome::Matched {
                count: 1,
                status: Status::May
            }
        );
    }

    #[test]
    fn every_call_yields_an_out_port() {
        let c = [
            call(Method::Get, Some("/a"), Status::Must, 1),
            call(Method::Get, None, Status::Unknown, 2),
            call(Method::Get, Some("/b"), Status::Must, 3),
        ];
        assert_eq!(out(&http_ports(&c, &[])).len(), 3);
    }

    /// How many of `ports` satisfy `f`.
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    fn count_where(ports: &[Port], f: impl Fn(&Port) -> bool) -> usize {
        ports.iter().filter(|p| f(p)).count()
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn none_dropped_every_call_and_route_has_exactly_one_outcome() {
        let calls = [
            call(Method::Post, Some("/pay"), Status::Must, 1),
            call(Method::Get, Some("/orders/:id"), Status::May, 2),
            call(Method::Get, Some("/missing"), Status::Must, 3),
            call(Method::Get, None, Status::Unknown, 4),
        ];
        let mut page = route(Method::Get, Some("/index"), Status::Must);
        page.component = Some("Home".into());
        let mut client = route(Method::Get, Some("/c"), Status::Must);
        client.client = true;
        let routes = [
            route(Method::Post, Some("/pay"), Status::Must),
            route(Method::Get, Some("/orders/:id"), Status::Must),
            route(Method::Get, Some("/unused"), Status::Must),
            route(Method::Any, None, Status::Unknown),
            page,
            client,
        ];
        let ports = http_ports(&calls, &routes);
        assert_eq!(out(&ports).len(), calls.len());
        assert_eq!(ports.len() - out(&ports).len(), routes.len());
        assert_eq!(count_where(&ports, |p| p.outcome == Outcome::Unresolved), 4);
        assert_eq!(
            count_where(&ports, |p| matches!(p.outcome, Outcome::Unmatched(_))),
            2
        );
        assert_eq!(
            count_where(&ports, |p| matches!(p.outcome, Outcome::Matched { .. })),
            4
        );
        // Unresolved outcomes always carry an unresolved key (fail closed).
        for p in &ports {
            assert_eq!(
                p.outcome == Outcome::Unresolved,
                matches!(p.key, Key::Unresolved { .. })
            );
        }
    }
}
