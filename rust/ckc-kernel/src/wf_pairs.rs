use crate::k2_engine::{EBodyItem, EClause};
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{clause_models_prefix, clause_valid, clause_view};
use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::wf_abs::*;
#[cfg(verus_keep_ghost)]
use crate::wf_check::{settled_of, terms_at};
use crate::wf_compile::{ECode, EStop};
#[cfg(verus_keep_ghost)]
use crate::wf_compile::{clause_at, groups_grow, seat_ok, seated};
use crate::wf_eval::EState;
#[cfg(verus_keep_ghost)]
use crate::wf_finite::{Grow, clause_finite, fine, gate_stratified, kb_finite};
use crate::wf_gate::*;
use crate::wf_growth::*;
use crate::wf_inst::EInst;
#[cfg(verus_keep_ghost)]
use crate::wf_inst::rules_grow;
use crate::wf_join::EJoin;
#[cfg(verus_keep_ghost)]
use crate::wf_join::{at_ok, facts_ok, prefix_trans};
use crate::wf_level::{EArc, EFound, levels};
use crate::wf_pair::pair_clause_exec;
#[cfg(verus_keep_ghost)]
use crate::wf_patient::{whole, whole_sides};
#[cfg(verus_keep_ghost)]
use crate::wf_plan::{body_of, group_of, rule_ok, rules_ok};
#[cfg(verus_keep_ghost)]
use crate::wf_rename::*;
use crate::wf_rules::*;
use crate::wf_run::enumerate_from;
#[cfg(verus_keep_ghost)]
use crate::wf_run::{own_ok, world_parts};
use crate::wf_sorts::ESorts;
use crate::wf_symbol::patient_seeds;
#[cfg(verus_keep_ghost)]
use crate::wf_symbol::{item_seeded_by, own_wait, rule_seeded, rule_wait, rules_seeded, seeded_by};
use crate::wf_terms::*;
use crate::wf_verdict::entry_of;
#[cfg(verus_keep_ghost)]
use crate::wf_verdict::groups_of;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::{
    admitted, admitted_clause, apply, docs_decode, item_terms, knowledge, program_of, safe_clause,
};
#[cfg(verus_keep_ghost)]
use ckc_spec::replay::db_of;
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::BodyItem;
use ckc_spec::v1text::{DocClause, DocFile};
#[cfg(verus_keep_ghost)]
use ckc_spec::wfm::{gated, locally_stratified};
use vstd::prelude::*;

