use crate::k2_term::*;
use crate::wf_ask::*;
use crate::wf_compile::{ECode, EStop};
#[cfg(verus_keep_ghost)]
use crate::wf_compile::{groups_grow, groups_ok};
#[cfg(verus_keep_ghost)]
use crate::wf_eval::passing;
use crate::wf_eval::{EPass, EState};
use crate::wf_inst::EInst;
use crate::wf_join::*;
use crate::wf_load::*;
use crate::wf_model::*;
#[cfg(verus_keep_ghost)]
use crate::wf_names::{flags_keep, flags_wait};
#[cfg(verus_keep_ghost)]
use crate::wf_pairs::gate_clears;
use crate::wf_patient::*;
#[cfg(verus_keep_ghost)]
use crate::wf_plan::{group_of, rule_ok, rules_ok};
#[cfg(verus_keep_ghost)]
use crate::wf_rename::settles_renamed;
use crate::wf_rules::*;
use crate::wf_run::*;
#[cfg(verus_keep_ghost)]
use crate::wf_settled::{settled_wfm, settles};
use crate::wf_sorts::ESorts;
use crate::wf_stand::*;
use crate::wf_standard::*;
use crate::wf_terms::*;
use crate::wf_verdict::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::answers::custody as custody_of;
use ckc_spec::model::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::replay::db_of;
use ckc_spec::replay::{EOut, ESrc};
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use ckc_spec::v1text::{DocClause, DocFile, QueryFile};
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// The loaded knowledge base (contract wfc D8): its rules, the facts below `low` they give every
// patient, then its own call kept: the facts its instances with a negation can add, their statuses
// without a patient. A call works on the same store + takes back what it appended.
pub struct EBase {
    pub src: Ghost<Seq<Seq<u8>>>,
    pub ds: Ghost<Seq<DocFile>>,
    pub known: Ghost<Known>,
    pub s: ETerms,
    pub flag: Vec<bool>,
    pub pats: Vec<EPat>,
    pub rules: Vec<ERule>,
    pub j: EJoin,
    pub insts: Vec<EInst>,
    pub low: usize,
    pub kept: bool,  // false = the knowledge base alone does not settle, so no call reads st, keep, now
    pub st: EState,
    pub keep: Vec<(usize, usize)>,  // the founders of the true facts from low on
    pub now: usize,  // a rank past every one in st
    pub order: Vec<usize>,  // the facts below low in standard order
    pub lines: Vec<Vec<u8>>,  // per fact its line
}

// What the enumeration of the knowledge base leaves.
pub open spec fn base_set(b: &EBase) -> bool {
    &&& world_ok(&b.s, b.pats@, b.rules@, &b.j, b.insts@)
    &&& b.j.n == b.j.facts@.len()
    &&& !b.j.may.on
    &&& b.low <= b.j.facts@.len()
    &&& base_ok(b.s.arena.nodes@, b.rules@, b.j.facts@, b.low as int)
    &&& handled(
        b.s.arena.nodes@,
        b.rules@,
        b.j.facts@,
        b.j.n as int,
        b.low as int,
        b.insts@,
        Seq::empty(),
    )
    &&& known_ok(b.s.arena.nodes@, groups_of(b.rules@), b.flag@, b.known@)
    &&& b.known@.p == db_of(b.ds@)
    &&& docs_decode(b.src@, b.ds@)
    &&& rising(b.s.arena.nodes@, b.order@)
    &&& base_ids(b.j.facts@, b.low as int, b.order@)
    &&& lines_ok(b.s.arena.nodes@, b.j.facts@, b.lines@)
}

pub open spec fn base_stands(b: &EBase) -> bool {
    &&& base_set(b)
    &&& closed_in(b.j.facts@, b.insts@)
    &&& b.kept ==> stood(
        b.s.arena.nodes@,
        b.rules@,
        b.j.facts@,
        b.low as int,
        b.insts@,
        &b.st,
        b.keep@,
    )
}

pub struct EWarm {
    base: EBase,
    documents: usize,
}

impl EWarm {
    #[verifier::type_invariant]
    spec fn inv(self) -> bool {
        &&& base_stands(&self.base)
        &&& self.documents == self.base.src@.len()
    }

    // The knowledge documents' bytes, in load order.
    pub closed spec fn src(self) -> Seq<Seq<u8>> {
        self.base.src@
    }

    pub fn documents(&self) -> (n: usize)
        ensures
            n == self.src().len(),
    {
        proof {
            use_type_invariant(self);
        }
        self.documents
    }
}

pub fn custody(query: &ESrc) -> (r: Option<EOut>)
    ensures
        r matches Some(o) ==> custody_of(query@) == Result::<
            (QueryFile, Seq<Term>),
            ckc_spec::replay::Out,
        >::Err(o@),
        r is None ==> custody_of(query@) is Ok,
{
    let mut arena = ETermArena { nodes: Vec::new() };
    let o = match crate::k2_answers::custody_exec(&mut arena, query) {
        Ok(_) => {
            return None;
        },
        Err(o) => o,
    };
    Some(o)
}

// --- the load ---
proof fn rules_groups(nodes: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>)
    requires
        rules_ok(nodes, pats, rules),
    ensures
        groups_ok(nodes, groups_of(rules)),
{
    assert forall|g: int| 0 <= g < groups_of(rules).len() implies crate::wf_compile::group_ok(
        nodes,
        #[trigger] groups_of(rules)[g],
    ) by {
        assert(rule_ok(nodes, pats, rules[g]));
        assert(groups_of(rules)[g] == group_of(rules[g]));
    }
}

proof fn known_grow(
    a: Seq<ENode>,
    b: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    flag: Seq<bool>,
    k: Known,
)
    requires
        a.is_prefix_of(b),
        rules_ok(a, pats, rules),
        known_ok(a, groups_of(rules), flag, k),
    ensures
        known_ok(b, groups_of(rules), flag, k),
{
    rules_groups(a, pats, rules);
    groups_grow(a, b, groups_of(rules), k.q, k.at);
    flags_wait(a, flag, b);
    assert forall|ci: int| 0 <= ci < k.p.len() implies cleared(b, flag, #[trigger] k.p[ci]) by {
        assert(cleared(a, flag, k.p[ci]));
        assert forall|n: Term| #[trigger]
            crate::mc_patient::clause_names(k.p[ci], n) implies crate::wf_names::flagged(
            b,
            flag,
            n,
        ) by {
            flags_keep(a, flag, b, flag, n);
        }
    }
}

proof fn loads(docs: Seq<Vec<u8>>, x: &ELoad)
    requires
        loaded(x, docs, docs.len() as int),
    ensures
        docs_decode(bytes_seq(docs), x.ds@),
        knowledge_loads(bytes_seq(docs)),
{
    let b = bytes_seq(docs);
    assert forall|i: int| 0 <= i < b.len() implies decode_doc(#[trigger] b[i]) == Some(
        x.ds@[i],
    ) by {
        assert(b[i] == docs[i]@);
    }
    let k = x.known@;
    assert forall|ci: int| 0 <= ci < db_of(x.ds@).len() implies g1_clause(
        #[trigger] db_of(x.ds@)[ci],
    ) && safe_clause(db_of(x.ds@)[ci]) by {
        assert(cleared(x.code.s.arena.nodes@, x.flag@, k.p[ci]));
    }
    assert(knowledge_admitted(x.ds@));
}

