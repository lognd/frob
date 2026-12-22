#!/usr/bin/env python3
"""GRL v2 design experiments. Standalone, stdlib only, no build step.

Run:  python grl_toy.py            (all experiments, fixed seed)
      python grl_toy.py E1 E3      (a subset)

E1  dual classical evaluation of Kleene K3 versus a brute-force completion oracle
E2  regular path queries by product automaton versus naive bounded-walk enumeration
E3  stratification checker with cycle-path diagnostics
E4  fix overlap detection (critical pairs of linear span rewrites) and batch apply + recheck

The interpreter here is a model of the semantics in 03-core.md, not the product engine.
"""
import itertools
import random
import sys

# ---------------------------------------------------------------------------
# E1. Three-valued evaluation by two classical passes
# ---------------------------------------------------------------------------
# Formulas over a universe 0..n-1 with a binary relation E and a unary relation P.
# A structure gives each relation a (lo, hi) pair, lo subset of hi.
# Formula AST: ('E',x,y) ('P',x) ('eq',x,y) ('not',f) ('and',f,g) ('or',f,g)
#              ('ex',x,f) ('all',x,f)

def nnf(f, neg=False):
    t = f[0]
    if t in ('E', 'P', 'eq'):
        return ('lit', f, neg)
    if t == 'not':
        return nnf(f[1], not neg)
    if t in ('and', 'or'):
        t2 = t if not neg else ('or' if t == 'and' else 'and')
        return (t2, nnf(f[1], neg), nnf(f[2], neg))
    if t in ('ex', 'all'):
        t2 = t if not neg else ('all' if t == 'ex' else 'ex')
        return (t2, f[1], nnf(f[2], neg))
    raise ValueError(t)


def classical(g, n, rel, env):
    """Evaluate an NNF formula classically. rel maps positive atoms to a set and
    negated atoms to a set (the dual pass picks different sets)."""
    t = g[0]
    if t == 'lit':
        atom, neg = g[1], g[2]
        if atom[0] == 'eq':
            v = env[atom[1]] == env[atom[2]]
            return (not v) if neg else v
        if atom[0] == 'E':
            key = (env[atom[1]], env[atom[2]])
        else:
            key = (env[atom[1]],)
        present = key in rel['neg' if neg else 'pos'][atom[0]]
        # positive literal true iff in pos set. negated literal true iff NOT in neg set.
        return (not present) if neg else present
    if t == 'and':
        return classical(g[1], n, rel, env) and classical(g[2], n, rel, env)
    if t == 'or':
        return classical(g[1], n, rel, env) or classical(g[2], n, rel, env)
    if t == 'ex':
        return any(classical(g[2], n, rel, {**env, g[1]: a}) for a in range(n))
    if t == 'all':
        return all(classical(g[2], n, rel, {**env, g[1]: a}) for a in range(n))
    raise ValueError(t)


def dual_eval(f, n, lo, hi):
    """Return 'Y', 'N' or 'U'. Certain pass: positive atoms read lo, negated atoms read hi.
    Possible pass: positive atoms read hi, negated atoms read lo."""
    g = nnf(f)
    certain = classical(g, n, {'pos': lo, 'neg': hi}, {})
    possible = classical(g, n, {'pos': hi, 'neg': lo}, {})
    assert not (certain and not possible), "monotonicity broken"
    return 'Y' if certain else ('U' if possible else 'N')


