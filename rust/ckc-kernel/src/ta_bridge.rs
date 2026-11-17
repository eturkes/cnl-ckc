// Contract ta core: the MC bridges (TA-MCBRIDGE, TA-QBRIDGE, TA-SELIDS) between the ground layer and
// ckc_spec::model.
use crate::ta_afp as afp;
use crate::ta_base::*;
use crate::ta_proof::*;
use ckc_spec::model;
use ckc_spec::ta::*;
use ckc_spec::term::Term;
use ckc_spec::v1text::{BodyItem, DocClause};
use vstd::prelude::*;

verus! {

// The selection's envelope lies inside the program's (fewer active clauses).
pub proof fn select_envelope(p: model::Program, s: ISet<nat>)
    ensures
        model_envelope(model::select(p, s)).subset_of(model_envelope(p)),
{
    let q = model::select(p, s);
    assert forall|x: ISet<Term>| model_env_closed(p, x) implies model_env_closed(q, x) by {
        assert forall|ci: int, th: Map<nat, Term>| #[trigger]
            model::instance_of(q, ci, th) && builtins_hold(q.clauses[ci], th) && body_atoms(
                q.clauses[ci],
                th,
            ).to_iset().subset_of(x) implies x.contains(model::apply(q.clauses[ci].head, th)) by {
            assert(model::instance_of(p, ci, th));
        }
    }
    assert forall|a: Term| model_envelope(q).contains(a) implies model_envelope(p).contains(a) by {
        assert forall|x: ISet<Term>| model_env_closed(p, x) implies #[trigger] x.contains(a) by {
            assert(model_env_closed(q, x));
        }
    }
}

// TA-SELIDS: MC's selection grounds as the ground selection, original ids, provenance + root
// identity kept.
pub proof fn ta_selids(
    p: model::Program,
    g: GProgram,
    origin: Seq<int>,
    vals: Seq<Map<nat, Term>>,
    chosen: Set<int>,
)
    requires
        wf(g),
        grounds(p, g, origin, vals),
    ensures
        grounds(
            model::select(p, chosen_ids(chosen)),
            select(g, origin, chosen),
            origin.filter_index(|i: int| chosen.contains(origin[i])),
            vals.filter_index(|i: int| chosen.contains(origin[i])),
        ),
        model::select(p, chosen_ids(chosen)).clauses == p.clauses,
        model::select(p, chosen_ids(chosen)).doc == p.doc,
        model::select(p, chosen_ids(chosen)).docids == p.docids,
        model::select(p, chosen_ids(chosen)).patient == p.patient,
        model::select(p, chosen_ids(chosen)).identity == p.identity,
{
    hide(instance_ok);
    let s = chosen_ids(chosen);
    let q = model::select(p, s);
    let pred = |i: int| chosen.contains(origin[i]);
    let n = g.rules.len();
    filter_index_kept(g.rules, pred);
    filter_index_kept(origin, pred);
    filter_index_kept(vals, pred);
    kept_props(pred, n);
    let ks = kept(pred, n);
    let g2 = select(g, origin, chosen);
    let o2 = origin.filter_index(pred);
    let v2 = vals.filter_index(pred);
    assert forall|k: int| 0 <= k < ks.len() implies #[trigger] g2.rules[k] == g.rules[ks[k]]
        && o2[k] == origin[ks[k]] && v2[k] == vals[ks[k]] by {}
    select_envelope(p, s);
    assert(g2.rules.len() == ks.len() && o2.len() == ks.len() && v2.len() == ks.len());
    assert(g2.atoms == g.atoms);
    assert forall|a: Term| model_envelope(q).contains(a) implies g2.atoms.to_iset().contains(a) by {
        assert(model_envelope(p).contains(a));
    }
    assert(model_envelope(q).subset_of(g2.atoms.to_iset()));
    assert forall|i: int| #![trigger o2[i]] 0 <= i < g2.rules.len() implies model::instance_of(
        q,
        o2[i],
        v2[i],
    ) && instance_ok(g2.rules[i], q.clauses[o2[i]], v2[i], g2.atoms) by {
        let j = ks[i];
        assert(g.rules[j] == g2.rules[i] && o2[i] == origin[j] && v2[i] == vals[j]);
        assert(model::instance_of(p, origin[j], vals[j]) && instance_ok(
            g.rules[j],
            p.clauses[origin[j]],
            vals[j],
            g.atoms,
        ));
        assert(pred(j));
        assert(s.contains(origin[j] as nat));
    }
    assert forall|ci: int, th: Map<nat, Term>| #[trigger]
        model::instance_of(q, ci, th) && builtins_hold(q.clauses[ci], th) && body_atoms(
            q.clauses[ci],
            th,
        ).to_iset().subset_of(model_envelope(q)) implies exists|k: int|
        0 <= k < g2.rules.len() && o2[k] == ci && #[trigger] v2[k] == th by {
        assert(model::instance_of(p, ci, th));
        assert(body_atoms(p.clauses[ci], th).to_iset().subset_of(model_envelope(p)));
        let i = choose|i: int|
            0 <= i < g.rules.len() && origin[i] == ci && #[trigger] vals[i] == th;
        assert(s.contains(ci as nat));
        assert(pred(i));
        let k = choose|k: int| 0 <= k < ks.len() && #[trigger] ks[k] == i;
        assert(o2[k] == ci && v2[k] == th);
    }
    assert(grounds(q, g2, o2, v2));
    assert(o2 == origin.filter_index(|i: int| chosen.contains(origin[i])));
    assert(v2 == vals.filter_index(|i: int| chosen.contains(origin[i])));
}

