// Contract jdg J2: one record per judgment word that a condition of the sentence states.
use crate::k2_term::ETermArena;
#[cfg(verus_keep_ghost)]
use crate::k2_term::arena_ok;
use crate::m6_model::*;
use crate::m6_scope::atom_named;
use crate::m6_symbols::Sym;
use crate::m6_term::*;
use crate::m7_annotate::arg_at;
#[cfg(verus_keep_ghost)]
use crate::m7_annotate::tab_view;
use crate::m7_q12::EEnv;
#[cfg(verus_keep_ghost)]
use crate::m7_temporal::lemmas_view;
use ckc_spec::emit as spec;
use ckc_spec::v1text::{BodyItem, DocClause};
use vstd::prelude::*;

verus! {

fn states(arena: &ETermArena, t: &T, w: &Vec<u8>) -> (out: bool)
    requires
        arena_ok(arena),
        valid(arena.nodes@, t),
    ensures
        out == spec::states(t@, w@),
{
    // Two tests, joined: that the names differ is no premise.
    let first = if is_comp(arena, t, &Sym::GuidelineEntity, 4) || is_comp(
        arena,
        t,
        &Sym::GuidelineEvent,
        3,
    ) || is_comp(arena, t, &Sym::GuidelineProperty, 4) {
        atom_named(arena, &arg_at(arena, t, 2), w)
    } else {
        false
    };
    let second = if is_comp(arena, t, &Sym::GuidelineQualifier, 4) {
        atom_named(arena, &arg_at(arena, t, 3), w)
    } else {
        false
    };
    first || second
}

fn item_states(arena: &ETermArena, it: &Body, w: &Vec<u8>) -> (out: bool)
    requires
        arena_ok(arena),
        body_valid(arena.nodes@, it),
    ensures
        out == spec::item_states(it@, w@),
{
    match it {
        Body::Pos(t) => states(arena, t, w),
        Body::Naf(gs) => goals_state(arena, gs, w),
    }
}

fn goals_state(arena: &ETermArena, gs: &Vec<T>, w: &Vec<u8>) -> (out: bool)
    requires
        arena_ok(arena),
        valid_all(arena.nodes@, gs@),
    ensures
        out == spec::goals_state(models(gs@), w@),
{
    let mut i = 0usize;
    while i < gs.len()
        invariant
            arena_ok(arena),
            valid_all(arena.nodes@, gs@),
            i <= gs.len(),
            forall|j: int| 0 <= j < i ==> !spec::states(#[trigger] models(gs@)[j], w@),
        decreases gs.len() - i,
    {
        proof {
            assert(models(gs@)[i as int] == gs@[i as int]@);
        }
        if states(arena, &gs[i], w) {
            proof {
                assert(spec::states(models(gs@)[i as int], w@));
                assert(spec::goals_state(models(gs@), w@));
            }
            return true;
        }
        i += 1;
    }
    false
}

fn clause_states(arena: &ETermArena, c: &Clause, w: &Vec<u8>) -> (out: bool)
    requires
        arena_ok(arena),
        clause_valid(arena.nodes@, c),
    ensures
        out == exists|j: int|
            0 <= j < c@.body.len() && spec::item_states(#[trigger] c@.body[j], w@),
{
    let mut j = 0usize;
    while j < c.body.len()
        invariant
            arena_ok(arena),
            clause_valid(arena.nodes@, c),
            j <= c.body.len(),
            forall|b: int| 0 <= b < j ==> !spec::item_states(#[trigger] c@.body[b], w@),
        decreases c.body.len() - j,
    {
        proof {
            assert(body_valid(arena.nodes@, &c.body@[j as int]));
            assert(c@.body[j as int] == c.body@[j as int]@);
        }
        if item_states(arena, &c.body[j], w) {
            return true;
        }
        j += 1;
    }
    false
}

fn group_states(arena: &ETermArena, g: &Group, w: &Vec<u8>) -> (out: bool)
    requires
        arena_ok(arena),
        group_valid(arena.nodes@, g),
    ensures
        out == spec::group_states(g@, w@),
{
    let mut i = 0usize;
    while i < g.clauses.len()
        invariant
            arena_ok(arena),
            group_valid(arena.nodes@, g),
            i <= g.clauses.len(),
            forall|a: int, b: int|
                0 <= a < i && 0 <= b < g@.clauses[a].body.len() ==> !spec::item_states(
                    #[trigger] g@.clauses[a].body[b],
                    w@,
                ),
        decreases g.clauses.len() - i,
    {
        proof {
            assert(clause_valid(arena.nodes@, &g.clauses@[i as int]));
            assert(g@.clauses[i as int] == g.clauses@[i as int]@);
        }
        if clause_states(arena, &g.clauses[i], w) {
            return true;
        }
        i += 1;
    }
    false
}

fn groups_state(arena: &ETermArena, gs: &Vec<Group>, w: &Vec<u8>) -> (out: bool)
    requires
        arena_ok(arena),
        groups_valid(arena.nodes@, gs@),
    ensures
        out == spec::stated(group_models(gs@), w@),
{
    let mut k = 0usize;
    while k < gs.len()
        invariant
            arena_ok(arena),
            groups_valid(arena.nodes@, gs@),
            k <= gs.len(),
            forall|j: int| 0 <= j < k ==> !spec::group_states(#[trigger] group_models(gs@)[j], w@),
        decreases gs.len() - k,
    {
        proof {
            assert(group_valid(arena.nodes@, &gs@[k as int]));
            assert(group_models(gs@)[k as int] == gs@[k as int]@);
        }
        if group_states(arena, &gs[k], w) {
            return true;
        }
        k += 1;
    }
    false
}

fn fact(arena: &mut ETermArena, docid: &Vec<u8>, s: usize, w: &Vec<u8>) -> (out: Clause)
    requires
        arena_ok(old(arena)),
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        clause_valid(final(arena).nodes@, &out),
        out@ == spec::judgment_record(docid@, s as nat, w@),
{
    let ghost start = arena.nodes@;
    let doc = atom(arena, docid);
    let ghost a = arena.nodes@;
    let sentence = crate::m6_term::int(arena, s);
    proof {
        crate::k2_load::prefix_chain(start, a, arena.nodes@);
        prefix(a, arena.nodes@, &doc);
    }
    let ghost b = arena.nodes@;
    let word = atom(arena, w);
    proof {
        crate::k2_load::prefix_chain(start, b, arena.nodes@);
        prefix(b, arena.nodes@, &doc);
        prefix(b, arena.nodes@, &sentence);
    }
    let ghost d = arena.nodes@;
    let head = c3(arena, &Sym::GuidelineJudgment, &doc, &sentence, &word);
    proof {
        crate::k2_load::prefix_chain(start, d, arena.nodes@);
    }
    let body: Vec<Body> = Vec::new();
    proof {
        assert(body_models(body@) =~= Seq::<BodyItem>::empty());
    }
    Clause { head, body }
}

pub fn judgment_records(
    arena: &mut ETermArena,
    tab: &Option<EEnv>,
    docid: &Vec<u8>,
    s: usize,
    gs: &Vec<Group>,
) -> (out: Vec<Clause>)
    requires
        arena_ok(old(arena)),
        groups_valid(old(arena).nodes@, gs@),
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        clauses_valid(final(arena).nodes@, out@),
        clause_models(out@) == spec::judgment_records(
            tab_view(tab),
            docid@,
            s as nat,
            group_models(gs@),
        ),
{
    let ghost start = arena.nodes@;
    let mut out: Vec<Clause> = Vec::new();
    proof {
        assert(clause_models(out@) =~= Seq::<DocClause>::empty());
    }
    let js = match tab {
        Some(env) => &env.tab.judgments,
        None => return out,
    };
    let ghost jv = lemmas_view(js@);
    let ghost keep = |w: Seq<u8>| spec::stated(group_models(gs@), w);
    let ghost make = |w: Seq<u8>| spec::judgment_record(docid@, s as nat, w);
    let mut i = 0usize;
    while i < js.len()
        invariant
            arena_ok(arena),
            start == old(arena).nodes@,
            start.is_prefix_of(arena.nodes@),
            groups_valid(arena.nodes@, gs@),
            clauses_valid(arena.nodes@, out@),
            i <= js.len(),
            jv == lemmas_view(js@),
            keep == (|w: Seq<u8>| spec::stated(group_models(gs@), w)),
            make == (|w: Seq<u8>| spec::judgment_record(docid@, s as nat, w)),
            clause_models(out@) == jv.take(i as int).filter(keep).map_values(make),
        decreases js.len() - i,
    {
        let ghost held = jv.take(i as int).filter(keep);
        proof {
            assert(jv[i as int] == js@[i as int]@);
            assert(jv.take(i + 1) =~= jv.take(i as int).push(jv[i as int]));
            jv.take(i as int).lemma_filter_push(jv[i as int], keep);
        }
        if groups_state(arena, gs, &js[i]) {
            let ghost before = arena.nodes@;
            let next = fact(arena, docid, s, &js[i]);
            let ghost written = out@;
            out.push(next);
            proof {
                crate::k2_load::prefix_chain(start, before, arena.nodes@);
                groups_prefix(before, arena.nodes@, gs@);
                clauses_prefix(before, arena.nodes@, written);
                assert forall|j: int| 0 <= j < out@.len() implies #[trigger] clause_valid(
                    arena.nodes@,
                    &out@[j],
                ) by {
                    if j < written.len() {
                        assert(out@[j] == written[j]);
                    }
                }
                assert(clause_models(out@) =~= clause_models(written).push(next@));
                assert(held.push(jv[i as int]).map_values(make) =~= held.map_values(make).push(
                    make(jv[i as int]),
                ));
            }
        }
        i += 1;
    }
    proof {
        assert(jv.take(i as int) =~= jv);
        let env = tab_view(tab)->Some_0;
        assert(env.tab.judgments == jv);
        assert(spec::judgment_records(tab_view(tab), docid@, s as nat, group_models(gs@))
            =~= jv.filter(keep).map_values(make));
    }
    out
}

pub fn joined(arena: &ETermArena, a: Vec<Clause>, b: Vec<Clause>) -> (out: Vec<Clause>)
    requires
        clauses_valid(arena.nodes@, a@),
        clauses_valid(arena.nodes@, b@),
    ensures
        clauses_valid(arena.nodes@, out@),
        clause_models(out@) == clause_models(a@) + clause_models(b@),
{
    let mut out = a;
    let mut more = b;
    let ghost all = a@ + b@;
    out.append(&mut more);
    proof {
        assert(out@ =~= all);
        assert(clause_models(out@) =~= clause_models(a@) + clause_models(b@));
        assert forall|i: int| 0 <= i < out@.len() implies #[trigger] clause_valid(
            arena.nodes@,
            &out@[i],
        ) by {
            if i < a@.len() {
                assert(out@[i] == a@[i]);
            } else {
                assert(out@[i] == b@[i - a@.len()]);
            }
        }
    }
    out
}

} // verus!
