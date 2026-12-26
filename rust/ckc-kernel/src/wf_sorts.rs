use crate::k2_engine::{EBodyItem, EClause};
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{
    body_item_valid, body_item_view, clause_valid, clause_view, root_terms, roots_valid,
};
use crate::k2_term::*;
use crate::mc_g1::name_is;
#[cfg(verus_keep_ghost)]
use crate::mc_safe::occurs_all_any;
#[cfg(verus_keep_ghost)]
use crate::wf_abs::{
    arg_sorted, identity_shape, is_num, is_ref, item_sorted, letter, letters, lit_sorted,
    slot_from, sorted, spine,
};
#[cfg(verus_keep_ghost)]
use crate::wf_finite::{arg_fine, fine, lit_fine};
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::{builtin, item_terms};
#[cfg(verus_keep_ghost)]
use ckc_spec::term::{Term, ground};
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::{BodyItem, indicator};
use vstd::prelude::*;

verus! {

// The argument sorts of the schema (contract wfc D6): C context, I individual, V vocabulary atom,
// S integer, N number-like, R a record kept whole. The shape law on a knowledge clause refuses
// alone; the static gate reads the same table (`letters`) + what the law leaves (`sorted`, `fine`),
// G3's `actual` rule on patient facts its I positions (`wf_patient`).
pub fn sorts_of(i: usize) -> (r: &'static [u8])
    ensures
        r@ == letters(i as int),
{
    let r: &'static [u8] = match i {
        2 | 7 | 17 => b"CIVV",
        3 => b"CIVNN",
        4 => b"CIV",
        5 => b"CISI",
        6 | 12 => b"CIVI",
        8 => b"CCV",
        9 => b"CIVINI",
        10 => b"CIIN",
        11 => b"CIIIN",
        13 => b"CIINIIN",
        14 => b"CII",
        15 => b"CIVVI",
        16 => b"CIII",
        18 => b"CIN",
        19 => b"V",
        21 => b"N",
        22 => b"VSV",
        23 => b"CN",
        _ => b"R",
    };
    proof {
        reveal_byteslit(b"CIVV");
        reveal_byteslit(b"CIVNN");
        reveal_byteslit(b"CIV");
        reveal_byteslit(b"CISI");
        reveal_byteslit(b"CIVI");
        reveal_byteslit(b"CCV");
        reveal_byteslit(b"CIVINI");
        reveal_byteslit(b"CIIN");
        reveal_byteslit(b"CIIIN");
        reveal_byteslit(b"CIINIIN");
        reveal_byteslit(b"CII");
        reveal_byteslit(b"CIVVI");
        reveal_byteslit(b"CIII");
        reveal_byteslit(b"CIN");
        reveal_byteslit(b"V");
        reveal_byteslit(b"N");
        reveal_byteslit(b"VSV");
        reveal_byteslit(b"CN");
        reveal_byteslit(b"R");
        assert(r@ =~= letters(i as int));
    }
    r
}

// The schema's functors, built once per load.
pub struct ESorts {
    pub names: Vec<Vec<u8>>,
    pub arities: Vec<usize>,
}

impl ESorts {
    pub open spec fn ok(&self) -> bool {
        &&& self.names@.len() == 24
        &&& self.arities@.len() == 24
        &&& forall|i: int|
            0 <= i < 24 ==> ((#[trigger] self.names@[i])@, self.arities@[i] as nat) == indicator(i)
    }

    pub fn new() -> (t: ESorts)
        ensures
            t.ok(),
    {
        let mut names: Vec<Vec<u8>> = Vec::with_capacity(24);
        let mut arities: Vec<usize> = Vec::with_capacity(24);
        let mut i = 0usize;
        while i < 24
            invariant
                i <= 24,
                names@.len() == i,
                arities@.len() == i,
                forall|q: int|
                    0 <= q < i ==> ((#[trigger] names@[q])@, arities@[q] as nat) == indicator(q),
            decreases 24 - i,
        {
            let (name, arity) = crate::k2_recursion::indicator_exec(i);
            names.push(name);
            arities.push(arity);
            i += 1;
        }
        ESorts { names, arities }
    }

    // The schema row of a functor, 24 = none.
    pub fn slot(&self, name: &Vec<u8>, arity: usize) -> (i: usize)
        requires
            self.ok(),
        ensures
            i == slot_from(name@, arity as nat, 0),
            i <= 24,
    {
        let mut i = 0usize;
        while i < 24
            invariant
                self.ok(),
                i <= 24,
                slot_from(name@, arity as nat, 0) == slot_from(name@, arity as nat, i as int),
            decreases 24 - i,
        {
            proof {
                assert((self.names@[i as int]@, self.arities@[i as int] as nat) == indicator(
                    i as int,
                ));
                reveal_with_fuel(slot_from, 2);
            }
            if self.arities[i] == arity && crate::k2_engine::vec_equal(&self.names[i], name) {
                return i;
            }
            i += 1;
        }
        i
    }
}

// What a variable has been read as.
const NUMBER: u8 = 1;

const REFERENCE: u8 = 2;

pub open spec fn marked(mk: Seq<u8>, x: nat, kind: u8) -> bool {
    x < mk.len() && mk[x as int] == kind
}

pub open spec fn marks_grow(a: Seq<u8>, b: Seq<u8>) -> bool {
    &&& a.len() == b.len()
    &&& forall|x: int| 0 <= x < a.len() && #[trigger] a[x] != 0 ==> b[x] == a[x]
}

fn read_as(marks: &mut Vec<u8>, key: usize, kind: u8) -> (ok: bool)
    ensures
        marks_grow(old(marks)@, final(marks)@),
        ok ==> marked(final(marks)@, key as nat, kind),
{
    if key >= marks.len() {
        return false;
    }
    let m = marks[key];
    if m != 0 && m != kind {
        return false;
    }
    marks.set(key, kind);
    true
}

// The variables of an identity's Deps are references; in a body there are none.
pub open spec fn deps_marked(d: Term, mk: Seq<u8>) -> bool {
    forall|x: nat| #[trigger] occurs(x, d) ==> marked(mk, x, 2)
}

fn deps_ok(arena: &ETermArena, root: usize, head: bool, marks: &mut Vec<u8>) -> (ok: bool)
    requires
        root_ok(arena, root),
    ensures
        marks_grow(old(marks)@, final(marks)@),
        ok ==> {
            &&& spine(arena.nodes@[root as int].term@)
            &&& deps_marked(arena.nodes@[root as int].term@, final(marks)@)
            &&& !head ==> arena.nodes@[root as int].term@ == Term::Nil
        },
    decreases root,
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Nil => true,
        ENodeKind::Comp { child_roots, form, .. } => {
            if !head {
                return false;
            }
            match form {
                ECompForm::Cons => {},
                _ => {
                    return false;
                },
            }
            let ghost d = arena.nodes@[root as int].term@;
            let ghost args = child_terms(arena.nodes@, child_roots@);
            assert(d == Term::Comp(d->Comp_0, args) && args.len() == 2);
            let (first, rest) = (child_roots[0], child_roots[1]);
            assert(args[0] == arena.nodes@[first as int].term@);
            assert(args[1] == arena.nodes@[rest as int].term@);
            assert(node_ok(arena.nodes@, first as int));
            let ok = match &arena.nodes[first].kind {
                ENodeKind::Var { key, .. } => read_as(marks, *key, REFERENCE),
                _ => false,
            };
            if !ok {
                return false;
            }
            let ghost m1 = marks@;
            if !deps_ok(arena, rest, head, marks) {
                return false;
            }
            proof {
                assert forall|x: nat| #[trigger] occurs(x, d) implies marked(marks@, x, 2) by {
                    occurs_all_any(x, args);
                    let i = choose|i: int| 0 <= i < args.len() && #[trigger] occurs(x, args[i]);
                    if i == 0 {
                        assert(marked(m1, x, 2));
                    } else {
                        assert(occurs(x, args[1]));
                    }
                }
            }
            true
        },
        _ => false,
    }
}

pub open spec fn arg_marked(s: u8, t: Term, head: bool, mk: Seq<u8>) -> bool {
    match t {
        Term::Var(x) => if is_num(s) {
            marked(mk, x, 1)
        } else {
            is_ref(s) && marked(mk, x, 2)
        },
        _ => ground(t) || (head && is_ref(s) && identity_shape(t) && deps_marked(t, mk)),
    }
}

proof fn marked_wait(s: u8, t: Term, head: bool, a: Seq<u8>, b: Seq<u8>)
    requires
        arg_marked(s, t, head, a),
        marks_grow(a, b),
    ensures
        arg_marked(s, t, head, b),
{
    if !(t is Var) && !ground(t) {
        assert forall|x: nat| #[trigger] occurs(x, t) implies marked(b, x, 2) by {
            assert(marked(a, x, 2));
        }
    }
}

fn arg_ok(arena: &ETermArena, root: usize, sort: u8, head: bool, marks: &mut Vec<u8>) -> (ok: bool)
    requires
        root_ok(arena, root),
    ensures
        marks_grow(old(marks)@, final(marks)@),
        ok ==> {
            &&& arg_sorted(sort, arena.nodes@[root as int].term@)
            &&& arg_marked(sort, arena.nodes@[root as int].term@, head, final(marks)@)
        },
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
        reveal_strlit("$guideline_id");
        reveal_byteslit(b"$guideline_id");
        assert(b"$guideline_id"@ =~= ckc_spec::v1text::ascii("$guideline_id"@));
        reveal(ckc_spec::v1text::ascii);
    }
    match &arena.nodes[root].kind {
        ENodeKind::Var { key, .. } => {
            if sort == 78 {
                read_as(marks, *key, NUMBER)
            } else if sort == 67 || sort == 73 {
                read_as(marks, *key, REFERENCE)
            } else {
                false
            }
        },
        ENodeKind::Atom { .. } => sort != 83,
        ENodeKind::Int { .. } => sort != 86,
        ENodeKind::Nil => false,
        ENodeKind::Comp { name, child_roots, .. } => {
            let id = child_roots.len() == 5 && name_is(
                name,
                b"$guideline_id",
                Ghost("$guideline_id"@),
            );
            if sort == 86 || sort == 83 || (id && sort == 78) {
                return false;
            }
            let ghost t = arena.nodes@[root as int].term@;
            let ghost args = child_terms(arena.nodes@, child_roots@);
            assert(t == Term::Comp(name@, args));
            if !id || (sort != 67 && sort != 73) {
                // Outside an identity a compound is a number, or a record's part: ground.
                return crate::k2_walk::ground_root(arena, root);
            }
            let mut k = 0usize;
            while k < 4
                invariant
                    root_ok(arena, root),
                    k <= 4,
                    child_roots@.len() == 5,
                    child_roots_valid(arena.nodes@, child_roots@),
                    args == child_terms(arena.nodes@, child_roots@),
                    forall|q: int| 0 <= q < k ==> ground(#[trigger] args[q]),
                decreases 4 - k,
            {
                assert(args[k as int] == arena.nodes@[child_roots@[k as int] as int].term@);
                if !crate::k2_walk::ground_root(arena, child_roots[k]) {
                    return false;
                }
                k += 1;
            }
            assert(args[4] == arena.nodes@[child_roots@[4] as int].term@);
            let ok = deps_ok(arena, child_roots[4], head, marks);
            proof {
                if ok {
                    assert forall|x: nat| #[trigger] occurs(x, t) implies marked(marks@, x, 2) by {
                        occurs_all_any(x, args);
                        let i = choose|i: int| 0 <= i < args.len() && #[trigger] occurs(x, args[i]);
                        if i < 4 {
                            crate::wf_abs::ground_free(args[i], x);
                        }
                        assert(occurs(x, args[4]));
                    }
                    if !head {
                        assert forall|i: int| 0 <= i < args.len() implies ground(
                            #[trigger] args[i],
                        ) by {}
                        crate::mc_subst::ground_all_from(args);
                    }
                }
            }
            ok
        },
    }
}