pub proof fn filter_all<A>(s: Seq<A>, pred: spec_fn(A) -> bool)
    requires
        forall|i: int| 0 <= i < s.len() ==> pred(#[trigger] s[i]),
    ensures
        s.filter(pred) == s,
    decreases s.len(),
{
    reveal(Seq::filter);
    if s.len() == 0 {
        assert(s.filter(pred) =~= s);
    } else {
        let t = s.drop_last();
        assert forall|i: int| 0 <= i < t.len() implies pred(#[trigger] t[i]) by {
            assert(t[i] == s[i]);
        }
        filter_all(t, pred);
        assert(pred(s[s.len() - 1]));
        assert(t.push(s.last()) =~= s);
    }
}

pub proof fn filter_none<A>(s: Seq<A>, pred: spec_fn(A) -> bool)
    requires
        forall|i: int| 0 <= i < s.len() ==> !pred(#[trigger] s[i]),
    ensures
        s.filter(pred).len() == 0,
    decreases s.len(),
{
    reveal(Seq::filter);
    if s.len() > 0 {
        let t = s.drop_last();
        assert forall|i: int| 0 <= i < t.len() implies !pred(#[trigger] t[i]) by {
            assert(t[i] == s[i]);
        }
        filter_none(t, pred);
        assert(!pred(s[s.len() - 1]));
    }
}

// A question clause = positive goals alone: its ground instance holds iff MC's body does.
pub proof fn question_goal_holds(q: model::Question, m: Set<Term>, th: Map<nat, Term>, r: Instance)
    requires
        instance_ok(r, model::question_clause(q), th, m),
    ensures
        goal_holds(r, m) <==> model::body_holds(
            m.to_iset(),
            m.to_iset(),
            model::question_clause(q),
            th,
        ),
{
    let qc = model::question_clause(q);
    let mi = m.to_iset();
    assert forall|i: int| 0 <= i < qc.body.len() implies (|it: BodyItem| it is Pos)(
        #[trigger] qc.body[i],
    ) by {}
    filter_all(qc.body, |it: BodyItem| it is Pos);
    assert forall|i: int| 0 <= i < qc.body.len() implies !(|it: BodyItem| naf_item(it))(
        #[trigger] qc.body[i],
    ) by {}
    filter_none(qc.body, |it: BodyItem| naf_item(it));
    let pl = pos_lits(qc, th);
    assert(pl.len() == qc.body.len());
    assert forall|k: int| 0 <= k < pl.len() implies #[trigger] pl[k] == model::apply(
        q.goals[k],
        th,
    ) by {}
    assert(r.naf.len() == 0);
    let keep = |a: Term| !model::builtin(a);
    filter_from(pl, keep);
    let atoms = pl.filter(keep);
    if goal_holds(r, m) {
        assert forall|j: int| 0 <= j < qc.body.len() implies #[trigger] model::item_holds(
            mi,
            mi,
            qc.body[j],
            th,
        ) by {
            let a = pl[j];
            if !model::builtin(a) {
                pl.lemma_filter_contains(keep, j);
                assert(atoms.contains(a));
                assert(atoms.to_set().contains(a));
                assert(r.positive.contains(a));
            }
        }
    }
    if model::body_holds(mi, mi, qc, th) {
        assert forall|k: int| 0 <= k < pl.len() && model::builtin(pl[k]) implies model::holds(
            ISet::empty(),
            #[trigger] pl[k],
        ) by {
            assert(model::item_holds(mi, mi, qc.body[k], th));
        }
        assert(builtins_hold(qc, th));
        assert forall|a: Term| r.positive.contains(a) implies m.contains(a) by {
            assert(atoms.to_set().contains(a));
            assert(atoms.contains(a));
            let w = choose|w: int| 0 <= w < atoms.len() && atoms[w] == a;
            assert(pl.contains(atoms[w]) && keep(atoms[w]));
            let k = choose|k: int| 0 <= k < pl.len() && pl[k] == a;
            assert(model::item_holds(mi, mi, qc.body[k], th));
        }
    }
}

