use crate::k2_engine::EBodyItem;
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{
    body_item_valid, body_item_view, body_items_valid, root_terms, roots_valid,
};
use crate::k2_term::*;
use crate::mc_g1::name_is;
#[cfg(verus_keep_ghost)]
use crate::mc_safe::occurs_all_any;
#[cfg(verus_keep_ghost)]
use crate::mc_subst::{apply_agree, apply_all_index, apply_ground, apply_of_ground};
#[cfg(verus_keep_ghost)]
use crate::wf_abs::{
    actual, ground_free, is_num, is_ref, letter, letters, patient_lit, patient_slot, slot_from,
};
use crate::wf_compile::EStop;
#[cfg(verus_keep_ghost)]
use crate::wf_compile::{group_ok, items_grow};
#[cfg(verus_keep_ghost)]
use crate::wf_inst::rules_grow;
#[cfg(verus_keep_ghost)]
use crate::wf_join::{prefix_push, prefix_refl, prefix_trans};
#[cfg(verus_keep_ghost)]
use crate::wf_plan::{body_of, group_of, rule_ok, rules_ok};
#[cfg(verus_keep_ghost)]
use crate::wf_rename::{upto, upto_has};
use crate::wf_rules::*;
#[cfg(verus_keep_ghost)]
use crate::wf_run::own_ok;
use crate::wf_sorts::{ESorts, sorts_of};
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::{apply, item_terms};
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::{BodyItem, ascii};
use ckc_spec::wfm::EResource;
use vstd::prelude::*;

verus! {

// The symbolic patient (contract wfc D7): for each goal the rules read, every image that some
// patient fact matching this goal alone can have.
// --- what one slot of a paired literal takes ---
// 0 = any term, 1 = the symbolic patient alone, 2 = `actual` too.
pub open spec fn takes(s: u8, first: bool) -> u8 {
    if is_ref(s) {
        if first && s == 67 {
            2
        } else {
            1
        }
    } else if is_num(s) || !first {
        1
    } else {
        0
    }
}

fn takes_exec(s: u8, first: bool) -> (r: u8)
    ensures
        r == takes(s, first),
{
    if s == 67 && first {
        2
    } else if s == 67 || s == 73 || s == 78 || !first {
        1
    } else {
        0
    }
}

pub open spec fn taken(l: Term, q: int) -> u8 {
    takes(letter(l->Comp_0, l->Comp_1.len() / 2, q / 2), q % 2 == 0)
}

pub open spec fn stands_at(l: Term, x: nat, q: int) -> bool {
    0 <= q < l->Comp_1.len() && l->Comp_1[q] == Term::Var(x)
}

// Per variable x of the goal's first i slots: 1 = one of its slots takes the symbolic patient alone,
// 2 = every one takes `actual` too, 0 = x stands in none. Every other slot is ground.
pub open spec fn kinds_ok(l: Term, k: Seq<u8>, i: int) -> bool {
    &&& l is Comp
    &&& forall|q: int|
        0 <= q < i ==> match #[trigger] l->Comp_1[q] {
            Term::Var(x) => x < k.len() && k[x as int] != 0 && taken(l, q) != 0,
            t => ground(t),
        }
    &&& forall|x: int|
        0 <= x < k.len() && #[trigger] k[x] != 0 ==> k[x] <= 2 && exists|q: int| #[trigger]
            stands_at(l, x as nat, q)
    &&& forall|x: int|
        0 <= x < k.len() && #[trigger] k[x] == 1 ==> exists|q: int| #[trigger]
            stands_at(l, x as nat, q) && taken(l, q) == 1
}

pub open spec fn size(l: Term) -> int {
    l->Comp_1.len() as int
}

