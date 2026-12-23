use crate::k2_engine::{EBodyItem, EClause, var_spelling};
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{
    body_item_valid, body_item_view, body_items_valid, body_items_view, clause_valid, clause_view,
    root_terms, roots_models_prefix, roots_valid,
};
use crate::k2_term::*;
use crate::mc_g1::name_is;
#[cfg(verus_keep_ghost)]
use crate::wf_abs::*;
#[cfg(verus_keep_ghost)]
use crate::wf_compile::items_grow;
#[cfg(verus_keep_ghost)]
use crate::wf_join::{prefix_push, prefix_refl, prefix_trans};
use crate::wf_sorts::{ESorts, sorts_of};
#[cfg(verus_keep_ghost)]
use ckc_spec::model::{builtin, id_name};
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::{BodyItem, ascii};
use vstd::prelude::*;
use vstd::slice::slice_to_vec;

verus! {

// The clause the static gate reads (`pair_clause`), written into the document's own arena: the terms
// it keeps are the document's own nodes.
pub open spec fn added(a: Seq<ENode>, b: &ETermArena, r: usize, t: Term) -> bool {
    &&& arena_ok(b)
    &&& a.is_prefix_of(b.nodes@)
    &&& r < b.nodes@.len()
    &&& b.nodes@[r as int].term@ == t
}

fn put_nil(arena: &mut ETermArena) -> (r: usize)
    requires
        arena_ok(old(arena)),
    ensures
        added(old(arena).nodes@, final(arena), r, Term::Nil),
{
    let ghost a = arena.nodes@;
    let r = push_nil(arena);
    proof {
        prefix_push(a, arena.nodes@[r as int]);
        assert(arena@[r as int] == arena.nodes@[r as int].term@);
    }
    r
}

pub fn put_var(arena: &mut ETermArena, key: usize) -> (r: usize)
    requires
        arena_ok(old(arena)),
    ensures
        added(old(arena).nodes@, final(arena), r, Term::Var(key as nat)),
{
    let ghost a = arena.nodes@;
    let r = push_var(arena, key, var_spelling(key));
    proof {
        prefix_push(a, arena.nodes@[r as int]);
        assert(arena@[r as int] == arena.nodes@[r as int].term@);
    }
    r
}

pub fn put_comp(arena: &mut ETermArena, name: Vec<u8>, kids: Vec<usize>) -> (r: usize)
    requires
        arena_ok(old(arena)),
        kids@.len() > 0,
        roots_valid(old(arena).nodes@, kids@),
    ensures
        added(
            old(arena).nodes@,
            final(arena),
            r,
            Term::Comp(name@, root_terms(old(arena).nodes@, kids@)),
        ),
{
    let ghost a = arena.nodes@;
    let ghost (f, ks) = (name@, kids@);
    let r = push_comp(arena, name, kids);
    proof {
        prefix_push(a, arena.nodes@[r as int]);
        assert(arena@[r as int] == arena.nodes@[r as int].term@);
        assert(child_terms(a, ks) =~= root_terms(a, ks));
    }
    r
}

// What a reference position holds.
enum ERef {
    Var(usize),
    Identity(Vec<u8>, Vec<usize>),
    Actual,
    Other,
}

spec fn ref_is(nodes: Seq<ENode>, t: Term, r: ERef) -> bool {
    match r {
        ERef::Var(k) => t == Term::Var(k as nat),
        ERef::Identity(f, kids) => {
            &&& kids@.len() == 5
            &&& roots_valid(nodes, kids@)
            &&& f@ == id_name()
            &&& t == Term::Comp(f@, root_terms(nodes, kids@))
        },
        ERef::Actual => t == actual(),
        ERef::Other => !(t is Var) && !identity_shape(t) && t != actual(),
    }
}

fn ref_of(arena: &ETermArena, root: usize) -> (r: ERef)
    requires
        root_ok(arena, root),
    ensures
        ref_is(arena.nodes@, arena.nodes@[root as int].term@, r),
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
        reveal_strlit("$guideline_id");
        reveal_byteslit(b"$guideline_id");
        assert(b"$guideline_id"@ =~= ascii("$guideline_id"@));
        reveal_strlit("actual");
        reveal_byteslit(b"actual");
        assert(b"actual"@ =~= ascii("actual"@));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Var { key, .. } => ERef::Var(*key),
        ENodeKind::Atom { name } => if name_is(name, b"actual", Ghost("actual"@)) {
            ERef::Actual
        } else {
            ERef::Other
        },
        ENodeKind::Comp { name, child_roots, .. } => if child_roots.len() == 5 && name_is(
            name,
            b"$guideline_id",
            Ghost("$guideline_id"@),
        ) {
            proof {
                assert(child_terms(arena.nodes@, child_roots@) =~= root_terms(
                    arena.nodes@,
                    child_roots@,
                ));
            }
            ERef::Identity(slice_to_vec(name.as_slice()), slice_to_vec(child_roots.as_slice()))
        } else {
            ERef::Other
        },
        _ => ERef::Other,
    }
}