// TA-QBRIDGE: a question's complete indexed grounding over m ⇒ MC's answer terms = the projections
// of the goal answers.
pub proof fn ta_qbridge(
    q: model::Question,
    m: Set<Term>,
    domain: Set<int>,
    vals: spec_fn(int) -> Map<nat, Term>,
    goals: spec_fn(int) -> Instance,
)
    requires
        grounds_question(q, m, domain, vals, goals),
    ensures
        model::answer_terms(m.to_iset(), q) == ISet::new(
            |t: Term|
                exists|id: int| #[trigger]
                    goal_answers(m, domain, goals).contains(id) && t == model::apply(
                        model::question_clause(q).head,
                        vals(id),
                    ),
        ),
{
    let qc = model::question_clause(q);
    let mi = m.to_iset();
    let rhs = ISet::new(
        |t: Term|
            exists|id: int| #[trigger]
                goal_answers(m, domain, goals).contains(id) && t == model::apply(qc.head, vals(id)),
    );
    assert forall|t: Term| model::answer_terms(mi, q).contains(t) <==> rhs.contains(t) by {
        if model::answer_terms(mi, q).contains(t) {
            let th = choose|th: Map<nat, Term>| #[trigger]
                model::valuation(qc, th) && model::body_holds(mi, mi, qc, th) && t == model::apply(
                    qc.head,
                    th,
                );
            let id = choose|id: int| #[trigger] domain.contains(id) && vals(id) == th;
            question_goal_holds(q, m, th, goals(id));
            assert(goal_answers(m, domain, goals).contains(id));
        }
        if rhs.contains(t) {
            let id = choose|id: int| #[trigger]
                goal_answers(m, domain, goals).contains(id) && t == model::apply(qc.head, vals(id));
            assert(domain.contains(id) && goal_holds(goals(id), m));
            question_goal_holds(q, m, vals(id), goals(id));
            assert(model::valuation(qc, vals(id)));
        }
    }
    assert(model::answer_terms(mi, q) =~= rhs);
}

// --- TA-MCBRIDGE ---
// The finite restriction of an ISet to a ground program's atoms.
pub open spec fn fin(x: ISet<Term>, a: Set<Term>) -> Set<Term> {
    a.filter(|t: Term| x.contains(t))
}

pub proof fn fin_iset(x: ISet<Term>, a: Set<Term>)
    requires
        x.subset_of(a.to_iset()),
    ensures
        fin(x, a).to_iset() == x,
{
    assert(fin(x, a).to_iset() =~= x);
}

// The positive items of c under θ hold over i iff its built-ins hold + its schema atoms lie in i.
pub proof fn pos_holds_iff(c: DocClause, th: Map<nat, Term>, i: ISet<Term>)
    ensures
        (forall|j: int|
            0 <= j < c.body.len() && c.body[j] is Pos ==> model::holds(
                i,
                #[trigger] model::apply(item_lit(c.body[j]), th),
            )) <==> (builtins_hold(c, th) && body_atoms(c, th).to_iset().subset_of(i)),
{
    let posf = |it: BodyItem| it is Pos;
    let fb = c.body.filter(posf);
    filter_from(c.body, posf);
    let pl = pos_lits(c, th);
    assert(pl.len() == fb.len());
    let keep = |a: Term| !model::builtin(a);
    filter_from(pl, keep);
    let atoms = pl.filter(keep);
    if forall|j: int|
        0 <= j < c.body.len() && c.body[j] is Pos ==> model::holds(
            i,
            #[trigger] model::apply(item_lit(c.body[j]), th),
        ) {
        assert forall|k: int| 0 <= k < pl.len() && model::builtin(pl[k]) implies model::holds(
            ISet::empty(),
            #[trigger] pl[k],
        ) by {
            assert(c.body.contains(fb[k]));
            let j = choose|j: int| 0 <= j < c.body.len() && c.body[j] == fb[k];
            assert(model::holds(i, model::apply(item_lit(c.body[j]), th)));
        }
        assert forall|a: Term| body_atoms(c, th).to_iset().contains(a) implies i.contains(a) by {
            assert(atoms.to_set().contains(a));
            assert(atoms.contains(a));
            let w = choose|w: int| 0 <= w < atoms.len() && atoms[w] == a;
            assert(pl.contains(atoms[w]) && keep(atoms[w]));
            let k = choose|k: int| 0 <= k < pl.len() && pl[k] == a;
            assert(c.body.contains(fb[k]));
            let j = choose|j: int| 0 <= j < c.body.len() && c.body[j] == fb[k];
            assert(model::holds(i, model::apply(item_lit(c.body[j]), th)));
        }
    }
    if builtins_hold(c, th) && body_atoms(c, th).to_iset().subset_of(i) {
        assert forall|j: int| 0 <= j < c.body.len() && c.body[j] is Pos implies model::holds(
            i,
            #[trigger] model::apply(item_lit(c.body[j]), th),
        ) by {
            c.body.lemma_filter_contains(posf, j);
            assert(fb.contains(c.body[j]));
            let k = choose|k: int| 0 <= k < fb.len() && fb[k] == c.body[j];
            let a = pl[k];
            assert(a == model::apply(item_lit(c.body[j]), th));
            if !model::builtin(a) {
                pl.lemma_filter_contains(keep, k);
                assert(atoms.contains(a));
                assert(atoms.to_set().contains(a));
            }
        }
    }
}