fn bound(e: EResource) -> (o: EWfOutcome)
    ensures
        halts(o),
{
    stop_outcome(EStop::Bound(e))
}

// The admitted documents' own run: what they give every patient.
fn open_base(docs: &Vec<Vec<u8>>, x: ELoad) -> (r: Result<(EWarm, Vec<Vec<u8>>), EWfOutcome>)
    requires
        loaded(&x, docs@, docs@.len() as int),
    ensures
        r matches Ok((k, names)) ==> {
            &&& k.src() == bytes_seq(docs@)
            &&& knowledge_loads(k.src())
            &&& named(k.src(), names@)
        },
        r matches Err(o) ==> load_failed(o, bytes_seq(docs@)),
{
    proof {
        loads(docs@, &x);
        assert(named(bytes_seq(docs@), x.names@)) by {
            assert forall|k: int| 0 <= k < docs@.len() implies {
                &&& decode_doc(#[trigger] bytes_seq(docs@)[k]) is Some
                &&& x.names@[k]@ == decode_doc(bytes_seq(docs@)[k])->Some_0.docid
            } by {
                assert(decode_doc(docs@[k]@) == Some(x.ds@[k]));
            }
        }
    }
    let ghost groups = x.code.groups@;
    let ghost ds = x.ds@;
    let ghost known = x.known@;
    let ELoad { code, flag, count: _, starts: _, names, known: _, ds: _ } = x;
    let ECode { s, groups: gs, ix: _ } = code;
    let mut s = s;
    let ghost s0 = s;
    let (pats, rules) = match crate::wf_weigh::plan_all(&s, gs, false) {
        Some(v) => v,
        None => {
            return Err(unsettled());
        },
    };
    let (j, insts) = match enumerate(&mut s, &pats, &rules) {
        Ok(v) => v,
        Err(e) => {
            return Err(bound(e));
        },
    };
    proof {
        world_parts(&s, pats@, rules@, &j, insts@);
        known_grow(s0.arena.nodes@, s.arena.nodes@, pats@, rules@, flag@, known);
        assert(listed(s.arena.nodes@, j.facts@));
    }
    let order = sort(&s, &j.facts);
    let low = j.facts.len();
    proof {
        assert forall|x: usize| #[trigger]
            order@.contains(x) <==> exists|f: int|
                0 <= f < j.facts@.len() && #[trigger] j.facts@[f] == x by {
            assert(order@.contains(x) <==> j.facts@.contains(x));
            if j.facts@.contains(x) {
                let f = choose|f: int| 0 <= f < j.facts@.len() && j.facts@[f] == x;
                assert(j.facts@[f] == x);
            }
        }
    }
    let mut base = EBase {
        src: Ghost(bytes_seq(docs@)),
        ds: Ghost(ds),
        known: Ghost(known),
        s,
        flag,
        pats,
        rules,
        j,
        insts,
        low,
        kept: false,
        st: EState::empty(low),
        keep: Vec::new(),
        now: 0,
        order,
        lines: Vec::new(),
    };
    if let Err(e) = stand(&mut base) {
        return Err(bound(e));
    }
    Ok((EWarm { base, documents: docs.len() }, names))
}

// The load without the static gate: the kernel's own test seam (contract wfc P6), never a public
// surface.
pub(crate) fn load_ungated(docs: &Vec<Vec<u8>>) -> (r: Result<EWarm, EWfOutcome>)
    ensures
        r matches Ok(k) ==> k.src() == bytes_seq(docs@) && knowledge_loads(k.src()),
        r matches Err(o) ==> load_failed(o, bytes_seq(docs@)),
{
    match load_docs(docs, false) {
        Ok((x, _)) => match open_base(docs, x) {
            Ok((k, _)) => Ok(k),
            Err(o) => Err(o),
        },
        Err(o) => Err(o),
    }
}

// Admission, then the static gate.
pub fn admit(docs: &Vec<Vec<u8>>) -> (r: Result<ELoad, EWfOutcome>)
    ensures
        r matches Ok(x) ==> {
            &&& loaded(&x, docs@, docs@.len() as int)
            &&& knowledge_loads(bytes_seq(docs@))
            &&& gated(bytes_seq(docs@))
        },
        r matches Err(o) ==> load_failed(o, bytes_seq(docs@)),
{
    let (x, pairs) = match load_docs(docs, true) {
        Ok(v) => v,
        Err(o) => {
            return Err(o);
        },
    };
    let t = ESorts::new();
    if let Err(e) = crate::wf_pairs::judge(&t, pairs, Ghost(x.known@.p)) {
        return Err(crate::wf_cycle::gate_outcome(&t, docs, &x.starts, e));
    }
    proof {
        loads(docs@, &x);
        gate_clears(bytes_seq(docs@), x.ds@);
    }
    Ok(x)
}

pub fn load(docs: &Vec<Vec<u8>>) -> (r: Result<EWarm, EWfOutcome>)
    ensures
        r matches Ok(k) ==> {
            &&& k.src() == bytes_seq(docs@)
            &&& knowledge_loads(k.src())
            &&& gated(k.src())
        },
        r matches Err(o) ==> load_failed(o, bytes_seq(docs@)),
{
    match load_named(docs) {
        Ok((k, _)) => Ok(k),
        Err(o) => Err(o),
    }
}

// The load, beside it the documents' own names.
pub fn load_named(docs: &Vec<Vec<u8>>) -> (r: Result<(EWarm, Vec<Vec<u8>>), EWfOutcome>)
    ensures
        r matches Ok((k, names)) ==> {
            &&& k.src() == bytes_seq(docs@)
            &&& knowledge_loads(k.src())
            &&& gated(k.src())
            &&& named(k.src(), names@)
        },
        r matches Err(o) ==> load_failed(o, bytes_seq(docs@)),
{
    match admit(docs) {
        Ok(x) => open_base(docs, x),
        Err(o) => Err(o),
    }
}

// --- a call on the open store ---
// b = a + what a call appended.
pub open spec fn over(a: &EBase, b: &EBase) -> bool {
    &&& b.src == a.src
    &&& b.ds == a.ds
    &&& b.known == a.known
    &&& b.flag == a.flag
    &&& b.pats == a.pats
    &&& b.rules == a.rules
    &&& b.low == a.low
    &&& b.kept == a.kept
    &&& b.st == a.st
    &&& b.keep == a.keep
    &&& b.now == a.now
    &&& b.order == a.order
    &&& b.lines == a.lines
    &&& grown(&a.s, &b.s)
    &&& later(&a.j, &b.j)
    &&& a.insts@.is_prefix_of(b.insts@)
}

