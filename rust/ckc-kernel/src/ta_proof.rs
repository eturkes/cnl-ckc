// Contract ta core: the G-row theorems the contract.rs bindings call (generic over the analysis
// instance; the spike prototype/sb1/spike ported onto ckc_spec::ta).
use crate::ta_base::*;
use crate::{
    ta_afp as afp, ta_envelope as envelope, ta_flow as flow, ta_grounding as grounding,
    ta_origins as origins, ta_rank as rank, ta_selection as selection, ta_slice as slice,
    ta_stratified as stratified, ta_support as support,
};
use ckc_spec::ta::*;
use ckc_spec::term::Term;
use vstd::prelude::*;

verus! {

// --- the contract ta G rows (dev statements = the seed's contract.rs bindings) ---
pub proof fn ta_t1_growth<T>(
    rules: Seq<Rule>,
    types: spec_fn(int, nat) -> Set<T>,
    binder: spec_fn(int, nat) -> (int, int),
    may: spec_fn(int, int, int) -> bool,
    ty: spec_fn(Value) -> T,
    ctor: spec_fn(int, Seq<T>) -> T,
    fits: spec_fn(int, nat, T) -> bool,
    i: int,
    val: Seq<Value>,
    depth: nat,
    k: int,
    sym: int,
    deps: Seq<nat>,
    e: int,
)
    requires
        compositional(ty, ctor),
        bound(rules, binder),
        may_sound(rules, may),
        fits_sound(rules, fits, ty),
        closed_hint(rules, types, binder, may, ty, ctor, fits),
        0 <= i < rules.len(),
        body_derived(rules, i, val, depth),
        0 <= k < rules[i].head.args.len(),
        rules[i].head.args[k] == FTerm::Construct(sym, deps),
        0 <= e < deps.len(),
    ensures
        growth_edge(
            rules,
            types,
            ctor,
            ty(value(rules[i].head.args[k], val)),
            ty(val[deps[e] as int]),
        ),
{
    flow::growth_covered(rules, types, binder, may, ty, ctor, fits, i, val, depth, k, sym, deps, e);
}

pub proof fn ta_t3(s: Signature, clauses: Seq<GClause>, eval: spec_fn(int, Seq<Value>) -> Value)
    requires
        signature_wf(s),
        forall|i: int| 0 <= i < clauses.len() ==> clause_wf(s, #[trigger] clauses[i]),
    ensures
        all_legal_instances(s, clauses, eval).finite(),
        all_legal_instances(s, clauses, eval) == ground_instances(s, clauses, eval).to_iset(),
        forall|i: int, v: Seq<Value>, j: int|
            0 <= i < clauses.len() && valuation_ok(s, clauses[i], eval, v) && 0 <= j
                < clauses[i].terms.len() ==> global_values(s, eval).contains(
                #[trigger] instantiate(clauses[i], v, eval)[j],
            ),
{
    grounding::finite_grounding(s, clauses, eval);
}

pub proof fn ta_valuations(s: Signature, eval: spec_fn(int, Seq<Value>) -> Value, ty: int)
    ensures
        type_values(s, eval, ty).subset_of(global_values(s, eval)),
{
    grounding::type_bounded(s, eval, ty);
}

// D5: a rank (weak positive, strict negative) leaves no cycle through a negative edge.
pub proof fn ranked_acyclic(g: Graph, r: spec_fn(int) -> nat)
    requires
        graph_wf(g),
        ranked(g, r),
    ensures
        no_negative_cycle(g),
{
    assert forall|u: int, v: int| g.negative.contains((u, v)) implies !reach(g, v).contains(u) by {
        let s = g.nodes.filter(|w: int| r(w) <= r(v));
        assert(edge(g, u, v));
        assert(s.contains(v));
        assert forall|a: int, b: int| edge(g, a, b) && s.contains(a) implies s.contains(b) by {
            if g.positive.contains((a, b)) {
                assert(r(a) >= r(b));
            } else {
                assert(r(a) > r(b));
            }
        }
        assert(forward_closed(g, s));
        if reach(g, v).contains(u) {
            assert(s.contains(u));
            assert(r(u) > r(v));
        }
    }
}

pub proof fn ta_t2(q: GProgram, g: Graph, origin: Seq<int>, r: spec_fn(int) -> nat)
    requires
        wf(q),
        graph_wf(g),
        clause_coverage(q, g, origin),
        ranked(g, r),
    ensures
        lower(q) == upper(q),
        stable(q, lower(q)),
        forall|m: Set<Term>| #[trigger] stable(q, m) ==> m == lower(q),
{
    ranked_acyclic(g, r);
    afp::covered_wfm(q, g, origin);
}

// --- index filtering = the kept indices, mapped ---
pub open spec fn kept(pred: spec_fn(int) -> bool, n: nat) -> Seq<int>
    decreases n,
{
    if n == 0 {
        Seq::empty()
    } else if pred(n - 1) {
        kept(pred, (n - 1) as nat).push(n - 1)
    } else {
        kept(pred, (n - 1) as nat)
    }
}

pub proof fn kept_props(pred: spec_fn(int) -> bool, n: nat)
    ensures
        forall|k: int|
            0 <= k < kept(pred, n).len() ==> 0 <= #[trigger] kept(pred, n)[k] < n && pred(
                kept(pred, n)[k],
            ),
        forall|i: int|
            #![trigger pred(i)]
            0 <= i < n && pred(i) ==> exists|k: int|
                0 <= k < kept(pred, n).len() && #[trigger] kept(pred, n)[k] == i,
    decreases n,
{
    if n > 0 {
        kept_props(pred, (n - 1) as nat);
        let rest = kept(pred, (n - 1) as nat);
        if pred(n - 1) {
            let me = rest.push(n - 1);
            assert(kept(pred, n) == me);
            assert forall|i: int| 0 <= i < n && #[trigger] pred(i) implies exists|k: int|
                0 <= k < me.len() && #[trigger] me[k] == i by {
                if i == n - 1 {
                    assert(me[rest.len() as int] == i);
                } else {
                    let k = choose|k: int| 0 <= k < rest.len() && #[trigger] rest[k] == i;
                    assert(me[k] == i);
                }
            }
        } else {
            assert(kept(pred, n) == rest);
        }
    }
}

