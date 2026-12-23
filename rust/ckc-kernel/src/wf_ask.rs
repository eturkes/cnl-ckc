use crate::k2_answers::{custody_exec, print_answers_exec};
use crate::k2_engine::EBodyItem;
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{
    body_item_valid, body_item_view, body_items_valid, body_items_view, clause_view, root_terms,
    roots_valid,
};
use crate::k2_term::*;
use crate::mc_answer::*;
#[cfg(verus_keep_ghost)]
use crate::mc_model::{apply_wf, goal_ok, goals_sat, iset_of_seq};
#[cfg(verus_keep_ghost)]
use crate::mc_safe::{binders_any, set_of, vars_below, vars_occurs};
use crate::mc_safe::{clause_bound, none_flags, pos_step};
#[cfg(verus_keep_ghost)]
use crate::mc_subst::*;
use crate::wf_compile::{EStop, identity, import_body, name_nodes, no_names};
#[cfg(verus_keep_ghost)]
use crate::wf_compile::{below_same, body_below, is_perm, items_grow, names, names_rename};
use crate::wf_eval::*;
#[cfg(verus_keep_ghost)]
use crate::wf_inst::{ground_longer, sub_map};
use crate::wf_join::*;
#[cfg(verus_keep_ghost)]
use crate::wf_load::halts;
use crate::wf_plan::*;
#[cfg(verus_keep_ghost)]
use crate::wf_rename::{clause_below, rename_clause, rename_item, renames, upto_has};
use crate::wf_rules::*;
use crate::wf_skew::ESkew;
use crate::wf_standard::*;
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::answers::custody;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::{list_term, occurs};
#[cfg(verus_keep_ghost)]
use ckc_spec::model::*;
use ckc_spec::model::{EMcInput, Question};
use ckc_spec::replay::{ESrc, Out, Src};
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::{ground, wf_term};
use ckc_spec::v1text::{AnswersFile, BodyItem, DocClause, QueryFile};
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::{ascii, print_answers};
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// A question over the settled facts (contract wfc D2, D5): its goals run as one join, in an order
// that is a guess; its answers = the instances of its head, sorted, each once.
pub struct EAskd {
    pub arena: ETermArena,
    pub q: EQuestion,
    pub qid: Vec<u8>,
    pub wh: bool,  // it has answer rows
    pub n: usize,  // its variables are below n
    pub file: Ghost<QueryFile>,
    pub rows: Ghost<Seq<Term>>,
}

pub open spec fn question(x: &EAskd) -> Question {
    question_of(x.file@, x.rows@)
}

pub open spec fn asked_ok(x: &EAskd) -> bool {
    &&& arena_ok(&x.arena)
    &&& x.qid@ == x.file@.qid
    &&& question_ok(x.arena.nodes@, &x.q, question(x))
    &&& vars_below(question_clause(question(x)), x.n as nat)
    &&& x.wh == (x.rows@.len() > 0)
}

pub open spec fn asked_by(x: &EAskd, src: Src) -> bool {
    custody(src) == Result::<(QueryFile, Seq<Term>), Out>::Ok((x.file@, x.rows@))
}

pub fn unsettled() -> (o: EWfOutcome)
    ensures
        halts(o),
        o is Indeterminate,
{
    crate::wf_load::stop_outcome(EStop::Unsettled)
}

pub fn read_ask(src: &ESrc) -> (r: Result<EAskd, EWfOutcome>)
    ensures
        r matches Ok(x) ==> asked_ok(&x) && asked_by(&x, src@),
        r matches Err(o) ==> call_failed(o, Seq::empty(), Seq::empty(), Some(src@)),
{
    let mut arena = ETermArena { nodes: Vec::new() };
    let query = match custody_exec(&mut arena, src) {
        Ok(q) => q,
        Err(o) => {
            return Err(EWfOutcome::Input(EMcInput::Query(o)));
        },
    };
    let wh = query.rows.len() > 0;
    let ghost file = query.file@;
    let ghost rows = root_terms(arena.nodes@, query.rows@);
    let q = build_question(&mut arena, &query);
    let n = match clause_bound(&arena, &q.clause) {
        Some(n) => n,
        None => {
            return Err(unsettled());
        },
    };
    Ok(EAskd { arena, q, qid: query.qid, wh, n, file: Ghost(file), rows: Ghost(rows) })
}

// The question's own admission.
pub fn admit_ask(x: &EAskd) -> (r: Result<(), EWfOutcome>)
    requires
        asked_ok(x),
    ensures
        r is Ok ==> safe_question(question(x)) && safe_clause(question_clause(question(x))),
        r matches Err(o) ==> call_ends(o, true),
{
    match question_check(&x.arena, &x.q, Ghost(question(x)), x.n) {
        Ok(_) => Ok(()),
        Err(EUnsafe::Goal(i)) => {
            let o = EWfOutcome::Refused(crate::wf_out::goal_row(i));
            assert(carries(o, Row::Refused(Refusal::Goal(i as nat))));
            Err(o)
        },
        // Custody lets no row through whose variable no goal names.
        Err(EUnsafe::Row(_)) => Err(unsettled()),
    }
}

// --- into the store ---
proof fn same_name(t: Term, r: Map<nat, Term>)
    requires
        forall|x: nat| #[trigger] occurs(x, t) ==> r.contains_key(x) && r[x] == Term::Var(x),
    ensures
        apply(t, r) == t,
    decreases t,
{
    if let Term::Var(k) = t {
        assert(occurs(k, t));
    }
    if let Term::Comp(f, args) = t {
        apply_all_index(args, r);
        assert forall|q: int| 0 <= q < args.len() implies #[trigger] apply_all(args, r)[q]
            == args[q] by {
            assert forall|x: nat| #[trigger] occurs(x, args[q]) implies r.contains_key(x) && r[x]
                == Term::Var(x) by {
                occurs_in_arg(f, args, q, x);
            }
            same_name(args[q], r);
        }
        assert(apply_all(args, r) =~= args);
    }
}