// One NAF item over m ⊆ a: MC's correlated-witness absence = no ground witness inside fin(m, a).
pub proof fn naf_item_iff(
    item: Seq<Set<Term>>,
    gs: Seq<Term>,
    th: Map<nat, Term>,
    a: Set<Term>,
    m: ISet<Term>,
)
    requires
        naf_item_ok(item, gs, th, a),
        m.subset_of(a.to_iset()),
    ensures
        model::naf_holds(m, gs, th) <==> (forall|k: int|
            0 <= k < item.len() ==> !(#[trigger] item[k]).subset_of(fin(m, a))),
{
    let ms = fin(m, a);
    let keep = |t: Term| !model::builtin(t);
    if model::naf_holds(m, gs, th) {
        assert forall|k: int| 0 <= k < item.len() implies !(#[trigger] item[k]).subset_of(ms) by {
            let w = item[k];
            assert(item.contains(w));
            let s = choose|s: Map<nat, Term>| #[trigger]
                naf_candidate(gs, th, s) && w == naf_atoms(gs, th, s);
            if w.subset_of(ms) {
                let inst = model::apply_all(model::apply_all(gs, th), s);
                assert forall|q: int| 0 <= q < inst.len() implies #[trigger] model::holds(
                    m,
                    inst[q],
                ) by {
                    if !model::builtin(inst[q]) {
                        inst.lemma_filter_contains(keep, q);
                        assert(inst.filter(keep).to_set().contains(inst[q]));
                        assert(ms.contains(inst[q]));
                    }
                }
                assert(model::conj_holds(m, inst));
            }
        }
    }
    if forall|k: int| 0 <= k < item.len() ==> !(#[trigger] item[k]).subset_of(ms) {
        if !model::naf_holds(m, gs, th) {
            let s = choose|s: Map<nat, Term>| #[trigger]
                model::conj_holds(m, model::apply_all(model::apply_all(gs, th), s));
            let inst = model::apply_all(model::apply_all(gs, th), s);
            assert forall|q: int|
                0 <= q < inst.len() && model::builtin(inst[q]) implies model::holds(
                ISet::empty(),
                #[trigger] inst[q],
            ) by {
                assert(model::holds(m, inst[q]));
            }
            assert(naf_candidate(gs, th, s));
            let w = naf_atoms(gs, th, s);
            filter_from(inst, keep);
            assert forall|t: Term| w.contains(t) implies m.contains(t) && a.contains(t) by {
                assert(inst.filter(keep).contains(t));
                let q = choose|q: int|
                    0 <= q < inst.filter(keep).len() && inst.filter(keep)[q] == t;
                assert(inst.contains(t) && keep(t));
                let z = choose|z: int| 0 <= z < inst.len() && inst[z] == t;
                assert(model::holds(m, inst[z]));
            }
            assert(w.subset_of(a));
            assert(item.contains(w));
            let k = choose|k: int| 0 <= k < item.len() && item[k] == w;
            assert(w.subset_of(ms));
        }
    }
}

// A grounded rule's body (m, i ⊆ a): MC's body over (m, i) holds iff the ground rule is retained over
// fin(m, a) + its positive atoms lie in fin(i, a).
pub proof fn body_iff(
    c: DocClause,
    th: Map<nat, Term>,
    r: Instance,
    a: Set<Term>,
    m: ISet<Term>,
    i: ISet<Term>,
)
    requires
        instance_ok(r, c, th, a),
        r.positive.subset_of(a),
        m.subset_of(a.to_iset()),
        i.subset_of(a.to_iset()),
    ensures
        model::body_holds(m, i, c, th) <==> (retained(r, fin(m, a)) && r.positive.subset_of(
            fin(i, a),
        )),
{
    let ms = fin(m, a);
    let is_ = fin(i, a);
    pos_holds_iff(c, th, i);
    let nff = |it: BodyItem| naf_item(it);
    let nf = c.body.filter(nff);
    filter_from(c.body, nff);
    assert forall|j: int| 0 <= j < r.naf.len() implies (model::naf_holds(
        m,
        #[trigger] naf_items(c)[j],
        th,
    ) <==> forall|k: int| 0 <= k < r.naf[j].len() ==> !(#[trigger] r.naf[j][k]).subset_of(ms)) by {
        naf_item_iff(r.naf[j], naf_items(c)[j], th, a, m);
    }
    if model::body_holds(m, i, c, th) {
        assert forall|j: int| 0 <= j < c.body.len() && c.body[j] is Pos implies model::holds(
            i,
            #[trigger] model::apply(item_lit(c.body[j]), th),
        ) by {
            assert(model::item_holds(m, i, c.body[j], th));
        }
        assert forall|x: Term| r.positive.contains(x) implies is_.contains(x) by {
            assert(i.contains(x));
        }
        assert forall|j: int, k: int| 0 <= j < r.naf.len() && 0 <= k < r.naf[j].len() implies !(
        #[trigger] r.naf[j][k]).subset_of(ms) by {
            assert(c.body.contains(nf[j]));
            let b = choose|b: int| 0 <= b < c.body.len() && c.body[b] == nf[j];
            assert(model::item_holds(m, i, c.body[b], th));
            assert(naf_items(c)[j] == item_goals(nf[j]));
            assert(model::naf_holds(m, naf_items(c)[j], th));
        }
    }
    if retained(r, ms) && r.positive.subset_of(is_) {
        assert(body_atoms(c, th).to_iset().subset_of(i)) by {
            assert forall|x: Term| body_atoms(c, th).to_iset().contains(x) implies i.contains(
                x,
            ) by {
                assert(is_.contains(x));
            }
        }
        assert forall|b: int| 0 <= b < c.body.len() implies #[trigger] model::item_holds(
            m,
            i,
            c.body[b],
            th,
        ) by {
            if c.body[b] is Naf {
                c.body.lemma_filter_contains(nff, b);
                let j = choose|j: int| 0 <= j < nf.len() && nf[j] == c.body[b];
                assert(naf_items(c)[j] == item_goals(c.body[b]));
                assert(forall|k: int|
                    0 <= k < r.naf[j].len() ==> !(#[trigger] r.naf[j][k]).subset_of(ms));
            } else {
                assert(model::holds(i, model::apply(item_lit(c.body[b]), th)));
            }
        }
    }
}

pub proof fn env_closed(p: model::Program)
    ensures
        model_env_closed(p, model_envelope(p)),
{
    let e = model_envelope(p);
    assert forall|ci: int, th: Map<nat, Term>| #[trigger]
        model::instance_of(p, ci, th) && builtins_hold(p.clauses[ci], th) && body_atoms(
            p.clauses[ci],
            th,
        ).to_iset().subset_of(e) implies e.contains(model::apply(p.clauses[ci].head, th)) by {
        assert forall|x: ISet<Term>| model_env_closed(p, x) implies #[trigger] x.contains(
            model::apply(p.clauses[ci].head, th),
        ) by {
            assert forall|t: Term|
                body_atoms(p.clauses[ci], th).to_iset().contains(t) implies x.contains(t) by {
                assert(e.contains(t));
            }
        }
    }
}

// The envelope is closed for every reduct ⇒ every reduct's least model lies inside it.
pub proof fn env_reduct_closed(p: model::Program, m: ISet<Term>)
    ensures
        model::closed(p, m, model_envelope(p)),
        model::lfp(p, m).subset_of(model_envelope(p)),
{
    let e = model_envelope(p);
    env_closed(p);
    assert forall|h: Term| model::immediate(p, m, e).contains(h) implies e.contains(h) by {
        let (ci, th) = choose|ci: int, th: Map<nat, Term>| #[trigger]
            model::instance_of(p, ci, th) && model::body_holds(m, e, p.clauses[ci], th) && h
                == model::apply(p.clauses[ci].head, th);
        pos_holds_iff(p.clauses[ci], th, e);
        assert forall|j: int|
            0 <= j < p.clauses[ci].body.len() && p.clauses[ci].body[j] is Pos implies model::holds(
            e,
            #[trigger] model::apply(item_lit(p.clauses[ci].body[j]), th),
        ) by {
            assert(model::item_holds(m, e, p.clauses[ci].body[j], th));
        }
    }
    assert(model::closed(p, m, e));
    assert forall|t: Term| model::lfp(p, m).contains(t) implies e.contains(t) by {}
}

// Ground side: the envelope's restriction is closed for every reduct of g.
pub proof fn ground_env_closed(
    p: model::Program,
    g: GProgram,
    origin: Seq<int>,
    vals: Seq<Map<nat, Term>>,
    ms: Set<Term>,
)
    requires
        wf(g),
        grounds(p, g, origin, vals),
    ensures
        closed(g, ms, fin(model_envelope(p), g.atoms)),
        lfp(g, ms).subset_of(fin(model_envelope(p), g.atoms)),
{
    let e = model_envelope(p);
    let es = fin(e, g.atoms);
    env_closed(p);
    assert forall|i: int|
        0 <= i < g.rules.len() && retained(g.rules[i], ms) && g.rules[i].positive.subset_of(
            es,
        ) implies es.contains(g.rules[i].head) by {
        let r = g.rules[i];
        let c = p.clauses[origin[i]];
        let th = vals[i];
        assert(model::instance_of(p, origin[i], vals[i]) && instance_ok(r, c, th, g.atoms));
        assert forall|x: Term| body_atoms(c, th).to_iset().contains(x) implies e.contains(x) by {
            assert(es.contains(x));
        }
        assert(e.contains(model::apply(c.head, th)));
    }
    assert(closed(g, ms, es));
    assert forall|t: Term| lfp(g, ms).contains(t) implies es.contains(t) by {}
}

pub proof fn ground_closed_meet(g: GProgram, ms: Set<Term>, x: Set<Term>, y: Set<Term>)
    requires
        closed(g, ms, x),
        closed(g, ms, y),
    ensures
        closed(g, ms, x.intersect(y)),
{
}

pub proof fn model_closed_meet(p: model::Program, m: ISet<Term>, x: ISet<Term>, y: ISet<Term>)
    requires
        model::closed(p, m, x),
        model::closed(p, m, y),
    ensures
        model::closed(p, m, x.intersect(y)),
{
    let xy = x.intersect(y);
    assert forall|h: Term| model::immediate(p, m, xy).contains(h) implies xy.contains(h) by {
        let (ci, th) = choose|ci: int, th: Map<nat, Term>| #[trigger]
            model::instance_of(p, ci, th) && model::body_holds(m, xy, p.clauses[ci], th) && h
                == model::apply(p.clauses[ci].head, th);
        let c = p.clauses[ci];
        assert forall|j: int| 0 <= j < c.body.len() implies #[trigger] model::item_holds(
            m,
            x,
            c.body[j],
            th,
        ) by {
            assert(model::item_holds(m, xy, c.body[j], th));
        }
        assert forall|j: int| 0 <= j < c.body.len() implies #[trigger] model::item_holds(
            m,
            y,
            c.body[j],
            th,
        ) by {
            assert(model::item_holds(m, xy, c.body[j], th));
        }
        assert(model::body_holds(m, x, c, th) && model::body_holds(m, y, c, th));
        assert(model::immediate(p, m, x).contains(h));
        assert(model::immediate(p, m, y).contains(h));
    }
}