pub proof fn filter_index_kept<A>(s: Seq<A>, pred: spec_fn(int) -> bool)
    ensures
        s.filter_index(pred) == kept(pred, s.len()).map_values(|i: int| s[i]),
    decreases s.len(),
{
    reveal(Seq::filter_index);
    if s.len() == 0 {
        assert(s.filter_index(pred) =~= Seq::<A>::empty());
        assert(kept(pred, s.len()).map_values(|i: int| s[i]) =~= Seq::<A>::empty());
    } else {
        let t = s.drop_last();
        filter_index_kept(t, pred);
        kept_props(pred, t.len());
        let kt = kept(pred, t.len());
        assert(kt.map_values(|i: int| t[i]) =~= kt.map_values(|i: int| s[i]));
        if pred(s.len() - 1) {
            assert(kept(pred, s.len()) == kt.push(s.len() - 1));
            assert(kept(pred, s.len()).map_values(|i: int| s[i]) =~= kt.map_values(
                |i: int| s[i],
            ).push(s.last()));
        } else {
            assert(kept(pred, s.len()) == kt);
        }
    }
}

// --- programs whose built-in-true rules coincide as sets agree on every reduct ---
pub open spec fn same_effective(p: GProgram, q: GProgram) -> bool {
    &&& p.atoms == q.atoms
    &&& forall|r: Instance| r.builtins ==> (p.rules.contains(r) <==> q.rules.contains(r))
}

proof fn closed_transfer(p: GProgram, q: GProgram, m: Set<Term>, x: Set<Term>)
    requires
        forall|r: Instance| r.builtins ==> (p.rules.contains(r) ==> q.rules.contains(r)),
        closed(q, m, x),
    ensures
        closed(p, m, x),
{
    assert forall|i: int|
        0 <= i < p.rules.len() && retained(p.rules[i], m) && p.rules[i].positive.subset_of(
            x,
        ) implies x.contains(p.rules[i].head) by {
        let r = p.rules[i];
        assert(p.rules.contains(r));
        let j = choose|j: int| 0 <= j < q.rules.len() && q.rules[j] == r;
        assert(retained(q.rules[j], m) && q.rules[j].positive.subset_of(x));
    }
}

