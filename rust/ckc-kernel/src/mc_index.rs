use crate::k2_term::{ENode, ENodeKind, ETermArena};
use ckc_spec::term::Term;
use vstd::prelude::*;

verus! {

// Contract mc D8 (amendment spike): bucket indices over the proposed model. A bucket only
// narrows the facts a lookup tries; the existing matchers still decide each one, so a lookup
// needs completeness alone: every fact a pattern can match sits in the bucket its key selects.
// Key = a hash of the term alone, read at most HD levels deep: equal terms ⇒ equal keys, so a
// deep or crafted term costs collisions (time), never a missed fact; no recursion past HD.
pub const HP: u64 = 2147483647;

pub const HD: u64 = 6;

// Fact argument positions with their own table (the schema's widest predicate has 7).
pub const AMAX: usize = 7;

pub open spec fn mixb(h: nat, b: u8) -> nat {
    (h * 257 + b as nat + 1) % (HP as nat)
}

pub open spec fn hbytes(h: nat, bs: Seq<u8>) -> nat
    decreases bs.len(),
{
    if bs.len() == 0 {
        h
    } else {
        mixb(hbytes(h, bs.drop_last()), bs.last())
    }
}

pub open spec fn mixn(h: nat, x: nat) -> nat {
    (h * 31 + x) % (HP as nat)
}

// th + hargs: lexicographic (depth, kind, length) ⇒ no structural measure on terms; no closure
// in the definition, so an unfolding meets the exec loop's fold term for term.
pub open spec fn hargs(h: nat, args: Seq<Term>, d: nat) -> nat
    decreases d, 1nat, args.len(),
{
    if args.len() == 0 {
        h
    } else {
        mixn(hargs(h, args.drop_last(), d), th(args.last(), d))
    }
}

pub open spec fn th(t: Term, d: nat) -> nat
    decreases d, 0nat, 0nat,
{
    if d == 0 {
        0
    } else {
        match t {
            Term::Var(_) => 1,
            Term::Int(n) => hbytes(2, ckc_spec::v1text::dec_bytes(n)),
            Term::Nil => 3,
            Term::Atom(b) => hbytes(4, b),
            Term::Comp(n, args) => hargs(hbytes(5, n), args, (d - 1) as nat),
        }
    }
}

fn hash_bytes(h0: u64, bs: &Vec<u8>) -> (h: u64)
    requires
        h0 < HP,
    ensures
        h < HP,
        h as nat == hbytes(h0 as nat, bs@),
{
    let mut h = h0;
    let mut i = 0usize;
    while i < bs.len()
        invariant
            h < HP,
            i <= bs@.len(),
            h as nat == hbytes(h0 as nat, bs@.take(i as int)),
        decreases bs.len() - i,
    {
        proof {
            assert(bs@.take(i as int + 1).drop_last() =~= bs@.take(i as int));
            assert(bs@.take(i as int + 1).last() == bs@[i as int]);
            assert(h * 257 <= 2147483646 * 257) by (nonlinear_arith)
                requires
                    h < 2147483647,
            ;
        }
        h = (h * 257 + bs[i] as u64 + 1) % HP;
        i += 1;
    }
    proof {
        assert(bs@.take(bs@.len() as int) =~= bs@);
    }
    h
}

fn mix(h: u64, x: u64) -> (o: u64)
    requires
        h < HP,
        x < HP,
    ensures
        o < HP,
        o as nat == mixn(h as nat, x as nat),
{
    proof {
        assert(h * 31 <= 2147483646 * 31) by (nonlinear_arith)
            requires
                h < 2147483647,
        ;
    }
    (h * 31 + x) % HP
}

// th(arena@[root], d), d levels deep at most.
pub fn term_hash(arena: &ETermArena, root: usize, d: u64) -> (h: u64)
    requires
        crate::k2_term::root_ok(arena, root),
    ensures
        h < HP,
        h as nat == th(arena@[root as int], d as nat),
    decreases d,
{
    if d == 0 {
        return 0;
    }
    proof {
        assert(crate::k2_term::node_ok(arena.nodes@, root as int));
        assert(arena@[root as int] == arena.nodes@[root as int].term@);
    }
    match &arena.nodes[root].kind {
        ENodeKind::Var { .. } => {
            proof {
                assert(arena@[root as int] is Var);
                assert(th(arena@[root as int], d as nat) == 1);
            }
            1
        },
        ENodeKind::Int { spelling, .. } => {
            proof {
                assert(arena@[root as int] is Int);
                assert(spelling@ == ckc_spec::v1text::dec_bytes(arena@[root as int]->Int_0));
                assert(th(arena@[root as int], d as nat) == hbytes(2, spelling@));
            }
            hash_bytes(2, spelling)
        },
        ENodeKind::Nil => {
            proof {
                assert(arena@[root as int] is Nil);
                assert(th(arena@[root as int], d as nat) == 3);
            }
            3
        },
        ENodeKind::Atom { name } => {
            proof {
                assert(arena@[root as int] is Atom);
                assert(name@ == arena@[root as int]->Atom_0);
                assert(th(arena@[root as int], d as nat) == hbytes(4, name@));
            }
            hash_bytes(4, name)
        },
        ENodeKind::Comp { name, child_roots, .. } => {
            let ghost args = crate::k2_term::child_terms(arena.nodes@, child_roots@);
            proof {
                assert(arena@[root as int] == Term::Comp(name@, args));
            }
            let mut h = hash_bytes(5, name);
            let mut q = 0usize;
            while q < child_roots.len()
                invariant
                    crate::k2_term::arena_ok(arena),
                    crate::k2_term::child_roots_valid(arena.nodes@, child_roots@),
                    args == crate::k2_term::child_terms(arena.nodes@, child_roots@),
                    d > 0,
                    h < HP,
                    q <= child_roots@.len(),
                    h as nat == hargs(hbytes(5, name@), args.take(q as int), (d - 1) as nat),
                decreases child_roots.len() - q,
            {
                proof {
                    assert(child_roots@[q as int] < arena.nodes@.len());
                }
                let x = term_hash(arena, child_roots[q], d - 1);
                proof {
                    assert(args.take(q as int + 1).drop_last() =~= args.take(q as int));
                    assert(args.take(q as int + 1).last() == args[q as int]);
                    assert(args[q as int] == arena@[child_roots@[q as int] as int]);
                    assert(h * 31 <= 2147483646 * 31) by (nonlinear_arith)
                        requires
                            h < 2147483647,
                    ;
                }
                h = (h * 31 + x) % HP;
                q += 1;
            }
            proof {
                assert(args.take(args.len() as int) =~= args);
            }
            h
        },
    }
}

// Chained buckets over entries 0..n: head[b] = 0 (empty) | 1 + its first entry; next[e] = 0
// (last) | 1 + the entry after e, a larger one ⇒ a chain lists its entries in increasing
// order (callers keep model order: the first failing item stays the full scan's).
pub struct EChains {
    pub head: Vec<usize>,
    pub next: Vec<usize>,
}

pub open spec fn chain(next: Seq<usize>, e: nat) -> Seq<nat>
    decreases next.len() + 1 - e,
{
    if e == 0 || e > next.len() {
        Seq::empty()
    } else {
        let n2 = next[e - 1] as nat;
        if e < n2 && n2 <= next.len() {
            seq![(e - 1) as nat] + chain(next, n2)
        } else {
            seq![(e - 1) as nat]
        }
    }
}

pub open spec fn next_wf(next: Seq<usize>) -> bool {
    forall|x: int|
        0 <= x < next.len() ==> #[trigger] next[x] == 0 || (x + 1 < next[x] && next[x]
            <= next.len())
}