proof fn over_refl(a: &EBase)
    requires
        base_stands(a),
    ensures
        over(a, a),
{
    world_parts(&a.s, a.pats@, a.rules@, &a.j, a.insts@);
    grown_refl(&a.s);
    core_cuttable(&a.j, a.s.arena.nodes@, a.pats@, a.rules@);
    prefix_refl(a.insts@);
}

// The enumerator's own part reads the vectors' contents alone.
proof fn core_same(a: &EJoin, b: &EJoin, nodes: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>)
    requires
        a.core_ok(nodes, pats, rules),
        b.facts@ == a.facts@,
        at_ok(b.facts@, b.at@),
        b.n == a.n,
        b.ix.ch.ok(),
        b.ix.who@ == a.ix.who@,
        b.ix.ch.key@ == a.ix.ch.key@,
        b.recs@ == a.recs@,
        b.rix.ok(),
        b.rix.key@ == a.rix.key@,
        b.may == a.may,
    ensures
        b.core_ok(nodes, pats, rules),
{
    prefix_refl(a.ix.who@);
    prefix_refl(a.ix.ch.key@);
    assert(index_ok(nodes, pats, b.facts@, b.n as int, &b.ix)) by {
        assert forall|f: int, p: usize|
            0 <= f < b.n && p < pats.len() && #[trigger] applies(
                nodes,
                pats[p as int],
                b.facts@[f],
            ) implies indexed(
            &b.ix,
            f,
            pat_key(p, fact_ids(nodes, pats[p as int].mask@, b.facts@[f])),
        ) by {
            indexed_mono(
                &a.ix,
                &b.ix,
                f,
                pat_key(p, fact_ids(nodes, pats[p as int].mask@, a.facts@[f])),
            );
        }
    }
}

fn restore(
    c: &mut EBase,
    nodes: usize,
    facts: usize,
    ix: usize,
    recs: usize,
    insts: usize,
    Ghost(c0): Ghost<EBase>,
)
    requires
        base_stands(&c0),
        over(&c0, old(c)),
        nodes == c0.s.arena.nodes@.len(),
        facts == c0.j.facts@.len(),
        ix == c0.j.ix.who@.len(),
        recs == c0.j.recs@.len(),
        insts == c0.insts@.len(),
    ensures
        base_stands(final(c)),
        final(c).src == c0.src,
{
    let ghost c1 = *c;
    proof {
        world_parts(&c0.s, c0.pats@, c0.rules@, &c0.j, c0.insts@);
        core_cuttable(&c0.j, c0.s.arena.nodes@, c0.pats@, c0.rules@);
    }
    c.s.cut(nodes);
    c.j.cut(facts, ix, recs, facts);
    c.insts.truncate(insts);
    proof {
        assert(c.s.arena.nodes@ =~= c0.s.arena.nodes@);
        assert(c.j.facts@ =~= c0.j.facts@);
        assert(c.j.ix.who@ =~= c0.j.ix.who@);
        assert(c.j.ix.ch.key@ =~= c0.j.ix.ch.key@);
        assert(c.j.recs@ =~= c0.j.recs@);
        assert(c.j.rix.key@ =~= c0.j.rix.key@);
        assert(c.insts@ =~= c0.insts@);
        let n = c0.s.arena.nodes@;
        core_same(&c0.j, &c.j, n, c0.pats@, c0.rules@);
        reveal(world_ok);
        assert(world_ok(&c.s, c.pats@, c.rules@, &c.j, c.insts@));
    }
}