pub proof fn same_effective_lfp(p: GProgram, q: GProgram, m: Set<Term>)
    requires
        same_effective(p, q),
    ensures
        lfp(p, m) == lfp(q, m),
{
    assert forall|x: Set<Term>| closed(p, m, x) <==> closed(q, m, x) by {
        if closed(q, m, x) {
            closed_transfer(p, q, m, x);
        }
        if closed(p, m, x) {
            closed_transfer(q, p, m, x);
        }
    }
    assert(lfp(p, m) =~= lfp(q, m));
}

pub proof fn same_effective_wfm(p: GProgram, q: GProgram)
    requires
        same_effective(p, q),
    ensures
        lower(p) == lower(q),
        upper(p) == upper(q),
        forall|m: Set<Term>| #[trigger] stable(p, m) == stable(q, m),
{
    assert forall|x: Set<Term>| #[trigger] lfp(p, x) == lfp(q, x) by {
        same_effective_lfp(p, q, x);
    }
    assert(lower(p) =~= lower(q));
}

// A filtered element comes from the source + satisfies the predicate.
pub proof fn filter_from<A>(s: Seq<A>, pred: spec_fn(A) -> bool)
    ensures
        forall|i: int|
            0 <= i < s.filter(pred).len() ==> s.contains(#[trigger] s.filter(pred)[i]) && pred(
                s.filter(pred)[i],
            ),
    decreases s.len(),
{
    reveal(Seq::filter);
    if s.len() > 0 {
        let t = s.drop_last();
        filter_from(t, pred);
        let out = s.filter(pred);
        let rest = t.filter(pred);
        if pred(s.last()) {
            assert(out == rest.push(s.last()));
        } else {
            assert(out == rest);
        }
        assert forall|i: int| 0 <= i < out.len() implies s.contains(#[trigger] out[i]) && pred(
            out[i],
        ) by {
            if pred(s.last()) && i == out.len() - 1 {
                assert(out[i] == s[s.len() - 1]);
            } else {
                assert(out[i] == rest[i]);
                assert(t.contains(rest[i]));
                let j = choose|j: int| 0 <= j < t.len() && t[j] == rest[i];
                assert(s[j] == out[i]);
            }
        }
    }
}

// P_L, masked (the spike's `prune`) = P_L, filtered (`pruned`): the same built-in-true rules.
pub proof fn prune_pruned(p: GProgram, l: Set<Term>)
    ensures
        same_effective(envelope::prune(p, l), pruned(p, l)),
{
    let n = p.rules.len();
    let pred = |i: int| live(p.rules[i], l);
    filter_index_kept(p.rules, pred);
    kept_props(pred, n);
    let ks = kept(pred, n);
    let q = pruned(p, l);
    let mp = envelope::prune(p, l);
    assert(q.rules.len() == ks.len());
    assert forall|k: int| 0 <= k < ks.len() implies #[trigger] q.rules[k] == cut(
        p.rules[ks[k]],
        l,
    ) by {}
    assert forall|i: int| 0 <= i < n && live(p.rules[i], l) implies #[trigger] envelope::prune_rule(
        p.rules[i],
        l,
    ) == cut(p.rules[i], l) by {
        assert(p.rules[i].naf.map_values(|item: Seq<Set<Term>>| item.filter(envelope::inside(l)))
            =~= p.rules[i].naf.map_values(
            |item: Seq<Set<Term>>| item.filter(|w: Set<Term>| w.subset_of(l)),
        ));
    }
    assert forall|r: Instance| r.builtins implies (mp.rules.contains(r) <==> q.rules.contains(
        r,
    )) by {
        if mp.rules.contains(r) {
            let i = choose|i: int| 0 <= i < n && mp.rules[i] == r;
            assert(mp.rules[i] == envelope::prune_rule(p.rules[i], l));
            assert(live(p.rules[i], l));
            assert(pred(i));
            let k = choose|k: int| 0 <= k < ks.len() && #[trigger] ks[k] == i;
            assert(q.rules[k] == r);
        }
        if q.rules.contains(r) {
            let k = choose|k: int| 0 <= k < q.rules.len() && q.rules[k] == r;
            let i = ks[k];
            assert(live(p.rules[i], l));
            assert(mp.rules[i] == r);
        }
    }
}