pub open spec fn heads_wf(head: Seq<usize>, n: nat) -> bool {
    forall|b: int| 0 <= b < head.len() ==> #[trigger] head[b] <= n
}

pub open spec fn tab_ok(ch: &EChains, nb: usize, n: nat) -> bool {
    &&& ch.head@.len() == nb
    &&& ch.next@.len() == n
    &&& next_wf(ch.next@)
    &&& heads_wf(ch.head@, n)
}

pub open spec fn bucket(h: nat, nb: usize) -> int {
    (h % (nb as nat)) as int
}

pub open spec fn has(ch: &EChains, b: int, e: nat) -> bool {
    0 <= b < ch.head@.len() && chain(ch.next@, ch.head@[b] as nat).contains(e)
}

// Every entry of a chain is below n.
proof fn chain_bounded(next: Seq<usize>, e: nat, x: nat)
    requires
        chain(next, e).contains(x),
    ensures
        x < next.len(),
    decreases next.len() + 1 - e,
{
    let n2 = next[e - 1] as nat;
    if e < n2 && n2 <= next.len() {
        if x != (e - 1) as nat {
            assert(chain(next, n2).contains(x)) by {
                let q = choose|q: int| 0 <= q < chain(next, e).len() && chain(next, e)[q] == x;
                assert(q > 0);
                assert(chain(next, e)[q] == chain(next, n2)[q - 1]);
            }
            chain_bounded(next, n2, x);
        }
    }
}

