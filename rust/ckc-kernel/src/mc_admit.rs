use crate::k2_engine::EBodyItem;
use crate::k2_term::ETermArena;
use vstd::prelude::*;

verus! {

pub fn g1_clause_exec(arena: &ETermArena, clause: &crate::k2_engine::EClause) -> (out: bool)
    requires
        crate::k2_term::arena_ok(arena),
        crate::k2_engine::clause_valid(arena.nodes@, clause),
    ensures
        out == ckc_spec::model::g1_clause(crate::k2_engine::clause_view(arena.nodes@, clause)),
{
    let ghost c = crate::k2_engine::clause_view(arena.nodes@, clause);
    if !crate::mc_g1::schema_literal_exec(arena, clause.head) || !crate::mc_g1::g1_literal_exec(
        arena,
        clause.head,
    ) {
        return false;
    }
    let mut j = 0usize;
    while j < clause.body.len()
        invariant
            crate::k2_term::arena_ok(arena),
            crate::k2_engine::clause_valid(arena.nodes@, clause),
            c == crate::k2_engine::clause_view(arena.nodes@, clause),
            ckc_spec::model::schema_literal(c.head),
            ckc_spec::model::g1_literal(c.head),
            j <= clause.body@.len(),
            forall|q: int| 0 <= q < j ==> #[trigger] ckc_spec::model::g1_item(c.body[q]),
        decreases clause.body.len() - j,
    {
        proof {
            assert(crate::k2_engine::body_item_valid(arena.nodes@, &clause.body@[j as int]));
            assert(c.body[j as int] == crate::k2_engine::body_item_view(
                arena.nodes@,
                &clause.body@[j as int],
            ));
        }
        match &clause.body[j] {
            EBodyItem::Pos { root } => {
                if !crate::mc_g1::g1_literal_exec(arena, *root) {
                    proof {
                        assert(c.body[j as int] == ckc_spec::v1text::BodyItem::Pos(
                            arena@[*root as int],
                        ));
                        assert(!ckc_spec::model::g1_item(c.body[j as int]));
                    }
                    return false;
                }
            },
            EBodyItem::Naf { roots } => {
                let ghost gs = crate::k2_engine::root_terms(arena.nodes@, roots@);
                proof {
                    assert(c.body[j as int] == ckc_spec::v1text::BodyItem::Naf(gs));
                }
                let mut k = 0usize;
                while k < roots.len()
                    invariant
                        crate::k2_term::arena_ok(arena),
                        crate::k2_engine::clause_valid(arena.nodes@, clause),
                        c == crate::k2_engine::clause_view(arena.nodes@, clause),
                        j < clause.body@.len(),
                        c.body[j as int] == ckc_spec::v1text::BodyItem::Naf(gs),
                        crate::k2_engine::roots_valid(arena.nodes@, roots@),
                        gs == crate::k2_engine::root_terms(arena.nodes@, roots@),
                        k <= roots@.len(),
                        forall|q: int| 0 <= q < k ==> ckc_spec::model::g1_literal(#[trigger] gs[q]),
                    decreases roots.len() - k,
                {
                    proof {
                        assert(gs[k as int] == arena@[roots@[k as int] as int]);
                    }
                    if !crate::mc_g1::g1_literal_exec(arena, roots[k]) {
                        proof {
                            assert(!ckc_spec::model::g1_literal(gs[k as int]));
                            assert(c.body[j as int]->Naf_0 == gs);
                            assert(k < gs.len());
                            assert(!ckc_spec::model::g1_item(c.body[j as int]));
                        }
                        return false;
                    }
                    k += 1;
                }
            },
        }
        j += 1;
    }
    true
}

} // verus!