// The stored instances' heads join the table.
fn feed_heads(c: &mut EBase) -> (ok: bool)
    requires
        world_ok(&old(c).s, old(c).pats@, old(c).rules@, &old(c).j, old(c).insts@),
    ensures
        final(c).src == old(c).src,
        final(c).ds == old(c).ds,
        final(c).known == old(c).known,
        final(c).flag == old(c).flag,
        final(c).pats == old(c).pats,
        final(c).rules == old(c).rules,
        final(c).low == old(c).low,
        final(c).kept == old(c).kept,
        final(c).st == old(c).st,
        final(c).keep == old(c).keep,
        final(c).now == old(c).now,
        final(c).order == old(c).order,
        final(c).lines == old(c).lines,
        final(c).s == old(c).s,
        final(c).insts == old(c).insts,
        later(&old(c).j, &final(c).j),
        ok ==> {
            &&& world_ok(&final(c).s, final(c).pats@, final(c).rules@, &final(c).j, final(c).insts@)
            &&& final(c).j.n == old(c).j.n
            &&& closed_in(final(c).j.facts@, final(c).insts@)
        },
{
    let ghost c0 = *c;
    proof {
        world_parts(&c.s, c.pats@, c.rules@, &c.j, c.insts@);
        core_cuttable(&c.j, c.s.arena.nodes@, c.pats@, c.rules@);
    }
    let mut i = 0usize;
    while i < c.insts.len()
        invariant
            c0 == *old(c),
            c.src == c0.src,
            c.ds == c0.ds,
            c.known == c0.known,
            c.flag == c0.flag,
            c.pats == c0.pats,
            c.rules == c0.rules,
            c.low == c0.low,
            c.kept == c0.kept,
            c.st == c0.st,
            c.keep == c0.keep,
            c.now == c0.now,
            c.order == c0.order,
            c.lines == c0.lines,
            c.s == c0.s,
            c.insts == c0.insts,
            later(&c0.j, &c.j),
            world_ok(&c.s, c.pats@, c.rules@, &c.j, c.insts@),
            c.j.n == c0.j.n,
            i <= c.insts@.len(),
            forall|k: int| 0 <= k < i ==> inst_closed(c.j.facts@, #[trigger] c.insts@[k]),
        decreases c.insts@.len() - i,
    {
        let ghost j1 = c.j;
        proof {
            world_parts(&c.s, c.pats@, c.rules@, &c.j, c.insts@);
        }
        let ok = add_heads(
            &c.s,
            &c.pats,
            &c.rules,
            &mut c.j,
            &c.insts[i],
            Ghost(c.insts@),
            Ghost(false),
        );
        proof {
            later_trans(&c0.j, &j1, &c.j);
        }
        if !ok {
            return false;
        }
        proof {
            assert forall|k: int| 0 <= k < i + 1 implies inst_closed(
                c.j.facts@,
                #[trigger] c.insts@[k],
            ) by {
                if k < i {
                    closed_longer(j1.facts@, c.j.facts@, c.insts@[k]);
                }
            }
        }
        i += 1;
    }
    true
}

// The patient's facts join the table.
fn feed_own(c: &mut EBase, own: &Vec<usize>) -> (ok: bool)
    requires
        world_ok(&old(c).s, old(c).pats@, old(c).rules@, &old(c).j, old(c).insts@),
        closed_in(old(c).j.facts@, old(c).insts@),
        own_ok(old(c).s.arena.nodes@, own@),
        !old(c).j.may.on,
    ensures
        final(c).src == old(c).src,
        final(c).ds == old(c).ds,
        final(c).known == old(c).known,
        final(c).flag == old(c).flag,
        final(c).pats == old(c).pats,
        final(c).rules == old(c).rules,
        final(c).low == old(c).low,
        final(c).kept == old(c).kept,
        final(c).st == old(c).st,
        final(c).keep == old(c).keep,
        final(c).now == old(c).now,
        final(c).order == old(c).order,
        final(c).lines == old(c).lines,
        final(c).s == old(c).s,
        final(c).insts == old(c).insts,
        later(&old(c).j, &final(c).j),
        ok ==> {
            &&& world_ok(&final(c).s, final(c).pats@, final(c).rules@, &final(c).j, final(c).insts@)
            &&& final(c).j.n == old(c).j.n
            &&& closed_in(final(c).j.facts@, final(c).insts@)
        },
{
    let ghost c0 = *c;
    proof {
        world_parts(&c.s, c.pats@, c.rules@, &c.j, c.insts@);
        core_cuttable(&c.j, c.s.arena.nodes@, c.pats@, c.rules@);
    }
    let mut k = 0usize;
    while k < own.len()
        invariant
            c0 == *old(c),
            c.src == c0.src,
            c.ds == c0.ds,
            c.known == c0.known,
            c.flag == c0.flag,
            c.pats == c0.pats,
            c.rules == c0.rules,
            c.low == c0.low,
            c.kept == c0.kept,
            c.st == c0.st,
            c.keep == c0.keep,
            c.now == c0.now,
            c.order == c0.order,
            c.lines == c0.lines,
            c.s == c0.s,
            c.insts == c0.insts,
            later(&c0.j, &c.j),
            world_ok(&c.s, c.pats@, c.rules@, &c.j, c.insts@),
            c.j.n == c0.j.n,
            own_ok(c.s.arena.nodes@, own@),
            !c0.j.may.on,
            closed_in(c.j.facts@, c.insts@),
        decreases own@.len() - k,
    {
        let ghost j1 = c.j;
        proof {
            world_parts(&c.s, c.pats@, c.rules@, &c.j, c.insts@);
        }
        let ok = add_fact(&c.s, &c.pats, &c.rules, &mut c.j, own[k], Ghost(c.insts@));
        proof {
            later_trans(&c0.j, &j1, &c.j);
        }
        if !ok {
            return false;
        }
        proof {
            assert forall|q: int| 0 <= q < c.insts@.len() implies inst_closed(
                c.j.facts@,
                #[trigger] c.insts@[q],
            ) by {
                closed_longer(j1.facts@, c.j.facts@, c.insts@[q]);
            }
        }
        k += 1;
    }
    true
}

// The enumerated world at a later size of the store.
proof fn world_later(
    s: &ETerms,
    s1: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    insts: Seq<EInst>,
    base: int,
)
    requires
        world_ok(s, pats, rules, j, insts),
        grown(s, s1),
        0 <= base <= j.facts@.len(),
        base_ok(s.arena.nodes@, rules, j.facts@, base),
        handled(s.arena.nodes@, rules, j.facts@, j.facts@.len() as int, base, insts, Seq::empty()),
    ensures
        world_ok(s1, pats, rules, j, insts),
        base_ok(s1.arena.nodes@, rules, j.facts@, base),
        handled(s1.arena.nodes@, rules, j.facts@, j.facts@.len() as int, base, insts, Seq::empty()),
{
    world_parts(s, pats, rules, j, insts);
    world_grow(s, s1, pats, rules, j, insts);
    prefix_refl(j.facts@);
    prefix_refl(insts);
    let (b, n) = (s1.arena.nodes@, j.facts@.len() as int);
    handled_grow(s, b, pats, rules, j.facts@, j.facts@, n, base, base, insts, insts, Seq::empty());
    base_grow(s, b, pats, rules, j.facts@, j.facts@, base);
}

// What a settled call says of the composition: its true facts are the well-founded model.
pub open spec fn told(b: &EBase, base: int, st: &EState, p: Program) -> bool {
    &&& world_ok(&b.s, b.pats@, b.rules@, &b.j, b.insts@)
    &&& b.j.n == b.j.facts@.len()
    &&& st.covers(b.j.facts@.len() as int)
    &&& st.low == base
    &&& two_valued(p)
    &&& lower(p) == passing(b.s.arena.nodes@, b.j.facts@, st, EPass::True)
}

// The check's theorem over a call: rules + patient facts, renamed back to the composition.
proof fn call_theorem(
    b: &EBase,
    base: int,
    own: Seq<usize>,
    st: &EState,
    pds: Seq<DocFile>,
    fs: Seq<Term>,
)
    requires
        world_ok(&b.s, b.pats@, b.rules@, &b.j, b.insts@),
        0 <= base <= b.j.facts@.len(),
        base_ok(b.s.arena.nodes@, b.rules@, b.j.facts@, base),
        handled(
            b.s.arena.nodes@,
            b.rules@,
            b.j.facts@,
            b.j.facts@.len() as int,
            base,
            b.insts@,
            Seq::empty(),
        ),
        passed(b.s.arena.nodes@, b.rules@, b.j.facts@, base, b.insts@, own, st),
        known_ok(b.s.arena.nodes@, groups_of(b.rules@), b.flag@, b.known@),
        b.known@.p == db_of(b.ds@),
        suffix_ok(b.s.arena.nodes@, b.flag@, own, suffix(pds, fs)),
    ensures
        two_valued(whole(b.ds@, pds, fs)),
        lower(whole(b.ds@, pds, fs)) == passing(b.s.arena.nodes@, b.j.facts@, st, EPass::True),
{
    let nodes = b.s.arena.nodes@;
    let k = b.known@;
    let p = whole(b.ds@, pds, fs);
    let q = Program { clauses: k.q + owns(nodes, own), ..p };
    let z = crate::wf_check::settled_of(nodes, b.j.facts@, st);
    own_grounded(nodes, b.flag@, own, suffix(pds, fs));
    passed_settles(&b.s, b.pats@, b.rules@, &b.j, base, b.insts@, own, st, k.q, k.at, q);
    let (rs, ns) = whole_renamed(nodes, b.flag@, k, b.ds@, pds, fs, own, q);
    settles_renamed(p, q, rs, ns, z);
    settled_wfm(p, z);
}

proof fn own_grounded(nodes: Seq<ENode>, flag: Seq<bool>, own: Seq<usize>, pc: Seq<DocClause>)
    requires
        suffix_ok(nodes, flag, own, pc),
    ensures
        own_ok(nodes, own),
{
    assert forall|k: int| 0 <= k < own.len() implies (#[trigger] own[k]) < nodes.len() && ground(
        term_of(nodes, own[k]),
    ) by {
        assert(patient_clear(nodes, flag, pc[k]));
    }
}

// Enumerates + settles the call; short of that = a bound or the kernel's own defect. Most calls
// touch no kept status, so what they settle is what they added.
fn settle_call(
    c: &mut EBase,
    own: &Vec<usize>,
    fuel: &mut usize,
    Ghost(c0): Ghost<EBase>,
    Ghost(pds): Ghost<Seq<DocFile>>,
    Ghost(fs): Ghost<Seq<Term>>,
) -> (r: Result<EState, EStop>)
    requires
        base_stands(&c0),
        over(&c0, old(c)),
        old(c).j == c0.j,
        old(c).insts == c0.insts,
        suffix_ok(old(c).s.arena.nodes@, old(c).flag@, own@, suffix(pds, fs)),
    ensures
        over(&c0, final(c)),
        r matches Ok(st) ==> told(final(c), c0.low as int, &st, whole(c0.ds@, pds, fs)),
{
    let ghost c1 = *c;
    let low = c.low;
    let (n0, i0) = (c.j.facts.len(), c.insts.len());
    proof {
        world_parts(&c0.s, c0.pats@, c0.rules@, &c0.j, c0.insts@);
        world_grow(&c0.s, &c.s, c.pats@, c.rules@, &c.j, c.insts@);
        own_grounded(c.s.arena.nodes@, c.flag@, own@, suffix(pds, fs));
    }
    let fed = feed_own(c, own);
    let ghost c2 = *c;
    proof {
        later_trans(&c0.j, &c1.j, &c.j);
    }
    if !fed {
        return Err(EStop::Bound(EResource::Work));
    }
    proof {
        fed_handled(&c0.s, c, c0.j, low as int);
    }
    let r = run(&mut c.s, &c.pats, &c.rules, &mut c.j, &mut c.insts, false, Ghost(low as int));
    let ghost c3 = *c;
    proof {
        grown_trans(&c0.s, &c2.s, &c.s);
        later_trans(&c0.j, &c2.j, &c.j);
        prefix_trans(c0.insts@, c2.insts@, c.insts@);
    }
    if let Err(e) = r {
        return Err(EStop::Bound(e));
    }
    let mut out: Option<EState> = None;
    if c.kept {
        let on = settle_on(
            &mut c.s,
            &c.pats,
            &c.rules,
            &c.j,
            &c.insts,
            own,
            &c.st,
            &c.keep,
            c.now,
            n0,
            i0,
            fuel,
            Ghost(c0.s),
            Ghost(c0.j),
            Ghost(c0.insts@),
        );
        proof {
            grown_trans(&c0.s, &c3.s, &c.s);
        }
        match on {
            Ok(st) => {
                out = st;
            },
            Err(e) => {
                return Err(EStop::Bound(e));
            },
        }
    }
    let ghost c4 = *c;
    proof {
        world_grow(&c3.s, &c.s, c.pats@, c.rules@, &c.j, c.insts@);
    }
    let st = match out {
        Some(st) => st,
        None => {
            let all = settle_all(&mut c.s, &c.pats, &c.rules, &c.j, low, &c.insts, own, fuel);
            proof {
                grown_trans(&c0.s, &c4.s, &c.s);
                grown_trans(&c3.s, &c4.s, &c.s);
            }
            match all {
                Ok(Some(x)) => x.st,
                Ok(None) => {
                    return Err(EStop::Unsettled);
                },
                Err(e) => {
                    return Err(EStop::Bound(e));
                },
            }
        },
    };
    proof {
        let a = c.s.arena.nodes@;
        world_later(&c3.s, &c.s, c.pats@, c.rules@, &c.j, c.insts@, low as int);
        assert(c1.s.arena.nodes@.is_prefix_of(a)) by {
            prefix_trans(c1.s.arena.nodes@, c3.s.arena.nodes@, a);
        }
        suffix_grow(c1.s.arena.nodes@, a, c.flag@, own@, suffix(pds, fs));
        known_grow(c0.s.arena.nodes@, a, c0.pats@, c0.rules@, c0.flag@, c0.known@);
        call_theorem(c, low as int, own@, &st, pds, fs);
    }
    Ok(st)
}

// What a load or a call handled before it fed the table stays handled.
proof fn fed_handled(s0: &ETerms, c: &EBase, j0: EJoin, low: int)
    requires
        world_ok(s0, c.pats@, c.rules@, &j0, c.insts@),
        s0.arena.nodes@.is_prefix_of(c.s.arena.nodes@),
        later(&j0, &c.j),
        0 <= low <= j0.facts@.len(),
        j0.n == j0.facts@.len(),
        base_ok(s0.arena.nodes@, c.rules@, j0.facts@, low),
        handled(s0.arena.nodes@, c.rules@, j0.facts@, j0.n as int, low, c.insts@, Seq::empty()),
    ensures
        base_ok(c.s.arena.nodes@, c.rules@, c.j.facts@, low),
        handled(c.s.arena.nodes@, c.rules@, c.j.facts@, j0.n as int, low, c.insts@, Seq::empty()),
{
    let nodes = c.s.arena.nodes@;
    world_parts(s0, c.pats@, c.rules@, &j0, c.insts@);
    prefix_refl(c.insts@);
    handled_grow(
        s0,
        nodes,
        c.pats@,
        c.rules@,
        j0.facts@,
        c.j.facts@,
        j0.n as int,
        low,
        low,
        c.insts@,
        c.insts@,
        Seq::empty(),
    );
    base_grow(s0, nodes, c.pats@, c.rules@, j0.facts@, c.j.facts@, low);
}

// The knowledge base's own call, kept (contract wfc D4): what its instances with a negation add once
// negations are dropped joins the table with the status it has without a patient.
fn stand(c: &mut EBase) -> (r: Result<(), EResource>)
    requires
        base_set(old(c)),
        old(c).low == old(c).j.facts@.len(),
        !old(c).kept,
    ensures
        r is Ok ==> base_stands(final(c)),
        final(c).src == old(c).src,
{
    let ghost c0 = *c;
    let low = c.low;
    proof {
        world_parts(&c.s, c.pats@, c.rules@, &c.j, c.insts@);
    }
    let fed = feed_heads(c);
    let ghost c2 = *c;
    if !fed {
        return Err(EResource::Work);
    }
    proof {
        prefix_refl(c.s.arena.nodes@);
        fed_handled(&c0.s, c, c0.j, low as int);
    }
    let r = run(&mut c.s, &c.pats, &c.rules, &mut c.j, &mut c.insts, false, Ghost(low as int));
    let ghost c3 = *c;
    if let Err(e) = r {
        return Err(e);
    }
    let own: Vec<usize> = Vec::new();
    let mut fuel = MAX_WORK;
    let all = settle_all(&mut c.s, &c.pats, &c.rules, &c.j, low, &c.insts, &own, &mut fuel);
    proof {
        world_later(&c3.s, &c.s, c.pats@, c.rules@, &c.j, c.insts@, low as int);
        world_parts(&c.s, c.pats@, c.rules@, &c.j, c.insts@);
    }
    match all {
        Err(e) => {
            return Err(e);
        },
        Ok(None) => {},
        Ok(Some(x)) => {
            if let Some(keep) = founders(&c.j, &c.insts, &x.st, &x.why, low) {
                c.keep = keep;
                c.now = x.now;
                c.st = x.st;
                c.kept = true;
            }
        },
    }
    c.lines = fact_lines(&c.s, &c.j.facts);
    proof {
        let (a, b) = (c0.s.arena.nodes@, c.s.arena.nodes@);
        prefix_trans(a, c3.s.arena.nodes@, b);
        known_grow(a, b, c.pats@, c.rules@, c.flag@, c.known@);
        rising_grow(a, b, c.order@);
        ids_longer(c0.j.facts@, c.j.facts@, low as int, c.order@);
    }
    Ok(())
}

// --- the comparison ---
proof fn rising_once(s: &ETerms, v: Seq<usize>)
    requires
        rising(s.arena.nodes@, v),
    ensures
        v.no_duplicates(),
{
    let ts = terms_in(s.arena.nodes@, v);
    assert forall|i: int, j: int| 0 <= i < v.len() && 0 <= j < v.len() && i != j implies v[i]
        != v[j] by {
        if v[i] == v[j] {
            assert(ts[i] == ts[j]);
            term_lt_irreflexive(ts[i]);
            if i < j {
                assert(ckc_spec::engine::term_lt(ts[i], ts[j]));
            } else {
                assert(ckc_spec::engine::term_lt(ts[j], ts[i]));
            }
        }
    }
}

pub open spec fn printed(m: ISet<Term>, list: Seq<u8>, n: nat) -> bool {
    exists|r: Seq<Term>| #[trigger] canonical_model(r, m) && r.len() == n && lines_bytes(r) == list
}

pub open spec fn counted(m: ISet<Term>, n: nat) -> bool {
    exists|r: Seq<Term>| #[trigger] canonical_model(r, m) && r.len() == n
}

// The list a two-valued program's model prints is another one: they part at byte k.
pub open spec fn printed_apart(m: ISet<Term>, list: Seq<u8>, k: int) -> bool {
    exists|right: Seq<u8>, n: nat|
        #![trigger printed(m, right, n), part_at(list, right, k)]
        printed(m, right, n) && list != right && part_at(list, right, k)
}

// The proposed list against the model; Err = how far they agree.
fn judge_list(b: &EBase, base: usize, st: &EState, list: &Vec<u8>, Ghost(p): Ghost<Program>) -> (r:
    Result<usize, usize>)
    requires
        told(b, base as int, st, p),
        rising(b.s.arena.nodes@, b.order@),
        base_ids(b.j.facts@, base as int, b.order@),
        lines_ok(b.s.arena.nodes@, b.j.facts@, b.lines@),
    ensures
        r matches Ok(n) ==> printed(lower(p), list@, n as nat),
        r matches Err(k) ==> printed_apart(lower(p), list@, k as int),
{
    let ghost nodes = b.s.arena.nodes@;
    let ghost facts = b.j.facts@;
    proof {
        world_parts(&b.s, b.pats@, b.rules@, &b.j, b.insts@);
    }
    let more = true_facts(&b.j, st, base);
    proof {
        assert forall|k: int| 0 <= k < more@.len() implies (#[trigger] more@[k]) < nodes.len()
            && ground(term_of(nodes, more@[k])) by {
            assert(picked_at(facts, st, base as int, facts.len() as int, more@[k]));
            let f = choose|f: int|
                base <= f < facts.len() && #[trigger] facts[f] == more@[k] && st.holds(f);
            assert(facts[f] < nodes.len());
        }
    }
    let part = sort(&b.s, &more);
    let ids = merge(&b.s, &b.order, &part);
    proof {
        rising_once(&b.s, ids@);
        ids_join(facts, st, b.order@, base as int, more@, ids@);
        rising_model(&b.s, facts, st, ids@);
        let r = terms_in(nodes, ids@);
        assert(canonical_model(r, lower(p)));
        assert(r.len() == ids@.len());
        assert(printed(lower(p), lines_bytes(r), ids@.len()));
    }
    match compare(&b.s, &b.j, &b.lines, &ids, list) {
        Ok(_) => Ok(ids.len()),
        Err(k) => Err(k),
    }
}

// How many facts the model holds, without sorting them.
fn model_size(b: &EBase, base: usize, st: &EState, Ghost(p): Ghost<Program>) -> (r: Option<usize>)
    requires
        told(b, base as int, st, p),
    ensures
        r matches Some(n) ==> counted(lower(p), n as nat),
{
    let ghost facts = b.j.facts@;
    proof {
        world_parts(&b.s, b.pats@, b.rules@, &b.j, b.insts@);
    }
    let more = true_facts(&b.j, st, base);
    if more.len() > usize::MAX - base {
        return None;
    }
    proof {
        let first = facts.take(base as int);
        let ids = first + more@;
        assert forall|x: usize| #[trigger]
            first.contains(x) <==> exists|f: int| 0 <= f < base && #[trigger] facts[f] == x by {
            if first.contains(x) {
                let f = choose|f: int| 0 <= f < first.len() && first[f] == x;
                assert(facts[f] == x);
            }
            if exists|f: int| 0 <= f < base && #[trigger] facts[f] == x {
                let f = choose|f: int| 0 <= f < base && #[trigger] facts[f] == x;
                assert(first[f] == x);
            }
        }
        assert forall|x: usize| #[trigger]
            ids.contains(x) <==> first.contains(x) || more@.contains(x) by {
            if ids.contains(x) {
                let i = choose|i: int| 0 <= i < ids.len() && ids[i] == x;
                if i < base {
                    assert(first[i] == x);
                } else {
                    assert(more@[i - base] == x);
                }
            }
            if first.contains(x) {
                let i = choose|i: int| 0 <= i < first.len() && first[i] == x;
                assert(ids[i] == x);
            }
            if more@.contains(x) {
                let i = choose|i: int| 0 <= i < more@.len() && more@[i] == x;
                assert(ids[base + i] == x);
            }
        }
        assert(ids.no_duplicates()) by {
            assert forall|i: int, j: int|
                0 <= i < ids.len() && 0 <= j < ids.len() && i != j implies ids[i] != ids[j] by {
                once(facts, st, base as int, more@, i, j);
            }
        }
        ids_join(facts, st, first, base as int, more@, ids);
        let r = some_model(&b.s, facts, st, ids);
        assert(canonical_model(r, lower(p)));
    }
    Some(base + more.len())
}

