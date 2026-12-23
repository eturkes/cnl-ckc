use crate::k2_engine::{EBodyItem, EClause};
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{root_terms, roots_valid};
use crate::k2_term::{ENode, ENodeKind, ETermArena};
use ckc_spec::model::Question;
use ckc_spec::term::Term;
use ckc_spec::v1text::{BodyItem, DocClause};
#[cfg(verus_keep_ghost)]
use vstd::assert_seqs_equal;
use vstd::prelude::*;

verus! {

// --- the question as arena roots ---
// The two conjuncts of a ','/2 goal, if the term at root is one.
fn conj_split(arena: &ETermArena, root: usize) -> (out: Option<(usize, usize)>)
    requires
        crate::k2_term::root_ok(arena, root),
    ensures
        out matches Some((l, r)) ==> l < root && r < root && ckc_spec::model::conj_goals(
            arena@[root as int],
        ) == ckc_spec::model::conj_goals(arena@[l as int]) + ckc_spec::model::conj_goals(
            arena@[r as int],
        ),
        out is None ==> ckc_spec::model::conj_goals(arena@[root as int]) == seq![
            arena@[root as int],
        ],
{
    proof {
        assert(crate::k2_term::node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => {
            let ghost args = crate::k2_term::child_terms(arena.nodes@, child_roots@);
            let comma: &[u8] = b",";
            proof {
                assert(arena@[root as int] == Term::Comp(name@, args));
                reveal_byteslit(b",");
                reveal_strlit(",");
                reveal(ckc_spec::v1text::ascii);
                assert(comma@ == ckc_spec::engine::comma_name());
            }
            if child_roots.len() == 2 && crate::k3_front::bytes_equal(name, comma) {
                let l = child_roots[0];
                let r = child_roots[1];
                proof {
                    assert(args[0] == arena@[l as int]);
                    assert(args[1] == arena@[r as int]);
                }
                Some((l, r))
            } else {
                None
            }
        },
        _ => None,
    }
}

// The ','/2 tree at root, flattened left to right onto out (conj_goals).
fn conj_roots(arena: &ETermArena, root: usize, out: &mut Vec<usize>)
    requires
        crate::k2_term::root_ok(arena, root),
        roots_valid(arena.nodes@, old(out)@),
    ensures
        roots_valid(arena.nodes@, final(out)@),
        root_terms(arena.nodes@, final(out)@) == root_terms(arena.nodes@, old(out)@)
            + ckc_spec::model::conj_goals(arena@[root as int]),
    decreases root,
{
    let ghost nodes = arena.nodes@;
    let ghost o0 = out@;
    match conj_split(arena, root) {
        Some((l, r)) => {
            conj_roots(arena, l, out);
            let ghost o1 = out@;
            conj_roots(arena, r, out);
            proof {
                let gl = ckc_spec::model::conj_goals(arena@[l as int]);
                let gr = ckc_spec::model::conj_goals(arena@[r as int]);
                assert(root_terms(nodes, o0) + gl + gr =~= root_terms(nodes, o0) + (gl + gr));
            }
        },
        None => {
            out.push(root);
            proof {
                assert(root_terms(nodes, out@) =~= root_terms(nodes, o0) + seq![
                    arena@[root as int],
                ]);
            }
        },
    }
}

// The first argument's root (replay::arg(t, 0)), None where it is Nil.
fn first_arg(arena: &ETermArena, root: usize) -> (out: Option<usize>)
    requires
        crate::k2_term::root_ok(arena, root),
    ensures
        out matches Some(a) ==> a < arena.nodes@.len() && arena@[a as int] == ckc_spec::replay::arg(
            arena@[root as int],
            0,
        ),
        out is None ==> ckc_spec::replay::arg(arena@[root as int], 0) == Term::Nil,
{
    proof {
        assert(crate::k2_term::node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => {
            let ghost args = crate::k2_term::child_terms(arena.nodes@, child_roots@);
            proof {
                assert(arena@[root as int] == Term::Comp(name@, args));
            }
            if child_roots.len() > 0 {
                proof {
                    assert(args[0] == arena@[child_roots@[0] as int]);
                }
                Some(child_roots[0])
            } else {
                None
            }
        },
        _ => None,
    }
}

pub struct EQuestion {
    pub goals: Vec<usize>,
    pub proj: Vec<usize>,
    pub clause: EClause,
}

pub open spec fn question_ok(nodes: Seq<ENode>, eq: &EQuestion, q: Question) -> bool {
    &&& roots_valid(nodes, eq.goals@)
    &&& root_terms(nodes, eq.goals@) == q.goals
    &&& roots_valid(nodes, eq.proj@)
    &&& root_terms(nodes, eq.proj@) == q.projection
    &&& crate::k2_engine::clause_valid(nodes, &eq.clause)
    &&& crate::k2_engine::clause_view(nodes, &eq.clause) == ckc_spec::model::question_clause(q)
}

// question_of(custody's query, its rows) as roots: goals, projection, the clause `sol(…) :- goals`.
pub fn build_question(arena: &mut ETermArena, query: &crate::k2_answers::EQuery) -> (out: EQuestion)
    requires
        crate::k2_term::arena_ok(old(arena)),
        crate::k2_answers::query_ok(old(arena).nodes@, query),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        question_ok(
            final(arena).nodes@,
            &out,
            ckc_spec::model::question_of(query.file@, root_terms(old(arena).nodes@, query.rows@)),
        ),
{
    let ghost a0 = arena.nodes@;
    let ghost rows = root_terms(a0, query.rows@);
    let ghost q = ckc_spec::model::question_of(query.file@, rows);
    let mut goals: Vec<usize> = Vec::new();
    proof {
        assert(root_terms(a0, goals@) =~= Seq::<Term>::empty());
    }
    conj_roots(arena, query.goal, &mut goals);
    proof {
        assert(root_terms(a0, goals@) =~= q.goals);
        assert(a0.is_prefix_of(a0)) by {
            assert(a0.take(a0.len() as int) =~= a0);
        }
    }
    let mut proj: Vec<usize> = Vec::new();
    let mut i = 0usize;
    while i < query.rows.len()
        invariant
            crate::k2_term::arena_ok(arena),
            a0 == old(arena).nodes@,
            a0.is_prefix_of(arena.nodes@),
            crate::k2_answers::query_ok(a0, query),
            rows == root_terms(a0, query.rows@),
            q == ckc_spec::model::question_of(query.file@, rows),
            roots_valid(arena.nodes@, goals@),
            root_terms(arena.nodes@, goals@) == q.goals,
            i <= query.rows@.len(),
            proj@.len() == i,
            roots_valid(arena.nodes@, proj@),
            forall|k: int|
                0 <= k < i ==> #[trigger] arena.nodes@[proj@[k] as int].term@
                    == ckc_spec::replay::arg(rows[k], 0),
        decreases query.rows.len() - i,
    {
        let ghost before = arena.nodes@;
        let row = query.rows[i];
        proof {
            assert(row < a0.len());
            assert(before[row as int] == a0[row as int]);
            assert(rows[i as int] == a0[row as int].term@);
        }
        let a = match first_arg(arena, row) {
            Some(a) => a,
            None => crate::k2_term::push_nil(arena),
        };
        proof {
            crate::k2_load::prefix_chain(a0, before, arena.nodes@);
            crate::k2_engine::roots_models_prefix(before, arena.nodes@, goals@);
            crate::k2_engine::roots_models_prefix(before, arena.nodes@, proj@);
        }
        proj.push(a);
        proof {
            assert forall|k: int|
                0 <= k < i + 1 implies #[trigger] arena.nodes@[proj@[k] as int].term@
                == ckc_spec::replay::arg(rows[k], 0) by {
                if k < i {
                    assert(arena.nodes@[proj@[k] as int].term@ == before[proj@[k] as int].term@);
                }
            }
        }
        i += 1;
    }
    let ghost a1 = arena.nodes@;
    proof {
        assert(root_terms(a1, proj@) =~= q.projection);
    }
    let list = crate::k2_walk::list_root(arena, &proj);
    let name: &[u8] = b"sol";
    proof {
        reveal_byteslit(b"sol");
        reveal_strlit("sol");
        reveal(ckc_spec::v1text::ascii);
        assert(name@ == ckc_spec::v1text::ascii("sol"@));
    }
    let head = crate::k2_output::comp1(arena, name, list);
    let ghost a2 = arena.nodes@;
    proof {
        crate::k2_load::prefix_chain(a0, a1, a2);
        crate::k2_engine::roots_models_prefix(a1, a2, goals@);
        crate::k2_engine::roots_models_prefix(a1, a2, proj@);
        assert(a2[head as int].term@ == ckc_spec::answers::sol_term(q.projection));
    }
    let mut body: Vec<EBodyItem> = Vec::new();
    let mut k = 0usize;
    while k < goals.len()
        invariant
            k <= goals@.len(),
            body@.len() == k,
            forall|j: int|
                0 <= j < k ==> #[trigger] body@[j] == (EBodyItem::Pos { root: goals@[j] }),
        decreases goals.len() - k,
    {
        body.push(EBodyItem::Pos { root: goals[k] });
        k += 1;
    }
    let clause = EClause { head, body };
    proof {
        assert forall|j: int|
            0 <= j < clause.body@.len() implies #[trigger] crate::k2_engine::body_item_valid(
            a2,
            &clause.body@[j],
        ) by {
            assert(clause.body@[j] == (EBodyItem::Pos { root: goals@[j] }));
        }
        assert(crate::k2_engine::clause_valid(a2, &clause));
        assert(crate::k2_engine::body_items_view(a2, clause.body@) =~= q.goals.map_values(
            |g: Term| BodyItem::Pos(g),
        )) by {
            assert forall|j: int|
                0 <= j < clause.body@.len() implies crate::k2_engine::body_item_view(
                a2,
                &clause.body@[j],
            ) == BodyItem::Pos(q.goals[j]) by {
                assert(clause.body@[j] == (EBodyItem::Pos { root: goals@[j] }));
                assert(root_terms(a2, goals@)[j] == a2[goals@[j] as int].term@);
            }
        }
        assert(crate::k2_engine::clause_view(a2, &clause) == ckc_spec::model::question_clause(q));
    }
    EQuestion { goals, proj, clause }
}

// The first goal | answer row that is not safe, 1-based; custody lets no row through once every goal is safe.
pub enum EUnsafe {
    Goal(usize),
    Row(usize),
}

// --- question admission (contract wfc D9: goal positions 1-based) ---
proof fn list_occurs(ps: Seq<Term>, x: nat)
    ensures
        ckc_spec::engine::occurs(x, ckc_spec::engine::list_term(ps)) == exists|r: int|
            0 <= r < ps.len() && #[trigger] ckc_spec::engine::occurs(x, ps[r]),
    decreases ps.len(),
{
    if ps.len() > 0 {
        let rest = ps.drop_first();
        list_occurs(rest, x);
        let lt = ckc_spec::engine::list_term(rest);
        let args = seq![ps[0], lt];
        assert(ckc_spec::engine::list_term(ps) == Term::Comp(ckc_spec::v1text::cons_name(), args));
        crate::mc_safe::occurs_all_any(x, args);
        if ckc_spec::engine::occurs(x, ckc_spec::engine::list_term(ps))
            && !ckc_spec::engine::occurs(x, ps[0]) {
            let k = choose|k: int|
                0 <= k < args.len() && #[trigger] ckc_spec::engine::occurs(x, args[k]);
            assert(k == 1);
            let r = choose|r: int|
                0 <= r < rest.len() && #[trigger] ckc_spec::engine::occurs(x, rest[r]);
            assert(rest[r] == ps[r + 1]);
        }
        if exists|r: int| 0 <= r < ps.len() && #[trigger] ckc_spec::engine::occurs(x, ps[r]) {
            let r = choose|r: int|
                0 <= r < ps.len() && #[trigger] ckc_spec::engine::occurs(x, ps[r]);
            if r == 0 {
                assert(ckc_spec::engine::occurs(x, args[0]));
            } else {
                assert(rest[r - 1] == ps[r]);
                assert(ckc_spec::engine::occurs(x, args[1]));
            }
        }
    }
}

// The answer head's variables = the projection's.
pub proof fn sol_vars(ps: Seq<Term>, x: nat)
    ensures
        ckc_spec::model::vars(ckc_spec::answers::sol_term(ps)).contains(x)
            == ckc_spec::model::vars_all(ps).contains(x),
{
    let l = ckc_spec::engine::list_term(ps);
    let args = seq![l];
    crate::mc_safe::vars_occurs(ckc_spec::answers::sol_term(ps), x);
    crate::mc_safe::occurs_all_any(x, args);
    list_occurs(ps, x);
    crate::mc_safe::vars_all_any(ps, x);
    if ckc_spec::engine::occurs(x, ckc_spec::answers::sol_term(ps)) {
        let k = choose|k: int|
            0 <= k < args.len() && #[trigger] ckc_spec::engine::occurs(x, args[k]);
        assert(k == 0);
    }
    if ckc_spec::engine::occurs(x, l) {
        assert(ckc_spec::engine::occurs(x, args[0]));
    }
}

// The first goal that is not left-to-right safe, else the first answer row whose variable no goal
// binds; Ok → safe_question + the question clause's safe_clause.
pub fn question_check(
    arena: &ETermArena,
    eq: &EQuestion,
    Ghost(q): Ghost<Question>,
    n: usize,
) -> (out: Result<(), EUnsafe>)
    requires
        crate::k2_term::arena_ok(arena),
        question_ok(arena.nodes@, eq, q),
        crate::mc_safe::vars_below(ckc_spec::model::question_clause(q), n as nat),
    ensures
        out is Ok ==> ckc_spec::model::safe_question(q) && ckc_spec::model::safe_clause(
            ckc_spec::model::question_clause(q),
        ),
{
    let ghost qc = ckc_spec::model::question_clause(q);
    let mut bv = crate::mc_safe::none_flags(n);
    let ghost mut b: Set<nat> = Set::empty();
    let mut binders = crate::mc_safe::none_flags(n);
    let ghost mut bs: Set<nat> = Set::empty();
    let mut j = 0usize;
    proof {
        assert(q.goals.skip(0) =~= q.goals);
    }
    while j < eq.goals.len()
        invariant
            crate::k2_term::arena_ok(arena),
            question_ok(arena.nodes@, eq, q),
            qc == ckc_spec::model::question_clause(q),
            crate::mc_safe::vars_below(qc, n as nat),
            j <= eq.goals@.len(),
            bv@.len() == n,
            crate::mc_safe::set_of(bv@, b),
            binders@.len() == n,
            crate::mc_safe::set_of(binders@, bs),
            forall|x: nat| #[trigger]
                bs.contains(x) == exists|q2: int|
                    0 <= q2 < j && #[trigger] ckc_spec::model::item_binds(qc.body[q2]).contains(x),
            ckc_spec::model::items_safe(qc, 0, Set::empty()) == ckc_spec::model::items_safe(
                qc,
                j as nat,
                b,
            ),
            ckc_spec::model::conj_safe(q.goals, Set::empty()) == ckc_spec::model::conj_safe(
                q.goals.skip(j as int),
                b,
            ),
        decreases eq.goals.len() - j,
    {
        let root = eq.goals[j];
        let ghost l = arena@[root as int];
        proof {
            assert(root_terms(arena.nodes@, eq.goals@)[j as int] == l);
            assert(qc.body[j as int] == BodyItem::Pos(l));
            assert forall|x: nat| #[trigger] ckc_spec::model::vars(l).contains(x) implies x < n by {
                assert(ckc_spec::model::item_vars(qc.body[j as int]).contains(x));
            }
            assert(q.goals.skip(j as int)[0] == l);
            assert(q.goals.skip(j as int).drop_first() =~= q.goals.skip(j as int + 1));
        }
        let next = match crate::mc_safe::pos_step(arena, root, &bv, Ghost(b), n) {
            None => return Err(EUnsafe::Goal(j + 1)),
            Some(next) => next,
        };
        let ghost lb = ckc_spec::model::binds(l);
        proof {
            assert(ckc_spec::model::item_binds(qc.body[j as int]) == lb);
            assert forall|x: nat| #[trigger] lb.contains(x) implies x < n by {
                assert(b.union(lb).contains(x));
            }
        }
        let lflags = crate::mc_safe::pos_binds(arena, root, n);
        binders = crate::mc_safe::union_flags(&binders, &lflags, Ghost(bs), Ghost(lb));
        proof {
            bs = bs.union(lb);
            assert forall|x: nat| #[trigger]
                bs.contains(x) == exists|q2: int|
                    0 <= q2 < j + 1 && #[trigger] ckc_spec::model::item_binds(qc.body[q2]).contains(
                        x,
                    ) by {
                if lb.contains(x) {
                    assert(ckc_spec::model::item_binds(qc.body[j as int]).contains(x));
                }
            }
            b = b.union(lb);
        }
        bv = next;
        j += 1;
    }
    proof {
        assert forall|x: nat| #[trigger]
            bs.contains(x) == ckc_spec::model::binders(qc.body).contains(x) by {
            crate::mc_safe::binders_any(qc.body, x);
        }
        assert(bs =~= ckc_spec::model::binders(qc.body));
        assert(q.goals.skip(j as int).len() == 0);
    }
    let mut r = 0usize;
    while r < eq.proj.len()
        invariant
            crate::k2_term::arena_ok(arena),
            question_ok(arena.nodes@, eq, q),
            qc == ckc_spec::model::question_clause(q),
            crate::mc_safe::vars_below(qc, n as nat),
            binders@.len() == n,
            crate::mc_safe::set_of(binders@, bs),
            bs == ckc_spec::model::binders(qc.body),
            ckc_spec::model::items_safe(qc, 0, Set::empty()),
            ckc_spec::model::conj_safe(q.goals, Set::empty()),
            r <= eq.proj@.len(),
            forall|r2: int, x: nat|
                0 <= r2 < r && #[trigger] ckc_spec::engine::occurs(x, q.projection[r2])
                    ==> bs.contains(x),
        decreases eq.proj.len() - r,
    {
        let p = eq.proj[r];
        proof {
            assert(root_terms(arena.nodes@, eq.proj@)[r as int] == arena@[p as int]);
            assert(arena@[p as int] == q.projection[r as int]);
            assert forall|x: nat| #[trigger]
                ckc_spec::model::vars(arena@[p as int]).contains(x) implies x < n by {
                crate::mc_safe::vars_occurs(arena@[p as int], x);
                crate::mc_safe::vars_all_any(q.projection, x);
                sol_vars(q.projection, x);
            }
        }
        let pf = crate::mc_safe::term_flags(arena, p, n);
        if !crate::mc_safe::subset_flags(
            &pf,
            &binders,
            Ghost(ckc_spec::model::vars(arena@[p as int])),
            Ghost(bs),
        ) {
            return Err(EUnsafe::Row(r + 1));
        }
        proof {
            assert forall|r2: int, x: nat|
                0 <= r2 < r + 1 && #[trigger] ckc_spec::engine::occurs(
                    x,
                    q.projection[r2],
                ) implies bs.contains(x) by {
                if r2 == r {
                    crate::mc_safe::vars_occurs(arena@[p as int], x);
                }
            }
        }
        r += 1;
    }
    proof {
        assert(ckc_spec::model::vars_all(q.projection).subset_of(ckc_spec::model::binders(qc.body)))
            by {
            assert forall|x: nat|
                ckc_spec::model::vars_all(q.projection).contains(
                    x,
                ) implies ckc_spec::model::binders(qc.body).contains(x) by {
                crate::mc_safe::vars_all_any(q.projection, x);
            }
        }
        assert(ckc_spec::model::vars(qc.head).subset_of(ckc_spec::model::binders(qc.body))) by {
            assert forall|x: nat|
                ckc_spec::model::vars(qc.head).contains(x) implies ckc_spec::model::binders(
                qc.body,
            ).contains(x) by {
                sol_vars(q.projection, x);
                crate::mc_safe::vars_all_any(q.projection, x);
            }
        }
    }
    Ok(())
}