// Inside the envelope, MC's closed sets = g's closed sets (restricted).
pub proof fn closed_iff(
    p: model::Program,
    g: GProgram,
    origin: Seq<int>,
    vals: Seq<Map<nat, Term>>,
    m: ISet<Term>,
    x: ISet<Term>,
)
    requires
        wf(g),
        grounds(p, g, origin, vals),
        m.subset_of(model_envelope(p)),
        x.subset_of(model_envelope(p)),
    ensures
        model::closed(p, m, x) <==> closed(g, fin(m, g.atoms), fin(x, g.atoms)),
{
    let a = g.atoms;
    let ms = fin(m, a);
    let xs = fin(x, a);
    assert(m.subset_of(a.to_iset()) && x.subset_of(a.to_iset()));
    if model::closed(p, m, x) {
        assert forall|i: int|
            0 <= i < g.rules.len() && retained(g.rules[i], ms) && g.rules[i].positive.subset_of(
                xs,
            ) implies xs.contains(g.rules[i].head) by {
            let r = g.rules[i];
            let c = p.clauses[origin[i]];
            let th = vals[i];
            assert(model::instance_of(p, origin[i], vals[i]) && instance_ok(r, c, th, a));
            body_iff(c, th, r, a, m, x);
            assert(model::immediate(p, m, x).contains(model::apply(c.head, th)));
        }
    }
    if closed(g, ms, xs) {
        assert forall|h: Term| model::immediate(p, m, x).contains(h) implies x.contains(h) by {
            let (ci, th) = choose|ci: int, th: Map<nat, Term>| #[trigger]
                model::instance_of(p, ci, th) && model::body_holds(m, x, p.clauses[ci], th) && h
                    == model::apply(p.clauses[ci].head, th);
            let c = p.clauses[ci];
            pos_holds_iff(c, th, x);
            assert forall|j: int| 0 <= j < c.body.len() && c.body[j] is Pos implies model::holds(
                x,
                #[trigger] model::apply(item_lit(c.body[j]), th),
            ) by {
                assert(model::item_holds(m, x, c.body[j], th));
            }
            assert(body_atoms(c, th).to_iset().subset_of(model_envelope(p)));
            let i = choose|i: int|
                0 <= i < g.rules.len() && origin[i] == ci && #[trigger] vals[i] == th;
            let r = g.rules[i];
            assert(model::instance_of(p, origin[i], vals[i]) && instance_ok(r, c, th, a));
            body_iff(c, th, r, a, m, x);
        }
    }
}