proof fn once(facts: Seq<usize>, st: &EState, base: int, v: Seq<usize>, i: int, j: int)
    requires
        facts_distinct(facts),
        0 <= base <= facts.len(),
        picked(facts, st, base, facts.len() as int, v),
        0 <= i < base + v.len(),
        0 <= j < base + v.len(),
        i != j,
    ensures
        (facts.take(base) + v)[i] != (facts.take(base) + v)[j],
{
    let ids = facts.take(base) + v;
    let n = facts.len() as int;
    if ids[i] == ids[j] {
        if i < base && j < base {
            assert(facts[i] == facts[j]);
        } else if i >= base && j >= base {
            assert(v[i - base] == v[j - base]);
        } else {
            let (a, k) = if i < base {
                (i, j - base)
            } else {
                (j, i - base)
            };
            assert(picked_at(facts, st, base, n, v[k]));
            let f = choose|f: int| base <= f < n && #[trigger] facts[f] == v[k] && st.holds(f);
            assert(facts[a] == facts[f]);
        }
    }
}

proof fn composed(b: &EBase, docs: Seq<Vec<u8>>, facts: Seq<Vec<u8>>, parts: &EParts)
    requires
        docs_decode(b.src@, b.ds@),
        parts_ok(parts, docs, facts),
    ensures
        composes(
            b.src@ + bytes_seq(docs),
            bytes_seq(facts),
            b.src@.len(),
            whole(b.ds@, docs_of(parts.docs@), facts_of(&parts.arena, parts.roots@)),
        ),
{
    let (ds, pds, fs) = (b.ds@, docs_of(parts.docs@), facts_of(&parts.arena, parts.roots@));
    let all = b.src@ + bytes_seq(docs);
    assert forall|i: int| 0 <= i < all.len() implies decode_doc(#[trigger] all[i]) == Some(
        (ds + pds)[i],
    ) by {
        if i < b.src@.len() {
            assert(all[i] == b.src@[i]);
        } else {
            let k = i - b.src@.len();
            assert(all[i] == docs[k]@);
            assert(doc_ok(&parts.docs@[k]));
            assert(pds[k] == parts.docs@[k].d@);
        }
    }
    let ts = bytes_seq(facts);
    assert forall|i: int| 0 <= i < ts.len() implies term_decodes(#[trigger] ts[i], fs[i]) by {
        assert(ts[i] == facts[i]@);
        assert(parts.roots@[i] < parts.arena.nodes@.len());
        assert(fs[i] == parts.arena@[parts.roots@[i] as int]);
    }
    assert(docs_decode(all, ds + pds));
    assert(terms_decode(ts, fs));
    assert(whole(ds, pds, fs) == program_of(ds + pds, fs, b.src@.len()));
}