// The name + the arguments of a compound.
fn parts_of(arena: &ETermArena, root: usize) -> (r: Option<(Vec<u8>, Vec<usize>)>)
    requires
        root_ok(arena, root),
    ensures
        match r {
            Some((f, kids)) => {
                &&& roots_valid(arena.nodes@, kids@)
                &&& child_roots_before(kids@, root as int)
                &&& arena.nodes@[root as int].term@ == Term::Comp(
                    f@,
                    root_terms(arena.nodes@, kids@),
                )
            },
            None => !(arena.nodes@[root as int].term@ is Comp),
        },
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => {
            proof {
                assert(child_terms(arena.nodes@, child_roots@) =~= root_terms(
                    arena.nodes@,
                    child_roots@,
                ));
            }
            Some((slice_to_vec(name.as_slice()), slice_to_vec(child_roots.as_slice())))
        },
        _ => None,
    }
}

// `None` = a variable number the pair cannot carry.
fn deps_pair_exec(arena: &mut ETermArena, root: usize) -> (r: Option<usize>)
    requires
        arena_ok(old(arena)),
        root < old(arena).nodes@.len(),
    ensures
        r matches Some(x) ==> added(
            old(arena).nodes@,
            final(arena),
            x,
            deps_pair(old(arena).nodes@[root as int].term@),
        ),
    decreases root,
{
    let ghost a = arena.nodes@;
    let (name, kids) = match parts_of(arena, root) {
        Some(p) if p.1.len() == 2 => p,
        _ => {
            proof {
                prefix_refl(a);
            }
            return Some(root);
        },
    };
    let ghost d = a[root as int].term@;
    let ghost args = root_terms(a, kids@);
    let (first, rest) = (kids[0], kids[1]);
    assert(args[0] == a[first as int].term@ && args[1] == a[rest as int].term@);
    let head = match ref_of(arena, first) {
        ERef::Var(k) => {
            if k >= usize::MAX / 2 {
                return None;
            }
            put_var(arena, 2 * k + 1)
        },
        _ => put_nil(arena),
    };
    let ghost b = arena.nodes@;
    assert(b[rest as int] == a[rest as int]);
    let tail = match deps_pair_exec(arena, rest) {
        Some(x) => x,
        None => {
            return None;
        },
    };
    let ghost c = arena.nodes@;
    assert(c[head as int] == b[head as int]);
    let mut out: Vec<usize> = Vec::with_capacity(2);
    out.push(head);
    out.push(tail);
    let r = put_comp(arena, name, out);
    proof {
        prefix_trans(a, b, c);
        prefix_trans(a, c, arena.nodes@);
        assert(root_terms(c, out@) =~= seq![
            match args[0] {
                Term::Var(x) => Term::Var((2 * x + 1) as nat),
                _ => Term::Nil,
            },
            deps_pair(args[1]),
        ]);
    }
    Some(r)
}