pub open spec fn lit_marked(l: Term, head: bool, mk: Seq<u8>) -> bool {
    match l {
        Term::Comp(f, a) => forall|i: int|
            0 <= i < a.len() ==> arg_marked(
                if builtin(l) {
                    78u8
                } else {
                    letter(f, a.len(), i)
                },
                #[trigger] a[i],
                head,
                mk,
            ),
        _ => false,
    }
}

proof fn lit_waits(l: Term, head: bool, a: Seq<u8>, b: Seq<u8>)
    requires
        lit_marked(l, head, a),
        marks_grow(a, b),
    ensures
        lit_marked(l, head, b),
{
    if let Term::Comp(f, args) = l {
        assert forall|i: int| 0 <= i < args.len() implies arg_marked(
            if builtin(l) {
                78u8
            } else {
                letter(f, args.len(), i)
            },
            #[trigger] args[i],
            head,
            b,
        ) by {
            marked_wait(
                if builtin(l) {
                    78u8
                } else {
                    letter(f, args.len(), i)
                },
                args[i],
                head,
                a,
                b,
            );
        }
    }
}

fn literal_ok(t: &ESorts, arena: &ETermArena, root: usize, head: bool, marks: &mut Vec<u8>) -> (ok:
    bool)
    requires
        t.ok(),
        root_ok(arena, root),
    ensures
        marks_grow(old(marks)@, final(marks)@),
        ok ==> {
            let l = arena.nodes@[root as int].term@;
            &&& lit_marked(l, head, final(marks)@)
            &&& builtin(l) || lit_sorted(l)
            &&& head ==> !builtin(l)
        },
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => {
            let test = crate::compare_impl::is_builtin_exec(name, child_roots.len());
            let i = t.slot(name, child_roots.len());
            if test && head || !test && i == 24 {
                return false;
            }
            let ghost l = arena.nodes@[root as int].term@;
            let ghost args = child_terms(arena.nodes@, child_roots@);
            assert(l == Term::Comp(name@, args));
            let ghost sort_at = |q: int|
                if test {
                    78u8
                } else {
                    letter(name@, args.len(), q)
                };
            let sorts = sorts_of(i);
            let mut k = 0usize;
            while k < child_roots.len()
                invariant
                    arena_ok(arena),
                    k <= child_roots@.len(),
                    child_roots_valid(arena.nodes@, child_roots@),
                    args == child_terms(arena.nodes@, child_roots@),
                    sorts@ == letters(i as int),
                    i == slot_from(name@, args.len(), 0),
                    forall|q: int| #[trigger]
                        sort_at(q) == if test {
                            78u8
                        } else {
                            letter(name@, args.len(), q)
                        },
                    marks_grow(old(marks)@, marks@),
                    forall|q: int|
                        0 <= q < k ==> arg_marked(sort_at(q), #[trigger] args[q], head, marks@)
                            && arg_sorted(sort_at(q), args[q]),
                decreases child_roots@.len() - k,
            {
                let sort = if test {
                    78
                } else if k < sorts.len() {
                    sorts[k]
                } else {
                    82
                };
                assert(sort == sort_at(k as int));
                assert(args[k as int] == arena.nodes@[child_roots@[k as int] as int].term@);
                let ghost m0 = marks@;
                if !arg_ok(arena, child_roots[k], sort, head, marks) {
                    return false;
                }
                proof {
                    assert forall|q: int| 0 <= q <= k implies arg_marked(
                        sort_at(q),
                        #[trigger] args[q],
                        head,
                        marks@,
                    ) && arg_sorted(sort_at(q), args[q]) by {
                        if q < k {
                            marked_wait(sort_at(q), args[q], head, m0, marks@);
                        }
                    }
                }
                k += 1;
            }
            proof {
                assert forall|q: int| 0 <= q < args.len() implies arg_marked(
                    if builtin(l) {
                        78u8
                    } else {
                        letter(name@, args.len(), q)
                    },
                    #[trigger] args[q],
                    head,
                    marks@,
                ) by {
                    assert(arg_marked(sort_at(q), args[q], head, marks@));
                }
                if !test {
                    assert forall|q: int| 0 <= q < args.len() implies arg_sorted(
                        letter(name@, args.len(), q),
                        #[trigger] args[q],
                    ) by {
                        assert(arg_sorted(sort_at(q), args[q]));
                    }
                }
            }
            true
        },
        _ => false,
    }
}