pub proof fn ta_t0(p: GProgram, l: Set<Term>)
    requires
        wf(p),
        envelope(p, l),
    ensures
        lower(p) == lower(pruned(p, l)),
        upper(p) == upper(pruned(p, l)),
        forall|m: Set<Term>| #[trigger] stable(p, m) == stable(pruned(p, l), m),
{
    envelope::pruned_wfm(p, l);
    prune_pruned(p, l);
    same_effective_wfm(envelope::prune(p, l), pruned(p, l));
}

pub proof fn pruned_wf(p: GProgram, l: Set<Term>)
    requires
        wf(p),
    ensures
        wf(pruned(p, l)),
{
    let n = p.rules.len();
    let pred = |i: int| live(p.rules[i], l);
    filter_index_kept(p.rules, pred);
    kept_props(pred, n);
    let ks = kept(pred, n);
    let q = pruned(p, l);
    assert forall|k: int| 0 <= k < q.rules.len() implies {
        let r = #[trigger] q.rules[k];
        &&& q.atoms.contains(r.head)
        &&& r.positive.subset_of(q.atoms)
        &&& forall|j: int, w: int|
            0 <= j < r.naf.len() && 0 <= w < r.naf[j].len() ==> r.naf[j][w].subset_of(q.atoms)
    } by {
        let i = ks[k];
        let src = p.rules[i];
        assert(q.rules[k] == cut(src, l));
        assert forall|j: int, w: int|
            0 <= j < q.rules[k].naf.len() && 0 <= w
                < q.rules[k].naf[j].len() implies q.rules[k].naf[j][w].subset_of(q.atoms) by {
            let item = src.naf[j];
            filter_from(item, |x: Set<Term>| x.subset_of(l));
            assert(q.rules[k].naf[j] == item.filter(|x: Set<Term>| x.subset_of(l)));
            assert(item.contains(q.rules[k].naf[j][w]));
            let v = choose|v: int| 0 <= v < item.len() && item[v] == q.rules[k].naf[j][w];
            assert(src.naf[j][v].subset_of(p.atoms));
        }
    }
}

// Fixpoint soundness (D2): F closed under the abstract transfer ⇒ F encloses the least envelope.
pub proof fn ta_fix<A>(p: GProgram, abs: spec_fn(Term) -> A, f: ISet<A>)
    requires
        wf(p),
        abs_closed(p, abs, f),
    ensures
        envelope(p, least_envelope(p)),
        encloses(least_envelope(p), abs, f),
{
    let le = least_envelope(p);
    assert forall|i: int|
        0 <= i < p.rules.len() && p.rules[i].builtins && p.rules[i].positive.subset_of(
            le,
        ) implies le.contains(p.rules[i].head) by {
        assert(p.atoms.contains(p.rules[i].head));
        assert forall|x: Set<Term>| envelope(p, x) implies x.contains(p.rules[i].head) by {
            assert(p.rules[i].positive.subset_of(x));
        }
    }
    let gam = p.atoms.filter(|a: Term| f.contains(abs(a)));
    assert forall|i: int|
        0 <= i < p.rules.len() && p.rules[i].builtins && p.rules[i].positive.subset_of(
            gam,
        ) implies gam.contains(p.rules[i].head) by {
        assert(forall|b: Term| p.rules[i].positive.contains(b) ==> f.contains(abs(b)));
    }
    assert(envelope(p, gam));
    assert forall|a: Term| le.contains(a) implies f.contains(abs(a)) by {
        assert(gam.contains(a));
    }
}