// Each variable renamed to itself: the question's clause stands as written.
proof fn same_question(q: Question, r: Map<nat, Term>, n: nat)
    requires
        clause_below(question_clause(q), n),
        forall|x: nat| x < n ==> #[trigger] r.contains_key(x) && r[x] == Term::Var(x),
    ensures
        rename_clause(question_clause(q), r) == question_clause(q),
{
    let c = question_clause(q);
    same_name(c.head, r);
    assert forall|k: int| 0 <= k < c.body.len() implies #[trigger] rename_item(c.body[k], r)
        == c.body[k] by {
        assert(c.body[k] == BodyItem::Pos(q.goals[k]));
        assert forall|x: nat| #[trigger] occurs(x, q.goals[k]) implies r.contains_key(x) && r[x]
            == Term::Var(x) by {
            vars_occurs(q.goals[k], x);
            assert(item_vars(c.body[k]).contains(x));
        }
        same_name(q.goals[k], r);
    }
    assert(rename_clause(c, r).body =~= c.body);
}

fn bring(s: &mut ETerms, x: &EAskd) -> (r: Result<(Vec<EBodyItem>, usize), EStop>)
    requires
        terms_ok(old(s)),
        asked_ok(x),
    ensures
        grown(old(s), final(s)),
        r matches Ok((body, head)) ==> {
            &&& body_items_valid(final(s).arena.nodes@, body@)
            &&& body_items_view(final(s).arena.nodes@, body@) == question_clause(question(x)).body
            &&& holds_at(final(s), head, question_clause(question(x)).head)
        },
{
    let ghost s0 = *s;
    let ghost q = question(x);
    let ghost c = question_clause(q);
    let n = x.n;
    let own = identity(n);
    let ghost rm = names(own@);
    proof {
        names_rename(own@, n as nat);
        below_same(c, n as nat);
        assert forall|y: nat| y < n implies #[trigger] rm.contains_key(y) && rm[y] == Term::Var(
            y,
        ) by {
            upto_has(own@.len(), y);
        }
        same_question(q, rm, n as nat);
    }
    let sub = match name_nodes(s, &own) {
        Ok(v) => v,
        Err(e) => {
            return Err(EStop::Bound(e));
        },
    };
    let ghost s1 = *s;
    let body = match import_body(s, &x.arena, &x.q.clause, &sub, Ghost(rm), Ghost(n as nat)) {
        Ok(v) => v,
        Err(e) => {
            proof {
                grown_trans(&s0, &s1, s);
            }
            return Err(EStop::Bound(e));
        },
    };
    let ghost s2 = *s;
    proof {
        grown_trans(&s0, &s1, &s2);
        map_grow(s1.arena.nodes@, s2.arena.nodes@, sub@, rm);
        assert(x.arena@[x.q.clause.head as int] == c.head);
        assert forall|y: nat| #[trigger]
            occurs(y, x.arena@[x.q.clause.head as int]) implies rm.contains_key(y) by {
            assert(y < n);
        }
    }
    let head = match s.import(&x.arena, x.q.clause.head, &sub, Ghost(rm), MAX_HEIGHT) {
        Ok(i) => i,
        Err(e) => {
            proof {
                grown_trans(&s0, &s2, s);
            }
            return Err(EStop::Bound(e));
        },
    };
    proof {
        grown_trans(&s0, &s2, s);
        items_grow(s2.arena.nodes@, s.arena.nodes@, body@);
    }
    Ok((body, head))
}

// --- the order of its goals ---
// The pattern serves the literal once the flagged variables are bound.
fn serves(s: &ETerms, p: &EPat, root: usize, flags: &Vec<bool>, Ghost(b): Ghost<Set<nat>>) -> (r:
    bool)
    requires
        terms_ok(s),
        root < s.arena.nodes@.len(),
        set_of(flags@, b),
    ensures
        r ==> pat_ok(s.arena.nodes@, *p, root, |x: nat| b.contains(x)),
{
    let ghost nodes = s.arena.nodes@;
    if !applies_exec(s, p, root) {
        return false;
    }
    proof {
        terms_arena(s);
        assert(node_ok(nodes, root as int));
        kids_ok(nodes, root);
    }
    match &s.arena.nodes[root].kind {
        ENodeKind::Comp { child_roots, .. } => {
            let mut m = 0usize;
            while m < p.mask.len()
                invariant
                    terms_ok(s),
                    nodes == s.arena.nodes@,
                    set_of(flags@, b),
                    kids(nodes, root) == child_roots@,
                    child_roots@.len() == p.arity,
                    forall|k: int|
                        0 <= k < kids(nodes, root).len() ==> #[trigger] kids(nodes, root)[k]
                            < nodes.len(),
                    m <= p.mask@.len(),
                    forall|q: int|
                        0 <= q < m ==> (#[trigger] p.mask@[q]) < p.arity && known(
                            term_of(nodes, kids(nodes, root)[p.mask@[q] as int]),
                            |x: nat| b.contains(x),
                        ),
                decreases p.mask@.len() - m,
            {
                let a = p.mask[m];
                if a >= child_roots.len() {
                    return false;
                }
                proof {
                    assert(kids(nodes, root)[a as int] < nodes.len());
                }
                if !knows(s, child_roots[a], flags, Ghost(b)) {
                    return false;
                }
                m += 1;
            }
            true
        },
        _ => false,
    }
}

// The pattern with the most arguments that serves the literal.
fn serving(
    s: &ETerms,
    pats: &Vec<EPat>,
    root: usize,
    flags: &Vec<bool>,
    Ghost(b): Ghost<Set<nat>>,
) -> (r: Option<usize>)
    requires
        terms_ok(s),
        root < s.arena.nodes@.len(),
        set_of(flags@, b),
    ensures
        r matches Some(p) ==> p < pats@.len() && pat_ok(
            s.arena.nodes@,
            pats@[p as int],
            root,
            |x: nat| b.contains(x),
        ),
{
    let mut best: Option<usize> = None;
    let mut p = 0usize;
    while p < pats.len()
        invariant
            terms_ok(s),
            root < s.arena.nodes@.len(),
            set_of(flags@, b),
            p <= pats@.len(),
            best matches Some(i) ==> i < pats@.len() && pat_ok(
                s.arena.nodes@,
                pats@[i as int],
                root,
                |x: nat| b.contains(x),
            ),
        decreases pats@.len() - p,
    {
        let more = match best {
            Some(i) => pats[p].mask.len() > pats[i].mask.len(),
            None => true,
        };
        if more && serves(s, &pats[p], root, flags, Ghost(b)) {
            best = Some(p);
        }
        p += 1;
    }
    best
}