// Chains starting past entry j never read next[j].
proof fn chain_frame(next: Seq<usize>, j: int, v: usize, e: nat)
    requires
        0 <= j < next.len(),
        e == 0 || e > j + 1,
    ensures
        chain(next.update(j, v), e) == chain(next, e),
    decreases next.len() + 1 - e,
{
    if e != 0 && e <= next.len() {
        let n2 = next[e - 1] as nat;
        assert(next.update(j, v)[e - 1] == next[e - 1]);
        if e < n2 && n2 <= next.len() {
            chain_frame(next, j, v, n2);
        }
    }
}

fn zeros(n: usize) -> (out: Vec<usize>)
    ensures
        out@.len() == n,
        forall|i: int| 0 <= i < n ==> #[trigger] out@[i] == 0,
{
    let mut out = Vec::new();
    while out.len() < n
        invariant
            out@.len() <= n,
            forall|i: int| 0 <= i < out@.len() ==> #[trigger] out@[i] == 0,
        decreases n - out.len(),
    {
        out.push(0);
    }
    out
}

// out[b] = the keys falling in bucket b (saturating): a choice heuristic, never a premise.
fn counts(keys: &Vec<Option<u64>>, nb: usize) -> (out: Vec<usize>)
    requires
        nb > 0,
    ensures
        out@.len() == nb,
{
    let mut out = zeros(nb);
    let mut j = 0usize;
    while j < keys.len()
        invariant
            out@.len() == nb,
            nb > 0,
            j <= keys@.len(),
        decreases keys.len() - j,
    {
        if let Some(h) = keys[j] {
            let b = (h % (nb as u64)) as usize;
            if out[b] < usize::MAX {
                let v = out[b] + 1;
                out.set(b, v);
            }
        }
        j += 1;
    }
    out
}

// keys[e] = Some(hash) ⇒ entry e lies in bucket hash % nb; None = entry left out.
pub fn build_chains(keys: &Vec<Option<u64>>, nb: usize) -> (out: EChains)
    requires
        nb > 0,
    ensures
        tab_ok(&out, nb, keys@.len() as nat),
        forall|e: int|
            0 <= e < keys@.len() && #[trigger] keys@[e] is Some ==> has(
                &out,
                bucket(keys@[e]->Some_0 as nat, nb),
                e as nat,
            ),
{
    let n = keys.len();
    let mut head = zeros(nb);
    let mut next = zeros(n);
    let mut j = n;
    proof {
        assert(next_wf(next@));
    }
    while j > 0
        invariant
            head@.len() == nb,
            next@.len() == n,
            n == keys@.len(),
            nb > 0,
            j <= n,
            next_wf(next@),
            forall|b: int|
                0 <= b < nb ==> #[trigger] head@[b] == 0 || (j < head@[b] && head@[b] <= n),
            forall|e: int|
                j <= e < n && #[trigger] keys@[e] is Some ==> has(
                    &EChains { head, next },
                    bucket(keys@[e]->Some_0 as nat, nb),
                    e as nat,
                ),
        decreases j,
    {
        j -= 1;
        if let Some(h) = keys[j] {
            let b = (h % (nb as u64)) as usize;
            let old = head[b];
            let ghost next0 = next@;
            let ghost head0 = head@;
            next.set(j, old);
            head.set(b, j + 1);
            proof {
                assert(b as int == bucket(h as nat, nb));
                assert(next_wf(next@)) by {
                    assert forall|x: int| 0 <= x < next@.len() implies #[trigger] next@[x] == 0 || (
                    x + 1 < next@[x] && next@[x] <= next@.len()) by {
                        if x != j {
                            assert(next@[x] == next0[x]);
                        }
                    }
                }
                assert(chain(next@, (j + 1) as nat) == seq![j as nat] + chain(next0, old as nat)
                    || (old == 0 && chain(next@, (j + 1) as nat) == seq![j as nat])) by {
                    chain_frame(next0, j as int, old, old as nat);
                }
                assert forall|e: int| j <= e < n && #[trigger] keys@[e] is Some implies has(
                    &EChains { head, next },
                    bucket(keys@[e]->Some_0 as nat, nb),
                    e as nat,
                ) by {
                    let be = bucket(keys@[e]->Some_0 as nat, nb);
                    if e == j {
                        assert(be == b as int);
                        assert(chain(next@, (j + 1) as nat)[0] == j as nat);
                    } else {
                        assert(chain(next0, head0[be] as nat).contains(e as nat));
                        if be == b as int {
                            assert(old != 0) by {
                                if old == 0 {
                                    assert(chain(next0, 0) =~= Seq::<nat>::empty());
                                }
                            }
                            chain_frame(next0, j as int, old, old as nat);
                            let q = choose|q: int|
                                0 <= q < chain(next0, old as nat).len() && chain(
                                    next0,
                                    old as nat,
                                )[q] == e as nat;
                            assert(chain(next@, (j + 1) as nat)[q + 1] == e as nat);
                        } else {
                            assert(head@[be] == head0[be]);
                            chain_frame(next0, j as int, old, head0[be] as nat);
                        }
                    }
                }
            }
        }
    }
    proof {
        assert(heads_wf(head@, n as nat));
    }
    EChains { head, next }
}