// P_L's rules + origins at the kept live indices.
pub proof fn pruned_align(p: GProgram, l: Set<Term>, origin: Seq<int>)
    requires
        origin.len() == p.rules.len(),
    ensures
        ({
            let ks = kept(|i: int| live(p.rules[i], l), p.rules.len());
            &&& pruned(p, l).rules.len() == ks.len()
            &&& pruned_origin(p, l, origin).len() == ks.len()
            &&& forall|k: int|
                0 <= k < ks.len() ==> 0 <= #[trigger] ks[k] < p.rules.len() && live(
                    p.rules[ks[k]],
                    l,
                ) && pruned(p, l).rules[k] == cut(p.rules[ks[k]], l) && pruned_origin(
                    p,
                    l,
                    origin,
                )[k] == origin[ks[k]]
            &&& forall|i: int|
                0 <= i < p.rules.len() && live(#[trigger] p.rules[i], l) ==> exists|k: int|
                    0 <= k < ks.len() && ks[k] == i
        }),
{
    let pred = |i: int| live(p.rules[i], l);
    filter_index_kept(p.rules, pred);
    filter_index_kept(origin, pred);
    kept_props(pred, p.rules.len());
    let ks = kept(pred, p.rules.len());
    assert forall|i: int| 0 <= i < p.rules.len() && live(#[trigger] p.rules[i], l) implies exists|
        k: int,
    |
        0 <= k < ks.len() && ks[k] == i by {
        assert(pred(i));
    }
}

// TA-T1 (D2's interface): F encloses the envelope, reads + produces sound, the edges = those F
// induces ⇒ every signed dependency of P_L maps to an edge.
pub proof fn ta_t1<A>(
    p: GProgram,
    l: Set<Term>,
    origin: Seq<int>,
    abs: spec_fn(Term) -> A,
    f: ISet<A>,
    reads: spec_fn(int, bool, A) -> bool,
    produces: spec_fn(int, A) -> bool,
    g: Graph,
)
    requires
        wf(p),
        envelope(p, l),
        origin.len() == p.rules.len(),
        encloses(l, abs, f),
        reads_sound(p, l, origin, abs, reads),
        produces_sound(p, l, origin, abs, produces),
        induced(g, f, reads, produces),
        forall|i: int|
            0 <= i < p.rules.len() && live(#[trigger] p.rules[i], l) ==> g.nodes.contains(
                origin[i],
            ),
    ensures
        clause_coverage(pruned(p, l), g, pruned_origin(p, l, origin)),
{
    pruned_align(p, l, origin);
    let ks = kept(|i: int| live(p.rules[i], l), p.rules.len());
    let q = pruned(p, l);
    let oq = pruned_origin(p, l, origin);
    assert forall|a: int| 0 <= a < q.rules.len() implies g.nodes.contains(oq[a]) by {
        assert(live(p.rules[ks[a]], l));
    }
    assert forall|a: int, b: int|
        0 <= a < q.rules.len() && 0 <= b < q.rules.len() && q.rules[a].positive.contains(
            q.rules[b].head,
        ) implies g.positive.contains((oq[a], oq[b])) by {
        let i = ks[a];
        let j = ks[b];
        let x = p.rules[j].head;
        assert(q.rules[a] == cut(p.rules[i], l) && q.rules[b] == cut(p.rules[j], l));
        assert(p.rules[i].positive.contains(x));
        assert(live(p.rules[i], l) && live(p.rules[j], l));
        assert(l.contains(x));
        assert(f.contains(abs(x)));
        assert(reads(origin[i], true, abs(x)));
        assert(produces(origin[j], abs(x)));
    }
    assert forall|a: int, b: int, nn: int, w: int|
        0 <= a < q.rules.len() && 0 <= b < q.rules.len() && 0 <= nn < q.rules[a].naf.len() && 0 <= w
            < q.rules[a].naf[nn].len() && q.rules[a].naf[nn][w].contains(
            q.rules[b].head,
        ) implies g.negative.contains((oq[a], oq[b])) by {
        let i = ks[a];
        let j = ks[b];
        let x = p.rules[j].head;
        assert(q.rules[a] == cut(p.rules[i], l) && q.rules[b] == cut(p.rules[j], l));
        let item = p.rules[i].naf[nn];
        filter_from(item, |v: Set<Term>| v.subset_of(l));
        let wit = q.rules[a].naf[nn][w];
        assert(q.rules[a].naf[nn] == item.filter(|v: Set<Term>| v.subset_of(l)));
        assert(item.contains(wit) && wit.subset_of(l));
        let v = choose|v: int| 0 <= v < item.len() && item[v] == wit;
        assert(p.rules[i].naf[nn][v].contains(x));
        assert(live(p.rules[i], l) && live(p.rules[j], l));
        assert(l.contains(x));
        assert(f.contains(abs(x)));
        assert(reads(origin[i], false, abs(x)));
        assert(produces(origin[j], abs(x)));
    }
}

// The patient extension = TA-T1 on `extend(k, e)` once F stays closed over it (k = the knowledge
// grounding over the extended universe; origin need not be injective).
pub proof fn ta_patient<A>(
    k: GProgram,
    e: Seq<Term>,
    origin: Seq<int>,
    abs: spec_fn(Term) -> A,
    f: ISet<A>,
    reads: spec_fn(int, bool, A) -> bool,
    produces: spec_fn(int, A) -> bool,
    g: Graph,
)
    requires
        wf(k),
        abs_closed(k, abs, f),
        forall|j: int| 0 <= j < e.len() ==> f.contains(abs(#[trigger] e[j])),
        origin.len() == k.rules.len() + e.len(),
        reads_sound(extend(k, e), least_envelope(extend(k, e)), origin, abs, reads),
        produces_sound(extend(k, e), least_envelope(extend(k, e)), origin, abs, produces),
        induced(g, f, reads, produces),
        forall|i: int| 0 <= i < origin.len() ==> g.nodes.contains(#[trigger] origin[i]),
    ensures
        wf(extend(k, e)),
        encloses(least_envelope(extend(k, e)), abs, f),
        clause_coverage(
            pruned(extend(k, e), least_envelope(extend(k, e))),
            g,
            pruned_origin(extend(k, e), least_envelope(extend(k, e)), origin),
        ),
{
    let x = extend(k, e);
    let facts = e.map_values(
        |h: Term| Instance { head: h, positive: Set::empty(), naf: Seq::empty(), builtins: true },
    );
    assert(x.rules == k.rules + facts);
    assert forall|i: int| 0 <= i < x.rules.len() implies {
        let r = #[trigger] x.rules[i];
        &&& x.atoms.contains(r.head)
        &&& r.positive.subset_of(x.atoms)
        &&& forall|j: int, w: int|
            0 <= j < r.naf.len() && 0 <= w < r.naf[j].len() ==> r.naf[j][w].subset_of(x.atoms)
    } by {
        if i < k.rules.len() {
            assert(x.rules[i] == k.rules[i]);
        } else {
            let j = i - k.rules.len();
            assert(x.rules[i] == facts[j]);
            assert(e.contains(e[j]));
            assert(e.to_set().contains(e[j]));
        }
    }
    assert(wf(x));
    assert forall|i: int|
        0 <= i < x.rules.len() && x.rules[i].builtins && (forall|b: Term| #[trigger]
            x.rules[i].positive.contains(b) ==> f.contains(abs(b))) implies f.contains(
        abs(x.rules[i].head),
    ) by {
        if i < k.rules.len() {
            assert(x.rules[i] == k.rules[i]);
        } else {
            let j = i - k.rules.len();
            assert(x.rules[i] == facts[j]);
        }
    }
    assert(abs_closed(x, abs, f));
    ta_fix(x, abs, f);
    let le = least_envelope(x);
    assert forall|i: int|
        0 <= i < x.rules.len() && live(#[trigger] x.rules[i], le) implies g.nodes.contains(
        origin[i],
    ) by {}
    ta_t1(x, le, origin, abs, f, reads, produces, g);
}

// The selection's rules = the chosen rules, at the kept chosen indices.
pub proof fn select_members(p: GProgram, origin: Seq<int>, chosen: Set<int>)
    requires
        origin.len() == p.rules.len(),
    ensures
        ({
            let ks = kept(|i: int| chosen.contains(origin[i]), p.rules.len());
            &&& select(p, origin, chosen).rules.len() == ks.len()
            &&& forall|j: int|
                0 <= j < ks.len() ==> 0 <= #[trigger] ks[j] < p.rules.len() && chosen.contains(
                    origin[ks[j]],
                ) && select(p, origin, chosen).rules[j] == p.rules[ks[j]]
        }),
        forall|i: int|
            0 <= i < p.rules.len() && chosen.contains(origin[i]) ==> select(
                p,
                origin,
                chosen,
            ).rules.contains(#[trigger] p.rules[i]),
{
    let pred = |i: int| chosen.contains(origin[i]);
    filter_index_kept(p.rules, pred);
    kept_props(pred, p.rules.len());
    let ks = kept(pred, p.rules.len());
    let s = select(p, origin, chosen);
    assert forall|i: int|
        0 <= i < p.rules.len() && chosen.contains(origin[i]) implies s.rules.contains(
        #[trigger] p.rules[i],
    ) by {
        assert(pred(i));
        let k = choose|k: int| 0 <= k < ks.len() && #[trigger] ks[k] == i;
        assert(s.rules[k] == p.rules[i]);
    }
}

// P_L's rules = the cut live rules (membership both ways).
pub proof fn pruned_members(p: GProgram, l: Set<Term>)
    ensures
        forall|a: int|
            0 <= a < pruned(p, l).rules.len() ==> exists|j: int|
                0 <= j < p.rules.len() && live(p.rules[j], l) && #[trigger] pruned(p, l).rules[a]
                    == cut(p.rules[j], l),
        forall|j: int|
            0 <= j < p.rules.len() && live(#[trigger] p.rules[j], l) ==> pruned(
                p,
                l,
            ).rules.contains(cut(p.rules[j], l)),
{
    let pred = |i: int| live(p.rules[i], l);
    filter_index_kept(p.rules, pred);
    kept_props(pred, p.rules.len());
    let ks = kept(pred, p.rules.len());
    let q = pruned(p, l);
    assert forall|a: int| 0 <= a < q.rules.len() implies exists|j: int|
        0 <= j < p.rules.len() && live(p.rules[j], l) && #[trigger] q.rules[a] == cut(
            p.rules[j],
            l,
        ) by {
        assert(q.rules[a] == cut(p.rules[ks[a]], l));
        assert(pred(ks[a]));
    }
    assert forall|j: int|
        0 <= j < p.rules.len() && live(#[trigger] p.rules[j], l) implies q.rules.contains(
        cut(p.rules[j], l),
    ) by {
        assert(pred(j));
        let k = choose|k: int| 0 <= k < ks.len() && #[trigger] ks[k] == j;
        assert(q.rules[k] == cut(p.rules[j], l));
    }
}

pub proof fn select_wf_env(p: GProgram, l: Set<Term>, origin: Seq<int>, chosen: Set<int>)
    requires
        wf(p),
        envelope(p, l),
        origin.len() == p.rules.len(),
    ensures
        wf(select(p, origin, chosen)),
        envelope(select(p, origin, chosen), l),
{
    select_members(p, origin, chosen);
    let s = select(p, origin, chosen);
    assert forall|j: int| 0 <= j < s.rules.len() implies {
        let r = #[trigger] s.rules[j];
        &&& s.atoms.contains(r.head)
        &&& r.positive.subset_of(s.atoms)
        &&& forall|a: int, w: int|
            0 <= a < r.naf.len() && 0 <= w < r.naf[a].len() ==> r.naf[a][w].subset_of(s.atoms)
    } by {
        let i = kept(|i: int| chosen.contains(origin[i]), p.rules.len())[j];
        assert(s.rules[j] == p.rules[i]);
    }
    assert forall|j: int|
        0 <= j < s.rules.len() && s.rules[j].builtins && s.rules[j].positive.subset_of(
            l,
        ) implies l.contains(s.rules[j].head) by {
        let i = kept(|i: int| chosen.contains(origin[i]), p.rules.len())[j];
        assert(s.rules[j] == p.rules[i]);
    }
}

// Selecting then pruning = pruning then selecting (as built-in-true rule sets).
pub proof fn select_pruned_commute(p: GProgram, l: Set<Term>, origin: Seq<int>, chosen: Set<int>)
    requires
        origin.len() == p.rules.len(),
    ensures
        same_effective(
            pruned(select(p, origin, chosen), l),
            select(pruned(p, l), pruned_origin(p, l, origin), chosen),
        ),
{
    let sp = select(p, origin, chosen);
    let q = pruned(p, l);
    let oq = pruned_origin(p, l, origin);
    let lhs = pruned(sp, l);
    let rhs = select(q, oq, chosen);
    select_members(p, origin, chosen);
    pruned_align(p, l, origin);
    let ks = kept(|i: int| live(p.rules[i], l), p.rules.len());
    pruned_members(sp, l);
    select_members(q, oq, chosen);
    assert forall|r: Instance| r.builtins implies (lhs.rules.contains(r) <==> rhs.rules.contains(
        r,
    )) by {
        if lhs.rules.contains(r) {
            let a = choose|a: int| 0 <= a < lhs.rules.len() && lhs.rules[a] == r;
            let j = choose|j: int|
                0 <= j < sp.rules.len() && live(sp.rules[j], l) && #[trigger] lhs.rules[a] == cut(
                    sp.rules[j],
                    l,
                );
            let i = kept(|i: int| chosen.contains(origin[i]), p.rules.len())[j];
            assert(sp.rules[j] == p.rules[i] && chosen.contains(origin[i]));
            assert(live(p.rules[i], l));
            let k = choose|k: int| 0 <= k < ks.len() && ks[k] == i;
            assert(q.rules[k] == cut(p.rules[i], l) && oq[k] == origin[i]);
            assert(rhs.rules.contains(q.rules[k]));
        }
        if rhs.rules.contains(r) {
            let b = choose|b: int| 0 <= b < rhs.rules.len() && rhs.rules[b] == r;
            let k = kept(|k: int| chosen.contains(oq[k]), q.rules.len())[b];
            assert(rhs.rules[b] == q.rules[k] && chosen.contains(oq[k]) && 0 <= k < q.rules.len());
            let i = ks[k];
            assert(q.rules[k] == cut(p.rules[i], l) && oq[k] == origin[i] && live(p.rules[i], l));
            assert(sp.rules.contains(p.rules[i]));
            let j = choose|j: int| 0 <= j < sp.rules.len() && sp.rules[j] == p.rules[i];
            assert(live(sp.rules[j], l));
            assert(lhs.rules.contains(cut(sp.rules[j], l)));
        }
    }
}

// TA-T4: a forward-closed clause selection whose atom slice holds the operators + every goal's
// reads ⇒ both programs two-valued, equal operator enumerations + goal answers.
pub proof fn ta_t4(
    p: GProgram,
    l: Set<Term>,
    g: Graph,
    origin: Seq<int>,
    r: spec_fn(int) -> nat,
    chosen: Set<int>,
    operators: Set<Term>,
    valuations: Set<int>,
    goals: spec_fn(int) -> Instance,
)
    requires
        wf(p),
        envelope(p, l),
        origin.len() == p.rules.len(),
        graph_wf(g),
        clause_coverage(pruned(p, l), g, pruned_origin(p, l, origin)),
        ranked(g, r),
        forward_closed(g, chosen),
        operators.subset_of(atom_slice(pruned(p, l), pruned_origin(p, l, origin), chosen)),
        forall|id: int| #[trigger]
            valuations.contains(id) ==> reads_inside(
                goals(id),
                atom_slice(pruned(p, l), pruned_origin(p, l, origin), chosen),
            ),
    ensures
        lower(p) == upper(p),
        lower(select(p, origin, chosen)) == upper(select(p, origin, chosen)),
        enumerate(lower(p), operators) == enumerate(lower(select(p, origin, chosen)), operators),
        goal_answers(lower(p), valuations, goals) == goal_answers(
            lower(select(p, origin, chosen)),
            valuations,
            goals,
        ),
{
    let q = pruned(p, l);
    let oq = pruned_origin(p, l, origin);
    pruned_wf(p, l);
    ranked_acyclic(g, r);
    selection::selected_wfm_queries(q, g, oq, chosen, operators, valuations, goals);
    ta_t0(p, l);
    let sp = select(p, origin, chosen);
    select_wf_env(p, l, origin, chosen);
    ta_t0(sp, l);
    select_pruned_commute(p, l, origin, chosen);
    same_effective_wfm(pruned(sp, l), select(q, oq, chosen));
}

} // verus!
