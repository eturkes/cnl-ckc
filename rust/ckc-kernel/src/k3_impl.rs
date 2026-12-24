// K3 public bindings: custody, directed proofs, materialization, and committed joins.
use crate::contract::TraceSrc;
use crate::k2_term::ETermArena;
#[cfg(verus_keep_ghost)]
use crate::k2_term::arena_ok;
use crate::k3_front::EFront;
#[cfg(verus_keep_ghost)]
use crate::k3_front::{front_model, front_ok};
use ckc_spec::replay::{EOut, ESrc};
use vstd::prelude::*;
use vstd::slice::slice_to_vec;

verus! {

// The composition + the question of one trace command, read once (contract kca D8). The invariant
// ties them to their sources, so whoever holds a run needs no further condition.
pub struct ETraceRun {
    arena: ETermArena,
    front: EFront,
    qsha: Vec<u8>,
    src: Ghost<TraceSrc>,
}

spec fn front_of(s: TraceSrc) -> Result<ckc_spec::trace::Front, ckc_spec::replay::Out> {
    ckc_spec::trace::front(s.mpath, s.m, s.pls, s.pys, s.query, s.qsha, s.answers)
}

impl ETraceRun {
    #[verifier::type_invariant]
    spec fn inv(self) -> bool {
        &&& arena_ok(&self.arena)
        &&& front_ok(self.arena.nodes@, &self.front)
        &&& self.qsha@ == self.src@.qsha
        &&& front_of(self.src@) == Ok::<ckc_spec::trace::Front, ckc_spec::replay::Out>(
            front_model(self.arena.nodes@, &self.front),
        )
    }

    pub closed spec fn src(self) -> TraceSrc {
        self.src@
    }
}

pub fn v1_trace_open_impl(
    mpath: &[u8],
    m: &ESrc,
    pls: &Vec<ESrc>,
    pys: &Vec<ESrc>,
    query: &ESrc,
    qsha: &[u8],
    answers: &ESrc,
) -> (r: Result<ETraceRun, EOut>)
    requires
        ckc_spec::replay::cells_ok(m@, ckc_spec::replay::srcs(pls@), ckc_spec::replay::srcs(pys@)),
    ensures
        r matches Ok(run) ==> run.src() == (TraceSrc {
            mpath: mpath@,
            m: m@,
            pls: ckc_spec::replay::srcs(pls@),
            pys: ckc_spec::replay::srcs(pys@),
            query: query@,
            qsha: qsha@,
            answers: answers@,
        }),
        r matches Err(o) ==> ckc_spec::trace::trace_lines(
            mpath@,
            m@,
            ckc_spec::replay::srcs(pls@),
            ckc_spec::replay::srcs(pys@),
            query@,
            qsha@,
            answers@,
        ) == Err::<Seq<Seq<u8>>, ckc_spec::replay::Out>(o@),
{
    let ghost src = TraceSrc {
        mpath: mpath@,
        m: m@,
        pls: ckc_spec::replay::srcs(pls@),
        pys: ckc_spec::replay::srcs(pys@),
        query: query@,
        qsha: qsha@,
        answers: answers@,
    };
    let mut arena = crate::k2_reject::empty_arena();
    match crate::k3_front::front_exec(&mut arena, mpath, m, pls, pys, query, qsha, answers) {
        Err(o) => Err(o),
        Ok(front) => Ok(ETraceRun { arena, front, qsha: slice_to_vec(qsha), src: Ghost(src) }),
    }
}

pub fn v1_trace_lines_impl(run: &ETraceRun) -> (r: Vec<Vec<u8>>)
    ensures
        ckc_spec::trace::lines_view(Ok(r)) == ckc_spec::trace::trace_lines(
            run.src().mpath,
            run.src().m,
            run.src().pls,
            run.src().pys,
            run.src().query,
            run.src().qsha,
            run.src().answers,
        ),
{
    proof {
        use_type_invariant(run);
    }
    crate::k3_print::db_lines(&run.arena, &run.front.loaded.db)
}

pub fn v1_trace_impl(run: ETraceRun, asha: &[u8], digests: &Vec<Vec<u8>>) -> (r: EOut)
    ensures
        r@ == ckc_spec::trace::trace_output(
            run.src().mpath,
            run.src().m,
            run.src().pls,
            run.src().pys,
            run.src().query,
            run.src().qsha,
            run.src().answers,
            asha@,
            ckc_spec::trace::digests_view(digests@),
        ),
{
    proof {
        use_type_invariant(&run);
    }
    let ETraceRun { arena: input, front, qsha, src } = run;
    let mut arena = input;
    let result = match crate::k3_rows::result_exec(
        &mut arena,
        &front.loaded.db,
        &front.loaded.coords,
        digests,
        &front.query,
        &front.answer,
    ) {
        Err(o) => return o,
        Ok(root) => root,
    };
    crate::k3_print::traces_exec(
        &mut arena,
        front.query.qid.as_slice(),
        qsha.as_slice(),
        asha,
        result,
    )
}

pub fn v1_trace_check_impl(run: ETraceRun, asha: &[u8], trace: &ESrc, digests: &Vec<Vec<u8>>) -> (r:
    EOut)
    ensures
        r@ == ckc_spec::trace::trace_check_output(
            run.src().mpath,
            run.src().m,
            run.src().pls,
            run.src().pys,
            run.src().query,
            run.src().qsha,
            run.src().answers,
            asha@,
            trace@,
            ckc_spec::trace::digests_view(digests@),
        ),
{
    hide(ckc_spec::trace::front);
    hide(ckc_spec::trace::trace_custody);
    hide(ckc_spec::trace::trace_result);
    hide(ckc_spec::trace::result_join);
    proof {
        use_type_invariant(&run);
    }
    let ETraceRun { arena: input, front, qsha, src } = run;
    let mut arena = input;
    let ghost before_trace = arena.nodes@;
    let committed = match crate::k3_front::trace_custody_exec(
        &mut arena,
        trace,
        qsha.as_slice(),
        asha,
        &front.query.qid,
        Ghost(front.query.file@),
    ) {
        Err(o) => return o,
        Ok(t) => t,
    };
    proof {
        crate::k3_front::front_prefix(before_trace, arena.nodes@, &front);
    }
    let ghost before_derive = arena.nodes@;
    let derived = match crate::k3_rows::result_exec(
        &mut arena,
        &front.loaded.db,
        &front.loaded.coords,
        digests,
        &front.query,
        &front.answer,
    ) {
        Err(o) => return o,
        Ok(root) => root,
    };
    proof {
        crate::k3_front::front_prefix(before_derive, arena.nodes@, &front);
        assert(crate::k3_front::trace_ok(arena.nodes@, &committed));
    }
    if !crate::k2_walk::ground_root(&arena, derived) || !crate::k2_sort::term_equal(
        &arena,
        derived,
        committed.result,
    ) {
        let name: &[u8] = b"trace_check";
        let stale: &[u8] = b"stale";
        proof {
            reveal_byteslit(b"trace_check");
            reveal_strlit("trace_check");
            reveal_byteslit(b"stale");
            reveal_strlit("stale");
            reveal(ckc_spec::v1text::ascii);
            assert(name@ == ckc_spec::v1text::ascii("trace_check"@));
            assert(stale@ == ckc_spec::v1text::ascii("stale"@));
        }
        return crate::k2_output::named_atom_error(name, stale, true);
    }
    match crate::k3_join::result_join_exec(
        &arena,
        &front.loaded.coords,
        digests,
        committed.result,
    ) {
        crate::k3_join::EJoin::Bad(why) => crate::k3_join::tc_fail_exec(&mut arena, why),
        crate::k3_join::EJoin::Ok(nodes) => crate::k3_join::tc_meter_exec(
            front.query.qid.as_slice(),
            nodes.len(),
        ),
    }
}

} // verus!