// The entries of bucket b, in chain (= increasing) order.
pub fn bucket_list(ch: &EChains, b: usize) -> (out: Vec<usize>)
    requires
        b < ch.head@.len(),
        next_wf(ch.next@),
        heads_wf(ch.head@, ch.next@.len()),
    ensures
        forall|e: nat|
            chain(ch.next@, ch.head@[b as int] as nat).contains(e) ==> out@.contains(e as usize),
        forall|q: int| 0 <= q < out@.len() ==> #[trigger] out@[q] < ch.next@.len(),
{
    let ghost all = chain(ch.next@, ch.head@[b as int] as nat);
    let mut out: Vec<usize> = Vec::new();
    let mut e = ch.head[b];
    while e != 0
        invariant
            next_wf(ch.next@),
            e <= ch.next@.len(),
            all == chain(ch.next@, ch.head@[b as int] as nat),
            forall|x: nat|
                all.contains(x) ==> out@.contains(x as usize) || chain(ch.next@, e as nat).contains(
                    x,
                ),
            forall|q: int| 0 <= q < out@.len() ==> #[trigger] out@[q] < ch.next@.len(),
        decreases
                if e == 0 {
                    0
                } else {
                    ch.next@.len() + 1 - e
                },
    {
        let x = e - 1;
        let ghost before = out@;
        let ghost e0 = e as nat;
        out.push(x);
        e = ch.next[x];
        proof {
            assert(chain(ch.next@, e0) == seq![x as nat] + chain(ch.next@, e as nat) || (e == 0
                && chain(ch.next@, e0) == seq![x as nat]));
            assert forall|y: nat| all.contains(y) implies out@.contains(y as usize) || chain(
                ch.next@,
                e as nat,
            ).contains(y) by {
                if !before.contains(y as usize) {
                    assert(chain(ch.next@, e0).contains(y));
                    if y == x as nat {
                        assert(out@[out@.len() - 1] == x);
                    } else if e != 0 {
                        let q = choose|q: int|
                            0 <= q < chain(ch.next@, e0).len() && chain(ch.next@, e0)[q] == y;
                        assert(q > 0);
                        assert(chain(ch.next@, e as nat)[q - 1] == y);
                    }
                } else {
                    let q = choose|q: int| 0 <= q < before.len() && before[q] == y as usize;
                    assert(out@[q] == y as usize);
                }
            }
        }
    }
    out
}

// roots[j] holds terms[j].
pub open spec fn roots_hold(nodes: Seq<ENode>, roots: Seq<usize>, terms: Seq<Term>) -> bool {
    &&& roots.len() == terms.len()
    &&& forall|j: int|
        0 <= j < roots.len() ==> #[trigger] roots[j] < nodes.len() && nodes[roots[j] as int].term@
            == terms[j]
}

// A table over terms[0..n] keyed by th(term, HD).
pub struct ERootTable {
    pub nb: usize,
    pub ch: EChains,
}

pub open spec fn rtab_ok(terms: Seq<Term>, t: &ERootTable) -> bool {
    &&& t.nb > 0
    &&& tab_ok(&t.ch, t.nb, terms.len())
    &&& forall|j: int|
        0 <= j < terms.len() ==> #[trigger] has(
            &t.ch,
            bucket(th(terms[j], HD as nat), t.nb),
            j as nat,
        )
}

pub fn build_rtab(arena: &ETermArena, roots: &Vec<usize>, Ghost(terms): Ghost<Seq<Term>>) -> (t:
    ERootTable)
    requires
        crate::k2_term::arena_ok(arena),
        roots_hold(arena.nodes@, roots@, terms),
    ensures
        rtab_ok(terms, &t),
{
    let mut keys: Vec<Option<u64>> = Vec::new();
    let mut j = 0usize;
    while j < roots.len()
        invariant
            crate::k2_term::arena_ok(arena),
            roots_hold(arena.nodes@, roots@, terms),
            j <= roots@.len(),
            keys@.len() == j,
            forall|e: int|
                0 <= e < j ==> (#[trigger] keys@[e]) is Some && keys@[e]->Some_0 as nat == th(
                    terms[e],
                    HD as nat,
                ),
        decreases roots.len() - j,
    {
        proof {
            assert(roots@[j as int] < arena.nodes@.len());
            assert(arena@[roots@[j as int] as int] == terms[j as int]);
        }
        let h = term_hash(arena, roots[j], HD);
        keys.push(Some(h));
        j += 1;
    }
    let nb = if roots.len() == 0 {
        1
    } else {
        roots.len()
    };
    let ch = build_chains(&keys, nb);
    proof {
        assert forall|e: int| 0 <= e < terms.len() implies #[trigger] has(
            &ch,
            bucket(th(terms[e], HD as nat), nb),
            e as nat,
        ) by {
            assert(keys@[e] is Some);
        }
    }
    ERootTable { nb, ch }
}