pub open spec fn no_patient(l: Term) -> bool {
    forall|m: Map<nat, Term>| !patient_lit(#[trigger] apply(l, m))
}

// The slot of a patient image at position q.
proof fn image_slot(l: Term, m: Map<nat, Term>, q: int)
    requires
        l is Comp,
        patient_lit(apply(l, m)),
        0 <= q < l->Comp_1.len(),
    ensures
        ground(apply(l->Comp_1[q], m)),
        taken(l, q) == 1 ==> apply(l->Comp_1[q], m) == Term::Nil,
        taken(l, q) == 2 ==> apply(l->Comp_1[q], m) == Term::Nil || apply(l->Comp_1[q], m)
            == actual(),
{
    let b = l->Comp_1;
    apply_all_index(b, m);
    let c = apply(l, m)->Comp_1;
    assert(c[q] == apply(b[q], m));
    assert(c.len() == b.len());
    assert(patient_slot(letter(l->Comp_0, c.len() / 2, q / 2), c[q], q % 2 == 0));
    crate::mc_patient::ground_all_at(c, q);
}

// A slot that holds what no patient image has.
proof fn clash(l: Term, q: int)
    requires
        l is Comp,
        0 <= q < l->Comp_1.len(),
        ground(l->Comp_1[q]),
        l->Comp_1[q] != Term::Nil,
        taken(l, q) == 1 || taken(l, q) == 2,
        taken(l, q) == 2 ==> l->Comp_1[q] != actual(),
    ensures
        no_patient(l),
{
    assert forall|m: Map<nat, Term>| !patient_lit(#[trigger] apply(l, m)) by {
        if patient_lit(apply(l, m)) {
            image_slot(l, m, q);
            apply_of_ground(l->Comp_1[q], m);
        }
    }
}

fn is_actual(name: &Vec<u8>) -> (r: bool)
    ensures
        r == (Term::Atom(name@) == actual()),
{
    proof {
        reveal_strlit("actual");
        reveal_byteslit(b"actual");
        assert(b"actual"@ =~= ascii("actual"@));
    }
    name_is(name, b"actual", Ghost("actual"@))
}

// `None` = no patient fact has an image of this goal's shape.
fn kinds_of(t: &ESorts, s: &ETerms, root: usize, n: usize) -> (r: Result<Option<Vec<u8>>, EStop>)
    requires
        t.ok(),
        terms_ok(s),
        root < s.arena.nodes@.len(),
    ensures
        r matches Ok(Some(k)) ==> k@.len() == n && kinds_ok(
            term_of(s.arena.nodes@, root),
            k@,
            size(term_of(s.arena.nodes@, root)),
        ),
        r matches Ok(None) ==> no_patient(term_of(s.arena.nodes@, root)),
{
    proof {
        terms_arena(s);
        reveal(node_ok);
        assert(node_ok(s.arena.nodes@, root as int));
    }
    let ghost l = term_of(s.arena.nodes@, root);
    let (name, kids) = match &s.arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => (name, child_roots),
        _ => {
            return Err(EStop::Unsettled);
        },
    };
    let n2 = kids.len();
    if n2 != 2 * (n2 / 2) {
        return Err(EStop::Unsettled);
    }
    let ghost b = child_terms(s.arena.nodes@, kids@);
    assert(l == Term::Comp(name@, b));
    let i = t.slot(name, n2 / 2);
    let sorts = sorts_of(i);
    let mut k: Vec<u8> = Vec::with_capacity(n);
    while k.len() < n
        invariant
            k@.len() <= n,
            forall|x: int| 0 <= x < k@.len() ==> #[trigger] k@[x] == 0,
        decreases n - k@.len(),
    {
        k.push(0);
    }
    let mut q = 0usize;
    while q < n2
        invariant
            arena_ok(&s.arena),
            child_roots_valid(s.arena.nodes@, kids@),
            b == child_terms(s.arena.nodes@, kids@),
            l == term_of(s.arena.nodes@, root),
            l == Term::Comp(name@, b),
            n2 == kids@.len(),
            n2 % 2 == 0,
            sorts@ == letters(i as int),
            i == slot_from(name@, (n2 / 2) as nat, 0),
            q <= n2,
            k@.len() == n,
            kinds_ok(l, k@, q as int),
        decreases n2 - q,
    {
        let sort = if q / 2 < sorts.len() {
            sorts[q / 2]
        } else {
            82
        };
        let first = q == 2 * (q / 2);
        assert(first == (q % 2 == 0));
        let want = takes_exec(sort, first);
        assert(l->Comp_1 == b);
        assert(want == taken(l, q as int));
        let kid = kids[q];
        assert(b[q as int] == s.arena.nodes@[kid as int].term@);
        proof {
            reveal(node_ok);
            assert(node_ok(s.arena.nodes@, kid as int));
        }
        let ghost k0 = k@;
        let plain = match &s.arena.nodes[kid].kind {
            ENodeKind::Var { key, .. } => {
                if want == 0 || *key >= n {
                    return Err(EStop::Unsettled);
                }
                assert(stands_at(l, *key as nat, q as int));
                if want == 1 || k[*key] == 0 {
                    k.set(*key, want);
                }
                true
            },
            ENodeKind::Nil => true,
            ENodeKind::Atom { name: a } => want == 0 || want == 2 && is_actual(a),
            ENodeKind::Int { .. } => want == 0,
            ENodeKind::Comp { .. } => {
                if !crate::k2_walk::ground_root(&s.arena, kid) {
                    return Err(EStop::Unsettled);
                }
                assert(s.arena@[kid as int] == b[q as int]);
                want == 0
            },
        };
        if !plain {
            proof {
                clash(l, q as int);
            }
            return Ok(None);
        }
        proof {
            assert forall|p: int| 0 <= p <= q implies match #[trigger] l->Comp_1[p] {
                Term::Var(x) => x < k@.len() && k@[x as int] != 0 && taken(l, p) != 0,
                t => ground(t),
            } by {}
            assert forall|x: int| 0 <= x < k@.len() && #[trigger] k@[x] != 0 implies k@[x] <= 2
                && exists|p: int| #[trigger] stands_at(l, x as nat, p) by {
                if k0[x] != 0 {
                    let p = choose|p: int| #[trigger] stands_at(l, x as nat, p);
                    assert(stands_at(l, x as nat, p));
                } else {
                    assert(stands_at(l, x as nat, q as int));
                }
            }
            assert forall|x: int| 0 <= x < k@.len() && #[trigger] k@[x] == 1 implies exists|p: int|
             #[trigger]
                stands_at(l, x as nat, p) && taken(l, p) == 1 by {
                if k0[x] == 1 {
                    let p = choose|p: int| #[trigger] stands_at(l, x as nat, p) && taken(l, p) == 1;
                    assert(stands_at(l, x as nat, p));
                } else {
                    assert(stands_at(l, x as nat, q as int));
                }
            }
        }
        q += 1;
    }
    Ok(Some(k))
}