def kleene_eval(f, n, lo, hi, env=None):
    """Direct compositional Kleene evaluation, independent implementation (cross-check)."""
    env = env or {}
    t = f[0]
    order = {'N': 0, 'U': 1, 'Y': 2}
    inv = {0: 'N', 1: 'U', 2: 'Y'}
    if t == 'eq':
        return 'Y' if env[f[1]] == env[f[2]] else 'N'
    if t in ('E', 'P'):
        key = tuple(env[v] for v in f[1:])
        if key in lo[t]:
            return 'Y'
        return 'U' if key in hi[t] else 'N'
    if t == 'not':
        return {'Y': 'N', 'N': 'Y', 'U': 'U'}[kleene_eval(f[1], n, lo, hi, env)]
    if t == 'and':
        return inv[min(order[kleene_eval(f[1], n, lo, hi, env)], order[kleene_eval(f[2], n, lo, hi, env)])]
    if t == 'or':
        return inv[max(order[kleene_eval(f[1], n, lo, hi, env)], order[kleene_eval(f[2], n, lo, hi, env)])]
    vals = [order[kleene_eval(f[2], n, lo, hi, {**env, f[1]: a})] for a in range(n)]
    return inv[max(vals)] if t == 'ex' else inv[min(vals)]


def oracle(f, n, lo, hi):
    """Brute force: enumerate every completion lo <= R <= hi. certain = all, possible = any."""
    undecided = [(r, k) for r in ('E', 'P') for k in sorted(hi[r] - lo[r])]
    certain, possible = True, False
    for bits in itertools.product((0, 1), repeat=len(undecided)):
        cur = {'E': set(lo['E']), 'P': set(lo['P'])}
        for (r, k), b in zip(undecided, bits):
            if b:
                cur[r].add(k)
        v = classical(nnf(f), n, {'pos': cur, 'neg': cur}, {})
        certain &= v
        possible |= v
    return 'Y' if certain else ('U' if possible else 'N')


def rand_formula(rng, depth, vars_):
    if not vars_:
        v = 'v0'
        return (rng.choice(['ex', 'all']), v, rand_formula(rng, depth, [v]))
    if depth == 0 or rng.random() < 0.25:
        k = rng.choice(['E', 'P', 'eq'])
        if k == 'E':
            return ('E', rng.choice(vars_), rng.choice(vars_))
        if k == 'P':
            return ('P', rng.choice(vars_))
        return ('eq', rng.choice(vars_), rng.choice(vars_))
    k = rng.choice(['not', 'and', 'or', 'ex', 'all', 'and', 'or'])
    if k == 'not':
        return ('not', rand_formula(rng, depth - 1, vars_))
    if k in ('and', 'or'):
        return (k, rand_formula(rng, depth - 1, vars_), rand_formula(rng, depth - 1, vars_))
    v = 'v%d' % len(vars_)
    return (k, v, rand_formula(rng, depth - 1, vars_ + [v]))


def rand_structure(rng, n, p_must, p_may):
    lo = {'E': set(), 'P': set()}
    hi = {'E': set(), 'P': set()}
    for a in range(n):
        for b in range(n):
            r = rng.random()
            if r < p_must:
                lo['E'].add((a, b)); hi['E'].add((a, b))
            elif r < p_must + p_may:
                hi['E'].add((a, b))
        r = rng.random()
        if r < p_must:
            lo['P'].add((a,)); hi['P'].add((a,))
        elif r < p_must + p_may:
            hi['P'].add((a,))
    return lo, hi


def run_e1(rng, trials=3000):
    stats = {'unsound_yes': 0, 'unsound_no': 0, 'incomplete_u_for_Y': 0, 'incomplete_u_for_N': 0,
             'exact': 0, 'oracle_U': 0, 'kleene_dual_disagree': 0, 'total': 0}
    by_depth = {}
    for _ in range(trials):
        n = 3
        lo, hi = rand_structure(rng, n, 0.25, 0.2)
        if len((hi['E'] - lo['E'])) + len(hi['P'] - lo['P']) > 12:
            continue
        depth = rng.choice([2, 3, 4])
        f = rand_formula(rng, depth, [])
        # close the formula: wrap free variables in a top-level exists
        free = sorted(set(v for v in _free(f)))
        for v in free:
            f = ('ex', v, f)
        d = dual_eval(f, n, lo, hi)
        k = kleene_eval(f, n, lo, hi)
        o = oracle(f, n, lo, hi)
        stats['total'] += 1
        if d != k:
            stats['kleene_dual_disagree'] += 1
        if o == 'U':
            stats['oracle_U'] += 1
        b = by_depth.setdefault(depth, [0, 0])
        b[0] += 1
        if d == o:
            stats['exact'] += 1
        elif d == 'Y':
            stats['unsound_yes'] += 1
        elif d == 'N':
            stats['unsound_no'] += 1
        elif o == 'Y':
            stats['incomplete_u_for_Y'] += 1; b[1] += 1
        else:
            stats['incomplete_u_for_N'] += 1; b[1] += 1
    return stats, by_depth