fn arg_pair_exec(arena: &mut ETermArena, root: usize, s: u8, first: bool) -> (r: Option<usize>)
    requires
        arena_ok(old(arena)),
        root < old(arena).nodes@.len(),
    ensures
        r matches Some(x) ==> added(
            old(arena).nodes@,
            final(arena),
            x,
            arg_pair(s, old(arena).nodes@[root as int].term@, first),
        ),
{
    let ghost a = arena.nodes@;
    let ghost t = a[root as int].term@;
    proof {
        prefix_refl(a);
    }
    if s == 78 {
        return Some(put_nil(arena));
    }
    if s != 67 && s != 73 {
        return Some(
            if first {
                root
            } else {
                put_nil(arena)
            },
        );
    }
    match ref_of(arena, root) {
        ERef::Var(k) => {
            if k >= usize::MAX / 2 {
                return None;
            }
            Some(
                put_var(
                    arena,
                    if first {
                        2 * k
                    } else {
                        2 * k + 1
                    },
                ),
            )
        },
        ERef::Actual => Some(
            if first {
                root
            } else {
                put_nil(arena)
            },
        ),
        ERef::Other => Some(put_nil(arena)),
        ERef::Identity(name, mut kids) => {
            let ghost args = root_terms(a, kids@);
            let ghost k0 = kids@;
            let deps = kids[4];
            assert(args[4] == a[deps as int].term@);
            let last = if first {
                match deps_pair_exec(arena, deps) {
                    Some(x) => x,
                    None => {
                        return None;
                    },
                }
            } else {
                put_nil(arena)
            };
            let ghost b = arena.nodes@;
            proof {
                roots_models_prefix(a, b, k0);
            }
            kids.set(4, last);
            proof {
                assert forall|i: int| 0 <= i < kids@.len() implies kids@[i] < b.len() by {
                    if i != 4 {
                        assert(kids@[i] == k0[i]);
                    }
                }
                assert(root_terms(b, kids@) =~= args.update(4, b[last as int].term@));
            }
            let r = put_comp(arena, name, kids);
            proof {
                prefix_trans(a, b, arena.nodes@);
            }
            Some(r)
        },
    }
}

fn pair_lit_exec(t: &ESorts, arena: &mut ETermArena, root: usize) -> (r: Option<usize>)
    requires
        t.ok(),
        arena_ok(old(arena)),
        root < old(arena).nodes@.len(),
    ensures
        r matches Some(x) ==> added(
            old(arena).nodes@,
            final(arena),
            x,
            pair_lit(old(arena).nodes@[root as int].term@),
        ),
{
    let ghost a = arena.nodes@;
    proof {
        prefix_refl(a);
    }
    let (name, srcs) = match parts_of(arena, root) {
        Some(p) => p,
        None => {
            return Some(root);
        },
    };
    let n = srcs.len();
    if n == 0 || n >= usize::MAX / 2 {
        return None;
    }
    let ghost args = root_terms(a, srcs@);
    let ghost want = pair_lit(a[root as int].term@)->Comp_1;
    let i = t.slot(&name, n);
    let sorts = sorts_of(i);
    let mut kids: Vec<usize> = Vec::with_capacity(2 * n);
    let mut k = 0usize;
    proof {
        assert(root_terms(a, kids@) =~= want.take(0));
    }
    while k < n
        invariant
            arena_ok(arena),
            a.is_prefix_of(arena.nodes@),
            n == srcs@.len(),
            n < usize::MAX / 2,
            k <= n,
            roots_valid(a, srcs@),
            args == root_terms(a, srcs@),
            sorts@ == letters(i as int),
            i == slot_from(name@, n as nat, 0),
            want == Seq::new(
                (2 * args.len()) as nat,
                |q: int| arg_pair(letter(name@, args.len(), q / 2), args[q / 2], q % 2 == 0),
            ),
            kids@.len() == 2 * k,
            roots_valid(arena.nodes@, kids@),
            root_terms(arena.nodes@, kids@) == want.take(2 * k as int),
        decreases n - k,
    {
        let s = if k < sorts.len() {
            sorts[k]
        } else {
            82
        };
        assert(s == letter(name@, args.len(), k as int));
        let src = srcs[k];
        assert(args[k as int] == a[src as int].term@);
        let ghost (b, k0) = (arena.nodes@, kids@);
        assert(b[src as int] == a[src as int]);
        let x = match arg_pair_exec(arena, src, s, true) {
            Some(x) => x,
            None => {
                return None;
            },
        };
        let ghost c = arena.nodes@;
        proof {
            prefix_trans(a, b, c);
            assert(c[src as int] == b[src as int]);
        }
        let y = match arg_pair_exec(arena, src, s, false) {
            Some(y) => y,
            None => {
                return None;
            },
        };
        kids.push(x);
        kids.push(y);
        proof {
            let d = arena.nodes@;
            prefix_trans(a, c, d);
            prefix_trans(b, c, d);
            roots_models_prefix(b, d, k0);
            assert(d[x as int] == c[x as int]);
            assert(d[x as int].term@ == want[2 * k as int]);
            assert(d[y as int].term@ == want[2 * k as int + 1]);
            assert(root_terms(d, kids@) =~= want.take(2 * k + 2)) by {
                assert forall|q: int| 0 <= q < 2 * k implies #[trigger] root_terms(d, kids@)[q]
                    == want[q] by {
                    assert(root_terms(d, k0)[q] == want.take(2 * k as int)[q]);
                }
            }
        }
        k += 1;
    }
    let ghost b = arena.nodes@;
    let r = put_comp(arena, name, kids);
    proof {
        prefix_trans(a, b, arena.nodes@);
        assert(want.take(2 * n as int) =~= want);
    }
    Some(r)
}