// Inside the envelope, MC's reduct least model = g's (restricted).
pub proof fn lfp_iff(
    p: model::Program,
    g: GProgram,
    origin: Seq<int>,
    vals: Seq<Map<nat, Term>>,
    m: ISet<Term>,
)
    requires
        wf(g),
        grounds(p, g, origin, vals),
        m.subset_of(model_envelope(p)),
    ensures
        model::lfp(p, m) == lfp(g, fin(m, g.atoms)).to_iset(),
{
    let e = model_envelope(p);
    let a = g.atoms;
    let es = fin(e, a);
    let ms = fin(m, a);
    env_reduct_closed(p, m);
    ground_env_closed(p, g, origin, vals, ms);
    assert forall|t: Term| model::lfp(p, m).contains(t) <==> lfp(g, ms).contains(t) by {
        if model::lfp(p, m).contains(t) {
            assert(e.contains(t));
            assert forall|x: Set<Term>| closed(g, ms, x) implies #[trigger] x.contains(t) by {
                ground_closed_meet(g, ms, x, es);
                let xp = x.intersect(es);
                let xi = xp.to_iset();
                assert(xi.subset_of(e));
                assert(fin(xi, a) =~= xp);
                closed_iff(p, g, origin, vals, m, xi);
                assert(xi.contains(t));
            }
        }
        if lfp(g, ms).contains(t) {
            assert forall|x: ISet<Term>| model::closed(p, m, x) implies #[trigger] x.contains(
                t,
            ) by {
                model_closed_meet(p, m, x, e);
                let xe = x.intersect(e);
                closed_iff(p, g, origin, vals, m, xe);
                assert(fin(xe, a).contains(t));
            }
        }
    }
    assert(model::lfp(p, m) =~= lfp(g, ms).to_iset());
}