proof fn model_claimed(
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    list: Seq<u8>,
    n: nat,
    p: Program,
)
    requires
        composes(docs, facts, patient, p),
        admitted(p),
        two_valued(p),
        printed(lower(p), list, n),
    ensures
        model_claim(docs, facts, patient, list, n),
{
    let r = choose|r: Seq<Term>| #[trigger]
        canonical_model(r, lower(p)) && r.len() == n && lines_bytes(r) == list;
    assert(composes(docs, facts, patient, p) && lines_bytes(r) == list);
}

proof fn answers_claimed(
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    query: ckc_spec::replay::Src,
    qsha: Seq<u8>,
    answers: Seq<u8>,
    n: nat,
    p: Program,
    x: &EAskd,
)
    requires
        composes(docs, facts, patient, p),
        admitted(p),
        two_valued(p),
        counted(lower(p), n),
        asked_by(x, query),
        safe_question(question(x)),
        answered(lower(p), x, qsha, answers),
    ensures
        answers_claim(docs, facts, patient, query, qsha, answers, n),
{
    let r = choose|r: Seq<Term>| #[trigger] canonical_model(r, lower(p)) && r.len() == n;
    let t = choose|t: Term| #[trigger]
        result_ok(lower(p), question(x), t) && answers == ckc_spec::v1text::print_answers(
            ckc_spec::v1text::AnswersFile { qid: x.file@.qid, qsha, result: t },
        );
    assert(composes(docs, facts, patient, p) && canonical_model(r, lower(p)) && result_ok(
        lower(p),
        question_of(x.file@, x.rows@),
        t,
    ));
}