verus! {

// The static gate over a knowledge base (contract wfc D7): the pair of each clause compiled as the
// clauses are, run once with a symbolic patient, its levels checked → `gated`.
pub ghost struct Paired {
    pub q: Seq<DocClause>,  // the pairs, renamed
    pub at: Seq<(int, int)>,
    pub rs: Seq<Map<nat, Term>>,
    pub ns: Seq<nat>,
}

pub struct EPairs {
    pub code: ECode,
    pub grown: Vec<EGrown>,  // per clause
    pub known: Ghost<Paired>,
}

pub open spec fn paired(k: Paired, c: DocClause, ci: int) -> bool {
    &&& renames(k.rs[ci], k.ns[ci])
    &&& clause_below(pair_clause(c), k.ns[ci])
    &&& safe_clause(pair_clause(c))
    &&& k.q[ci] == rename_clause(pair_clause(c), k.rs[ci])
}

pub open spec fn clause_shaped(c: DocClause) -> bool {
    &&& sorted(c)
    &&& safe_clause(c)
    &&& c.body.len() <= usize::MAX
    &&& exists|num: spec_fn(nat) -> bool| #[trigger] fine(c, num)
}

pub open spec fn pairs_ok(x: &EPairs, cs: Seq<DocClause>) -> bool {
    &&& x.code.ok()
    &&& seated(x.code.s.arena.nodes@, x.code.groups@, x.known@.q, x.known@.at)
    &&& x.known@.q.len() == cs.len()
    &&& x.known@.rs.len() == cs.len()
    &&& x.known@.ns.len() == cs.len()
    &&& forall|ci: int| 0 <= ci < cs.len() ==> paired(x.known@, #[trigger] cs[ci], ci)
    &&& forall|ci: int| 0 <= ci < cs.len() ==> clause_shaped(#[trigger] cs[ci])
    &&& x.grown@.len() == cs.len()
    &&& forall|ci: int| 0 <= ci < cs.len() ==> grown_ok(#[trigger] cs[ci], &x.grown@[ci])
}

impl EPairs {
    pub fn new() -> (x: EPairs)
        ensures
            pairs_ok(&x, Seq::empty()),
    {
        EPairs {
            code: ECode::new(PAIR_SIZE),
            grown: Vec::new(),
            known: Ghost(
                Paired { q: Seq::empty(), at: Seq::empty(), rs: Seq::empty(), ns: Seq::empty() },
            ),
        }
    }

    // One more knowledge clause; its pair grows the document's arena.
    pub fn take(
        &mut self,
        t: &ESorts,
        arena: &mut ETermArena,
        clause: &EClause,
        ci: usize,
        Ghost(cs): Ghost<Seq<DocClause>>,
    ) -> (r: Result<(), EStop>)
        requires
            t.ok(),
            pairs_ok(old(self), cs),
            ci == cs.len(),
            arena_ok(old(arena)),
            clause_valid(old(arena).nodes@, clause),
            clause_shaped(clause_view(old(arena).nodes@, clause)),
        ensures
            r is Ok ==> {
                &&& arena_ok(final(arena))
                &&& old(arena).nodes@.is_prefix_of(final(arena).nodes@)
                &&& pairs_ok(final(self), cs.push(clause_view(old(arena).nodes@, clause)))
            },
    {
        let ghost a = arena.nodes@;
        let ghost c = clause_view(a, clause);
        let ghost k = self.known@;
        let pair = match pair_clause_exec(t, arena, clause) {
            Some(p) => p,
            None => {
                return Err(EStop::Unsettled);
            },
        };
        match crate::mc_safe::safe_clause_exec(arena, &pair) {
            Some(true) => {},
            _ => {
                return Err(EStop::Unsettled);
            },
        }
        proof {
            clause_models_prefix(a, arena.nodes@, clause);
        }
        let ghost g0 = self.grown@;
        match grown_of(t, arena, clause, &pair) {
            Some(x) => {
                self.grown.push(x);
            },
            None => {
                return Err(EStop::Unsettled);
            },
        }
        let (r, n, at) = match self.code.add(arena, &pair, ci, Ghost(k.q), Ghost(k.at)) {
            Ok(v) => v,
            Err(e) => {
                return Err(e);
            },
        };
        self.known = Ghost(
            Paired {
                q: k.q.push(rename_clause(pair_clause(c), r@)),
                at: at@,
                rs: k.rs.push(r@),
                ns: k.ns.push(n@),
            },
        );
        proof {
            let k2 = self.known@;
            let cs2 = cs.push(c);
            assert forall|i: int| 0 <= i < cs2.len() implies paired(k2, #[trigger] cs2[i], i) by {
                if i < cs.len() {
                    assert(paired(k, cs[i], i));
                }
            }
            assert forall|i: int| 0 <= i < cs2.len() implies clause_shaped(#[trigger] cs2[i]) by {
                if i < cs.len() {
                    assert(clause_shaped(cs[i]));
                }
            }
            assert forall|i: int| 0 <= i < cs2.len() implies grown_ok(
                #[trigger] cs2[i],
                &self.grown@[i],
            ) by {
                if i < cs.len() {
                    assert(grown_ok(cs[i], &g0[i]));
                    assert(self.grown@[i] == g0[i]);
                }
            }
        }
        Ok(())
    }
}

// --- the conditions, on the knowledge clauses alone ---
pub open spec fn clause_passes(
    c: DocClause,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    w: Grow,
) -> bool {
    &&& sorted(c)
    &&& clause_gated(e, r, pair_clause(c))
    &&& clause_seeded(e, pair_clause(c))
    &&& clause_finite(e, w, c)
}

pub open spec fn gate_holds(
    cs: Seq<DocClause>,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    w: Grow,
) -> bool {
    &&& forall|t: Term| #[trigger] (w.o)(t) <= w.cap
    &&& forall|t: Term| #[trigger] (w.k)(t) <= w.cap
    &&& forall|ci: int| 0 <= ci < cs.len() ==> clause_passes(#[trigger] cs[ci], e, r, w)
}

pub open spec fn clauses_gated(cs: Seq<DocClause>) -> bool {
    exists|e: ISet<Term>, r: spec_fn(Term) -> nat, w: Grow| #[trigger] gate_holds(cs, e, r, w)
}

// They hold for every admitted patient beside these clauses.
pub proof fn gate_clears(docs: Seq<Seq<u8>>, ds: Seq<DocFile>)
    requires
        docs_decode(docs, ds),
        clauses_gated(db_of(ds)),
    ensures
        gated(docs),
{
    let (e, r, w) = choose|e: ISet<Term>, r: spec_fn(Term) -> nat, w: Grow| #[trigger]
        gate_holds(db_of(ds), e, r, w);
    assert forall|d2: Seq<DocFile>, pds: Seq<DocFile>, fs: Seq<Term>|
        #![trigger docs_decode(docs, d2), program_of(d2 + pds, fs, d2.len())]
        docs_decode(docs, d2) && admitted(
            program_of(d2 + pds, fs, d2.len()),
        ) implies locally_stratified(program_of(d2 + pds, fs, d2.len())) by {
        assert(d2 =~= ds) by {
            assert forall|i: int| 0 <= i < ds.len() implies d2[i] == ds[i] by {
                assert(ckc_spec::model::decode_doc(docs[i]) == Some(ds[i]));
                assert(ckc_spec::model::decode_doc(docs[i]) == Some(d2[i]));
            }
        }
        let p = whole(ds, pds, fs);
        whole_sides(ds, pds, fs);
        assert forall|ci: int| #[trigger] knowledge(p, ci) implies clause_passes(
            p.clauses[ci],
            e,
            r,
            w,
        ) by {
            assert(p.clauses[ci] == db_of(ds)[ci]);
            assert(clause_passes(db_of(ds)[ci], e, r, w));
        }
        assert(patients_ok(p)) by {
            assert forall|ci: int|
                0 <= ci < p.clauses.len() && p.doc[ci]
                    >= p.patient implies ckc_spec::model::schema_literal(
                (#[trigger] p.clauses[ci]).head,
            ) && ckc_spec::model::patient_ok(p, ci) by {
                assert(admitted_clause(p, ci));
            }
        }
        assert(gate_ok(p, e, r));
        assert(kb_finite(p, e, w));
        gate_stratified(p, e, r, w);
    }
}

// --- why it refuses ---
// One read of a cycle: clause `clause` reads item `item` of its pair's body, at `goal` inside a
// negation.
pub struct ERead {
    pub clause: usize,
    pub item: usize,
    pub goal: Option<usize>,
}

// One identity built: its Deps name the variable at argument `at` of item `item` of the pair's body.
pub struct EBuilt {
    pub clause: usize,
    pub item: usize,
    pub at: usize,
}

pub enum EFault {
    Stop(EStop),
    Negative(Vec<ERead>),
    Number(Vec<ERead>),
    Identity(Vec<EBuilt>),
}

fn defect() -> EFault {
    EFault::Stop(EStop::Unsettled)
}

// The levels of the first n nodes.
// The levels of n nodes as ranks, each raised by `up`.
fn state_of(n: usize, level: &Vec<usize>, up: usize) -> (r: Option<EState>)
    ensures
        r matches Some(st) ==> st.covers(n as int),
{
    if level.len() < n {
        return None;
    }
    let mut tr: Vec<bool> = Vec::with_capacity(n);
    let mut rk: Vec<usize> = Vec::with_capacity(n);
    let mut f = 0usize;
    while f < n
        invariant
            f <= n <= level@.len(),
            tr@.len() == f,
            rk@.len() == f,
        decreases n - f,
    {
        if level[f] > usize::MAX - up {
            return None;
        }
        tr.push(false);
        rk.push(level[f] + up);
        f += 1;
    }
    Some(EState { low: 0, tr, rk })
}

// The graph of the ranks: the facts, then the instances. A head → its instance, an instance → what
// it reads; `tag` = the head | the join position | the witness entry.
fn rank_arcs(j: &EJoin, insts: &Vec<EInst>, wits: &Vec<EWit>) -> (r: Option<Vec<EArc>>)
    requires
        at_ok(j.facts@, j.at@),
    ensures
        r is Some ==> j.facts@.len() + insts@.len() < usize::MAX,
{
    let nf = j.facts.len();
    if insts.len() >= usize::MAX - nf {
        return None;
    }
    let mut arcs: Vec<EArc> = Vec::new();
    let mut i = 0usize;
    while i < insts.len()
        invariant
            at_ok(j.facts@, j.at@),
            i <= insts@.len(),
            nf + insts@.len() < usize::MAX,
        decreases insts@.len() - i,
    {
        let inst = &insts[i];
        let mut h = 0usize;
        while h < inst.heads.len()
            invariant
                at_ok(j.facts@, j.at@),
                i < insts@.len(),
                nf + insts@.len() < usize::MAX,
            decreases inst.heads@.len() - h,
        {
            match entry_of(j, inst.heads[h]) {
                Some(from) => {
                    arcs.push(EArc { from, to: nf + i, strict: false, tag: h });
                },
                None => {
                    return None;
                },
            }
            h += 1;
        }
        let mut p = 0usize;
        while p < inst.from.len()
            invariant
                i < insts@.len(),
                nf + insts@.len() < usize::MAX,
            decreases inst.from@.len() - p,
        {
            arcs.push(EArc { from: nf + i, to: inst.from[p], strict: false, tag: p });
            p += 1;
        }
        i += 1;
    }
    let mut z = 0usize;
    while z < wits.len()
        invariant
            z <= wits@.len(),
            nf + insts@.len() < usize::MAX,
        decreases wits@.len() - z,
    {
        let w = &wits[z];
        if w.inst >= insts.len() {
            return None;
        }
        arcs.push(EArc { from: nf + w.inst, to: w.fact, strict: true, tag: z });
        z += 1;
    }
    Some(arcs)
}

// The clause behind head h of instance i.
fn clause_behind(rules: &Vec<ERule>, insts: &Vec<EInst>, i: usize, h: usize) -> Option<usize> {
    if i >= insts.len() || insts[i].rule >= rules.len() {
        return None;
    }
    let r = &rules[insts[i].rule];
    if h < r.clauses.len() {
        Some(r.clauses[h])
    } else {
        None
    }
}

// The body item that a join position runs.
fn item_of(r: &ERule, p: usize) -> Option<usize> {
    if p >= r.pos.len() {
        return None;
    }
    let root = r.pos[p].root;
    let mut q = 0usize;
    while q < r.body.len()
        decreases r.body@.len() - q,
    {
        if let EBodyItem::Pos { root: x } = &r.body[q] {
            if *x == root {
                return Some(q);
            }
        }
        q += 1;
    }
    None
}

// A cycle of the ranks as the reads it runs through: each pair of arcs fact → instance → fact.
fn negative_reads(
    nf: usize,
    rules: &Vec<ERule>,
    insts: &Vec<EInst>,
    wits: &Vec<EWit>,
    arcs: &Vec<EArc>,
    cycle: &Vec<usize>,
) -> Option<Vec<ERead>> {
    let n = cycle.len();
    let mut out: Vec<ERead> = Vec::new();
    let mut c = 0usize;
    while c < n
        invariant
            n == cycle@.len(),
            c <= n,
        decreases n - c,
    {
        let next = if c + 1 < n {
            c + 1
        } else {
            0
        };
        if cycle[c] >= arcs.len() || cycle[next] >= arcs.len() {
            return None;
        }
        let (a, b) = (&arcs[cycle[c]], &arcs[cycle[next]]);
        if a.from < nf {
            // A fact → its instance, then the instance → what it reads.
            if a.to < nf {
                return None;
            }
            let i = a.to - nf;
            let clause = match clause_behind(rules, insts, i, a.tag) {
                Some(x) => x,
                None => {
                    return None;
                },
            };
            if i >= insts.len() || insts[i].rule >= rules.len() {
                return None;
            }
            let r = &rules[insts[i].rule];
            if b.strict {
                if b.tag >= wits.len() || wits[b.tag].naf >= r.nafs.len() {
                    return None;
                }
                let w = &wits[b.tag];
                out.push(ERead { clause, item: r.nafs[w.naf].at, goal: Some(w.goal) });
            } else {
                match item_of(r, b.tag) {
                    Some(item) => {
                        out.push(ERead { clause, item, goal: None });
                    },
                    None => {
                        return None;
                    },
                }
            }
        }
        c += 1;
    }
    Some(out)
}

fn number_reads(
    rules: &Vec<ERule>,
    insts: &Vec<EInst>,
    sites: &Vec<ESite>,
    arcs: &Vec<EArc>,
    cycle: &Vec<usize>,
) -> Option<Vec<ERead>> {
    let mut out: Vec<ERead> = Vec::new();
    let mut c = 0usize;
    while c < cycle.len()
        decreases cycle@.len() - c,
    {
        if cycle[c] >= arcs.len() || arcs[cycle[c]].tag >= sites.len() {
            return None;
        }
        let x = &sites[arcs[cycle[c]].tag];
        match clause_behind(rules, insts, x.inst, x.head) {
            Some(clause) => {
                out.push(ERead { clause, item: x.read, goal: None });
            },
            None => {
                return None;
            },
        }
        c += 1;
    }
    Some(out)
}

// The arguments of a node.
fn identity_steps(
    rules: &Vec<ERule>,
    insts: &Vec<EInst>,
    grown: &Vec<EGrown>,
    sites: &Vec<ESite>,
    arcs: &Vec<EArc>,
    cycle: &Vec<usize>,
) -> Option<Vec<EBuilt>> {
    let mut out: Vec<EBuilt> = Vec::new();
    let mut c = 0usize;
    while c < cycle.len()
        decreases cycle@.len() - c,
    {
        if cycle[c] >= arcs.len() || arcs[cycle[c]].tag >= sites.len() {
            return None;
        }
        let x = &sites[arcs[cycle[c]].tag];
        match clause_behind(rules, insts, x.inst, x.head) {
            Some(clause) if clause < grown.len() && x.read < grown[clause].makes.len() => {
                let k = &grown[clause].makes[x.read];
                out.push(EBuilt { clause, item: k.read, at: k.at });
            },
            _ => {
                return None;
            },
        }
        c += 1;
    }
    Some(out)
}

fn no_built_ins(rules: &Vec<ERule>) -> (r: bool)
    ensures
        r ==> forall|g: int| 0 <= g < rules@.len() ==> (#[trigger] rules@[g]).tests@.len() == 0,
{
    let mut g = 0usize;
    while g < rules.len()
        invariant
            g <= rules@.len(),
            forall|x: int| 0 <= x < g ==> (#[trigger] rules@[x]).tests@.len() == 0,
        decreases rules@.len() - g,
    {
        if rules[g].tests.len() > 0 {
            return false;
        }
        g += 1;
    }
    true
}

// What the run + the three readings of its levels leave (the checked half of the gate).
pub open spec fn judged(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    own: Seq<usize>,
    j: &EJoin,
    insts: Seq<EInst>,
    wits: Seq<EWit>,
    st: &EState,
    ks: &EState,
    b: Seq<ENode>,  // the store once the witnesses stand in it
    w: Grow,
    grown: Seq<EGrown>,
) -> bool {
    &&& gate_run(s, pats, rules, j, insts)
    &&& wits_in(wits, j.facts@.len() as int, insts.len() as int)
    &&& all_listed(s.arena.nodes@, rules, j.facts@, insts, wits)
    &&& leveled(j.facts@, insts, wits, st)
    &&& s.arena.nodes@.is_prefix_of(b)
    &&& insts_grown(b, rules, j.facts@, insts, ks, w, grown)
    &&& own_ok(s.arena.nodes@, own)
    &&& rules_seeded(s.arena.nodes@, rules, own)
    &&& forall|q: int| 0 <= q < own.len() ==> j.facts@.contains(#[trigger] own[q])
}

proof fn seeds_reach(nodes: Seq<ENode>, facts: Seq<usize>, own: Seq<usize>, l: Term)
    requires
        seeded_by(nodes, l, own),
        forall|q: int| 0 <= q < own.len() ==> facts.contains(#[trigger] own[q]),
    ensures
        goal_seeded(held(terms_at(nodes, facts)), l),
{
    let ts = terms_at(nodes, facts);
    assert forall|m: Map<nat, Term>| patient_lit(#[trigger] apply(l, m)) implies held(ts).contains(
        apply(l, m),
    ) by {
        let q = choose|q: int|
            0 <= q < own.len() && term_of(nodes, #[trigger] own[q]) == apply(l, m);
        let f = choose|f: int| 0 <= f < facts.len() && facts[f] == own[q];
        assert(ts[f] == apply(l, m));
    }
}

// One knowledge clause passes: what holds of its renamed pair, carried back.
proof fn clause_done(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    own: Seq<usize>,
    j: &EJoin,
    insts: Seq<EInst>,
    wits: Seq<EWit>,
    st: &EState,
    ks: &EState,
    b: Seq<ENode>,
    grown: Seq<EGrown>,
    k: Paired,
    c: DocClause,
    ci: int,
    w: Grow,
)
    requires
        judged(s, pats, rules, own, j, insts, wits, st, ks, b, w, grown),
        seated(s.arena.nodes@, groups_of(rules), k.q, k.at),
        0 <= ci < k.q.len(),
        grown.len() == k.q.len(),
        paired(k, c, ci),
        clause_shaped(c),
        grown_ok(c, &grown[ci]),
        w.k == settled_of(s.arena.nodes@, j.facts@, ks).r,
        w.cap == usize::MAX as nat,
    ensures
        clause_passes(
            c,
            held(terms_at(s.arena.nodes@, j.facts@)),
            settled_of(s.arena.nodes@, j.facts@, st).r,
            w,
        ),
{
    let nodes = s.arena.nodes@;
    let facts = j.facts@;
    let e = held(terms_at(nodes, facts));
    let r = settled_of(nodes, facts, st).r;
    let pc = pair_clause(c);
    let (g, h) = k.at[ci];
    assert(seat_ok(nodes, groups_of(rules), k.q, ci, k.at[ci]));
    assert(groups_of(rules)[g] == group_of(rules[g]));
    let d = clause_at(nodes, rules[g].body@, rules[g].heads@[h]);
    assert(d == rename_clause(pc, k.rs[ci]));
    world_parts(s, pats, rules, j, insts);
    assert(all_ground(e)) by {
        assert forall|a: Term| #[trigger] e.contains(a) implies ground(a) by {
            let ts = terms_at(nodes, facts);
            let f = choose|f: int| 0 <= f < ts.len() && ts[f] == a;
            assert(ground(term_of(nodes, facts[f])));
        }
    }
    rule_gated(s, pats, rules, j, insts, wits, st, g, h);
    gated_renamed(e, r, pc, k.rs[ci], k.ns[ci]);
    assert(clause_seeded(e, d)) by {
        assert(rule_seeded(nodes, rules[g], own));
        assert(d.body == body_of(nodes, rules[g]));
        assert forall|q: int| 0 <= q < d.body.len() implies item_seeded(
            e,
            #[trigger] d.body[q],
        ) by {
            let it = body_of(nodes, rules[g])[q];
            assert(item_seeded_by(nodes, it, own));
            assert forall|a: int| 0 <= a < item_terms(it).len() implies goal_seeded(
                e,
                #[trigger] item_terms(it)[a],
            ) by {
                seeds_reach(nodes, facts, own, item_terms(it)[a]);
            }
            match it {
                BodyItem::Pos(l) => {
                    assert(item_terms(it)[0] == l);
                },
                BodyItem::Naf(gs) => {
                    assert(item_terms(it) == gs);
                },
            }
        }
    }
    seeded_renamed(e, pc, k.rs[ci], k.ns[ci]);
    assert(rules[g].clauses@[h] == ci);
    rule_grown(s, pats, rules, j, insts, ks, b, w, grown, g, h);
    grows_renamed(e, w, pc, &grown[ci], k.rs[ci], k.ns[ci]);
    grows_done(e, w, c, &grown[ci]);
}

// The gate's verdict on the knowledge clauses cs.
pub fn judge(t: &ESorts, x: EPairs, Ghost(cs): Ghost<Seq<DocClause>>) -> (r: Result<(), EFault>)
    requires
        t.ok(),
        pairs_ok(&x, cs),
    ensures
        r is Ok ==> clauses_gated(cs),
{
    let EPairs { code, grown, known } = x;
    let ghost k = known@;
    let ECode { s, groups, ix: _ } = code;
    let mut s = s;
    let ghost s0 = s;
    let ghost gs = groups@;
    let (pats, rules) = match crate::wf_weigh::plan_all(&s, groups, true) {
        Some(v) => v,
        None => {
            return Err(defect());
        },
    };
    if !no_built_ins(&rules) {
        return Err(defect());
    }
    let own = match patient_seeds(t, &mut s, &rules, Ghost(pats@)) {
        Ok(v) => v,
        Err(e) => {
            return Err(EFault::Stop(e));
        },
    };
    let ghost s1 = s;
    proof {
        rules_grow(&s0, s1.arena.nodes@, pats@, rules@);
    }
    let (j, insts) = match enumerate_from(&mut s, &pats, &rules, &own) {
        Ok(v) => v,
        Err(e) => {
            return Err(EFault::Stop(EStop::Bound(e)));
        },
    };
    let ghost s2 = s;
    let ghost nodes = s2.arena.nodes@;
    let ghost facts = j.facts@;
    proof {
        world_parts(&s2, pats@, rules@, &j, insts@);
    }
    let wits = match witnesses(&mut s, &pats, &rules, &j, &insts) {
        Ok(v) => v,
        Err(e) => {
            return Err(EFault::Stop(e));
        },
    };
    let nf = j.facts.len();
    let arcs = match rank_arcs(&j, &insts, &wits) {
        Some(v) => v,
        None => {
            return Err(defect());
        },
    };
    let st = match levels(nf + insts.len(), &arcs) {
        Some(EFound::Levels(v)) => state_of(nf, &v, 0),
        Some(EFound::Cycle(c)) => {
            return Err(
                match negative_reads(nf, &rules, &insts, &wits, &arcs, &c) {
                    Some(v) => EFault::Negative(v),
                    None => defect(),
                },
            );
        },
        None => None,
    };
    let st = match st {
        Some(st) => st,
        None => {
            return Err(defect());
        },
    };
    if !levels_hold(&j, &insts, &wits, &st) {
        return Err(defect());
    }
    let ghost b = s.arena.nodes@;
    proof {
        facts_wait(nodes, b, facts);
    }
    let (ids, arcs, sites) = match identity_arcs(&s, &j, &rules, &insts, &grown) {
        Some(v) => v,
        None => {
            return Err(defect());
        },
    };
    let os = match levels(ids.ids.len(), &arcs) {
        // An identity ranks above the patient too.
        Some(EFound::Levels(v)) => state_of(ids.ids.len(), &v, 1),
        Some(EFound::Cycle(c)) => {
            return Err(
                match identity_steps(&rules, &insts, &grown, &sites, &arcs, &c) {
                    Some(v) => EFault::Identity(v),
                    None => defect(),
                },
            );
        },
        None => None,
    };
    let os = match os {
        Some(os) => os,
        None => {
            return Err(defect());
        },
    };
    let (arcs, sites) = match number_arcs(&j, &rules, &insts, &grown) {
        Some(v) => v,
        None => {
            return Err(defect());
        },
    };
    let ks = match levels(nf + 1, &arcs) {
        Some(EFound::Levels(v)) => state_of(nf, &v, 0),
        Some(EFound::Cycle(c)) => {
            return Err(
                match number_reads(&rules, &insts, &sites, &arcs, &c) {
                    Some(v) => EFault::Number(v),
                    None => defect(),
                },
            );
        },
        None => None,
    };
    let ks = match ks {
        Some(ks) => ks,
        None => {
            return Err(defect());
        },
    };
    let ghost w = Grow {
        o: settled_of(b, ids.ids@, &os).r,
        k: settled_of(nodes, facts, &ks).r,
        cap: usize::MAX as nat,
    };
    if !grown_hold(&s, &j, &rules, &insts, &ks, &ids, &os, &grown, Ghost(w)) {
        return Err(defect());
    }
    proof {
        let e = held(terms_at(nodes, facts));
        let r = settled_of(nodes, facts, &st).r;
        prefix_trans(s0.arena.nodes@, s1.arena.nodes@, nodes);
        groups_grow(s0.arena.nodes@, nodes, gs, k.q, k.at);
        seeds_wait(&s1, nodes, pats@, rules@, own@);
        assert(judged(&s2, pats@, rules@, own@, &j, insts@, wits@, &st, &ks, b, w, grown@));
        assert forall|ci: int| 0 <= ci < cs.len() implies clause_passes(
            #[trigger] cs[ci],
            e,
            r,
            w,
        ) by {
            assert(paired(k, cs[ci], ci));
            assert(clause_shaped(cs[ci]));
            assert(grown_ok(cs[ci], &grown@[ci]));
            clause_done(
                &s2,
                pats@,
                rules@,
                own@,
                &j,
                insts@,
                wits@,
                &st,
                &ks,
                b,
                grown@,
                k,
                cs[ci],
                ci,
                w,
            );
        }
        assert(gate_holds(cs, e, r, w));
    }
    Ok(())
}

proof fn facts_wait(a: Seq<ENode>, b: Seq<ENode>, facts: Seq<usize>)
    requires
        a.is_prefix_of(b),
        facts_ok(a, facts),
    ensures
        facts_ok(b, facts),
{
    assert forall|f: int| 0 <= f < facts.len() implies (#[trigger] facts[f]) < b.len() && ground(
        term_of(b, facts[f]),
    ) by {
        assert(b[facts[f] as int] == a[facts[f] as int]);
    }
}

// The seeds of the rules at a later size of the store.
proof fn seeds_wait(s: &ETerms, b: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>, own: Seq<usize>)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        rules_ok(s.arena.nodes@, pats, rules),
        own_ok(s.arena.nodes@, own),
        rules_seeded(s.arena.nodes@, rules, own),
    ensures
        own_ok(b, own),
        rules_seeded(b, rules, own),
{
    let a = s.arena.nodes@;
    crate::wf_join::prefix_refl(own);
    own_wait(a, b, own);
    assert forall|g: int| 0 <= g < rules.len() implies rule_seeded(b, #[trigger] rules[g], own) by {
        assert(rule_ok(a, pats, rules[g]));
        assert(crate::wf_compile::group_ok(a, group_of(rules[g])));
        rule_wait(a, b, own, own, rules[g]);
    }
}

} // verus!