const COUNTED: usize = 4_096;

// How many facts carry the literal's constants, as far as one index chain says.
fn weight(s: &ETerms, pats: &Vec<EPat>, j: &EJoin, root: usize) -> (w: EWeight)
    requires
        terms_ok(s),
        pats_ok(pats@),
        root < s.arena.nodes@.len(),
        j.ix.ch.ok(),
{
    let none: Vec<bool> = none_flags(0);
    let mut c = 0usize;
    if let Some(p) = serving(s, pats, root, &none, Ghost(Set::empty())) {
        let sub: Vec<Option<usize>> = Vec::new();
        let k = lit_key(s, pats, p, root, &sub);
        let mut e = j.ix.ch.first(k);
        while e > 0 && c < COUNTED
            invariant
                j.ix.ch.ok(),
                (e as int) <= j.ix.ch.key@.len(),
                e > 0 ==> j.ix.ch.key@[e - 1] == k,
                c <= COUNTED,
            decreases COUNTED - c,
        {
            c += 1;
            e = j.ix.ch.after(k, (e - 1) as usize);
        }
    }
    EWeight { facts: c, uses: 0 }
}

pub open spec fn runs_item(goals: Seq<EGoal>, it: EBodyItem) -> bool {
    exists|g: int| 0 <= g < goals.len() && is_lit(it, (#[trigger] goals[g]).lit.root)
}

// A built-in not yet run whose inputs are bound.
fn ready_test(
    s: &ETerms,
    body: &Vec<EBodyItem>,
    used: &Vec<bool>,
    flags: &Vec<bool>,
    Ghost(b): Ghost<Set<nat>>,
) -> (r: Option<usize>)
    requires
        terms_ok(s),
        body_items_valid(s.arena.nodes@, body@),
        body_below(s.arena.nodes@, body@, flags@.len()),
        used@.len() == body@.len(),
        set_of(flags@, b),
    ensures
        r matches Some(i) ==> i < body@.len(),
{
    let mut i = 0usize;
    while i < body.len()
        invariant
            terms_ok(s),
            body_items_valid(s.arena.nodes@, body@),
            body_below(s.arena.nodes@, body@, flags@.len()),
            used@.len() == body@.len(),
            set_of(flags@, b),
            i <= body@.len(),
        decreases body@.len() - i,
    {
        if !used[i] {
            proof {
                terms_arena(s);
                assert(body_item_valid(s.arena.nodes@, &body@[i as int]));
            }
            if let EBodyItem::Pos { root } = &body[i] {
                if is_test(s, *root) {
                    proof {
                        assert forall|x: nat| #[trigger]
                            vars(s.arena@[*root as int]).contains(x) implies x < flags@.len() by {
                            assert(item_vars(
                                body_item_view(s.arena.nodes@, &body@[i as int]),
                            ).contains(x));
                        }
                    }
                    if pos_step(&s.arena, *root, flags, Ghost(b), flags.len()).is_some() {
                        return Some(i);
                    }
                }
            }
        }
        i += 1;
    }
    None
}

fn all_set(v: &Vec<bool>) -> (r: bool)
    ensures
        r ==> forall|i: int| 0 <= i < v@.len() ==> #[trigger] v@[i],
{
    let mut i = 0usize;
    while i < v.len()
        invariant
            i <= v@.len(),
            forall|k: int| 0 <= k < i ==> #[trigger] v@[k],
        decreases v@.len() - i,
    {
        if !v[i] {
            return false;
        }
        i += 1;
    }
    true
}

// The goals not yet run, each after what binds it: built-ins as soon as they can, the rarest
// literal next; false = the kernel's own defect, since the written order is safe.
fn arrange(
    s: &ETerms,
    pats: &Vec<EPat>,
    body: &Vec<EBodyItem>,
    w: &Vec<EWeight>,
    used: &mut Vec<bool>,
    flags: &Vec<bool>,
    Ghost(b): Ghost<Set<nat>>,
    goals: &mut Vec<EGoal>,
) -> (ok: bool)
    requires
        terms_ok(s),
        body_items_valid(s.arena.nodes@, body@),
        body_below(s.arena.nodes@, body@, flags@.len()),
        old(used)@.len() == body@.len(),
        old(goals)@.len() <= body@.len(),
        forall|q: int|
            0 <= q < body@.len() && #[trigger] old(used)@[q] ==> runs_item(old(goals)@, body@[q]),
        forall|g: int|
            0 <= g < old(goals)@.len() ==> stands(body@, (#[trigger] old(goals)@[g]).lit.root),
        set_of(flags@, b),
    ensures
        ok ==> {
            &&& old(goals)@.is_prefix_of(final(goals)@)
            &&& forall|q: int|
                0 <= q < body@.len() ==> runs_item(final(goals)@, #[trigger] body@[q])
            &&& forall|g: int|
                0 <= g < final(goals)@.len() ==> stands(
                    body@,
                    (#[trigger] final(goals)@[g]).lit.root,
                )
            &&& goals_ok(s.arena.nodes@, pats@, final(goals)@, old(goals)@.len() as int, b)
            &&& conj_safe(
                goal_terms(s.arena.nodes@, final(goals)@).skip(old(goals)@.len() as int),
                b,
            )
        },
    decreases body@.len() - old(goals)@.len(),
{
    let ghost nodes = s.arena.nodes@;
    let ghost (g0, u0) = (goals@, used@);
    let k = goals.len();
    proof {
        prefix_refl(goals@);
        terms_arena(s);
    }
    if k == body.len() {
        let ok = all_set(used);
        proof {
            if ok {
                assert forall|q: int| 0 <= q < body@.len() implies runs_item(
                    goals@,
                    #[trigger] body@[q],
                ) by {
                    assert(used@[q]);
                }
            }
        }
        return ok;
    }
    let mut own = ESkew::off();
    let i = match ready_test(s, body, used, flags, Ghost(b)) {
        Some(i) => i,
        None => match pick(s, body, w, &mut own, used, flags, k > 0) {
            Some(i) => i,
            None => {
                return false;
            },
        },
    };
    proof {
        assert(body_item_valid(nodes, &body@[i as int]));
    }
    let root = match &body[i] {
        EBodyItem::Pos { root } => *root,
        _ => {
            return false;
        },
    };
    let ghost t = term_of(nodes, root);
    proof {
        assert forall|x: nat| #[trigger] vars(s.arena@[root as int]).contains(x) implies x
            < flags@.len() by {
            assert(item_vars(body_item_view(nodes, &body@[i as int])).contains(x));
        }
    }
    let next = match pos_step(&s.arena, root, flags, Ghost(b), flags.len()) {
        Some(f) => f,
        None => {
            return false;
        },
    };
    let test = is_test(s, root);
    let pat = if test {
        0
    } else {
        match serving(s, pats, root, flags, Ghost(b)) {
            Some(p) => p,
            None => {
                return false;
            },
        }
    };
    let g = EGoal { lit: ELit { root, pat }, test };
    goals.push(g);
    used.set(i, true);
    let ghost g1 = goals@;
    proof {
        prefix_push(g0, g);
        assert(is_lit(body@[i as int], root));
        assert(g1[k as int].lit.root == root);
        assert forall|q: int| 0 <= q < body@.len() && #[trigger] used@[q] implies runs_item(
            g1,
            body@[q],
        ) by {
            if q == i {
                assert(is_lit(body@[q], g1[k as int].lit.root));
            } else {
                assert(u0[q]);
                let p = choose|p: int|
                    0 <= p < g0.len() && is_lit(body@[q], (#[trigger] g0[p]).lit.root);
                assert(g1[p] == g0[p]);
            }
        }
        assert forall|p: int| 0 <= p < g1.len() implies stands(
            body@,
            (#[trigger] g1[p]).lit.root,
        ) by {
            if p < k {
                assert(g1[p] == g0[p]);
            }
        }
    }
    let ok = arrange(s, pats, body, w, used, &next, Ghost(b.union(binds(t))), goals);
    proof {
        if ok {
            prefix_trans(g0, g1, goals@);
            assert(goals@[k as int] == g1[k as int]);
            let ts = goal_terms(nodes, goals@);
            assert(ts.skip(k as int)[0] == t);
            assert(ts.skip(k as int).drop_first() =~= ts.skip(k + 1));
        }
    }
    ok
}

// --- what the goals' solutions say ---
pub open spec fn same_goals(a: Seq<Term>, b: Seq<Term>) -> bool {
    &&& forall|k: int| 0 <= k < a.len() ==> b.contains(#[trigger] a[k])
    &&& forall|k: int| 0 <= k < b.len() ==> a.contains(#[trigger] b[k])
}

proof fn same_goals_are(nodes: Seq<ENode>, body: Seq<EBodyItem>, goals: Seq<EGoal>, q: Question)
    requires
        body_items_view(nodes, body) == question_clause(q).body,
        forall|i: int| 0 <= i < body.len() ==> runs_item(goals, #[trigger] body[i]),
        forall|g: int| 0 <= g < goals.len() ==> stands(body, (#[trigger] goals[g]).lit.root),
    ensures
        same_goals(q.goals, goal_terms(nodes, goals)),
{
    let gs = goal_terms(nodes, goals);
    let c = question_clause(q);
    assert(body.len() == c.body.len());
    assert forall|k: int| 0 <= k < q.goals.len() implies gs.contains(#[trigger] q.goals[k]) by {
        assert(runs_item(goals, body[k]));
        let g = choose|g: int|
            0 <= g < goals.len() && is_lit(body[k], (#[trigger] goals[g]).lit.root);
        assert(body_items_view(nodes, body)[k] == body_item_view(nodes, &body[k]));
        assert(c.body[k] == BodyItem::Pos(q.goals[k]));
        assert(gs[g] == q.goals[k]);
    }
    assert forall|g: int| 0 <= g < gs.len() implies q.goals.contains(#[trigger] gs[g]) by {
        let root = goals[g].lit.root;
        assert(stands(body, root));
        let k = choose|k: int| 0 <= k < body.len() && #[trigger] is_lit(body[k], root);
        assert(body_items_view(nodes, body)[k] == body_item_view(nodes, &body[k]));
        assert(c.body[k] == BodyItem::Pos(q.goals[k]));
        assert(q.goals[k] == gs[g]);
    }
}

// What the goals bind = what the question's clause ranges over.
proof fn bound_are(q: Question, gs: Seq<Term>, x: nat)
    requires
        safe_clause(question_clause(q)),
        same_goals(q.goals, gs),
    ensures
        binds_from(gs, 0, Set::empty()).contains(x) <==> nonlocal(question_clause(q), x),
{
    let c = question_clause(q);
    nonlocal_binders(c, x);
    binders_any(c.body, x);
    binds_from_has(gs, 0, Set::empty(), x);
    if binders(c.body).contains(x) {
        let k = choose|k: int|
            0 <= k < c.body.len() && #[trigger] item_binds(c.body[k]).contains(x);
        assert(c.body[k] == BodyItem::Pos(q.goals[k]));
        assert(gs.contains(q.goals[k]));
        let l = choose|l: int| 0 <= l < gs.len() && gs[l] == q.goals[k];
        assert(binds(gs[l]).contains(x));
    }
    if binds_from(gs, 0, Set::empty()).contains(x) {
        let l = choose|l: int| 0 <= l < gs.len() && #[trigger] binds(gs[l]).contains(x);
        assert(q.goals.contains(gs[l]));
        let k = choose|k: int| 0 <= k < q.goals.len() && q.goals[k] == gs[l];
        assert(c.body[k] == BodyItem::Pos(q.goals[k]));
        assert(item_binds(c.body[k]).contains(x));
    }
}

pub open spec fn solves(m: ISet<Term>, gs: Seq<Term>, th: Map<nat, Term>) -> bool {
    &&& th.dom() == binds_from(gs, 0, Set::empty())
    &&& forall|k: nat| #[trigger] th.contains_key(k) ==> ground_wf(th[k])
    &&& goals_sat(m, gs, 0, th)
}

// A solution's head is an answer.
proof fn sol_answers(m: ISet<Term>, q: Question, gs: Seq<Term>, th: Map<nat, Term>)
    requires
        safe_clause(question_clause(q)),
        same_goals(q.goals, gs),
        solves(m, gs, th),
    ensures
        answer_terms(m, q).contains(apply(question_clause(q).head, th)),
{
    let c = question_clause(q);
    assert forall|x: nat|
        #![trigger th.contains_key(x)]
        #![trigger nonlocal(c, x)]
        th.contains_key(x) <==> nonlocal(c, x) by {
        bound_are(q, gs, x);
        assert(th.dom().contains(x) == th.contains_key(x));
    }
    assert(valuation(c, th));
    assert forall|k: int| 0 <= k < c.body.len() implies #[trigger] item_holds(
        m,
        m,
        c.body[k],
        th,
    ) by {
        assert(c.body[k] == BodyItem::Pos(q.goals[k]));
        assert(gs.contains(q.goals[k]));
        let l = choose|l: int| 0 <= l < gs.len() && gs[l] == q.goals[k];
        assert(goal_ok(m, gs[l], th));
    }
    assert(body_holds(m, m, c, th));
}

// An answer's valuation solves the goals.
proof fn answer_solves(m: ISet<Term>, q: Question, gs: Seq<Term>, th: Map<nat, Term>)
    requires
        same_goals(q.goals, gs),
        forall|k: int| 0 <= k < gs.len() ==> wf_term(#[trigger] gs[k]),
        valuation(question_clause(q), th),
        body_holds(m, m, question_clause(q), th),
    ensures
        goals_sat(m, gs, 0, th),
{
    let c = question_clause(q);
    assert forall|l: int| 0 <= l < gs.len() implies #[trigger] goal_ok(m, gs[l], th) by {
        assert(q.goals.contains(gs[l]));
        let k = choose|k: int| 0 <= k < q.goals.len() && q.goals[k] == gs[l];
        assert(c.body[k] == BodyItem::Pos(q.goals[k]));
        assert(item_holds(m, m, c.body[k], th));
        assert forall|x: nat| #[trigger] occurs(x, gs[l]) implies th.contains_key(x) && ground(
            th[x],
        ) by {
            vars_occurs(gs[l], x);
            assert(item_vars(c.body[k]).contains(x));
            assert(nonlocal(c, x));
        }
        apply_ground(gs[l], th);
        apply_wf(gs[l], th);
    }
}

// Every variable of the answer head is bound by a solution.
proof fn head_bound_by(q: Question, gs: Seq<Term>, th: Map<nat, Term>, x: nat)
    requires
        safe_clause(question_clause(q)),
        same_goals(q.goals, gs),
        th.dom() == binds_from(gs, 0, Set::empty()),
        occurs(x, question_clause(q).head),
    ensures
        th.contains_key(x),
{
    let c = question_clause(q);
    vars_occurs(c.head, x);
    bound_are(q, gs, x);
    assert(nonlocal(c, x));
    assert(th.dom().contains(x));
}

// The heads of the solutions.
pub open spec fn heads_of(q: Question, ths: Seq<Map<nat, Term>>) -> Seq<Term> {
    ths.map_values(|th: Map<nat, Term>| apply(question_clause(q).head, th))
}

pub open spec fn caught_by(ths: Seq<Map<nat, Term>>, t3: Map<nat, Term>) -> bool {
    exists|i: int| 0 <= i < ths.len() && extends(t3, #[trigger] ths[i])
}

proof fn heads_answer(m: ISet<Term>, q: Question, gs: Seq<Term>, ths: Seq<Map<nat, Term>>, t: Term)
    requires
        safe_clause(question_clause(q)),
        same_goals(q.goals, gs),
        forall|k: int| 0 <= k < gs.len() ==> wf_term(#[trigger] gs[k]),
        forall|i: int| 0 <= i < ths.len() ==> solves(m, gs, #[trigger] ths[i]),
    ensures
        heads_of(q, ths).contains(t) ==> answer_terms(m, q).contains(t),
        (forall|t3: Map<nat, Term>| #[trigger] goals_sat(m, gs, 0, t3) ==> caught_by(ths, t3))
            && answer_terms(m, q).contains(t) ==> heads_of(q, ths).contains(t),
{
    let c = question_clause(q);
    let hs = heads_of(q, ths);
    if hs.contains(t) {
        let i = choose|i: int| 0 <= i < hs.len() && hs[i] == t;
        assert(solves(m, gs, ths[i]));
        sol_answers(m, q, gs, ths[i]);
    }
    if (forall|t3: Map<nat, Term>| #[trigger] goals_sat(m, gs, 0, t3) ==> caught_by(ths, t3))
        && answer_terms(m, q).contains(t) {
        let th = choose|th: Map<nat, Term>| #[trigger]
            valuation(c, th) && body_holds(m, m, c, th) && t == apply(c.head, th);
        answer_solves(m, q, gs, th);
        assert(caught_by(ths, th));
        let i = choose|i: int| 0 <= i < ths.len() && extends(th, #[trigger] ths[i]);
        let e = ths[i];
        assert(solves(m, gs, e));
        assert forall|x: nat| #[trigger] occurs(x, c.head) implies e.contains_key(x) && ground(
            e[x],
        ) by {
            head_bound_by(q, gs, e, x);
        }
        apply_ground(c.head, e);
        ground_longer(c.head, e, th);
        assert(hs[i] == t);
    }
}

// --- the answers file ---
pub open spec fn result_term(ts: Seq<Term>, wh: bool) -> Term {
    if wh {
        Term::Comp(ascii("solutions"@), seq![list_term(ts)])
    } else if ts.len() > 0 {
        ckc_spec::replay::atom("yes"@)
    } else {
        Term::Comp(ascii("no"@), seq![ckc_spec::replay::atom("finite_failure"@)])
    }
}

fn print(s: &ETerms, ids: &Vec<usize>, x: &EAskd, qsha: &Vec<u8>) -> (v: Vec<u8>)
    requires
        terms_ok(s),
        listed(s.arena.nodes@, ids@),
    ensures
        v@ == print_answers(
            AnswersFile {
                qid: x.qid@,
                qsha: qsha@,
                result: result_term(terms_in(s.arena.nodes@, ids@), x.wh),
            },
        ),
{
    let ghost nodes = s.arena.nodes@;
    let mut d = ETermArena { nodes: Vec::new() };
    let mut roots: Vec<usize> = Vec::with_capacity(ids.len());
    while roots.len() < ids.len()
        invariant
            terms_ok(s),
            nodes == s.arena.nodes@,
            listed(nodes, ids@),
            arena_ok(&d),
            roots@.len() <= ids@.len(),
            forall|k: int|
                0 <= k < roots@.len() ==> (#[trigger] roots@[k]) < d.nodes@.len()
                    && d.nodes@[roots@[k] as int].term@ == term_of(nodes, ids@[k]),
        decreases ids@.len() - roots@.len(),
    {
        let k = roots.len();
        let ghost (d0, r0) = (d.nodes@, roots@);
        proof {
            terms_arena(s);
            assert(ids@[k as int] < nodes.len());
        }
        let r = copy_out(&s.arena, ids[k], &mut d);
        roots.push(r);
        proof {
            assert(d@[r as int] == s.arena@[ids@[k as int] as int]);
            assert forall|q: int| 0 <= q < roots@.len() implies (#[trigger] roots@[q])
                < d.nodes@.len() && d.nodes@[roots@[q] as int].term@ == term_of(nodes, ids@[q]) by {
                if q < r0.len() {
                    assert(roots@[q] == r0[q]);
                    assert(d.nodes@[r0[q] as int] == d0[r0[q] as int]);
                }
            }
        }
    }
    proof {
        assert(root_terms(d.nodes@, roots@) =~= terms_in(nodes, ids@));
    }
    let root = result_root(&mut d, &roots, x.wh);
    let out = print_answers_exec(&mut d, x.qid.as_slice(), qsha.as_slice(), root);
    out.out
}

// The answers file the kernel expects: its result holds over m.
pub open spec fn answered(m: ISet<Term>, x: &EAskd, qsha: Seq<u8>, v: Seq<u8>) -> bool {
    exists|t: Term| #[trigger]
        result_ok(m, question(x), t) && v == print_answers(
            AnswersFile { qid: x.file@.qid, qsha, result: t },
        )
}

proof fn result_is(m: ISet<Term>, x: &EAskd, gs: Seq<Term>, ths: Seq<Map<nat, Term>>, r: Seq<Term>)
    requires
        asked_ok(x),
        safe_clause(question_clause(question(x))),
        same_goals(question(x).goals, gs),
        forall|k: int| 0 <= k < gs.len() ==> wf_term(#[trigger] gs[k]),
        forall|i: int| 0 <= i < ths.len() ==> solves(m, gs, #[trigger] ths[i]),
        (!x.wh && ths.len() > 0) || forall|t3: Map<nat, Term>| #[trigger]
            goals_sat(m, gs, 0, t3) ==> caught_by(ths, t3),
        crate::mc_order::strict(r),
        forall|t: Term| #[trigger] r.contains(t) <==> heads_of(question(x), ths).contains(t),
    ensures
        result_ok(m, question(x), result_term(r, x.wh)),
{
    let q = question(x);
    let hs = heads_of(q, ths);
    assert(q.projection.len() == x.rows@.len());
    if x.wh {
        assert forall|t: Term| #[trigger]
            r.to_iset().contains(t) <==> answer_terms(m, q).contains(t) by {
            iset_of_seq(r, t);
            heads_answer(m, q, gs, ths, t);
        }
        assert(r.to_iset() =~= answer_terms(m, q));
        assert(canonical_answers(r, m, q));
    } else {
        if r.len() > 0 {
            assert(r.contains(r[0]));
            heads_answer(m, q, gs, ths, r[0]);
            assert(answer_terms(m, q).contains(r[0]));
        } else {
            if ths.len() > 0 {
                assert(hs.contains(hs[0]));
                assert(r.contains(hs[0]));
            }
            assert forall|t: Term| !#[trigger] answer_terms(m, q).contains(t) by {
                heads_answer(m, q, gs, ths, t);
                if hs.contains(t) {
                    assert(r.contains(t));
                }
            }
        }
    }
}

pub open spec fn thetas(sols: Seq<ESol>) -> Seq<Map<nat, Term>> {
    sols.map_values(|e: ESol| e.th@)
}

// Per solution its head's node.
fn head_nodes(
    s: &mut ETerms,
    head: usize,
    sols: &Vec<ESol>,
    Ghost(q): Ghost<Question>,
    Ghost(gs): Ghost<Seq<Term>>,
) -> (r: Result<Vec<usize>, EStop>)
    requires
        terms_ok(old(s)),
        holds_at(old(s), head, question_clause(q).head),
        safe_clause(question_clause(q)),
        same_goals(q.goals, gs),
        forall|i: int|
            0 <= i < sols@.len() ==> sub_ok(
                old(s).arena.nodes@,
                (#[trigger] sols@[i]).sub@,
                sols@[i].th@,
            ) && sols@[i].th@.dom() == binds_from(gs, 0, Set::empty()),
    ensures
        grown(old(s), final(s)),
        r matches Ok(v) ==> {
            &&& listed(final(s).arena.nodes@, v@)
            &&& terms_in(final(s).arena.nodes@, v@) == heads_of(q, thetas(sols@))
        },
{
    let ghost s0 = *s;
    let ghost h = question_clause(q).head;
    let mut v: Vec<usize> = Vec::with_capacity(sols.len());
    proof {
        grown_refl(s);
    }
    while v.len() < sols.len()
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            head < s0.arena.nodes@.len(),
            term_of(s0.arena.nodes@, head) == h,
            h == question_clause(q).head,
            safe_clause(question_clause(q)),
            same_goals(q.goals, gs),
            forall|i: int|
                0 <= i < sols@.len() ==> sub_ok(
                    s0.arena.nodes@,
                    (#[trigger] sols@[i]).sub@,
                    sols@[i].th@,
                ) && sols@[i].th@.dom() == binds_from(gs, 0, Set::empty()),
            v@.len() <= sols@.len(),
            forall|i: int|
                0 <= i < v@.len() ==> holds_at(s, #[trigger] v@[i], apply(h, sols@[i].th@))
                    && ground(apply(h, sols@[i].th@)),
        decreases sols@.len() - v@.len(),
    {
        let i = v.len();
        let ghost (s1, v0) = (*s, v@);
        let ghost th = sols@[i as int].th@;
        proof {
            assert(s.arena.nodes@[head as int] == s0.arena.nodes@[head as int]);
            assert(sub_ok(s0.arena.nodes@, sols@[i as int].sub@, th));
            sub_ok_prefix(s0.arena.nodes@, s.arena.nodes@, sols@[i as int].sub@, th);
            sub_map(s.arena.nodes@, sols@[i as int].sub@, th);
            assert forall|x: nat| #[trigger] occurs(x, h) implies th.contains_key(x) && ground(
                th[x],
            ) by {
                head_bound_by(q, gs, th, x);
            }
            apply_ground(h, th);
        }
        let node = match s.inst(head, &sols[i].sub, Ghost(th)) {
            Ok(n) => n,
            Err(e) => {
                proof {
                    grown_trans(&s0, &s1, s);
                }
                return Err(EStop::Bound(e));
            },
        };
        v.push(node);
        proof {
            grown_trans(&s0, &s1, s);
            assert forall|k: int| 0 <= k < v@.len() implies holds_at(
                s,
                #[trigger] v@[k],
                apply(h, sols@[k].th@),
            ) && ground(apply(h, sols@[k].th@)) by {
                if k < v0.len() {
                    assert(v@[k] == v0[k]);
                    assert(holds_at(&s1, v0[k], apply(h, sols@[k].th@)));
                    assert(s.arena.nodes@[v0[k] as int] == s1.arena.nodes@[v0[k] as int]);
                }
            }
        }
    }
    proof {
        let hs = heads_of(q, thetas(sols@));
        let nodes = s.arena.nodes@;
        assert forall|k: int| 0 <= k < v@.len() implies (#[trigger] v@[k]) < nodes.len() && ground(
            term_of(nodes, v@[k]),
        ) && term_of(nodes, v@[k]) == hs[k] by {
            assert(holds_at(s, v@[k], apply(h, sols@[k].th@)));
            assert(thetas(sols@)[k] == sols@[k].th@);
        }
        assert(terms_in(nodes, v@) =~= hs);
    }
    Ok(v)
}

proof fn terms_wf(s: &ETerms, body: Seq<EBodyItem>, goals: Seq<EGoal>)
    requires
        terms_ok(s),
        goals_in(s.arena.nodes@, goals),
    ensures
        forall|k: int|
            0 <= k < goals.len() ==> wf_term(#[trigger] goal_terms(s.arena.nodes@, goals)[k]),
{
    terms_arena(s);
    assert forall|k: int| 0 <= k < goals.len() implies wf_term(
        #[trigger] goal_terms(s.arena.nodes@, goals)[k],
    ) by {
        assert(goals[k].lit.root < s.arena.nodes@.len());
        assert(node_ok(s.arena.nodes@, goals[k].lit.root as int));
    }
}

// The goals of the question, ready to run.
fn ready(s: &ETerms, pats: &Vec<EPat>, j: &EJoin, body: &Vec<EBodyItem>, x: &EAskd) -> (r: Option<
    Vec<EGoal>,
>)
    requires
        terms_ok(s),
        pats_ok(pats@),
        j.ix.ch.ok(),
        asked_ok(x),
        body_items_valid(s.arena.nodes@, body@),
        body_items_view(s.arena.nodes@, body@) == question_clause(question(x)).body,
    ensures
        r matches Some(goals) ==> {
            &&& goals_ok(s.arena.nodes@, pats@, goals@, 0, Set::empty())
            &&& conj_safe(goal_terms(s.arena.nodes@, goals@), Set::empty())
            &&& goals_in(s.arena.nodes@, goals@)
            &&& goals_below(s.arena.nodes@, goals@, x.n as nat)
            &&& same_goals(question(x).goals, goal_terms(s.arena.nodes@, goals@))
        },
{
    let ghost nodes = s.arena.nodes@;
    let ghost c = question_clause(question(x));
    proof {
        assert forall|k: int, y: nat|
            0 <= k < body@.len() && #[trigger] item_vars(body_item_view(nodes, &body@[k])).contains(
                y,
            ) implies y < x.n by {
            assert(body_items_view(nodes, body@)[k] == body_item_view(nodes, &body@[k]));
            assert(item_vars(c.body[k]).contains(y));
        }
    }
    let mut w: Vec<EWeight> = Vec::with_capacity(body.len());
    while w.len() < body.len()
        invariant
            terms_ok(s),
            pats_ok(pats@),
            j.ix.ch.ok(),
            body_items_valid(s.arena.nodes@, body@),
        decreases body@.len() - w@.len(),
    {
        proof {
            assert(body_item_valid(s.arena.nodes@, &body@[w@.len() as int]));
        }
        let x = match &body[w.len()] {
            EBodyItem::Pos { root } => weight(s, pats, j, *root),
            _ => EWeight { facts: 0, uses: 0 },
        };
        w.push(x);
    }
    let mut used = none_flags(body.len());
    let flags = none_flags(x.n);
    let mut goals: Vec<EGoal> = Vec::new();
    proof {
        assert forall|q: int| 0 <= q < used@.len() implies !#[trigger] used@[q] by {
            assert(!Set::<nat>::empty().contains(q as nat));
        }
    }
    let ok = arrange(s, pats, body, &w, &mut used, &flags, Ghost(Set::empty()), &mut goals);
    if !ok {
        return None;
    }
    proof {
        let ts = goal_terms(nodes, goals@);
        assert(ts.skip(0) =~= ts);
        same_goals_are(nodes, body@, goals@, question(x));
        assert forall|g: int| 0 <= g < goals@.len() implies (#[trigger] goals@[g]).lit.root
            < nodes.len() by {
            let root = goals@[g].lit.root;
            assert(stands(body@, root));
            let k = choose|k: int| 0 <= k < body@.len() && #[trigger] is_lit(body@[k], root);
            assert(body_item_valid(nodes, &body@[k]));
        }
        assert forall|g: int, y: nat| 0 <= g < goals@.len() && #[trigger] occurs(y, ts[g]) implies y
            < x.n by {
            assert(question(x).goals.contains(ts[g]));
            let k = choose|k: int|
                0 <= k < question(x).goals.len() && question(x).goals[k] == ts[g];
            assert(c.body[k] == BodyItem::Pos(ts[g]));
            vars_occurs(ts[g], y);
            assert(item_vars(c.body[k]).contains(y));
        }
    }
    Some(goals)
}

// The answers file of the question over the true facts.
pub fn answer(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    j: &EJoin,
    st: &EState,
    x: &EAskd,
    qsha: &Vec<u8>,
    fuel: &mut usize,
) -> (r: Result<Vec<u8>, EStop>)
    requires
        terms_ok(old(s)),
        solver_ok(old(s).arena.nodes@, pats@, j, st),
        j.ix.ch.ok(),
        asked_ok(x),
        safe_clause(question_clause(question(x))),
    ensures
        grown(old(s), final(s)),
        r matches Ok(v) ==> answered(
            passing(old(s).arena.nodes@, j.facts@, st, EPass::True),
            x,
            qsha@,
            v@,
        ),
{
    let ghost s0 = *s;
    let ghost q = question(x);
    let (body, head) = match bring(s, x) {
        Ok(v) => v,
        Err(e) => {
            return Err(e);
        },
    };
    let ghost s1 = *s;
    let ghost m = passing(s1.arena.nodes@, j.facts@, st, EPass::True);
    proof {
        passing_grow(s0.arena.nodes@, s1.arena.nodes@, j.facts@, st, EPass::True);
        index_grow(&s0, s1.arena.nodes@, pats@, j.facts@, j.facts@.len() as int, &j.ix);
    }
    let goals = match ready(s, pats, j, &body, x) {
        Some(g) => g,
        None => {
            return Err(EStop::Unsettled);
        },
    };
    let ghost gs = goal_terms(s1.arena.nodes@, goals@);
    let none = no_names(x.n);
    let ghost th0 = Map::<nat, Term>::empty();
    let mut sols: Vec<ESol> = Vec::new();
    proof {
        assert(th0.dom() =~= Set::empty());
        assert(gs.skip(0) =~= gs);
        terms_wf(s, body@, goals@);
    }
    let r = solve(
        s,
        pats,
        j,
        &goals,
        0,
        &none,
        Ghost(th0),
        st,
        EPass::True,
        !x.wh,
        fuel,
        &mut sols,
    );
    let ghost s2 = *s;
    proof {
        grown_trans(&s0, &s1, &s2);
    }
    if let Err(e) = r {
        return Err(EStop::Bound(e));
    }
    let ghost ths = thetas(sols@);
    proof {
        assert(s2.arena.nodes@[head as int] == s1.arena.nodes@[head as int]);
        terms_arena(&s2);
        assert forall|i: int| 0 <= i < sols@.len() implies solves(m, gs, #[trigger] ths[i])
            && sub_ok(s2.arena.nodes@, sols@[i].sub@, sols@[i].th@) by {
            let e = sols@[i];
            assert(sol_ok(s2.arena.nodes@, e, x.n as nat, th0, m, gs, 0));
            assert forall|k: nat| #[trigger] e.th@.contains_key(k) implies ground_wf(e.th@[k]) by {
                assert(node_ok(s2.arena.nodes@, e.sub@[k as int]->Some_0 as int));
            }
        }
        if x.wh || sols@.len() == 0 {
            assert forall|t3: Map<nat, Term>| #[trigger] goals_sat(m, gs, 0, t3) implies caught_by(
                ths,
                t3,
            ) by {
                assert(extends(t3, th0));
                assert(caught(sols@, 0, t3));
                let i = choose|i: int|
                    0 <= i < sols@.len() && extends(t3, (#[trigger] sols@[i]).th@);
                assert(ths[i] == sols@[i].th@);
            }
        }
        assert forall|i: int| 0 <= i < sols@.len() implies sub_ok(
            s2.arena.nodes@,
            (#[trigger] sols@[i]).sub@,
            sols@[i].th@,
        ) && sols@[i].th@.dom() == binds_from(gs, 0, Set::empty()) by {
            assert(ths[i] == sols@[i].th@);
            assert(solves(m, gs, ths[i]));
        }
    }
    let heads = match head_nodes(s, head, &sols, Ghost(q), Ghost(gs)) {
        Ok(v) => v,
        Err(e) => {
            proof {
                grown_trans(&s0, &s2, s);
            }
            return Err(e);
        },
    };
    proof {
        grown_trans(&s0, &s2, s);
    }
    let ids = sort(s, &heads);
    proof {
        let nodes = s.arena.nodes@;
        let r = terms_in(nodes, ids@);
        let hs = heads_of(q, ths);
        assert forall|t: Term| #[trigger] r.contains(t) <==> hs.contains(t) by {
            if r.contains(t) {
                let k = choose|k: int| 0 <= k < r.len() && r[k] == t;
                assert(ids@.contains(ids@[k]));
                assert(heads@.contains(ids@[k]));
                let l = choose|l: int| 0 <= l < heads@.len() && heads@[l] == ids@[k];
                assert(terms_in(nodes, heads@)[l] == t);
            }
            if hs.contains(t) {
                let l = choose|l: int| 0 <= l < hs.len() && hs[l] == t;
                assert(terms_in(nodes, heads@)[l] == t);
                assert(heads@.contains(heads@[l]));
                assert(ids@.contains(heads@[l]));
                let k = choose|k: int| 0 <= k < ids@.len() && ids@[k] == heads@[l];
                assert(r[k] == t);
            }
        }
        result_is(m, x, gs, ths, r);
    }
    Ok(print(s, &ids, x, qsha))
}

} // verus!