// Every position whose term equals arena@[root] is in the result.
pub fn rtab_find(
    arena: &ETermArena,
    t: &ERootTable,
    Ghost(terms): Ghost<Seq<Term>>,
    root: usize,
) -> (out: Vec<usize>)
    requires
        crate::k2_term::root_ok(arena, root),
        rtab_ok(terms, t),
    ensures
        forall|j: int|
            0 <= j < terms.len() && #[trigger] terms[j] == arena@[root as int] ==> out@.contains(
                j as usize,
            ),
        forall|q: int| 0 <= q < out@.len() ==> #[trigger] out@[q] < terms.len(),
{
    let h = term_hash(arena, root, HD);
    let b = (h % (t.nb as u64)) as usize;
    proof {
        assert(b as int == bucket(h as nat, t.nb));
    }
    let out = bucket_list(&t.ch, b);
    proof {
        assert forall|j: int|
            0 <= j < terms.len() && #[trigger] terms[j]
                == arena@[root as int] implies out@.contains(j as usize) by {
            assert(has(&t.ch, bucket(th(terms[j], HD as nat), t.nb), j as nat));
        }
    }
    out
}

pub open spec fn arg_of(t: Term, p: int) -> Option<Term> {
    match t {
        Term::Comp(_, a) => if 0 <= p < a.len() {
            Some(a[p])
        } else {
            None
        },
        _ => None,
    }
}

// The model's tables: whole facts (rtab), functors (th at depth 1), argument positions < AMAX
// (key = mixn(functor key, th of the argument) ⇒ a bucket holds one predicate's facts).
pub struct EMcIndex {
    pub whole: ERootTable,
    pub functor: EChains,
    pub args: Vec<EChains>,
    // acnt[p][b] = the size of argument bucket b at p: picks the bucket, never a premise.
    pub acnt: Vec<Vec<usize>>,
}

pub open spec fn index_ok(ms: Seq<Term>, x: &EMcIndex) -> bool {
    &&& rtab_ok(ms, &x.whole)
    &&& tab_ok(&x.functor, x.whole.nb, ms.len())
    &&& x.args@.len() == AMAX
    &&& forall|p: int| 0 <= p < AMAX ==> #[trigger] tab_ok(&x.args@[p], x.whole.nb, ms.len())
    &&& forall|i: int|
        0 <= i < ms.len() ==> #[trigger] has(&x.functor, bucket(th(ms[i], 1), x.whole.nb), i as nat)
    &&& forall|i: int, p: int|
        0 <= i < ms.len() && 0 <= p < AMAX && (#[trigger] arg_of(ms[i], p)) is Some ==> has(
            &x.args@[p],
            bucket(mixn(th(ms[i], 1), th(arg_of(ms[i], p)->Some_0, HD as nat)), x.whole.nb),
            i as nat,
        )
}

fn functor_keys(arena: &ETermArena, facts: &Vec<usize>, Ghost(ms): Ghost<Seq<Term>>) -> (keys: Vec<
    Option<u64>,
>)
    requires
        crate::k2_term::arena_ok(arena),
        roots_hold(arena.nodes@, facts@, ms),
    ensures
        keys@.len() == ms.len(),
        forall|i: int|
            0 <= i < ms.len() ==> (#[trigger] keys@[i]) is Some && keys@[i]->Some_0 as nat == th(
                ms[i],
                1,
            ),
{
    let mut keys: Vec<Option<u64>> = Vec::new();
    let mut i = 0usize;
    while i < facts.len()
        invariant
            crate::k2_term::arena_ok(arena),
            roots_hold(arena.nodes@, facts@, ms),
            i <= facts@.len(),
            keys@.len() == i,
            forall|e: int|
                0 <= e < i ==> (#[trigger] keys@[e]) is Some && keys@[e]->Some_0 as nat == th(
                    ms[e],
                    1,
                ),
        decreases facts.len() - i,
    {
        proof {
            assert(facts@[i as int] < arena.nodes@.len());
            assert(arena@[facts@[i as int] as int] == ms[i as int]);
        }
        let h = term_hash(arena, facts[i], 1);
        keys.push(Some(h));
        i += 1;
    }
    keys
}

