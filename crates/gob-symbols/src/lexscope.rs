//! A lexical scope table shared by the per-language name resolvers.
//!
//! A binding is declared over a [`Span`]: the byte range of the scope that owns it, plus the offset
//! from which it is visible (the declaration itself in languages where a local only shadows after
//! its declaration, the start of the scope where the whole scope sees it). A name is then looked up
//! at a position: only bindings whose span holds the position are visible, so a local `fs` in one
//! function never hides an import `fs` used in another (ticket AEWDCSE, CNFJ9K7, 3FB8M1B).
//!
//! The table only answers "which bindings are visible here"; each resolver decides what a binding
//! means and how several visible bindings combine (a name bound twice in one scope is ambiguous and
//! its use is reported Unresolved by the caller, never dropped).

// frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
// frob:ticket 01M9NB9K7VT8WJYVGQ5CNFJ9K7
// frob:ticket 01M9NB9R97APNEG0H6D3FB8M1B

use std::collections::BTreeMap;

/// Where a binding is visible: inside `start..end`, at or after `from`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Span {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) from: usize,
}

impl Span {
    /// The whole file, from the start.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    pub(crate) const fn file() -> Self {
        Self {
            start: 0,
            end: usize::MAX,
            from: 0,
        }
    }

    /// `start..end`, visible from `from` (clamped into the range).
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    pub(crate) fn new(start: usize, end: usize, from: usize) -> Self {
        Self {
            start,
            end,
            from: from.clamp(start, end),
        }
    }

    /// True when the range `at_start..at_end` lies in this scope and at or after `from`.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    pub(crate) fn sees(&self, at_start: usize, at_end: usize) -> bool {
        self.start <= at_start && at_end <= self.end && self.from <= at_start
    }
}

/// The byte width of a scope; the innermost of several visible scopes is the narrowest.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
const fn width(span: &Span) -> usize {
    span.end - span.start
}

/// One declaration of a name.
#[derive(Clone, Debug)]
pub(crate) struct Entry<B> {
    pub(crate) span: Span,
    pub(crate) bind: B,
    /// The name is assigned again after its declaration, so it may no longer denote `bind`.
    pub(crate) reassigned: bool,
}

/// Every declaration in a file, by name.
#[derive(Debug)]
pub(crate) struct Table<B> {
    map: BTreeMap<String, Vec<Entry<B>>>,
}

impl<B> Default for Table<B> {
    fn default() -> Self {
        Self {
            map: BTreeMap::new(),
        }
    }
}

impl<B> Table<B> {
    /// Declares `name` over `span`.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    pub(crate) fn declare(&mut self, name: &str, span: Span, bind: B) {
        self.map.entry(name.to_owned()).or_default().push(Entry {
            span,
            bind,
            reassigned: false,
        });
    }

    /// Every declaration of `name`, wherever it is visible.
    // frob:ticket 01M9NB9R97APNEG0H6D3FB8M1B
    pub(crate) fn declared(&self, name: &str) -> &[Entry<B>] {
        self.map.get(name).map_or(&[], Vec::as_slice)
    }

    /// The declarations of `name` visible at `at_start..at_end`.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    pub(crate) fn visible(&self, name: &str, at_start: usize, at_end: usize) -> Vec<&Entry<B>> {
        self.declared(name)
            .iter()
            .filter(|e| e.span.sees(at_start, at_end))
            .collect()
    }

    /// The visible declarations of `name` from the innermost scope that declares it there.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    pub(crate) fn innermost(&self, name: &str, at_start: usize, at_end: usize) -> Vec<&Entry<B>> {
        let seen = self.visible(name, at_start, at_end);
        let Some(tight) = seen.iter().map(|e| width(&e.span)).min() else {
            return seen;
        };
        seen.into_iter()
            .filter(|e| width(&e.span) == tight)
            .collect()
    }

    /// Marks the declarations of `name` an assignment at `at_start..at_end` may rebind; false when
    /// none is visible (the name is an undeclared global).
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    pub(crate) fn reassign(&mut self, name: &str, at_start: usize, at_end: usize) -> bool {
        let Some(all) = self.map.get_mut(name) else {
            return false;
        };
        let tight = all
            .iter()
            .filter(|e| e.span.sees(at_start, at_end))
            .map(|e| width(&e.span))
            .min();
        let Some(tight) = tight else {
            return false;
        };
        for e in all
            .iter_mut()
            .filter(|e| e.span.sees(at_start, at_end) && width(&e.span) == tight)
        {
            e.reassigned = true;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    // frob:tests crates/gob-symbols/src/lexscope.rs::Table.visible
    #[test]
    fn a_binding_is_visible_only_inside_its_scope_and_after_its_start() {
        let mut t = Table::default();
        t.declare("fs", Span::file(), 1);
        t.declare("fs", Span::new(10, 20, 14), 2);
        assert_eq!(t.visible("fs", 30, 32).len(), 1);
        assert_eq!(t.visible("fs", 12, 14).len(), 1);
        assert_eq!(t.visible("fs", 15, 17).len(), 2);
        assert!(t.visible("other", 15, 17).is_empty());
    }

    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    // frob:tests crates/gob-symbols/src/lexscope.rs::Table.innermost
    #[test]
    fn the_innermost_scope_wins() {
        let mut t = Table::default();
        t.declare("x", Span::file(), 1);
        t.declare("x", Span::new(10, 40, 10), 2);
        t.declare("x", Span::new(20, 30, 20), 3);
        let at = t.innermost("x", 22, 23);
        assert_eq!(at.len(), 1);
        assert_eq!(at[0].bind, 3);
        assert_eq!(t.innermost("x", 35, 36)[0].bind, 2);
    }

    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    // frob:tests crates/gob-symbols/src/lexscope.rs::Table.reassign
    #[test]
    fn an_assignment_marks_the_visible_declaration_only() {
        let mut t = Table::default();
        t.declare("x", Span::file(), 1);
        t.declare("x", Span::new(10, 40, 10), 2);
        assert!(t.reassign("x", 50, 51));
        assert!(t.innermost("x", 50, 51)[0].reassigned);
        assert!(!t.innermost("x", 20, 21)[0].reassigned);
        assert!(!t.reassign("y", 50, 51));
    }
}