def _free(f, bound=()):
    t = f[0]
    if t in ('E', 'eq'):
        return [v for v in f[1:] if v not in bound]
    if t == 'P':
        return [v for v in f[1:] if v not in bound]
    if t == 'not':
        return _free(f[1], bound)
    if t in ('and', 'or'):
        return _free(f[1], bound) + _free(f[2], bound)
    return _free(f[2], bound + (f[1],))


def e1():
    rng = random.Random(1100)
    stats, by_depth = run_e1(rng)
    print("E1 dual-pass K3 versus brute-force completion oracle (n=3, <=12 undecided facts)")
    for k, v in stats.items():
        print("  %-22s %d" % (k, v))
    tot = stats['total']
    inc = stats['incomplete_u_for_Y'] + stats['incomplete_u_for_N']
    print("  completeness gap: %.2f%% of formulas answer Unknown where every completion agrees" % (100.0 * inc / tot))
    for d in sorted(by_depth):
        t, i = by_depth[d]
        print("  depth %d: %d formulas, gap %.2f%%" % (d, t, 100.0 * i / t))
    assert stats['unsound_yes'] == 0 and stats['unsound_no'] == 0, "soundness violated"
    assert stats['kleene_dual_disagree'] == 0, "dual pass differs from direct Kleene"
    # the textbook incomplete case: P(x) or not P(x) with P(0) undecided
    lo = {'E': set(), 'P': set()}; hi = {'E': set(), 'P': {(0,)}}
    f = ('ex', 'x', ('or', ('P', 'x'), ('not', ('P', 'x'))))
    print("  tautology P or not P over one undecided fact: K3=%s oracle=%s" % (dual_eval(f, 1, lo, hi), oracle(f, 1, lo, hi)))


# ---------------------------------------------------------------------------
# E2. Regular path queries by product automaton
# ---------------------------------------------------------------------------
# Regex AST over edge labels: ('lab',a) ('seq',r,s) ('alt',r,s) ('star',r) ('eps',)

class NFA:
    def __init__(self):
        self.n = 0
        self.eps = {}
        self.tr = {}

    def new(self):
        self.n += 1
        return self.n - 1


def build(r, nfa):
    s, t = nfa.new(), nfa.new()
    k = r[0]
    if k == 'lab':
        nfa.tr.setdefault(s, []).append((r[1], t))
    elif k == 'eps':
        nfa.eps.setdefault(s, []).append(t)
    elif k == 'seq':
        a, b = build(r[1], nfa), build(r[2], nfa)
        nfa.eps.setdefault(s, []).append(a[0]); nfa.eps.setdefault(a[1], []).append(b[0]); nfa.eps.setdefault(b[1], []).append(t)
    elif k == 'alt':
        a, b = build(r[1], nfa), build(r[2], nfa)
        for x in (a, b):
            nfa.eps.setdefault(s, []).append(x[0]); nfa.eps.setdefault(x[1], []).append(t)
    elif k == 'star':
        a = build(r[1], nfa)
        nfa.eps.setdefault(s, []).extend([a[0], t]); nfa.eps.setdefault(a[1], []).extend([a[0], t])
    return s, t


def eclose(nfa, states):
    seen, stack = set(states), list(states)
    while stack:
        q = stack.pop()
        for p in nfa.eps.get(q, []):
            if p not in seen:
                seen.add(p); stack.append(p)
    return seen