spec fn line_fault(model: bool, n: nat) -> Refusal {
    if model {
        Refusal::ModelLine(n)
    } else {
        Refusal::AnswersLine(n)
    }
}

// The refusal that names the line where the given text leaves the right one.
fn line_refusal(model: bool, given: &Vec<u8>, k: usize) -> (o: EWfOutcome)
    requires
        k <= given@.len(),
    ensures
        o matches EWfOutcome::Refused(x) ==> x@ == row_out(
            Row::Refused(line_fault(model, 1 + line_feeds(given@.take(k as int)))),
        ),
        o is Refused || halts(o),
{
    match line_at(given, k) {
        Some(n) => EWfOutcome::Refused(crate::wf_out::line_row(model, n)),
        None => unsettled(),
    }
}

// The question of a call, custody first.
fn question_in(ask: &EAsk) -> (r: Result<Option<EAskd>, EWfOutcome>)
    ensures
        r matches Ok(Some(x)) ==> asked_ok(&x),
        r matches Ok(None) ==> !(ask is Answers),
        r matches Ok(Some(_)) ==> asked(*ask) is Some,
        r matches Ok(Some(x)) ==> (ask matches EAsk::Answers(q, _, _) ==> asked_by(&x, q@)),
        r matches Err(o) ==> call_failed(o, Seq::empty(), Seq::empty(), asked(*ask)),
{
    match ask {
        EAsk::Model(_) => Ok(None),
        EAsk::Answers(q, _, _) => match read_ask(q) {
            Ok(x) => Ok(Some(x)),
            Err(o) => Err(o),
        },
        EAsk::Admit(Some(q)) => match read_ask(q) {
            Ok(x) => Ok(Some(x)),
            Err(o) => Err(o),
        },
        EAsk::Admit(None) => Ok(None),
    }
}