// --- every image ---
pub open spec fn listed(nodes: Seq<ENode>, out: Seq<usize>, t: Term) -> bool {
    exists|q: int| 0 <= q < out.len() && term_of(nodes, #[trigger] out[q]) == t
}

pub open spec fn seeded_by(nodes: Seq<ENode>, l: Term, out: Seq<usize>) -> bool {
    forall|m: Map<nat, Term>|
        patient_lit(#[trigger] apply(l, m)) ==> listed(nodes, out, apply(l, m))
}

// The symbolic patient's values for the variables of the goal.
pub open spec fn value_fits(kind: u8, t: Term) -> bool {
    t == Term::Nil || (kind == 2 && t == actual())
}

pub open spec fn fits(k: Seq<u8>, m: Map<nat, Term>) -> bool {
    forall|x: nat|
        x < k.len() && #[trigger] k[x as int] != 0 ==> m.contains_key(x) && value_fits(
            k[x as int],
            m[x],
        )
}

proof fn image_fits(l: Term, k: Seq<u8>, m: Map<nat, Term>)
    requires
        kinds_ok(l, k, size(l)),
        patient_lit(apply(l, m)),
    ensures
        fits(k, m),
{
    let b = l->Comp_1;
    assert forall|x: nat| x < k.len() && #[trigger] k[x as int] != 0 implies m.contains_key(x)
        && value_fits(k[x as int], m[x]) by {
        let q = choose|q: int| #[trigger] stands_at(l, x, q);
        assert(b[q] == Term::Var(x) && taken(l, q) != 0);
        image_slot(l, m, q);
        if k[x as int] == 1 {
            let p = choose|p: int| #[trigger] stands_at(l, x, p) && taken(l, p) == 1;
            assert(b[p] == Term::Var(x));
            image_slot(l, m, p);
        }
    }
}

// Every variable of the goal stands in a slot.
proof fn read_all(l: Term, k: Seq<u8>, x: nat)
    requires
        kinds_ok(l, k, size(l)),
        occurs(x, l),
    ensures
        x < k.len(),
        k[x as int] != 0,
{
    let b = l->Comp_1;
    occurs_all_any(x, b);
    let q = choose|q: int| 0 <= q < b.len() && #[trigger] occurs(x, b[q]);
    if !(b[q] is Var) {
        ground_free(b[q], x);
    }
}

pub open spec fn chosen(
    nodes: Seq<ENode>,
    k: Seq<u8>,
    sub: Seq<Option<usize>>,
    x: int,
    m: Map<nat, Term>,
) -> bool {
    forall|y: int|
        0 <= y < x && #[trigger] k[y] != 0 ==> sub[y] is Some && m[y as nat] == term_of(
            nodes,
            sub[y]->Some_0,
        )
}