def rpq(edges, regex, src):
    """Nodes reachable from src by a walk whose label word matches regex. Product BFS, O(|E| * |NFA|)."""
    nfa = NFA()
    s, t = build(regex, nfa)
    adj = {}
    for (a, lab, b) in edges:
        adj.setdefault(a, []).append((lab, b))
    start = [(src, q) for q in eclose(nfa, {s})]
    seen, stack, out = set(start), list(start), set()
    while stack:
        v, q = stack.pop()
        if q == t:
            out.add(v)
        for lab, w in adj.get(v, []):
            for (l2, q2) in nfa.tr.get(q, []):
                if l2 == lab:
                    for q3 in eclose(nfa, {q2}):
                        if (w, q3) not in seen:
                            seen.add((w, q3)); stack.append((w, q3))
    return out


def matches(regex, word):
    k = regex[0]
    if k == 'eps':
        return not word
    if k == 'lab':
        return len(word) == 1 and word[0] == regex[1]
    if k == 'seq':
        return any(matches(regex[1], word[:i]) and matches(regex[2], word[i:]) for i in range(len(word) + 1))
    if k == 'alt':
        return matches(regex[1], word) or matches(regex[2], word)
    if k == 'star':
        if not word:
            return True
        return any(matches(regex[1], word[:i]) and matches(regex, word[i:]) for i in range(1, len(word) + 1))


def naive(edges, regex, src, maxlen):
    adj = {}
    for (a, lab, b) in edges:
        adj.setdefault(a, []).append((lab, b))
    out, frontier = set(), [(src, ())]
    for _ in range(maxlen + 1):
        nxt = []
        for v, w in frontier:
            if matches(regex, w):
                out.add(v)
            for lab, u in adj.get(v, []):
                nxt.append((u, w + (lab,)))
        frontier = nxt
    return out


def rand_regex(rng, d):
    if d == 0 or rng.random() < 0.3:
        return ('lab', rng.choice('abc'))
    k = rng.choice(['seq', 'alt', 'star'])
    if k == 'star':
        return ('star', rand_regex(rng, d - 1))
    return (k, rand_regex(rng, d - 1), rand_regex(rng, d - 1))


def e2():
    rng = random.Random(1101)
    ok = bad = 0
    for _ in range(400):
        n = 6
        edges = [(rng.randrange(n), rng.choice('abc'), rng.randrange(n)) for _ in range(rng.randint(3, 10))]
        r = rand_regex(rng, 3)
        src = rng.randrange(n)
        # Walk length bound n * |NFA| suffices for a witness; use a modest cap and compare containment both ways.
        a = rpq(edges, r, src)
        b = naive(edges, r, src, 9)
        # naive is a subset (bounded). product result must contain it; any extra must need a longer witness.
        if b <= a:
            ok += 1
        else:
            bad += 1
    print("E2 product-automaton RPQ versus bounded naive walks: naive subset of product in %d/%d cases (%d violations)" % (ok, ok + bad, bad))
    # K3 over May edges: lo graph gives Yes, hi graph gives not-No
    must = [(0, 'a', 1), (1, 'a', 2)]
    may = [(2, 'a', 3)]
    r = ('seq', ('star', ('lab', 'a')), ('lab', 'a'))
    lo_r, hi_r = rpq(must, r, 0), rpq(must + may, r, 0)
    for target in range(4):
        v = 'Y' if target in lo_r else ('U' if target in hi_r else 'N')
        print("  reaches(0, %d) via a+ : %s" % (target, v))
    assert bad == 0


# ---------------------------------------------------------------------------
# E3. Stratification checker
# ---------------------------------------------------------------------------
# A program is a list of rules (head, [(pred, polarity)]) where polarity is '+', '-', or 'agg'.
# Negation and aggregation must not appear in a cycle of the dependency graph.