// The stages of a call in contract wfc D9's order.
fn judge(
    c: &mut EBase,
    patient_docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    ask: &EAsk,
    work: usize,
) -> (o: EWfOutcome)
    requires
        base_stands(old(c)),
    ensures
        over(old(c), final(c)),
        call_ok(
            *ask,
            old(c).src@ + bytes_seq(patient_docs@),
            bytes_seq(facts@),
            old(c).src@.len(),
            o,
        ),
{
    let ghost c0 = *c;
    let ghost docs = c0.src@ + bytes_seq(patient_docs@);
    proof {
        over_refl(&c0);
        world_parts(&c.s, c.pats@, c.rules@, &c.j, c.insts@);
        assert(docs.skip(c0.src@.len() as int) =~= bytes_seq(patient_docs@));
    }
    let asked = match question_in(ask) {
        Ok(x) => x,
        Err(o) => {
            return o;
        },
    };
    let parts = match read_patient(patient_docs, facts) {
        Ok(p) => p,
        Err(o) => {
            return o;
        },
    };
    let own = match admit_patient(&mut c.s, &c.flag, &parts, Ghost(patient_docs@), Ghost(facts@)) {
        Ok(v) => v,
        Err(o) => {
            return o;
        },
    };
    let safe = match &asked {
        Some(x) => admit_ask(x),
        None => Ok(()),
    };
    if let Err(o) = safe {
        return o;
    }
    match ask {
        EAsk::Admit(_) => {
            return EWfOutcome::Admitted;
        },
        _ => {},
    }
    let ghost pds = docs_of(parts.docs@);
    let ghost fs = facts_of(&parts.arena, parts.roots@);
    let ghost p = whole(c0.ds@, pds, fs);
    let base = c.low;
    let mut fuel = work;
    proof {
        let nodes = c.s.arena.nodes@;
        known_grow(c0.s.arena.nodes@, nodes, c0.pats@, c0.rules@, c0.flag@, c0.known@);
        whole_admitted(nodes, c0.flag@, c0.ds@, pds, fs, own@);
        composed(&c0, patient_docs@, facts@, &parts);
    }
    let st = match settle_call(c, &own, &mut fuel, Ghost(c0), Ghost(pds), Ghost(fs)) {
        Ok(st) => st,
        Err(e) => {
            return stop_outcome(e);
        },
    };
    match ask {
        EAsk::Model(list) => {
            proof {
                let nodes = c.s.arena.nodes@;
                rising_grow(c0.s.arena.nodes@, nodes, c.order@);
                kept_base(&c0, c);
            }
            match judge_list(c, base, &st, list, Ghost(p)) {
                Ok(n) => {
                    proof {
                        model_claimed(docs, bytes_seq(facts@), c0.src@.len(), list@, n as nat, p);
                    }
                    EWfOutcome::Verified(n)
                },
                Err(k) => {
                    let o = line_refusal(true, list, k);
                    proof {
                        let (right, m) = choose|right: Seq<u8>, m: nat|
                            #![trigger printed(lower(p), right, m), part_at(list@, right, k as int)]
                            printed(lower(p), right, m) && list@ != right && part_at(
                                list@,
                                right,
                                k as int,
                            );
                        model_claimed(docs, bytes_seq(facts@), c0.src@.len(), right, m, p);
                        if let EWfOutcome::Refused(x) = &o {
                            let n = 1 + line_feeds(list@.take(k as int));
                            assert(leaves_at(list@, right, n));
                            assert(x@ == row_out(Row::Refused(Refusal::ModelLine(n))));
                        }
                    }
                    o
                },
            }
        },
        EAsk::Answers(_, qsha, given) => {
            let x = match &asked {
                Some(x) => x,
                None => {
                    return unsettled();
                },
            };
            let n = match model_size(c, base, &st, Ghost(p)) {
                Some(n) => n,
                None => {
                    return unsettled();
                },
            };
            let ghost c1 = *c;
            proof {
                world_parts(&c.s, c.pats@, c.rules@, &c.j, c.insts@);
            }
            let r = answer(&mut c.s, &c.pats, &c.j, &st, x, qsha, &mut fuel);
            proof {
                grown_trans(&c0.s, &c1.s, &c.s);
            }
            match r {
                Ok(v) => {
                    proof {
                        answers_claimed(
                            docs,
                            bytes_seq(facts@),
                            c0.src@.len(),
                            ask->Answers_0@,
                            qsha@,
                            v@,
                            n as nat,
                            p,
                            x,
                        );
                    }
                    match parting(given, &v) {
                        None => EWfOutcome::Verified(n),
                        Some(k) => {
                            let o = line_refusal(false, given, k);
                            proof {
                                if let EWfOutcome::Refused(x) = &o {
                                    let n = 1 + line_feeds(given@.take(k as int));
                                    assert(leaves_at(given@, v@, n));
                                    assert(x@ == row_out(Row::Refused(Refusal::AnswersLine(n))));
                                }
                            }
                            o
                        },
                    }
                },
                Err(e) => stop_outcome(e),
            }
        },
        EAsk::Admit(_) => EWfOutcome::Admitted,
    }
}

// The order reads the facts below `low` alone, the lines those the load rendered.
proof fn ids_longer(f0: Seq<usize>, f1: Seq<usize>, low: int, order: Seq<usize>)
    requires
        f0.is_prefix_of(f1),
        0 <= low <= f0.len(),
        base_ids(f0, low, order),
    ensures
        base_ids(f1, low, order),
{
    assert forall|x: usize| #[trigger]
        order.contains(x) <==> exists|f: int| 0 <= f < low && #[trigger] f1[f] == x by {
        assert(order.contains(x) <==> exists|f: int| 0 <= f < low && #[trigger] f0[f] == x);
        if exists|f: int| 0 <= f < low && #[trigger] f0[f] == x {
            let f = choose|f: int| 0 <= f < low && #[trigger] f0[f] == x;
            assert(f1[f] == x);
        }
        if exists|f: int| 0 <= f < low && #[trigger] f1[f] == x {
            let f = choose|f: int| 0 <= f < low && #[trigger] f1[f] == x;
            assert(f0[f] == x);
        }
    }
}

proof fn kept_base(a: &EBase, b: &EBase)
    requires
        base_stands(a),
        over(a, b),
    ensures
        base_ids(b.j.facts@, a.low as int, b.order@),
        lines_ok(b.s.arena.nodes@, b.j.facts@, b.lines@),
{
    let (f0, f1) = (a.j.facts@, b.j.facts@);
    world_parts(&a.s, a.pats@, a.rules@, &a.j, a.insts@);
    ids_longer(f0, f1, a.low as int, b.order@);
    assert forall|f: int| 0 <= f < b.lines@.len() implies (#[trigger] b.lines@[f])@
        == ckc_spec::v1text::term_line(term_of(b.s.arena.nodes@, f1[f])) by {
        assert(a.lines@[f]@ == ckc_spec::v1text::term_line(term_of(a.s.arena.nodes@, f0[f])));
        assert(f1[f] == f0[f]);
        assert(f0[f] < a.s.arena.nodes@.len());
        assert(b.s.arena.nodes@[f0[f] as int] == a.s.arena.nodes@[f0[f] as int]);
    }
}

pub fn call(k: EWarm, patient_docs: &Vec<Vec<u8>>, facts: &Vec<Vec<u8>>, ask: &EAsk) -> (r: (
    EWarm,
    EWfOutcome,
))
    ensures
        r.0.src() == k.src(),
        call_ok(*ask, k.src() + bytes_seq(patient_docs@), bytes_seq(facts@), k.src().len(), r.1),
{
    call_within(k, patient_docs, facts, ask, MAX_WORK)
}

// The call under its own bound on the reads of its negations + its question (contract wfc D5).
pub(crate) fn call_within(
    k: EWarm,
    patient_docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    ask: &EAsk,
    work: usize,
) -> (r: (EWarm, EWfOutcome))
    ensures
        r.0.src() == k.src(),
        call_ok(*ask, k.src() + bytes_seq(patient_docs@), bytes_seq(facts@), k.src().len(), r.1),
{
    proof {
        use_type_invariant(&k);
    }
    let documents = k.documents;
    let mut c = k.base;
    let ghost c0 = c;
    let (nodes, table) = (c.s.arena.nodes.len(), c.j.facts.len());
    let (ix, recs, insts) = (c.j.ix.who.len(), c.j.recs.len(), c.insts.len());
    let o = judge(&mut c, patient_docs, facts, ask, work);
    restore(&mut c, nodes, table, ix, recs, insts, Ghost(c0));
    (EWarm { base: c, documents }, o)
}

} // verus!