pub open spec fn sub_fits(nodes: Seq<ENode>, k: Seq<u8>, sub: Seq<Option<usize>>, x: int) -> bool {
    &&& sub.len() == k.len()
    &&& forall|y: int|
        0 <= y < sub.len() && (#[trigger] sub[y]) is Some ==> k[y] != 0 && sub[y]->Some_0
            < nodes.len() && value_fits(k[y], term_of(nodes, sub[y]->Some_0))
    &&& forall|y: int| 0 <= y < x && #[trigger] k[y] != 0 ==> sub[y] is Some
}

pub open spec fn sub_map(nodes: Seq<ENode>, sub: Seq<Option<usize>>) -> Map<nat, Term> {
    Map::new(
        upto(sub.len()).filter(|y: nat| sub[y as int] is Some),
        |y: nat| term_of(nodes, sub[y as int]->Some_0),
    )
}

proof fn sub_fits_grow(
    a: Seq<ENode>,
    b: Seq<ENode>,
    k: Seq<u8>,
    sub: Seq<Option<usize>>,
    x: int,
    m: Map<nat, Term>,
)
    requires
        a.is_prefix_of(b),
        x <= k.len(),
        sub_fits(a, k, sub, x),
    ensures
        sub_fits(b, k, sub, x),
        chosen(b, k, sub, x, m) == chosen(a, k, sub, x, m),
{
    assert forall|y: int| 0 <= y < sub.len() && (#[trigger] sub[y]) is Some implies term_of(
        b,
        sub[y]->Some_0,
    ) == term_of(a, sub[y]->Some_0) && sub[y]->Some_0 < b.len() by {
        assert(b[sub[y]->Some_0 as int] == a[sub[y]->Some_0 as int]);
    }
    assert(chosen(b, k, sub, x, m) == chosen(a, k, sub, x, m)) by {
        if chosen(a, k, sub, x, m) {
            assert forall|y: int| 0 <= y < x && #[trigger] k[y] != 0 implies sub[y] is Some
                && m[y as nat] == term_of(b, sub[y]->Some_0) by {}
        }
        if chosen(b, k, sub, x, m) {
            assert forall|y: int| 0 <= y < x && #[trigger] k[y] != 0 implies sub[y] is Some
                && m[y as nat] == term_of(a, sub[y]->Some_0) by {}
        }
    }
}

// What is listed stays listed.
proof fn listed_wait(a: Seq<ENode>, b: Seq<ENode>, o0: Seq<usize>, o1: Seq<usize>, t: Term)
    requires
        a.is_prefix_of(b),
        o0.is_prefix_of(o1),
        own_ok(a, o0),
        listed(a, o0, t),
    ensures
        listed(b, o1, t),
{
    let q = choose|q: int| 0 <= q < o0.len() && term_of(a, #[trigger] o0[q]) == t;
    assert(o1[q] == o0[q]);
    assert(b[o0[q] as int] == a[o0[q] as int]);
}

pub proof fn own_wait(a: Seq<ENode>, b: Seq<ENode>, own: Seq<usize>)
    requires
        a.is_prefix_of(b),
        own_ok(a, own),
    ensures
        own_ok(b, own),
{
    assert forall|k: int| 0 <= k < own.len() implies (#[trigger] own[k]) < b.len() && ground(
        term_of(b, own[k]),
    ) by {
        assert(b[own[k] as int] == a[own[k] as int]);
    }
}

// The goal under every choice of values for its variables from x on.
fn emit(
    s: &mut ETerms,
    root: usize,
    k: &Vec<u8>,
    x: usize,
    sub: &mut Vec<Option<usize>>,
    nil: usize,
    act: usize,
    out: &mut Vec<usize>,
) -> (r: Result<(), EResource>)
    requires
        terms_ok(old(s)),
        root < old(s).arena.nodes@.len(),
        kinds_ok(term_of(old(s).arena.nodes@, root), k@, size(term_of(old(s).arena.nodes@, root))),
        x <= k@.len(),
        sub_fits(old(s).arena.nodes@, k@, old(sub)@, x as int),
        holds_at(old(s), nil, Term::Nil),
        holds_at(old(s), act, actual()),
        own_ok(old(s).arena.nodes@, old(out)@),
    ensures
        grown(old(s), final(s)),
        own_ok(final(s).arena.nodes@, final(out)@),
        old(out)@.is_prefix_of(final(out)@),
        sub_fits(final(s).arena.nodes@, k@, final(sub)@, x as int),
        forall|y: int| 0 <= y < x ==> #[trigger] final(sub)@[y] == old(sub)@[y],
        r is Ok ==> forall|m: Map<nat, Term>|
            fits(k@, m) && chosen(old(s).arena.nodes@, k@, old(sub)@, x as int, m) ==> listed(
                final(s).arena.nodes@,
                final(out)@,
                #[trigger] apply(term_of(old(s).arena.nodes@, root), m),
            ),
    decreases k@.len() - x,
{
    let ghost (s0, a, sub0, o0) = (*s, s.arena.nodes@, sub@, out@);
    let ghost l = term_of(a, root);
    if x >= k.len() {
        let ghost th = sub_map(a, sub@);
        proof {
            assert forall|y: nat| #[trigger]
                th.contains_key(y) <==> (y < sub@.len() && sub@[y as int] is Some) by {
                upto_has(sub@.len(), y);
            }
            assert(map_ok(a, sub@, th));
            assert forall|y: nat| #[trigger] occurs(y, l) implies th.contains_key(y) && ground(
                th[y],
            ) by {
                read_all(l, k@, y);
            }
            apply_ground(l, th);
        }
        let node = match s.inst(root, sub, Ghost(th)) {
            Ok(i) => i,
            Err(e) => {
                proof {
                    own_wait(a, s.arena.nodes@, o0);
                    sub_fits_grow(a, s.arena.nodes@, k@, sub0, x as int, Map::empty());
                    prefix_refl(o0);
                }
                return Err(e);
            },
        };
        out.push(node);
        proof {
            let b = s.arena.nodes@;
            own_wait(a, b, o0);
            sub_fits_grow(a, b, k@, sub0, x as int, Map::empty());
            prefix_push(o0, node);
            assert(own_ok(b, out@)) by {
                assert forall|q: int| 0 <= q < out@.len() implies (#[trigger] out@[q]) < b.len()
                    && ground(term_of(b, out@[q])) by {
                    if q < o0.len() {
                        assert(out@[q] == o0[q]);
                    }
                }
            }
            assert forall|m: Map<nat, Term>|
                fits(k@, m) && chosen(a, k@, sub0, x as int, m) implies listed(
                b,
                out@,
                #[trigger] apply(l, m),
            ) by {
                assert forall|y: nat| #[trigger] occurs(y, l) implies (m.contains_key(y)
                    == th.contains_key(y) && (m.contains_key(y) ==> m[y] == th[y])) by {
                    read_all(l, k@, y);
                }
                apply_agree(l, m, th);
                assert(term_of(b, out@[o0.len() as int]) == apply(l, m));
            }
        }
        return Ok(());
    }
    let kind = k[x];
    if kind == 0 {
        let r = emit(s, root, k, x + 1, sub, nil, act, out);
        proof {
            assert forall|m: Map<nat, Term>| #[trigger]
                chosen(a, k@, sub0, x as int, m) implies chosen(a, k@, sub0, x + 1, m) by {}
        }
        return r;
    }
    sub.set(x, Some(nil));
    let ghost sub1 = sub@;
    if let Err(e) = emit(s, root, k, x + 1, sub, nil, act, out) {
        return Err(e);
    }
    let ghost (b, o1) = (s.arena.nodes@, out@);
    let ghost sub2 = sub@;
    let ghost mut sub3 = sub2;
    if kind == 2 {
        sub.set(x, Some(act));
        proof {
            sub3 = sub@;
            assert(b[act as int] == a[act as int]);
            assert(b[nil as int] == a[nil as int]);
            assert(b[root as int] == a[root as int]);
        }
        if let Err(e) = emit(s, root, k, x + 1, sub, nil, act, out) {
            proof {
                prefix_trans(a, b, s.arena.nodes@);
                prefix_trans(o0, o1, out@);
            }
            return Err(e);
        }
    } else {
        proof {
            prefix_refl(b);
            prefix_refl(o1);
        }
    }
    proof {
        let c = s.arena.nodes@;
        prefix_trans(a, b, c);
        prefix_trans(o0, o1, out@);
        assert forall|m: Map<nat, Term>|
            fits(k@, m) && chosen(a, k@, sub0, x as int, m) implies listed(
            c,
            out@,
            #[trigger] apply(l, m),
        ) by {
            assert(m.contains_key(x as nat) && value_fits(k@[x as int], m[x as nat]));
            if m[x as nat] == Term::Nil {
                assert(chosen(a, k@, sub1, x + 1, m)) by {
                    assert forall|y: int|
                        0 <= y < x + 1 && #[trigger] k@[y] != 0 implies sub1[y] is Some
                        && m[y as nat] == term_of(a, sub1[y]->Some_0) by {
                        if y < x {
                            assert(sub1[y] == sub0[y]);
                        }
                    }
                }
                assert(listed(b, o1, apply(l, m)));
                listed_wait(b, c, o1, out@, apply(l, m));
            } else {
                assert(kind == 2);
                assert(chosen(b, k@, sub3, x + 1, m)) by {
                    assert forall|y: int|
                        0 <= y < x + 1 && #[trigger] k@[y] != 0 implies sub3[y] is Some
                        && m[y as nat] == term_of(b, sub3[y]->Some_0) by {
                        if y < x {
                            assert(sub2[y] == sub1[y]);
                            assert(sub1[y] == sub0[y]);
                            assert(sub3[y] == sub2[y]);
                            assert(b[sub0[y]->Some_0 as int] == a[sub0[y]->Some_0 as int]);
                        }
                    }
                }
                assert(term_of(b, root) == l);
            }
        }
    }
    Ok(())
}

fn goal_seeds(
    t: &ESorts,
    s: &mut ETerms,
    root: usize,
    n: usize,
    nil: usize,
    act: usize,
    out: &mut Vec<usize>,
) -> (r: Result<(), EStop>)
    requires
        t.ok(),
        terms_ok(old(s)),
        root < old(s).arena.nodes@.len(),
        holds_at(old(s), nil, Term::Nil),
        holds_at(old(s), act, actual()),
        own_ok(old(s).arena.nodes@, old(out)@),
    ensures
        grown(old(s), final(s)),
        own_ok(final(s).arena.nodes@, final(out)@),
        old(out)@.is_prefix_of(final(out)@),
        r is Ok ==> seeded_by(
            final(s).arena.nodes@,
            term_of(old(s).arena.nodes@, root),
            final(out)@,
        ),
{
    let ghost a = s.arena.nodes@;
    let ghost l = term_of(a, root);
    proof {
        grown_refl(s);
        prefix_refl(out@);
    }
    let k = match kinds_of(t, s, root, n) {
        Ok(Some(k)) => k,
        Ok(None) => {
            return Ok(());
        },
        Err(e) => {
            return Err(e);
        },
    };
    let mut sub = crate::wf_compile::no_names(n);
    let ghost sub0 = sub@;
    match emit(s, root, &k, 0, &mut sub, nil, act, out) {
        Ok(_) => {
            proof {
                assert forall|m: Map<nat, Term>| patient_lit(#[trigger] apply(l, m)) implies listed(
                    s.arena.nodes@,
                    out@,
                    apply(l, m),
                ) by {
                    image_fits(l, k@, m);
                    assert(chosen(a, k@, sub0, 0, m));
                }
            }
            Ok(())
        },
        Err(e) => Err(EStop::Bound(e)),
    }
}

// --- every goal the rules read ---
pub open spec fn item_seeded_by(nodes: Seq<ENode>, it: BodyItem, out: Seq<usize>) -> bool {
    forall|q: int|
        0 <= q < item_terms(it).len() ==> seeded_by(nodes, #[trigger] item_terms(it)[q], out)
}

proof fn seeded_wait(a: Seq<ENode>, b: Seq<ENode>, o0: Seq<usize>, o1: Seq<usize>, l: Term)
    requires
        a.is_prefix_of(b),
        o0.is_prefix_of(o1),
        own_ok(a, o0),
        seeded_by(a, l, o0),
    ensures
        seeded_by(b, l, o1),
{
    assert forall|m: Map<nat, Term>| patient_lit(#[trigger] apply(l, m)) implies listed(
        b,
        o1,
        apply(l, m),
    ) by {
        listed_wait(a, b, o0, o1, apply(l, m));
    }
}

proof fn item_wait(a: Seq<ENode>, b: Seq<ENode>, o0: Seq<usize>, o1: Seq<usize>, it: BodyItem)
    requires
        a.is_prefix_of(b),
        o0.is_prefix_of(o1),
        own_ok(a, o0),
        item_seeded_by(a, it, o0),
    ensures
        item_seeded_by(b, it, o1),
{
    assert forall|q: int| 0 <= q < item_terms(it).len() implies seeded_by(
        b,
        #[trigger] item_terms(it)[q],
        o1,
    ) by {
        seeded_wait(a, b, o0, o1, item_terms(it)[q]);
    }
}

fn item_seeds(
    t: &ESorts,
    s: &mut ETerms,
    it: &EBodyItem,
    n: usize,
    nil: usize,
    act: usize,
    out: &mut Vec<usize>,
) -> (r: Result<(), EStop>)
    requires
        t.ok(),
        terms_ok(old(s)),
        body_item_valid(old(s).arena.nodes@, it),
        holds_at(old(s), nil, Term::Nil),
        holds_at(old(s), act, actual()),
        own_ok(old(s).arena.nodes@, old(out)@),
    ensures
        grown(old(s), final(s)),
        own_ok(final(s).arena.nodes@, final(out)@),
        old(out)@.is_prefix_of(final(out)@),
        r is Ok ==> item_seeded_by(
            final(s).arena.nodes@,
            body_item_view(old(s).arena.nodes@, it),
            final(out)@,
        ),
{
    let ghost (s0, a, o0) = (*s, s.arena.nodes@, out@);
    let ghost view = body_item_view(a, it);
    match it {
        EBodyItem::Pos { root } => {
            assert(item_terms(view) =~= seq![term_of(a, *root)]);
            goal_seeds(t, s, *root, n, nil, act, out)
        },
        EBodyItem::Naf { roots } => {
            let ghost gs = root_terms(a, roots@);
            assert(item_terms(view) == gs);
            let mut q = 0usize;
            proof {
                grown_refl(s);
                prefix_refl(out@);
            }
            while q < roots.len()
                invariant
                    t.ok(),
                    terms_ok(s),
                    s0 == *old(s),
                    o0 == old(out)@,
                    a == s0.arena.nodes@,
                    a.is_prefix_of(s.arena.nodes@),
                    roots_valid(a, roots@),
                    gs == root_terms(a, roots@),
                    holds_at(s, nil, Term::Nil),
                    holds_at(s, act, actual()),
                    own_ok(s.arena.nodes@, out@),
                    o0.is_prefix_of(out@),
                    q <= roots@.len(),
                    forall|p: int| 0 <= p < q ==> seeded_by(s.arena.nodes@, #[trigger] gs[p], out@),
                decreases roots@.len() - q,
            {
                let root = roots[q];
                let ghost (b, o1) = (s.arena.nodes@, out@);
                assert(b[root as int] == a[root as int]);
                assert(gs[q as int] == term_of(b, root));
                if let Err(e) = goal_seeds(t, s, root, n, nil, act, out) {
                    proof {
                        prefix_trans(a, b, s.arena.nodes@);
                        prefix_trans(o0, o1, out@);
                    }
                    return Err(e);
                }
                proof {
                    let c = s.arena.nodes@;
                    prefix_trans(a, b, c);
                    prefix_trans(o0, o1, out@);
                    assert(c[nil as int] == b[nil as int]);
                    assert(c[act as int] == b[act as int]);
                    assert forall|p: int| 0 <= p <= q implies seeded_by(
                        c,
                        #[trigger] gs[p],
                        out@,
                    ) by {
                        if p < q {
                            seeded_wait(b, c, o1, out@, gs[p]);
                        }
                    }
                }
                q += 1;
            }
            Ok(())
        },
    }
}

pub open spec fn rule_seeded(nodes: Seq<ENode>, r: ERule, out: Seq<usize>) -> bool {
    forall|j: int|
        0 <= j < r.body@.len() ==> item_seeded_by(nodes, #[trigger] body_of(nodes, r)[j], out)
}

pub open spec fn rules_seeded(nodes: Seq<ENode>, rules: Seq<ERule>, out: Seq<usize>) -> bool {
    forall|g: int| 0 <= g < rules.len() ==> rule_seeded(nodes, #[trigger] rules[g], out)
}

pub proof fn rule_wait(a: Seq<ENode>, b: Seq<ENode>, o0: Seq<usize>, o1: Seq<usize>, r: ERule)
    requires
        a.is_prefix_of(b),
        o0.is_prefix_of(o1),
        own_ok(a, o0),
        body_items_valid(a, r.body@),
        rule_seeded(a, r, o0),
    ensures
        rule_seeded(b, r, o1),
{
    items_grow(a, b, r.body@);
    assert forall|j: int| 0 <= j < r.body@.len() implies item_seeded_by(
        b,
        #[trigger] body_of(b, r)[j],
        o1,
    ) by {
        item_wait(a, b, o0, o1, body_of(a, r)[j]);
    }
}

fn rule_seeds(
    t: &ESorts,
    s: &mut ETerms,
    r: &ERule,
    nil: usize,
    act: usize,
    out: &mut Vec<usize>,
) -> (done: Result<(), EStop>)
    requires
        t.ok(),
        terms_ok(old(s)),
        body_items_valid(old(s).arena.nodes@, r.body@),
        holds_at(old(s), nil, Term::Nil),
        holds_at(old(s), act, actual()),
        own_ok(old(s).arena.nodes@, old(out)@),
    ensures
        grown(old(s), final(s)),
        own_ok(final(s).arena.nodes@, final(out)@),
        old(out)@.is_prefix_of(final(out)@),
        done is Ok ==> rule_seeded(final(s).arena.nodes@, *r, final(out)@),
{
    let ghost (s0, a, o0) = (*s, s.arena.nodes@, out@);
    let mut j = 0usize;
    proof {
        grown_refl(s);
        prefix_refl(out@);
    }
    while j < r.body.len()
        invariant
            t.ok(),
            terms_ok(s),
            s0 == *old(s),
            o0 == old(out)@,
            a == s0.arena.nodes@,
            a.is_prefix_of(s.arena.nodes@),
            body_items_valid(a, r.body@),
            holds_at(s, nil, Term::Nil),
            holds_at(s, act, actual()),
            own_ok(s.arena.nodes@, out@),
            o0.is_prefix_of(out@),
            j <= r.body@.len(),
            forall|p: int|
                0 <= p < j ==> item_seeded_by(s.arena.nodes@, #[trigger] body_of(a, *r)[p], out@),
        decreases r.body@.len() - j,
    {
        let ghost (b, o1) = (s.arena.nodes@, out@);
        proof {
            items_grow(a, b, r.body@);
            assert(body_item_valid(b, &r.body@[j as int]));
            assert(body_of(b, *r)[j as int] == body_item_view(b, &r.body@[j as int]));
        }
        if let Err(e) = item_seeds(t, s, &r.body[j], r.nv, nil, act, out) {
            proof {
                prefix_trans(a, b, s.arena.nodes@);
                prefix_trans(o0, o1, out@);
            }
            return Err(e);
        }
        proof {
            let c = s.arena.nodes@;
            prefix_trans(a, b, c);
            prefix_trans(o0, o1, out@);
            assert(c[nil as int] == b[nil as int]);
            assert(c[act as int] == b[act as int]);
            assert forall|p: int| 0 <= p <= j implies item_seeded_by(
                c,
                #[trigger] body_of(a, *r)[p],
                out@,
            ) by {
                if p < j {
                    item_wait(b, c, o1, out@, body_of(a, *r)[p]);
                }
            }
        }
        j += 1;
    }
    proof {
        items_grow(a, s.arena.nodes@, r.body@);
        assert(body_of(s.arena.nodes@, *r) == body_of(a, *r));
    }
    Ok(())
}

pub fn patient_seeds(
    t: &ESorts,
    s: &mut ETerms,
    rules: &Vec<ERule>,
    Ghost(pats): Ghost<Seq<EPat>>,
) -> (r: Result<Vec<usize>, EStop>)
    requires
        t.ok(),
        terms_ok(old(s)),
        rules_ok(old(s).arena.nodes@, pats, rules@),
    ensures
        grown(old(s), final(s)),
        r matches Ok(out) ==> own_ok(final(s).arena.nodes@, out@) && rules_seeded(
            final(s).arena.nodes@,
            rules@,
            out@,
        ),
{
    let ghost (s0, a) = (*s, s.arena.nodes@);
    let nil = match s.nil() {
        Ok(i) => i,
        Err(e) => {
            return Err(EStop::Bound(e));
        },
    };
    let ghost s1 = *s;
    let mut name: Vec<u8> = Vec::with_capacity(6);
    name.push(97);
    name.push(99);
    name.push(116);
    name.push(117);
    name.push(97);
    name.push(108);
    if !is_actual(&name) {
        return Err(EStop::Unsettled);
    }
    let act = match s.atom(&name) {
        Ok(i) => i,
        Err(e) => {
            proof {
                grown_trans(&s0, &s1, s);
            }
            return Err(EStop::Bound(e));
        },
    };
    proof {
        grown_trans(&s0, &s1, s);
        assert(s.arena.nodes@[nil as int] == s1.arena.nodes@[nil as int]);
    }
    let mut out: Vec<usize> = Vec::new();
    let mut g = 0usize;
    while g < rules.len()
        invariant
            t.ok(),
            terms_ok(s),
            s0 == *old(s),
            terms_ok(&s0),
            a == s0.arena.nodes@,
            a.is_prefix_of(s.arena.nodes@),
            rules_ok(a, pats, rules@),
            holds_at(s, nil, Term::Nil),
            holds_at(s, act, actual()),
            own_ok(s.arena.nodes@, out@),
            g <= rules@.len(),
            forall|p: int| 0 <= p < g ==> rule_seeded(s.arena.nodes@, #[trigger] rules@[p], out@),
        decreases rules@.len() - g,
    {
        let ghost (b, o1) = (s.arena.nodes@, out@);
        proof {
            rules_grow(&s0, b, pats, rules@);
            assert(rule_ok(b, pats, rules@[g as int]));
            assert(group_ok(b, group_of(rules@[g as int])));
        }
        if let Err(e) = rule_seeds(t, s, &rules[g], nil, act, &mut out) {
            proof {
                prefix_trans(a, b, s.arena.nodes@);
            }
            return Err(e);
        }
        proof {
            let c = s.arena.nodes@;
            prefix_trans(a, b, c);
            assert(c[nil as int] == b[nil as int]);
            assert(c[act as int] == b[act as int]);
            assert forall|p: int| 0 <= p <= g implies rule_seeded(
                c,
                #[trigger] rules@[p],
                out@,
            ) by {
                if p < g {
                    assert(rule_ok(b, pats, rules@[p]));
                    assert(group_ok(b, group_of(rules@[p])));
                    rule_wait(b, c, o1, out@, rules@[p]);
                }
            }
        }
        g += 1;
    }
    Ok(out)
}

} // verus!