pub open spec fn item_marked(it: BodyItem, mk: Seq<u8>) -> bool {
    it matches BodyItem::Pos(l) ==> lit_marked(l, false, mk)
}

// The kind of a variable = its last mark.
proof fn marks_fine(l: Term, head: bool, mk: Seq<u8>, num: spec_fn(nat) -> bool)
    requires
        lit_marked(l, head, mk),
        forall|x: nat| #[trigger] num(x) == marked(mk, x, 1),
    ensures
        lit_fine(l, head, num),
{
    if let Term::Comp(f, a) = l {
        assert forall|i: int| 0 <= i < a.len() implies arg_fine(
            if builtin(l) {
                78u8
            } else {
                letter(f, a.len(), i)
            },
            #[trigger] a[i],
            head,
            num,
        ) by {
            let s = if builtin(l) {
                78u8
            } else {
                letter(f, a.len(), i)
            };
            assert(arg_marked(s, a[i], head, mk));
            if !(a[i] is Var) && !ground(a[i]) {
                assert forall|x: nat| #[trigger] occurs(x, a[i]) implies !num(x) by {
                    assert(marked(mk, x, 2));
                }
            }
        }
    }
}

// The shape law on a knowledge clause whose variables are below n (contract wfc D6).
pub fn shape_ok(t: &ESorts, arena: &ETermArena, clause: &EClause, n: usize) -> (ok: bool)
    requires
        t.ok(),
        arena_ok(arena),
        clause_valid(arena.nodes@, clause),
    ensures
        ok ==> {
            &&& sorted(clause_view(arena.nodes@, clause))
            &&& exists|num: spec_fn(nat) -> bool| #[trigger]
                fine(clause_view(arena.nodes@, clause), num)
        },
{
    let ghost c = clause_view(arena.nodes@, clause);
    let mut marks: Vec<u8> = Vec::with_capacity(n);
    while marks.len() < n
        invariant
            marks@.len() <= n,
        decreases n - marks@.len(),
    {
        marks.push(0);
    }
    if !literal_ok(t, arena, clause.head, true, &mut marks) {
        return false;
    }
    let mut j = 0usize;
    while j < clause.body.len()
        invariant
            t.ok(),
            arena_ok(arena),
            clause_valid(arena.nodes@, clause),
            c == clause_view(arena.nodes@, clause),
            j <= clause.body@.len(),
            !builtin(c.head),
            lit_sorted(c.head),
            lit_marked(c.head, true, marks@),
            forall|q: int|
                0 <= q < j ==> item_sorted(#[trigger] c.body[q]) && item_marked(c.body[q], marks@),
        decreases clause.body@.len() - j,
    {
        assert(body_item_valid(arena.nodes@, &clause.body@[j as int]));
        assert(c.body[j as int] == body_item_view(arena.nodes@, &clause.body@[j as int]));
        let ghost m0 = marks@;
        match &clause.body[j] {
            EBodyItem::Pos { root } => {
                if !literal_ok(t, arena, *root, false, &mut marks) {
                    return false;
                }
                assert(item_terms(c.body[j as int]) =~= seq![arena.nodes@[*root as int].term@]);
            },
            EBodyItem::Naf { roots } => {
                let ghost gs = root_terms(arena.nodes@, roots@);
                assert(item_terms(c.body[j as int]) == gs);
                let mut k = 0usize;
                while k < roots.len()
                    invariant
                        t.ok(),
                        arena_ok(arena),
                        roots_valid(arena.nodes@, roots@),
                        gs == root_terms(arena.nodes@, roots@),
                        k <= roots@.len(),
                        marks_grow(m0, marks@),
                        forall|q: int|
                            0 <= q < k ==> builtin(#[trigger] gs[q]) || lit_sorted(gs[q]),
                    decreases roots@.len() - k,
                {
                    let ghost m1 = marks@;
                    if !literal_ok(t, arena, roots[k], false, &mut marks) {
                        return false;
                    }
                    proof {
                        marks_through(m0, m1, marks@);
                    }
                    k += 1;
                }
            },
        }
        proof {
            lit_waits(c.head, true, m0, marks@);
            assert forall|q: int| 0 <= q <= j implies item_sorted(#[trigger] c.body[q])
                && item_marked(c.body[q], marks@) by {
                if q < j {
                    if let BodyItem::Pos(l) = c.body[q] {
                        assert(item_marked(c.body[q], m0));
                        lit_waits(l, false, m0, marks@);
                    }
                }
            }
        }
        j += 1;
    }
    proof {
        let mk = marks@;
        let num = |x: nat| marked(mk, x, 1);
        marks_fine(c.head, true, mk, num);
        assert forall|q: int|
            0 <= q < c.body.len() && (#[trigger] c.body[q]) is Pos implies lit_fine(
            c.body[q]->Pos_0,
            false,
            num,
        ) by {
            assert(item_marked(c.body[q], mk));
            marks_fine(c.body[q]->Pos_0, false, mk, num);
        }
        assert(fine(c, num));
    }
    true
}

proof fn marks_through(a: Seq<u8>, b: Seq<u8>, c: Seq<u8>)
    requires
        marks_grow(a, b),
        marks_grow(b, c),
    ensures
        marks_grow(a, c),
{
    assert forall|x: int| 0 <= x < a.len() && #[trigger] a[x] != 0 implies c[x] == a[x] by {
        assert(b[x] == a[x]);
    }
}

} // verus!