def check_strat(rules):
    graph = {}
    for head, body in rules:
        graph.setdefault(head, [])
        for pred, pol in body:
            graph.setdefault(pred, [])
            graph[head].append((pred, pol))
    # Tarjan SCC
    idx, low, onstack, stack, comp, counter = {}, {}, set(), [], {}, [0]

    def strong(v):
        idx[v] = low[v] = counter[0]; counter[0] += 1
        stack.append(v); onstack.add(v)
        for w, _ in graph[v]:
            if w not in idx:
                strong(w); low[v] = min(low[v], low[w])
            elif w in onstack:
                low[v] = min(low[v], idx[w])
        if low[v] == idx[v]:
            while True:
                w = stack.pop(); onstack.discard(w); comp[w] = v
                if w == v:
                    break
    for v in list(graph):
        if v not in idx:
            strong(v)
    errors = []
    for head, body in rules:
        for pred, pol in body:
            if pol in ('-', 'agg') and comp[pred] == comp[head]:
                errors.append(cycle_path(graph, head, pred, comp))
    if errors:
        return None, errors
    # strata: longest path of non-positive edges over the condensation
    memo = {}

    def level(v):
        if v in memo:
            return memo[v]
        memo[v] = 0
        best = 0
        for w, pol in graph[v]:
            if comp[w] != comp[v]:
                best = max(best, level(w) + (1 if pol in ('-', 'agg') else 0))
        memo[v] = best
        return best
    return {v: level(v) for v in graph}, []


def cycle_path(graph, head, pred, comp):
    # BFS from pred back to head within the SCC
    target, prev, queue = head, {pred: None}, [pred]
    while queue:
        v = queue.pop(0)
        if v == target:
            break
        for w, _ in graph[v]:
            if comp[w] == comp[head] and w not in prev:
                prev[w] = v; queue.append(w)
    path, v = [], target
    while v is not None:
        path.append(v); v = prev.get(v)
    return "%s -not/agg-> %s ... back to %s via %s" % (head, pred, head, " <- ".join(path))


def e3():
    good = [
        ('orphan_req', [('requirement', '+'), ('cited', '-')]),
        ('cited', [('evidence', '+')]),
        ('reach', [('edge', '+')]),
        ('reach', [('reach', '+'), ('edge', '+')]),
        ('cyclic', [('reach', '+')]),
        ('free_node', [('node', '+'), ('cyclic', '-')]),
    ]
    bad = [
        ('p', [('q', '-')]),
        ('q', [('r', '+')]),
        ('r', [('p', '+')]),
    ]
    s, e = check_strat(good)
    print("E3 stratification: good program strata =", dict(sorted(s.items())), "errors =", e)
    s, e = check_strat(bad)
    print("E3 stratification: bad program rejected:", e[0] if e else "NOT REJECTED")
    assert not e == [] and s is None


# ---------------------------------------------------------------------------
# E4. Fix overlap and batch apply with recheck
# ---------------------------------------------------------------------------
import re

MARK = re.compile(r'\b(TODO|FIXME|XXX|HACK)\b[^\n]*')


def findings(text):
    return [(m.start(), m.end()) for m in MARK.finditer(text)]


def fixes_for(text):
    # fix: delete the marker comment tail. Each fix is a linear span rewrite (start, end, replacement).
    return [(s, e, '') for (s, e) in findings(text)]


def overlaps(fixes):
    fs = sorted(fixes)
    return [(a, b) for a, b in zip(fs, fs[1:]) if b[0] < a[1]]


def apply_batch(text, fixes):
    for s, e, r in sorted(fixes, reverse=True):
        text = text[:s] + r + text[e:]
    return text


def e4():
    text = "// TODO a\nfn a() {}\n// FIXME b\n"
    fx = fixes_for(text)
    print("E4 fixes found:", len(fx), "overlapping pairs:", overlaps(fx))
    out = apply_batch(text, fx)
    print("  after one batch, findings remaining:", len(findings(out)), "(idempotent fix postcondition holds)")
    clash = [(0, 5, 'x'), (3, 8, 'y')]
    print("  synthetic clash detected:", overlaps(clash))
    assert not findings(out) and overlaps(clash)


if __name__ == '__main__':
    which = sys.argv[1:] or ['E1', 'E2', 'E3', 'E4']
    for name, fn in (('E1', e1), ('E2', e2), ('E3', e3), ('E4', e4)):
        if name in which:
            fn()
            print()
