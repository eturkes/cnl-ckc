// Clause index (contract cix3): the K2 engine's candidate clauses through one map
// token -> posting list. A token names a predicate, or one argument of it with the key of the
// clause head's argument there. A key is a function of the term, so different keys = different
// terms, and every clause a lookup skips makes the spec's `unify` fail: `call` sees the spec's
// result. A key or token collision lengthens a list, never drops a clause.
use crate::k2_db::EDb;
use crate::k2_engine::{EClause, literal_matches, max_var_root};
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{
    clash_intro, clause_valid, clause_view, db_valid, db_view, max_var_count, node_comp_model,
    rigid_clash, root_terms, roots_valid,
};
#[cfg(verus_keep_ghost)]
use crate::k2_rewrite::nvars_item;
use crate::k2_term::{ENodeKind, ETermArena};
#[cfg(verus_keep_ghost)]
use crate::k2_term::{arena_ok, child_terms, node_ok, root_ok};
use crate::ord_map::OrdMap;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::{args_of, lit_fa, nvars, nvars_all};
use ckc_spec::term::Term;
use ckc_spec::v1text::DocClause;
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::dec_bytes;
use vstd::prelude::*;

verus! {

broadcast use {vstd::seq::group_seq_axioms, vstd::seq_lib::group_seq_properties};
// --- keys (D1) ---

pub open spec fn mix(h: u64, b: u64) -> u64 {
    vstd::wrapping::u64_specs::wrapping_add(
        vstd::wrapping::u64_specs::wrapping_mul(h, 1099511628211),
        b,
    )
}

pub open spec fn fold_bytes(s: Seq<u8>, h: u64) -> u64
    decreases s.len(),
{
    if s.len() == 0 {
        h
    } else {
        fold_bytes(s.drop_first(), mix(h, s[0] as u64))
    }
}

pub open spec fn wrap64(n: nat) -> u64 {
    (n % 0x1_0000_0000_0000_0000) as u64
}

pub open spec fn atomic_fold(t: Term, h: u64) -> u64 {
    match t {
        Term::Atom(name) => fold_bytes(name, h),
        Term::Int(n) => fold_bytes(dec_bytes(n), h),
        _ => h,
    }
}

// The leaf bytes of an argument a key reads: a compound gives its name + its first argument alone.
pub open spec fn leaf_fold(t: Term, h: u64) -> u64 {
    match t {
        Term::Comp(name, args) => if args.len() > 0 {
            atomic_fold(args[0], fold_bytes(name, h))
        } else {
            fold_bytes(name, h)
        },
        _ => atomic_fold(t, h),
    }
}

pub open spec fn args_fold(ts: Seq<Term>, h: u64) -> u64
    decreases ts.len(),
{
    if ts.len() == 0 {
        h
    } else {
        args_fold(ts.drop_first(), leaf_fold(ts[0], mix(h, 0)))
    }
}

// The arguments a compound's key reads: the first four, so an identity's variable list stays out.
pub open spec fn key_args(args: Seq<Term>) -> Seq<Term> {
    args.take(
        if args.len() < 4 {
            args.len() as int
        } else {
            4
        },
    )
}

pub open spec fn closed_terms(ts: Seq<Term>) -> bool {
    forall|i: int| 0 <= i < ts.len() ==> nvars(#[trigger] ts[i]) == 0
}

pub open spec fn key_of(t: Term) -> Option<u64> {
    match t {
        Term::Var(_) => None,
        Term::Atom(name) => Some(fold_bytes(name, 1)),
        Term::Int(n) => Some(fold_bytes(dec_bytes(n), 3)),
        Term::Nil => Some(5),
        Term::Comp(name, args) => if closed_terms(key_args(args)) {
            Some(args_fold(key_args(args), fold_bytes(name, wrap64(args.len() + 7))))
        } else {
            None
        },
    }
}

// --- key law (D2) ---
proof fn ground_differ(a: Term, b: Term)
    requires
        nvars(a) == 0,
        nvars(b) == 0,
        a != b,
    ensures
        rigid_clash((a, b)),
    decreases a,
{
    reveal_with_fuel(nvars, 1);
    reveal_with_fuel(rigid_clash, 1);
    match (a, b) {
        (Term::Comp(n, xs), Term::Comp(m, ys)) => {
            if n == m && xs.len() == ys.len() {
                if forall|i: int| 0 <= i < xs.len() ==> xs[i] == ys[i] {
                    assert(xs =~= ys);
                }
                let i = choose|i: int| 0 <= i < xs.len() && xs[i] != ys[i];
                nvars_item(xs, i);
                nvars_item(ys, i);
                ground_differ(xs[i], ys[i]);
                clash_intro(n, xs, ys, i);
            }
        },
        _ => {},
    }
}

pub proof fn key_clash(a: Term, b: Term)
    requires
        key_of(a) is Some,
        key_of(b) is Some,
        key_of(a) != key_of(b),
    ensures
        rigid_clash((a, b)),
{
    reveal_with_fuel(rigid_clash, 1);
    match (a, b) {
        (Term::Comp(n, xs), Term::Comp(m, ys)) => {
            if n == m && xs.len() == ys.len() {
                let read = key_args(xs);
                let other = key_args(ys);
                if forall|i: int| 0 <= i < read.len() ==> read[i] == other[i] {
                    assert(read =~= other);
                }
                let i = choose|i: int| 0 <= i < read.len() && read[i] != other[i];
                assert(read[i] == xs[i] && other[i] == ys[i]);
                ground_differ(xs[i], ys[i]);
                clash_intro(n, xs, ys, i);
            }
        },
        _ => {},
    }
}

// --- candidates (D3) ---
pub open spec fn compatible(goal: Term, head: Term) -> bool {
    key_of(goal) is None || key_of(head) is None || key_of(goal) == key_of(head)
}

pub open spec fn candidate(c: DocClause, name: Seq<u8>, args: Seq<Term>) -> bool {
    &&& lit_fa(c.head) == Some((name, args.len()))
    &&& forall|a: int| 0 <= a < args.len() ==> #[trigger] compatible(args[a], args_of(c.head)[a])
}

// --- tokens + posting lists (D4) ---
pub open spec fn pred_token(name: Seq<u8>, arity: nat) -> u64 {
    fold_bytes(name, wrap64(arity + 1))
}

pub open spec fn arg_token(pred: u64, a: nat, key: Option<u64>) -> u64 {
    match key {
        None => mix(mix(pred, wrap64(a + 1)), 0),
        Some(h) => mix(mix(mix(pred, wrap64(a + 1)), 1), h),
    }
}

pub open spec fn head_token(c: DocClause, a: int) -> u64 {
    let args = args_of(c.head);
    arg_token(pred_token((lit_fa(c.head)->0).0, args.len()), a as nat, key_of(args[a]))
}

pub open spec fn carries(c: DocClause, h: u64) -> bool {
    &&& lit_fa(c.head) is Some
    &&& {
        ||| h == pred_token((lit_fa(c.head)->0).0, args_of(c.head).len())
        ||| exists|a: int| 0 <= a < args_of(c.head).len() && h == #[trigger] head_token(c, a)
    }
}

pub struct EClauseIndex {
    pub lists: OrdMap<u64, Vec<usize>>,
}

pub open spec fn posting(ix: EClauseIndex, h: u64) -> Seq<usize> {
    if ix.lists@.contains_key(h) {
        ix.lists@[h]@
    } else {
        Seq::empty()
    }
}

pub open spec fn increasing(s: Seq<usize>) -> bool {
    forall|i: int, j: int| 0 <= i < j < s.len() ==> s[i] < s[j]
}

// Clause k belongs to the list of token h once the first n clauses are listed, and clause n's own
// tokens in part (`now` = token h already).
pub open spec fn member(b: Seq<DocClause>, n: nat, h: u64, now: bool, k: int) -> bool {
    ||| 0 <= k < n && carries(b[k], h)
    ||| now && k == n
}

pub open spec fn posted(list: Seq<usize>, b: Seq<DocClause>, n: nat, h: u64, now: bool) -> bool {
    &&& increasing(list)
    &&& forall|i: int| 0 <= i < list.len() ==> member(b, n, h, now, #[trigger] list[i] as int)
    &&& forall|k: int| #[trigger] member(b, n, h, now, k) ==> list.contains(k as usize)
}

pub open spec fn index_part(ix: EClauseIndex, b: Seq<DocClause>, n: nat, done: Set<u64>) -> bool {
    &&& n <= b.len() <= usize::MAX
    &&& forall|h: u64| posted(#[trigger] posting(ix, h), b, n, h, done.contains(h))
}

// Every posting list strictly increasing + exact over `b`.
pub open spec fn index_over(ix: EClauseIndex, b: Seq<DocClause>) -> bool {
    index_part(ix, b, b.len(), Set::empty())
}

// The index covers db[front..]; the positions below `front` (an obligation's witness facts) are
// scanned directly.
pub open spec fn index_valid(ix: EClauseIndex, db: Seq<DocClause>, front: nat) -> bool {
    front <= db.len() && index_over(ix, db.skip(front as int))
}

// --- exec keys + tokens ---
pub fn mix_exec(h: u64, b: u64) -> (r: u64)
    ensures
        r == mix(h, b),
{
    h.wrapping_mul(1099511628211).wrapping_add(b)
}

pub fn fold_exec(bytes: &Vec<u8>, seed: u64) -> (h: u64)
    ensures
        h == fold_bytes(bytes@, seed),
{
    let mut h = seed;
    let mut i = 0usize;
    while i < bytes.len()
        invariant
            i <= bytes.len(),
            fold_bytes(bytes@, seed) == fold_bytes(bytes@.skip(i as int), h),
        decreases bytes.len() - i,
    {
        proof {
            assert(bytes@.skip(i as int).drop_first() =~= bytes@.skip(i as int + 1));
            assert(bytes@.skip(i as int)[0] == bytes@[i as int]);
        }
        h = mix_exec(h, bytes[i] as u64);
        i += 1;
    }
    proof {
        assert(bytes@.skip(i as int) =~= Seq::<u8>::empty());
    }
    h
}

fn atomic_exec(arena: &ETermArena, root: usize, h: u64) -> (r: u64)
    requires
        root_ok(arena, root),
    ensures
        r == atomic_fold(arena@[root as int], h),
{
    proof {
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Atom { name } => fold_exec(name, h),
        ENodeKind::Int { spelling, .. } => fold_exec(spelling, h),
        _ => h,
    }
}

fn leaf_exec(arena: &ETermArena, root: usize, h: u64) -> (r: u64)
    requires
        root_ok(arena, root),
    ensures
        r == leaf_fold(arena@[root as int], h),
{
    proof {
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => {
            proof {
                node_comp_model(arena.nodes@, root as int, name@, child_roots@);
                reveal(roots_valid);
            }
            let g = fold_exec(name, h);
            if child_roots.len() > 0 {
                atomic_exec(arena, child_roots[0], g)
            } else {
                g
            }
        },
        _ => atomic_exec(arena, root, h),
    }
}

pub fn node_key(arena: &ETermArena, root: usize) -> (key: Option<u64>)
    requires
        root_ok(arena, root),
    ensures
        key == key_of(arena@[root as int]),
{
    proof {
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Var { .. } => None,
        ENodeKind::Nil => Some(5),
        ENodeKind::Atom { name } => Some(fold_exec(name, 1)),
        ENodeKind::Int { spelling, .. } => Some(fold_exec(spelling, 3)),
        ENodeKind::Comp { name, child_roots, .. } => {
            let ghost args = child_terms(arena.nodes@, child_roots@);
            let ghost read = key_args(args);
            proof {
                node_comp_model(arena.nodes@, root as int, name@, child_roots@);
                reveal(roots_valid);
            }
            let k = if child_roots.len() < 4 {
                child_roots.len()
            } else {
                4
            };
            let mut i = 0usize;
            while i < k
                invariant
                    arena_ok(arena),
                    roots_valid(arena.nodes@, child_roots@),
                    args == child_terms(arena.nodes@, child_roots@),
                    arena@[root as int] == Term::Comp(name@, args),
                    read == key_args(args),
                    k == read.len(),
                    k <= child_roots.len(),
                    i <= k,
                    forall|j: int| 0 <= j < i ==> nvars(#[trigger] read[j]) == 0,
                decreases k - i,
            {
                proof {
                    reveal(roots_valid);
                    assert(read[i as int] == arena@[child_roots@[i as int] as int]);
                }
                if max_var_root(arena, child_roots[i]).is_some() {
                    proof {
                        assert(nvars(read[i as int]) != 0);
                        assert(!closed_terms(read));
                    }
                    return None;
                }
                i += 1;
            }
            let mut h = fold_exec(name, (child_roots.len() as u64).wrapping_add(7));
            let ghost seed = h;
            let mut i = 0usize;
            while i < k
                invariant
                    arena_ok(arena),
                    roots_valid(arena.nodes@, child_roots@),
                    args == child_terms(arena.nodes@, child_roots@),
                    read == key_args(args),
                    k == read.len(),
                    k <= child_roots.len(),
                    i <= k,
                    args_fold(read, seed) == args_fold(read.skip(i as int), h),
                decreases k - i,
            {
                proof {
                    reveal(roots_valid);
                    assert(read.skip(i as int)[0] == arena@[child_roots@[i as int] as int]);
                    assert(read.skip(i as int).drop_first() =~= read.skip(i as int + 1));
                }
                h = leaf_exec(arena, child_roots[i], mix_exec(h, 0));
                i += 1;
            }
            proof {
                assert(read.skip(k as int) =~= Seq::<Term>::empty());
            }
            Some(h)
        },
    }
}

pub fn pred_token_exec(name: &Vec<u8>, arity: usize) -> (h: u64)
    ensures
        h == pred_token(name@, arity as nat),
{
    fold_exec(name, (arity as u64).wrapping_add(1))
}

pub fn arg_token_exec(pred: u64, a: usize, key: Option<u64>) -> (h: u64)
    ensures
        h == arg_token(pred, a as nat, key),
{
    let at = mix_exec(pred, (a as u64).wrapping_add(1));
    match key {
        None => mix_exec(at, 0),
        Some(h) => mix_exec(mix_exec(at, 1), h),
    }
}

// --- build (D4) ---
fn post(
    ix: &mut EClauseIndex,
    h: u64,
    j: usize,
    Ghost(b): Ghost<Seq<DocClause>>,
    Ghost(done): Ghost<Set<u64>>,
)
    requires
        index_part(*old(ix), b, j as nat, done),
        j < b.len(),
    ensures
        index_part(*final(ix), b, j as nat, done.insert(h)),
{
    let ghost before = *ix;
    let mut list = match ix.lists.remove(&h) {
        Some(list) => list,
        None => Vec::new(),
    };
    let ghost was = list@;
    proof {
        assert(was =~= posting(before, h));
        assert(posted(was, b, j as nat, h, done.contains(h)));
    }
    if list.len() == 0 || list[list.len() - 1] != j {
        list.push(j);
    }
    proof {
        let now = done.contains(h);
        assert forall|i: int| 0 <= i < was.len() implies was[i] <= j by {
            assert(member(b, j as nat, h, now, was[i] as int));
        }
        assert forall|k: int| #[trigger] member(b, j as nat, h, true, k) implies list@.contains(
            k as usize,
        ) by {
            if k == j {
                assert(list@[list@.len() - 1] == j);
            } else {
                assert(member(b, j as nat, h, now, k));
                let i = choose|i: int| 0 <= i < was.len() && was[i] == k as usize;
                assert(list@[i] == k as usize);
            }
        }
        assert forall|i: int| 0 <= i < list@.len() implies member(
            b,
            j as nat,
            h,
            true,
            #[trigger] list@[i] as int,
        ) by {
            if i < was.len() {
                assert(list@[i] == was[i]);
                assert(member(b, j as nat, h, now, was[i] as int));
            }
        }
        assert(posted(list@, b, j as nat, h, true));
    }
    let ghost now_list = list@;
    let _ = ix.lists.insert(h, list);
    proof {
        assert forall|g: u64|
            posted(#[trigger] posting(*ix, g), b, j as nat, g, done.insert(h).contains(g)) by {
            if g == h {
                assert(posting(*ix, g) == now_list);
            } else {
                assert(posting(*ix, g) == posting(before, g));
            }
        }
    }
}

pub fn build_index(arena: &ETermArena, db: &Vec<EClause>) -> (ix: EClauseIndex)
    requires
        arena_ok(arena),
        db_valid(arena.nodes@, db@),
    ensures
        index_over(ix, db_view(arena.nodes@, db@)),
{
    let ghost b = db_view(arena.nodes@, db@);
    let mut ix = EClauseIndex { lists: OrdMap::new() };
    proof {
        assert forall|h: u64| posted(#[trigger] posting(ix, h), b, 0, h, false) by {
            assert(posting(ix, h) =~= Seq::<usize>::empty());
        }
        assert(b.len() == db.len());
        assert(forall|h: u64| !(#[trigger] Set::<u64>::empty().contains(h)));
    }
    let mut j = 0usize;
    while j < db.len()
        invariant
            arena_ok(arena),
            db_valid(arena.nodes@, db@),
            b == db_view(arena.nodes@, db@),
            j <= db.len(),
            index_part(ix, b, j as nat, Set::empty()),
        decreases db.len() - j,
    {
        let head = db[j].head;
        let ghost mut done = Set::<u64>::empty();
        proof {
            assert(clause_valid(arena.nodes@, &db@[j as int]));
            assert(node_ok(arena.nodes@, head as int));
            assert(b[j as int] == clause_view(arena.nodes@, &db@[j as int]));
        }
        if let ENodeKind::Comp { name, child_roots, .. } = &arena.nodes[head].kind {
            proof {
                node_comp_model(arena.nodes@, head as int, name@, child_roots@);
            }
            let ghost args = child_terms(arena.nodes@, child_roots@);
            let pred = pred_token_exec(name, child_roots.len());
            post(&mut ix, pred, j, Ghost(b), Ghost(done));
            proof {
                done = done.insert(pred);
            }
            let mut a = 0usize;
            while a < child_roots.len()
                invariant
                    arena_ok(arena),
                    roots_valid(arena.nodes@, child_roots@),
                    args == child_terms(arena.nodes@, child_roots@),
                    j < b.len(),
                    b[j as int].head == Term::Comp(name@, args),
                    pred == pred_token(name@, args.len()),
                    a <= child_roots.len(),
                    index_part(ix, b, j as nat, done),
                    done.contains(pred),
                    forall|i: int|
                        0 <= i < a ==> done.contains(#[trigger] head_token(b[j as int], i)),
                    forall|h: u64| #[trigger] done.contains(h) ==> carries(b[j as int], h),
                decreases child_roots.len() - a,
            {
                proof {
                    reveal(roots_valid);
                    assert(args[a as int] == arena@[child_roots@[a as int] as int]);
                }
                let token = arg_token_exec(pred, a, node_key(arena, child_roots[a]));
                proof {
                    assert(token == head_token(b[j as int], a as int));
                }
                post(&mut ix, token, j, Ghost(b), Ghost(done));
                proof {
                    done = done.insert(token);
                }
                a += 1;
            }
        }
        proof {
            assert forall|h: u64| posted(#[trigger] posting(ix, h), b, j as nat + 1, h, false) by {
                assert(done.contains(h) == carries(b[j as int], h));
                assert forall|k: int|
                    #![trigger member(b, j as nat, h, done.contains(h), k)]
                    #![trigger member(b, j as nat + 1, h, false, k)]
                    member(b, j as nat, h, done.contains(h), k) == member(
                        b,
                        j as nat + 1,
                        h,
                        false,
                        k,
                    ) by {}
            }
        }
        j += 1;
    }
    ix
}

// --- lookup (D5) ---
// The least element of `list` at or after x.
fn lower_bound(list: &Vec<usize>, x: usize) -> (out: Option<usize>)
    requires
        increasing(list@),
    ensures
        out matches Some(v) ==> {
            &&& list@.contains(v)
            &&& x <= v
            &&& forall|i: int| 0 <= i < list@.len() && x <= list@[i] ==> v <= list@[i]
        },
        out is None ==> forall|i: int| 0 <= i < list@.len() ==> list@[i] < x,
{
    let mut lo = 0usize;
    let mut hi = list.len();
    while lo < hi
        invariant
            lo <= hi <= list@.len(),
            increasing(list@),
            forall|i: int| 0 <= i < lo ==> list@[i] < x,
            forall|i: int| hi <= i < list@.len() ==> x <= list@[i],
        decreases hi - lo,
    {
        let mid = lo + (hi - lo) / 2;
        if list[mid] < x {
            proof {
                assert forall|i: int| 0 <= i < mid + 1 implies list@[i] < x by {
                    if i < mid {
                        assert(list@[i] < list@[mid as int]);
                    }
                }
            }
            lo = mid + 1;
        } else {
            proof {
                assert forall|i: int| mid <= i < list@.len() implies x <= list@[i] by {
                    if i > mid {
                        assert(list@[mid as int] < list@[i]);
                    }
                }
            }
            hi = mid;
        }
    }
    if lo < list.len() {
        proof {
            assert forall|i: int| 0 <= i < list@.len() && x <= list@[i] implies list@[lo as int]
                <= list@[i] by {
                if i > lo {
                    assert(list@[lo as int] < list@[i]);
                }
            }
        }
        Some(list[lo])
    } else {
        None
    }
}

fn posting_list<'a>(ix: &'a EClauseIndex, h: u64, none: &'a Vec<usize>) -> (list: &'a Vec<usize>)
    requires
        none@.len() == 0,
    ensures
        list@ == posting(*ix, h),
{
    match ix.lists.get(&h) {
        Some(list) => list,
        None => {
            proof {
                assert(none@ =~= Seq::<usize>::empty());
            }
            none
        },
    }
}

// Every candidate of `b` lies in one of the two lists.
spec fn covered(
    x: Seq<usize>,
    y: Seq<usize>,
    b: Seq<DocClause>,
    name: Seq<u8>,
    args: Seq<Term>,
) -> bool {
    forall|j: int|
        0 <= j < b.len() && candidate(#[trigger] b[j], name, args) ==> x.contains(j as usize)
            || y.contains(j as usize)
}

proof fn posted_bounds(list: Seq<usize>, b: Seq<DocClause>, h: u64)
    requires
        posted(list, b, b.len(), h, false),
    ensures
        increasing(list),
        forall|i: int| 0 <= i < list.len() ==> (#[trigger] list[i] as int) < b.len(),
{
    assert forall|i: int| 0 <= i < list.len() implies (#[trigger] list[i] as int) < b.len() by {
        assert(member(b, b.len(), h, false, list[i] as int));
    }
}

proof fn pred_covers(ix: EClauseIndex, b: Seq<DocClause>, name: Seq<u8>, args: Seq<Term>)
    requires
        index_over(ix, b),
    ensures
        covered(posting(ix, pred_token(name, args.len())), Seq::empty(), b, name, args),
{
    let h = pred_token(name, args.len());
    let list = posting(ix, h);
    assert(posted(list, b, b.len(), h, false));
    assert forall|j: int|
        0 <= j < b.len() && candidate(#[trigger] b[j], name, args) implies list.contains(
        j as usize,
    ) by {
        assert(carries(b[j], h));
        assert(member(b, b.len(), h, false, j));
    }
}

proof fn arg_covers(ix: EClauseIndex, b: Seq<DocClause>, name: Seq<u8>, args: Seq<Term>, a: int)
    requires
        index_over(ix, b),
        0 <= a < args.len(),
        key_of(args[a]) is Some,
    ensures
        ({
            let pred = pred_token(name, args.len());
            covered(
                posting(ix, arg_token(pred, a as nat, None)),
                posting(ix, arg_token(pred, a as nat, key_of(args[a]))),
                b,
                name,
                args,
            )
        }),
{
    let pred = pred_token(name, args.len());
    let open = arg_token(pred, a as nat, None);
    let keyed = arg_token(pred, a as nat, key_of(args[a]));
    assert(posted(posting(ix, open), b, b.len(), open, false));
    assert(posted(posting(ix, keyed), b, b.len(), keyed, false));
    assert forall|j: int|
        0 <= j < b.len() && candidate(#[trigger] b[j], name, args) implies posting(
        ix,
        open,
    ).contains(j as usize) || posting(ix, keyed).contains(j as usize) by {
        assert(compatible(args[a], args_of(b[j].head)[a]));
        let h = head_token(b[j], a);
        assert(h == open || h == keyed);
        assert(carries(b[j], h));
        assert(member(b, b.len(), h, false, j));
    }
}

// Two lists that hold every candidate of `b`, each strictly increasing + within `b`.
#[verifier::opaque]
spec fn chosen(
    x: Seq<usize>,
    y: Seq<usize>,
    b: Seq<DocClause>,
    name: Seq<u8>,
    args: Seq<Term>,
) -> bool {
    &&& increasing(x)
    &&& increasing(y)
    &&& forall|i: int| 0 <= i < x.len() ==> (#[trigger] x[i] as int) < b.len()
    &&& forall|i: int| 0 <= i < y.len() ==> (#[trigger] y[i] as int) < b.len()
    &&& covered(x, y, b, name, args)
}

// The least listed clause at or after s; no candidate lies between.
fn least_from(
    x: &Vec<usize>,
    y: &Vec<usize>,
    s: usize,
    Ghost(b): Ghost<Seq<DocClause>>,
    Ghost(name): Ghost<Seq<u8>>,
    Ghost(args): Ghost<Seq<Term>>,
) -> (out: Option<usize>)
    requires
        chosen(x@, y@, b, name, args),
        b.len() <= usize::MAX,
    ensures
        out matches Some(v) ==> s <= v < b.len(),
        forall|k: int|
            s <= k < b.len() && (out matches Some(v) ==> k < v) ==> !candidate(
                #[trigger] b[k],
                name,
                args,
            ),
{
    proof {
        reveal(chosen);
    }
    let out = match (lower_bound(x, s), lower_bound(y, s)) {
        (Some(v), Some(w)) => Some(
            if v <= w {
                v
            } else {
                w
            },
        ),
        (Some(v), None) => Some(v),
        (None, w) => w,
    };
    proof {
        if let Some(v) = out {
            let list = if x@.contains(v) {
                x@
            } else {
                y@
            };
            let i = choose|i: int| 0 <= i < list.len() && list[i] == v;
            assert((list[i] as int) < b.len());
        }
        assert forall|k: int|
            s <= k < b.len() && (out matches Some(v) ==> k < v) implies !candidate(
            #[trigger] b[k],
            name,
            args,
        ) by {
            let j = k as usize;
            if x@.contains(j) {
                let i = choose|i: int| 0 <= i < x@.len() && x@[i] == j;
                assert(s <= x@[i]);
            }
            if y@.contains(j) {
                let i = choose|i: int| 0 <= i < y@.len() && y@[i] == j;
                assert(s <= y@[i]);
            }
        }
    }
    out
}

// The first listed clause of the goal's predicate at or after `from`, in positions of `b`.
fn listed_match(
    arena: &ETermArena,
    db: &EDb,
    front: usize,
    x: &Vec<usize>,
    y: &Vec<usize>,
    name: &Vec<u8>,
    arity: usize,
    from: usize,
    Ghost(args): Ghost<Seq<Term>>,
) -> (out: Option<usize>)
    requires
        arena_ok(arena),
        db_valid(arena.nodes@, db@),
        front <= db@.len(),
        arity == args.len(),
        chosen(x@, y@, db_view(arena.nodes@, db@).skip(front as int), name@, args),
    ensures
        ({
            let b = db_view(arena.nodes@, db@).skip(front as int);
            &&& out matches Some(v) ==> from <= v < b.len() && lit_fa(b[v as int].head) == Some(
                (name@, args.len()),
            )
            &&& forall|k: int|
                from <= k < b.len() && (out matches Some(v) ==> k < v) ==> !candidate(
                    #[trigger] b[k],
                    name@,
                    args,
                )
        }),
{
    let ghost b = db_view(arena.nodes@, db@).skip(front as int);
    let total = db.len();
    let mut s = from;
    loop
        invariant
            arena_ok(arena),
            db_valid(arena.nodes@, db@),
            b == db_view(arena.nodes@, db@).skip(front as int),
            total == db@.len(),
            b.len() == total - front,
            front <= total,
            arity == args.len(),
            from <= s,
            chosen(x@, y@, b, name@, args),
            forall|k: int|
                from <= k < s && k < b.len() ==> !candidate(#[trigger] b[k], name@, args),
        decreases b.len() - s,
    {
        let v = match least_from(x, y, s, Ghost(b), Ghost(name@), Ghost(args)) {
            Some(v) => v,
            None => {
                return None;
            },
        };
        proof {
            assert(b[v as int] == clause_view(arena.nodes@, &db@[front + v]));
            assert(clause_valid(arena.nodes@, &db@[front + v]));
        }
        if literal_matches(arena, db.at(front + v).head, name, arity) {
            return Some(v);
        }
        s = v + 1;
    }
}

// The first clause of the goal's predicate at or after `from` in the goal's shortest lists (the
// clauses ahead of the composition: in a direct scan); no clause passed over is a candidate.
pub fn next_candidate(
    arena: &ETermArena,
    db: &EDb,
    ix: &EClauseIndex,
    name: &Vec<u8>,
    args: &Vec<usize>,
    from: usize,
) -> (out: Option<usize>)
    requires
        arena_ok(arena),
        db_valid(arena.nodes@, db@),
        roots_valid(arena.nodes@, args@),
        index_valid(*ix, db_view(arena.nodes@, db@), db.ahead().len()),
    ensures
        ({
            let d = db_view(arena.nodes@, db@);
            let goal = root_terms(arena.nodes@, args@);
            match out {
                Some(m) => {
                    &&& from <= m < db@.len()
                    &&& lit_fa(d[m as int].head) == Some((name@, args.len() as nat))
                    &&& forall|j: int| from <= j < m ==> !candidate(#[trigger] d[j], name@, goal)
                },
                None => forall|j: int|
                    from <= j < db@.len() ==> !candidate(#[trigger] d[j], name@, goal),
            }
        }),
{
    let front = db.ahead_len();
    let total = db.len();
    let ghost d = db_view(arena.nodes@, db@);
    let ghost goal = root_terms(arena.nodes@, args@);
    let ghost b = d.skip(front as int);
    let mut j = from;
    while j < front
        invariant
            arena_ok(arena),
            db_valid(arena.nodes@, db@),
            d == db_view(arena.nodes@, db@),
            goal == root_terms(arena.nodes@, args@),
            front <= total,
            total == db@.len(),
            from <= j,
            j <= front || j == from,
            forall|k: int| from <= k < j ==> !candidate(#[trigger] d[k], name@, goal),
        decreases front - j,
    {
        proof {
            assert(clause_valid(arena.nodes@, &db@[j as int]));
        }
        if literal_matches(arena, db.at(j).head, name, args.len()) {
            return Some(j);
        }
        j += 1;
    }
    let none: Vec<usize> = Vec::new();
    let pred = pred_token_exec(name, args.len());
    let mut open = posting_list(ix, pred, &none);
    let mut keyed = &none;
    let mut size = open.len();
    proof {
        pred_covers(*ix, b, name@, goal);
        assert(none@ =~= Seq::<usize>::empty());
        posted_bounds(open@, b, pred);
        assert(chosen(open@, keyed@, b, name@, goal)) by {
            reveal(chosen);
        }
    }
    let mut a = 0usize;
    while a < args.len() && size > 0
        invariant
            arena_ok(arena),
            roots_valid(arena.nodes@, args@),
            goal == root_terms(arena.nodes@, args@),
            index_over(*ix, b),
            pred == pred_token(name@, goal.len()),
            none@.len() == 0,
            a <= args.len(),
            chosen(open@, keyed@, b, name@, goal),
        decreases args.len() - a,
    {
        proof {
            reveal(roots_valid);
        }
        let key = node_key(arena, args[a]);
        if key.is_some() {
            let x = posting_list(ix, arg_token_exec(pred, a, None), &none);
            let y = posting_list(ix, arg_token_exec(pred, a, key), &none);
            if x.len() < size && y.len() < size - x.len() {
                proof {
                    let p = arg_token(pred, a as nat, None);
                    let q = arg_token(pred, a as nat, key);
                    assert(posted(posting(*ix, p), b, b.len(), p, false));
                    assert(posted(posting(*ix, q), b, b.len(), q, false));
                    posted_bounds(x@, b, p);
                    posted_bounds(y@, b, q);
                    arg_covers(*ix, b, name@, goal, a as int);
                    assert(chosen(x@, y@, b, name@, goal)) by {
                        reveal(chosen);
                    }
                }
                open = x;
                keyed = y;
                size = x.len() + y.len();
            }
        }
        a += 1;
    }
    let found = listed_match(
        arena,
        db,
        front,
        open,
        keyed,
        name,
        args.len(),
        from.saturating_sub(front),
        Ghost(goal),
    );
    proof {
        assert forall|k: int|
            front <= k < d.len() && from <= k && (found matches Some(v) ==> k < front
                + v) implies !candidate(#[trigger] d[k], name@, goal) by {
            assert(b[k - front] == d[k]);
        }
    }
    match found {
        Some(v) => Some(front + v),
        None => None,
    }
}

} // verus!