pub fn built_in(arena: &ETermArena, root: usize) -> (r: bool)
    requires
        root_ok(arena, root),
    ensures
        r == builtin(arena.nodes@[root as int].term@),
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => crate::compare_impl::is_builtin_exec(
            name,
            child_roots.len(),
        ),
        _ => false,
    }
}

fn pair_goals_exec(t: &ESorts, arena: &mut ETermArena, roots: &Vec<usize>) -> (r: Option<
    Vec<usize>,
>)
    requires
        t.ok(),
        arena_ok(old(arena)),
        roots_valid(old(arena).nodes@, roots@),
    ensures
        r matches Some(v) ==> {
            &&& arena_ok(final(arena))
            &&& old(arena).nodes@.is_prefix_of(final(arena).nodes@)
            &&& roots_valid(final(arena).nodes@, v@)
            &&& root_terms(final(arena).nodes@, v@) == pair_goals(
                root_terms(old(arena).nodes@, roots@),
            )
        },
{
    let ghost a = arena.nodes@;
    let ghost gs = root_terms(a, roots@);
    let mut out: Vec<usize> = Vec::new();
    let mut k = 0usize;
    proof {
        prefix_refl(a);
        assert(root_terms(a, out@) =~= pair_goals(gs.take(0)));
    }
    while k < roots.len()
        invariant
            t.ok(),
            arena_ok(arena),
            a.is_prefix_of(arena.nodes@),
            roots_valid(a, roots@),
            gs == root_terms(a, roots@),
            k <= roots@.len(),
            roots_valid(arena.nodes@, out@),
            root_terms(arena.nodes@, out@) == pair_goals(gs.take(k as int)),
        decreases roots@.len() - k,
    {
        let root = roots[k];
        let ghost (b, o0) = (arena.nodes@, out@);
        proof {
            assert(b[root as int] == a[root as int]);
            assert(gs[k as int] == a[root as int].term@);
            assert(gs.take(k + 1).drop_last() =~= gs.take(k as int));
            assert(gs.take(k + 1).last() == gs[k as int]);
        }
        if !built_in(arena, root) {
            let x = match pair_lit_exec(t, arena, root) {
                Some(x) => x,
                None => {
                    return None;
                },
            };
            out.push(x);
            proof {
                let c = arena.nodes@;
                prefix_trans(a, b, c);
                roots_models_prefix(b, c, o0);
                assert(root_terms(c, out@) =~= root_terms(c, o0).push(pair_lit(gs[k as int])));
            }
        }
        k += 1;
    }
    proof {
        assert(gs.take(k as int) =~= gs);
    }
    Some(out)
}