fn arg_keys(arena: &ETermArena, facts: &Vec<usize>, Ghost(ms): Ghost<Seq<Term>>, p: usize) -> (keys:
    Vec<Option<u64>>)
    requires
        crate::k2_term::arena_ok(arena),
        roots_hold(arena.nodes@, facts@, ms),
    ensures
        keys@.len() == ms.len(),
        forall|i: int|
            0 <= i < ms.len() && (#[trigger] arg_of(ms[i], p as int)) is Some ==> keys@[i] is Some
                && keys@[i]->Some_0 as nat == mixn(
                th(ms[i], 1),
                th(arg_of(ms[i], p as int)->Some_0, HD as nat),
            ),
{
    let mut keys: Vec<Option<u64>> = Vec::new();
    let mut i = 0usize;
    while i < facts.len()
        invariant
            crate::k2_term::arena_ok(arena),
            roots_hold(arena.nodes@, facts@, ms),
            i <= facts@.len(),
            keys@.len() == i,
            forall|e: int|
                0 <= e < i && (#[trigger] arg_of(ms[e], p as int)) is Some ==> keys@[e] is Some
                    && keys@[e]->Some_0 as nat == mixn(
                    th(ms[e], 1),
                    th(arg_of(ms[e], p as int)->Some_0, HD as nat),
                ),
        decreases facts.len() - i,
    {
        let r = facts[i];
        proof {
            assert(r < arena.nodes@.len());
            assert(arena.nodes@[r as int].term@ == ms[i as int]);
            assert(crate::k2_term::node_ok(arena.nodes@, r as int));
        }
        let k = match &arena.nodes[r].kind {
            ENodeKind::Comp { child_roots, .. } => {
                if p < child_roots.len() {
                    proof {
                        assert(child_roots@[p as int] < arena.nodes@.len());
                        assert(arg_of(ms[i as int], p as int) == Some(
                            arena@[child_roots@[p as int] as int],
                        ));
                        assert(arena@[r as int] == ms[i as int]);
                    }
                    let fh = term_hash(arena, r, 1);
                    let ah = term_hash(arena, child_roots[p], HD);
                    Some(mix(fh, ah))
                } else {
                    proof {
                        assert(arg_of(ms[i as int], p as int) is None);
                    }
                    None
                }
            },
            _ => {
                proof {
                    assert(!(ms[i as int] is Comp));
                    assert(arg_of(ms[i as int], p as int) is None);
                }
                None
            },
        };
        keys.push(k);
        i += 1;
    }
    keys
}

pub fn build_index(arena: &ETermArena, facts: &Vec<usize>, Ghost(ms): Ghost<Seq<Term>>) -> (x:
    EMcIndex)
    requires
        crate::k2_term::arena_ok(arena),
        roots_hold(arena.nodes@, facts@, ms),
    ensures
        index_ok(ms, &x),
{
    let whole = build_rtab(arena, facts, Ghost(ms));
    let nb = whole.nb;
    let fk = functor_keys(arena, facts, Ghost(ms));
    let functor = build_chains(&fk, nb);
    proof {
        assert forall|i: int| 0 <= i < ms.len() implies #[trigger] has(
            &functor,
            bucket(th(ms[i], 1), nb),
            i as nat,
        ) by {
            assert(fk@[i] is Some);
        }
    }
    let mut args: Vec<EChains> = Vec::new();
    let mut acnt: Vec<Vec<usize>> = Vec::new();
    let mut p = 0usize;
    while p < AMAX
        invariant
            crate::k2_term::arena_ok(arena),
            roots_hold(arena.nodes@, facts@, ms),
            nb == whole.nb,
            nb > 0,
            p <= AMAX,
            args@.len() == p,
            forall|q: int| 0 <= q < p ==> #[trigger] tab_ok(&args@[q], nb, ms.len()),
            forall|i: int, q: int|
                0 <= i < ms.len() && 0 <= q < p && (#[trigger] arg_of(ms[i], q)) is Some ==> has(
                    &args@[q],
                    bucket(mixn(th(ms[i], 1), th(arg_of(ms[i], q)->Some_0, HD as nat)), nb),
                    i as nat,
                ),
        decreases AMAX - p,
    {
        let ak = arg_keys(arena, facts, Ghost(ms), p);
        let ch = build_chains(&ak, nb);
        acnt.push(counts(&ak, nb));
        let ghost before = args@;
        args.push(ch);
        proof {
            assert forall|i: int, q: int|
                0 <= i < ms.len() && 0 <= q < p + 1 && (#[trigger] arg_of(
                    ms[i],
                    q,
                )) is Some implies has(
                &args@[q],
                bucket(mixn(th(ms[i], 1), th(arg_of(ms[i], q)->Some_0, HD as nat)), nb),
                i as nat,
            ) by {
                if q == p {
                    assert(ak@[i] is Some);
                } else {
                    assert(args@[q] == before[q]);
                }
            }
            assert forall|q: int| 0 <= q < p + 1 implies #[trigger] tab_ok(
                &args@[q],
                nb,
                ms.len(),
            ) by {
                if q < p {
                    assert(args@[q] == before[q]);
                }
            }
        }
        p += 1;
    }
    EMcIndex { whole, functor, args, acnt }
}