// MC's reduct is antitone in its reference set.
pub proof fn model_antitone(p: model::Program, m1: ISet<Term>, m2: ISet<Term>)
    requires
        m1.subset_of(m2),
    ensures
        model::lfp(p, m2).subset_of(model::lfp(p, m1)),
{
    assert forall|x: ISet<Term>| model::closed(p, m1, x) implies model::closed(p, m2, x) by {
        assert forall|h: Term| model::immediate(p, m2, x).contains(h) implies x.contains(h) by {
            let (ci, th) = choose|ci: int, th: Map<nat, Term>| #[trigger]
                model::instance_of(p, ci, th) && model::body_holds(m2, x, p.clauses[ci], th) && h
                    == model::apply(p.clauses[ci].head, th);
            let c = p.clauses[ci];
            assert forall|j: int| 0 <= j < c.body.len() implies #[trigger] model::item_holds(
                m1,
                x,
                c.body[j],
                th,
            ) by {
                assert(model::item_holds(m2, x, c.body[j], th));
                match c.body[j] {
                    BodyItem::Naf(gs) => {
                        if !model::naf_holds(m1, gs, th) {
                            let s = choose|s: Map<nat, Term>| #[trigger]
                                model::conj_holds(
                                    m1,
                                    model::apply_all(model::apply_all(gs, th), s),
                                );
                            let w = model::apply_all(model::apply_all(gs, th), s);
                            assert forall|k: int| 0 <= k < w.len() implies #[trigger] model::holds(
                                m2,
                                w[k],
                            ) by {
                                assert(model::holds(m1, w[k]));
                            }
                            assert(model::conj_holds(m2, w));
                        }
                    },
                    _ => {},
                }
            }
            assert(model::immediate(p, m1, x).contains(h));
        }
    }
    assert forall|t: Term| model::lfp(p, m2).contains(t) implies model::lfp(p, m1).contains(t) by {
        assert forall|x: ISet<Term>| model::closed(p, m1, x) implies #[trigger] x.contains(t) by {
            assert(model::closed(p, m2, x));
        }
    }
}

// TA-MCBRIDGE: a grounding of p complete for its envelope ⇒ MC's alternating fixpoint over p = the
// ground program's (both least pre-fixpoints live inside the envelope).
pub proof fn ta_mcbridge(
    p: model::Program,
    g: GProgram,
    origin: Seq<int>,
    vals: Seq<Map<nat, Term>>,
)
    requires
        wf(g),
        grounds(p, g, origin, vals),
    ensures
        model::lower(p) == lower(g).to_iset(),
        model::upper(p) == upper(g).to_iset(),
{
    let e = model_envelope(p);
    let a = g.atoms;
    let es = fin(e, a);
    let lg = lower(g);
    ground_env_closed(p, g, origin, vals, lfp(g, es));
    afp::lower_least(g, es);
    let xg = lg.to_iset();
    assert(xg.subset_of(e));
    assert(fin(xg, a) =~= lg);
    lfp_iff(p, g, origin, vals, xg);
    let y = lfp(g, lg).to_iset();
    ground_env_closed(p, g, origin, vals, lg);
    assert(y.subset_of(e));
    assert(fin(y, a) =~= lfp(g, lg));
    lfp_iff(p, g, origin, vals, y);
    afp::lower_fixed(g);
    assert(model::lfp(p, model::lfp(p, xg)) == xg);
    assert forall|t: Term| model::lower(p).contains(t) <==> xg.contains(t) by {
        if model::lower(p).contains(t) {
            assert(model::lfp(p, model::lfp(p, xg)).subset_of(xg));
        }
        if xg.contains(t) {
            assert forall|z: ISet<Term>|
                model::lfp(p, model::lfp(p, z)).subset_of(z) implies #[trigger] z.contains(t) by {
                let zp = z.intersect(e);
                model_antitone(p, zp, z);
                model_antitone(p, model::lfp(p, z), model::lfp(p, zp));
                env_reduct_closed(p, model::lfp(p, zp));
                assert(model::lfp(p, model::lfp(p, zp)).subset_of(zp));
                let zs = fin(zp, a);
                lfp_iff(p, g, origin, vals, zp);
                env_reduct_closed(p, zp);
                let w = lfp(g, zs).to_iset();
                assert(w.subset_of(e));
                ground_env_closed(p, g, origin, vals, zs);
                assert(fin(w, a) =~= lfp(g, zs));
                lfp_iff(p, g, origin, vals, w);
                assert(zp.subset_of(a.to_iset()));
                assert(lfp(g, lfp(g, zs)).subset_of(zs));
                afp::lower_least(g, zs);
                assert(zs.contains(t));
            }
        }
    }
    assert(model::lower(p) =~= xg);
}