pub fn pair_clause_exec(t: &ESorts, arena: &mut ETermArena, clause: &EClause) -> (r: Option<
    EClause,
>)
    requires
        t.ok(),
        arena_ok(old(arena)),
        clause_valid(old(arena).nodes@, clause),
    ensures
        r matches Some(c) ==> {
            &&& arena_ok(final(arena))
            &&& old(arena).nodes@.is_prefix_of(final(arena).nodes@)
            &&& clause_valid(final(arena).nodes@, &c)
            &&& clause_view(final(arena).nodes@, &c) == pair_clause(
                clause_view(old(arena).nodes@, clause),
            )
        },
{
    let ghost a = arena.nodes@;
    let ghost c = clause_view(a, clause);
    let head = match pair_lit_exec(t, arena, clause.head) {
        Some(x) => x,
        None => {
            return None;
        },
    };
    let ghost h = arena.nodes@;
    let mut body: Vec<EBodyItem> = Vec::new();
    let mut j = 0usize;
    proof {
        prefix_refl(h);
        assert(body_items_view(h, body@) =~= pair_body(c.body.take(0)));
    }
    while j < clause.body.len()
        invariant
            t.ok(),
            arena_ok(arena),
            a.is_prefix_of(h),
            h.is_prefix_of(arena.nodes@),
            a.is_prefix_of(arena.nodes@),
            clause_valid(a, clause),
            c == clause_view(a, clause),
            j <= clause.body@.len(),
            body_items_valid(arena.nodes@, body@),
            body_items_view(arena.nodes@, body@) == pair_body(c.body.take(j as int)),
        decreases clause.body@.len() - j,
    {
        let ghost (b, o0) = (arena.nodes@, body@);
        proof {
            assert(body_item_valid(a, &clause.body@[j as int]));
            assert(c.body[j as int] == body_item_view(a, &clause.body@[j as int]));
            assert(c.body.take(j + 1).drop_last() =~= c.body.take(j as int));
            assert(c.body.take(j + 1).last() == c.body[j as int]);
        }
        let item: Option<EBodyItem> = match &clause.body[j] {
            EBodyItem::Pos { root } => {
                assert(b[*root as int] == a[*root as int]);
                if built_in(arena, *root) {
                    None
                } else {
                    match pair_lit_exec(t, arena, *root) {
                        Some(x) => Some(EBodyItem::Pos { root: x }),
                        None => {
                            return None;
                        },
                    }
                }
            },
            EBodyItem::Naf { roots } => {
                proof {
                    roots_models_prefix(a, b, roots@);
                }
                match pair_goals_exec(t, arena, roots) {
                    Some(v) => if v.len() == 0 {
                        None
                    } else {
                        Some(EBodyItem::Naf { roots: v })
                    },
                    None => {
                        return None;
                    },
                }
            },
        };
        let ghost d = arena.nodes@;
        proof {
            if item is None && d == b {
                prefix_refl(b);
            }
            prefix_trans(a, b, d);
            prefix_trans(h, b, d);
            items_grow(b, d, o0);
        }
        if let Some(it) = item {
            proof {
                assert(pair_item(c.body[j as int]) =~= seq![body_item_view(d, &it)]);
                assert(body_item_valid(d, &it));
            }
            body.push(it);
            proof {
                assert forall|i: int| 0 <= i < body@.len() implies #[trigger] body_item_valid(
                    d,
                    &body@[i],
                ) by {
                    if i < o0.len() {
                        assert(body@[i] == o0[i]);
                        assert(body_item_valid(d, &o0[i]));
                    }
                }
                assert(body_items_view(d, body@) =~= body_items_view(d, o0) + pair_item(
                    c.body[j as int],
                ));
            }
        } else {
            proof {
                assert(pair_item(c.body[j as int]) =~= Seq::<BodyItem>::empty());
                assert(body_items_view(d, o0) + pair_item(c.body[j as int]) =~= body_items_view(
                    d,
                    o0,
                ));
            }
        }
        j += 1;
    }
    proof {
        assert(c.body.take(j as int) =~= c.body);
        assert(arena.nodes@[head as int] == h[head as int]);
    }
    Some(EClause { head, body })
}

} // verus!