// th at depth 0 is constant ⇒ hargs at depth 0 reads only the length.
proof fn hargs_zero(h: nat, a: Seq<Term>, b: Seq<Term>)
    requires
        a.len() == b.len(),
    ensures
        hargs(h, a, 0) == hargs(h, b, 0),
    decreases a.len(),
{
    if a.len() > 0 {
        hargs_zero(h, a.drop_last(), b.drop_last());
        assert(th(a.last(), 0) == 0);
        assert(th(b.last(), 0) == 0);
        assert(hargs(h, a, 0) == mixn(hargs(h, a.drop_last(), 0), th(a.last(), 0)));
        assert(hargs(h, b, 0) == mixn(hargs(h, b.drop_last(), 0), th(b.last(), 0)));
    }
}

// Every model fact an instance of the pattern arena@[root] under an extension of tb can equal.
pub fn candidates(
    arena: &ETermArena,
    Ghost(ms): Ghost<Seq<Term>>,
    x: &EMcIndex,
    root: usize,
    sub: &Vec<Option<usize>>,
    Ghost(tb): Ghost<Map<nat, Term>>,
) -> (out: Vec<usize>)
    requires
        crate::k2_term::arena_ok(arena),
        root < arena.nodes@.len(),
        arena@[root as int] is Comp,
        index_ok(ms, x),
        crate::mc_subst::sub_ok(arena.nodes@, sub@, tb),
    ensures
        forall|q: int| 0 <= q < out@.len() ==> #[trigger] out@[q] < ms.len(),
        forall|i: int, t3: Map<nat, Term>|
            #![trigger ms[i], ckc_spec::model::apply(arena@[root as int], t3)]
            0 <= i < ms.len() && crate::mc_subst::extends(t3, tb) && ms[i]
                == ckc_spec::model::apply(arena@[root as int], t3) ==> out@.contains(i as usize),
{
    proof {
        assert(crate::k2_term::node_ok(arena.nodes@, root as int));
    }
    let nb = x.whole.nb;
    let ghost l = arena@[root as int];
    match &arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => {
            let ghost largs = crate::k2_term::child_terms(arena.nodes@, child_roots@);
            proof {
                assert(l == Term::Comp(name@, largs));
            }
            let fh = term_hash(arena, root, 1);
            let mut best: Option<(usize, usize)> = None;
            let mut bestc: usize = 0;
            let mut p = 0usize;
            while p < child_roots.len() && p < AMAX
                invariant
                    crate::k2_term::arena_ok(arena),
                    crate::k2_term::child_roots_valid(arena.nodes@, child_roots@),
                    largs == crate::k2_term::child_terms(arena.nodes@, child_roots@),
                    l == Term::Comp(name@, largs),
                    l == arena@[root as int],
                    index_ok(ms, x),
                    nb == x.whole.nb,
                    fh < HP,
                    fh as nat == th(l, 1),
                    crate::mc_subst::sub_ok(arena.nodes@, sub@, tb),
                    p <= child_roots@.len(),
                    best matches Some((bp, bb)) ==> {
                        &&& bp < AMAX
                        &&& bb < nb
                        &&& forall|i: int, t3: Map<nat, Term>|
                            #![trigger ms[i], ckc_spec::model::apply(l, t3)]
                            0 <= i < ms.len() && crate::mc_subst::extends(t3, tb) && ms[i]
                                == ckc_spec::model::apply(l, t3) ==> has(
                                &x.args@[bp as int],
                                bb as int,
                                i as nat,
                            )
                    },
                decreases child_roots.len() - p,
            {
                let c = child_roots[p];
                proof {
                    assert(c < arena.nodes@.len());
                    assert(largs[p as int] == arena@[c as int]);
                    assert(crate::k2_term::node_ok(arena.nodes@, c as int));
                }
                // key = th of the argument every matching instance carries at p, when it is fixed
                let key: Option<u64> = if crate::k2_walk::ground_root(arena, c) {
                    Some(term_hash(arena, c, HD))
                } else {
                    match &arena.nodes[c].kind {
                        ENodeKind::Var { key, .. } => {
                            if *key < sub.len() {
                                match sub[*key] {
                                    Some(v) => {
                                        proof {
                                            assert(tb.contains_key(*key as nat));
                                            assert(v < arena.nodes@.len());
                                        }
                                        Some(term_hash(arena, v, HD))
                                    },
                                    None => None,
                                }
                            } else {
                                None
                            }
                        },
                        _ => None,
                    }
                };
                if let Some(h0) = key {
                    let h = mix(fh, h0);
                    let b = (h % (nb as u64)) as usize;
                    proof {
                        assert(b as int == bucket(h as nat, nb));
                        assert(tab_ok(&x.args@[p as int], nb, ms.len()));
                    }
                    proof {
                        assert forall|i: int, t3: Map<nat, Term>|
                            #![trigger ms[i], ckc_spec::model::apply(l, t3)]
                            0 <= i < ms.len() && crate::mc_subst::extends(t3, tb) && ms[i]
                                == ckc_spec::model::apply(l, t3) implies has(
                            &x.args@[p as int],
                            b as int,
                            i as nat,
                        ) by {
                            crate::mc_subst::apply_all_index(largs, t3);
                            let ai = ckc_spec::model::apply(largs[p as int], t3);
                            assert(arg_of(ms[i], p as int) == Some(ai));
                            if crate::k2_term::node_ok(arena.nodes@, c as int)
                                && ckc_spec::term::ground(arena@[c as int]) {
                            }
                            if ckc_spec::term::ground(largs[p as int]) {
                                crate::mc_subst::apply_of_ground(largs[p as int], t3);
                                assert(ai == arena@[c as int]);
                            } else {
                                let k = arena@[c as int]->Var_0;
                                assert(arena@[c as int] == Term::Var(k));
                                assert(tb.contains_key(k));
                                assert(ai == tb[k]);
                                assert(tb[k] == arena@[sub@[k as int]->Some_0 as int]);
                            }
                            assert(th(ai, HD as nat) == h0 as nat);
                            let aa = ckc_spec::model::apply_all(largs, t3);
                            assert(ms[i] == Term::Comp(name@, aa));
                            hargs_zero(hbytes(5, name@), aa, largs);
                            assert(th(ms[i], 1) == th(l, 1));
                            assert(has(&x.args@[p as int], bucket(h as nat, nb), i as nat));
                        }
                    }
                    let c = if p < x.acnt.len() && b < x.acnt[p].len() {
                        x.acnt[p][b]
                    } else {
                        usize::MAX
                    };
                    let better = match best {
                        None => true,
                        Some(_) => c < bestc,
                    };
                    if better {
                        best = Some((p, b));
                        bestc = c;
                    }
                }
                p += 1;
            }
            match best {
                Some((bp, bb)) => {
                    proof {
                        assert(tab_ok(&x.args@[bp as int], nb, ms.len()));
                    }
                    let list = bucket_list(&x.args[bp], bb);
                    proof {
                        assert forall|i: int, t3: Map<nat, Term>|
                            #![trigger ms[i], ckc_spec::model::apply(l, t3)]
                            0 <= i < ms.len() && crate::mc_subst::extends(t3, tb) && ms[i]
                                == ckc_spec::model::apply(l, t3) implies list@.contains(
                            i as usize,
                        ) by {
                            assert(has(&x.args@[bp as int], bb as int, i as nat));
                        }
                    }
                    list
                },
                None => {
                    let h = fh;
                    let b = (h % (nb as u64)) as usize;
                    proof {
                        assert(b as int == bucket(h as nat, nb));
                    }
                    let list = bucket_list(&x.functor, b);
                    proof {
                        assert forall|i: int, t3: Map<nat, Term>|
                            #![trigger ms[i], ckc_spec::model::apply(arena@[root as int], t3)]
                            0 <= i < ms.len() && crate::mc_subst::extends(t3, tb) && ms[i]
                                == ckc_spec::model::apply(
                                arena@[root as int],
                                t3,
                            ) implies list@.contains(i as usize) by {
                            crate::mc_subst::apply_all_index(largs, t3);
                            let aa = ckc_spec::model::apply_all(largs, t3);
                            assert(ms[i] == Term::Comp(name@, aa));
                            hargs_zero(hbytes(5, name@), aa, largs);
                            assert(th(ms[i], 1) == th(l, 1));
                            assert(has(&x.functor, bucket(th(ms[i], 1), nb), i as nat));
                        }
                    }
                    list
                },
            }
        },
        _ => {
            proof {
                assert(!(arena@[root as int] is Comp));
            }
            Vec::new()
        },
    }
}

} // verus!