// H1 from the core: the G rows compose to MC's hypothesis two_valued(p) once the analysis
// instance supplies its interface (abs_closed, reads/produces soundness, induced edges, the
// checked rank) + the finite grounding (the amendment's I rows).
pub proof fn ta_h1<A>(
    p: model::Program,
    g: GProgram,
    origin: Seq<int>,
    vals: Seq<Map<nat, Term>>,
    abs: spec_fn(Term) -> A,
    f: ISet<A>,
    reads: spec_fn(int, bool, A) -> bool,
    produces: spec_fn(int, A) -> bool,
    graph: Graph,
    r: spec_fn(int) -> nat,
)
    requires
        wf(g),
        grounds(p, g, origin, vals),
        abs_closed(g, abs, f),
        reads_sound(g, least_envelope(g), origin, abs, reads),
        produces_sound(g, least_envelope(g), origin, abs, produces),
        induced(graph, f, reads, produces),
        forall|i: int| 0 <= i < g.rules.len() ==> graph.nodes.contains(#[trigger] origin[i]),
        graph_wf(graph),
        ranked(graph, r),
    ensures
        model::two_valued(p),
{
    ta_fix(g, abs, f);
    let le = least_envelope(g);
    assert forall|i: int|
        0 <= i < g.rules.len() && live(#[trigger] g.rules[i], le) implies graph.nodes.contains(
        origin[i],
    ) by {}
    ta_t1(g, le, origin, abs, f, reads, produces, graph);
    pruned_wf(g, le);
    ta_t2(pruned(g, le), graph, pruned_origin(g, le, origin), r);
    ta_t0(g, le);
    ta_mcbridge(p, g, origin, vals);
}

// H2 from the core: a forward-closed clause selection whose atom slice holds the question's reads
// keeps the selected program two-valued + the question's answers (the instance's interface + the
// slice + the question's groundings = the amendment's I rows).
pub proof fn ta_h2<A>(
    p: model::Program,
    g: GProgram,
    origin: Seq<int>,
    vals: Seq<Map<nat, Term>>,
    abs: spec_fn(Term) -> A,
    f: ISet<A>,
    reads: spec_fn(int, bool, A) -> bool,
    produces: spec_fn(int, A) -> bool,
    graph: Graph,
    r: spec_fn(int) -> nat,
    chosen: Set<int>,
    q: model::Question,
    domain: Set<int>,
    qvals: spec_fn(int) -> Map<nat, Term>,
    goals: spec_fn(int) -> Instance,
)
    requires
        wf(g),
        grounds(p, g, origin, vals),
        abs_closed(g, abs, f),
        reads_sound(g, least_envelope(g), origin, abs, reads),
        produces_sound(g, least_envelope(g), origin, abs, produces),
        induced(graph, f, reads, produces),
        forall|i: int| 0 <= i < g.rules.len() ==> graph.nodes.contains(#[trigger] origin[i]),
        graph_wf(graph),
        ranked(graph, r),
        forward_closed(graph, chosen),
        forall|id: int| #[trigger]
            domain.contains(id) ==> reads_inside(
                goals(id),
                atom_slice(
                    pruned(g, least_envelope(g)),
                    pruned_origin(g, least_envelope(g), origin),
                    chosen,
                ),
            ),
        grounds_question(q, lower(g), domain, qvals, goals),
        grounds_question(q, lower(select(g, origin, chosen)), domain, qvals, goals),
    ensures
        model::two_valued(model::select(p, chosen_ids(chosen))),
        model::answer_terms(model::lower(model::select(p, chosen_ids(chosen))), q)
            == model::answer_terms(model::lower(p), q),
{
    ta_fix(g, abs, f);
    let le = least_envelope(g);
    assert forall|i: int|
        0 <= i < g.rules.len() && live(#[trigger] g.rules[i], le) implies graph.nodes.contains(
        origin[i],
    ) by {}
    ta_t1(g, le, origin, abs, f, reads, produces, graph);
    let sg = select(g, origin, chosen);
    ta_t4(g, le, graph, origin, r, chosen, Set::empty(), domain, goals);
    ta_selids(p, g, origin, vals, chosen);
    let o2 = origin.filter_index(|i: int| chosen.contains(origin[i]));
    let v2 = vals.filter_index(|i: int| chosen.contains(origin[i]));
    select_wf_env(g, le, origin, chosen);
    ta_mcbridge(model::select(p, chosen_ids(chosen)), sg, o2, v2);
    ta_mcbridge(p, g, origin, vals);
    ta_qbridge(q, lower(g), domain, qvals, goals);
    ta_qbridge(q, lower(sg), domain, qvals, goals);
}

} // verus!