// --- answers: one DFS over the goals (contract wfc D5) ---
// Every body item a positive compound literal.
pub open spec fn pos_comp(c: DocClause) -> bool {
    forall|q: int|
        0 <= q < c.body.len() ==> (#[trigger] c.body[q]) is Pos && c.body[q]->Pos_0 is Comp
}

// --- the result term (MC-T3: the answers-file vocabulary) ---
pub fn result_root(arena: &mut ETermArena, sorted: &Vec<usize>, rows: bool) -> (out: usize)
    requires
        crate::k2_term::arena_ok(old(arena)),
        roots_valid(old(arena).nodes@, sorted@),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        crate::k2_term::root_ok(final(arena), out),
        final(arena)@[out as int] == if rows {
            Term::Comp(
                ckc_spec::v1text::ascii("solutions"@),
                seq![ckc_spec::engine::list_term(root_terms(old(arena).nodes@, sorted@))],
            )
        } else if sorted@.len() > 0 {
            ckc_spec::replay::atom("yes"@)
        } else {
            Term::Comp(
                ckc_spec::v1text::ascii("no"@),
                seq![ckc_spec::replay::atom("finite_failure"@)],
            )
        },
{
    if rows {
        let list = crate::k2_walk::list_root(arena, sorted);
        let name: &[u8] = b"solutions";
        proof {
            reveal_byteslit(b"solutions");
            reveal_strlit("solutions");
            reveal(ckc_spec::v1text::ascii);
            assert(name@ == ckc_spec::v1text::ascii("solutions"@));
        }
        crate::k2_output::comp1(arena, name, list)
    } else if sorted.len() > 0 {
        let name: &[u8] = b"yes";
        proof {
            reveal_byteslit(b"yes");
            reveal_strlit("yes");
            reveal(ckc_spec::v1text::ascii);
            assert(name@ == ckc_spec::v1text::ascii("yes"@));
        }
        crate::k2_output::atom_root(arena, name)
    } else {
        let name: &[u8] = b"no";
        let why: &[u8] = b"finite_failure";
        proof {
            reveal_byteslit(b"no");
            reveal_strlit("no");
            reveal_byteslit(b"finite_failure");
            reveal_strlit("finite_failure");
            reveal(ckc_spec::v1text::ascii);
            assert(name@ == ckc_spec::v1text::ascii("no"@));
            assert(why@ == ckc_spec::v1text::ascii("finite_failure"@));
        }
        let detail = crate::k2_output::atom_root(arena, why);
        crate::k2_output::comp1(arena, name, detail)
    }
}

} // verus!
