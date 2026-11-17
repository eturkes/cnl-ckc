use crate::engine::*;
use crate::replay::*;
use crate::term::*;
use crate::v1text::*;
use vstd::prelude::*;

verus! {

// Contract `ta` core (.agent/contracts/ta.md): the typed dependency analysis's human-read
// statements. Ground layer (D9a, TA-T0–T2, TA-T4) = a finite ground program, its positive envelope
// L + the pruned program P_L, signed clause graphs + ranks, clause selection + query relations.
// Growth layer (D6, TA-T3) = typed flow + finite grounding. D2's soundness interface (TA-T1,
// fixpoint soundness, the patient extension). The MC bridges (TA-MCBRIDGE, TA-QBRIDGE,
// TA-SELIDS) to `model`. D1(a)'s first-line refusal grammar. The analysis instance (origins,
// features, links, the transfer, the edge predicate) = the D11 amendment's.
// --- ground programs (D9a) ---
// One ground rule instance: head, schema body atoms, per NAF item its candidate witnesses (one
// witness = the atom set of one valuation of the item's correlated conjunction; the item passes
// iff no whole witness lies in the model), the truth of its positive built-ins.
pub ghost struct Instance {
    pub head: Term,
    pub positive: Set<Term>,
    pub naf: Seq<Seq<Set<Term>>>,
    pub builtins: bool,
}

pub ghost struct GProgram {
    pub atoms: Set<Term>,
    pub rules: Seq<Instance>,
}

pub open spec fn wf(p: GProgram) -> bool {
    forall|i: int|
        #![trigger p.rules[i]]
        0 <= i < p.rules.len() ==> {
            let r = p.rules[i];
            &&& p.atoms.contains(r.head)
            &&& r.positive.subset_of(p.atoms)
            &&& forall|j: int, k: int|
                0 <= j < r.naf.len() && 0 <= k < r.naf[j].len() ==> r.naf[j][k].subset_of(p.atoms)
        }
}

pub open spec fn retained(r: Instance, m: Set<Term>) -> bool {
    r.builtins && forall|j: int, k: int|
        0 <= j < r.naf.len() && 0 <= k < r.naf[j].len() ==> !r.naf[j][k].subset_of(m)
}

pub open spec fn closed(p: GProgram, m: Set<Term>, x: Set<Term>) -> bool {
    forall|i: int|
        0 <= i < p.rules.len() && retained(p.rules[i], m) && p.rules[i].positive.subset_of(x)
            ==> x.contains(p.rules[i].head)
}

// Γ(m) = the reduct's least model: the intersection of every closed set.
pub open spec fn lfp(p: GProgram, m: Set<Term>) -> Set<Term> {
    p.atoms.filter(|a: Term| forall|x: Set<Term>| closed(p, m, x) ==> x.contains(a))
}

pub open spec fn stable(p: GProgram, m: Set<Term>) -> bool {
    m == lfp(p, m)
}

// Well-founded model (alternating fixpoint): lower = lfp(Γ∘Γ), upper = Γ(lower).
pub open spec fn lower(p: GProgram) -> Set<Term> {
    p.atoms.filter(|a: Term| forall|x: Set<Term>| lfp(p, lfp(p, x)).subset_of(x) ==> x.contains(a))
}

pub open spec fn upper(p: GProgram) -> Set<Term> {
    lfp(p, lower(p))
}

// --- the positive envelope + the pruned program P_L (D9a) ---
// L closed under every rule whose built-ins hold, NAF dropped (lfp(P⁺) or any post-fixpoint).
pub open spec fn envelope(p: GProgram, l: Set<Term>) -> bool {
    forall|i: int|
        #![trigger p.rules[i]]
        0 <= i < p.rules.len() && p.rules[i].builtins && p.rules[i].positive.subset_of(l)
            ==> l.contains(p.rules[i].head)
}

pub open spec fn least_envelope(p: GProgram) -> Set<Term> {
    p.atoms.filter(|a: Term| forall|x: Set<Term>| envelope(p, x) ==> x.contains(a))
}

pub open spec fn live(r: Instance, l: Set<Term>) -> bool {
    r.builtins && r.positive.subset_of(l)
}

// A live instance with each NAF item's witnesses cut to those inside l.
pub open spec fn cut(r: Instance, l: Set<Term>) -> Instance {
    Instance {
        head: r.head,
        positive: r.positive,
        naf: r.naf.map_values(|item: Seq<Set<Term>>| item.filter(|w: Set<Term>| w.subset_of(l))),
        builtins: r.builtins,
    }
}

// P_L = the live instances, NAF witnesses cut to l; `pruned_origin` keeps each one's clause node.
pub open spec fn pruned(p: GProgram, l: Set<Term>) -> GProgram {
    GProgram {
        atoms: p.atoms,
        rules: p.rules.filter_index(|i: int| live(p.rules[i], l)).map_values(
            |r: Instance| cut(r, l),
        ),
    }
}

pub open spec fn pruned_origin(p: GProgram, l: Set<Term>, origin: Seq<int>) -> Seq<int> {
    origin.filter_index(|i: int| live(p.rules[i], l))
}

// --- signed clause graphs + ranks (D5, TA-T1, TA-T2) ---
// Nodes = clause ids; an edge runs consumer → producer, negative iff the consumer's body
// position is a NAF item.
pub ghost struct Graph {
    pub nodes: Set<int>,
    pub positive: Set<(int, int)>,
    pub negative: Set<(int, int)>,
}

pub open spec fn edge(g: Graph, u: int, v: int) -> bool {
    g.positive.contains((u, v)) || g.negative.contains((u, v))
}

pub open spec fn graph_wf(g: Graph) -> bool {
    forall|u: int, v: int| edge(g, u, v) ==> g.nodes.contains(u) && g.nodes.contains(v)
}

pub open spec fn forward_closed(g: Graph, s: Set<int>) -> bool {
    forall|u: int, v: int| edge(g, u, v) && s.contains(u) ==> s.contains(v)
}

// Reachability = the least forward-closed set containing u (reflexive).
pub open spec fn reach(g: Graph, u: int) -> Set<int> {
    g.nodes.filter(
        |v: int| forall|s: Set<int>| s.contains(u) && forward_closed(g, s) ==> s.contains(v),
    )
}

pub open spec fn no_negative_cycle(g: Graph) -> bool {
    forall|u: int, v: int| g.negative.contains((u, v)) ==> !reach(g, v).contains(u)
}

pub open spec fn depth_of(g: Graph, u: int) -> nat {
    reach(g, u).len()
}

// D5: a clause rank r ≥ 1, weak along positive edges, strict along negative ones.
pub open spec fn ranked(g: Graph, r: spec_fn(int) -> nat) -> bool {
    &&& forall|u: int| g.nodes.contains(u) ==> #[trigger] r(u) >= 1
    &&& forall|u: int, v: int| #[trigger] g.positive.contains((u, v)) ==> r(u) >= r(v)
    &&& forall|u: int, v: int| #[trigger] g.negative.contains((u, v)) ==> r(u) > r(v)
}

// Every signed dependency between rules maps to an edge between their clause nodes.
pub open spec fn clause_coverage(p: GProgram, g: Graph, origin: Seq<int>) -> bool {
    &&& origin.len() == p.rules.len()
    &&& forall|i: int| 0 <= i < p.rules.len() ==> g.nodes.contains(origin[i])
    &&& forall|i: int, j: int|
        0 <= i < p.rules.len() && 0 <= j < p.rules.len() && p.rules[i].positive.contains(
            p.rules[j].head,
        ) ==> g.positive.contains((origin[i], origin[j]))
    &&& forall|i: int, j: int, n: int, w: int|
        0 <= i < p.rules.len() && 0 <= j < p.rules.len() && 0 <= n < p.rules[i].naf.len() && 0 <= w
            < p.rules[i].naf[n].len() && p.rules[i].naf[n][w].contains(p.rules[j].head)
            ==> g.negative.contains((origin[i], origin[j]))
}

// --- D2's soundness interface (TA-T1, fixpoint soundness, the patient extension) ---
// α = `abs`, F = `f`. F encloses l: every atom of l abstracts into F.
pub open spec fn encloses<A>(l: Set<Term>, abs: spec_fn(Term) -> A, f: ISet<A>) -> bool {
    forall|a: Term| #[trigger] l.contains(a) ==> f.contains(abs(a))
}

// F closed under the abstract transfer: a rule whose built-ins hold + whose schema atoms all
// abstract into F has its head's abstraction in F (facts = the seeds; an instance may
// over-approximate built-ins + NAF).
pub open spec fn abs_closed<A>(p: GProgram, abs: spec_fn(Term) -> A, f: ISet<A>) -> bool {
    forall|i: int|
        #![trigger p.rules[i]]
        0 <= i < p.rules.len() && p.rules[i].builtins && (forall|b: Term| #[trigger]
            p.rules[i].positive.contains(b) ==> f.contains(abs(b))) ==> f.contains(
            abs(p.rules[i].head),
        )
}

// reads(c, positive, x): clause c's body may read abstract atom x with that sign; produces(c, x):
// clause c's head may produce x. Sound = every live instance's schema atoms + its NAF witness atoms
// inside l, by sign; every live instance's head.
pub open spec fn reads_sound<A>(
    p: GProgram,
    l: Set<Term>,
    origin: Seq<int>,
    abs: spec_fn(Term) -> A,
    reads: spec_fn(int, bool, A) -> bool,
) -> bool {
    forall|i: int|
        #![trigger p.rules[i]]
        0 <= i < p.rules.len() && live(p.rules[i], l) ==> {
            &&& forall|b: Term| #[trigger]
                p.rules[i].positive.contains(b) ==> reads(origin[i], true, abs(b))
            &&& forall|n: int, w: int, b: Term|
                0 <= n < p.rules[i].naf.len() && 0 <= w < p.rules[i].naf[n].len()
                    && p.rules[i].naf[n][w].subset_of(l)
                    && #[trigger] p.rules[i].naf[n][w].contains(b) ==> reads(
                    origin[i],
                    false,
                    abs(b),
                )
        }
}

pub open spec fn produces_sound<A>(
    p: GProgram,
    l: Set<Term>,
    origin: Seq<int>,
    abs: spec_fn(Term) -> A,
    produces: spec_fn(int, A) -> bool,
) -> bool {
    forall|j: int|
        #![trigger p.rules[j]]
        0 <= j < p.rules.len() && live(p.rules[j], l) ==> produces(origin[j], abs(p.rules[j].head))
}

// The signed edges F induces: c reads x, d produces x, x ∈ F. Every pair sharing an x needs its
// edge ⇒ a coarse feature-level α demands more edges than a joint-witness relation holds; the
// instance discharges this with A = Term, α = id, F = γ(F♯) + reads/produces = the live relations.
pub open spec fn induced<A>(
    g: Graph,
    f: ISet<A>,
    reads: spec_fn(int, bool, A) -> bool,
    produces: spec_fn(int, A) -> bool,
) -> bool {
    forall|c: int, d: int, x: A, s: bool|
        #![trigger reads(c, s, x), produces(d, x)]
        f.contains(x) && reads(c, s, x) && produces(d, x) ==> if s {
            g.positive.contains((c, d))
        } else {
            g.negative.contains((c, d))
        }
}

// The patient extension: knowledge rules (their grounding over the extended universe) + one fact per
// patient atom.
pub open spec fn extend(k: GProgram, e: Seq<Term>) -> GProgram {
    GProgram {
        atoms: k.atoms.union(e.to_set()),
        rules: k.rules + e.map_values(
            |h: Term|
                Instance { head: h, positive: Set::empty(), naf: Seq::empty(), builtins: true },
        ),
    }
}

// --- clause selection + query relations (TA-T4) ---
pub open spec fn select(p: GProgram, origin: Seq<int>, chosen: Set<int>) -> GProgram {
    GProgram { atoms: p.atoms, rules: p.rules.filter_index(|i: int| chosen.contains(origin[i])) }
}

// The atoms every producer of which is selected.
pub open spec fn atom_slice(p: GProgram, origin: Seq<int>, selected: Set<int>) -> Set<Term> {
    p.atoms.filter(
        |a: Term|
            forall|i: int|
                0 <= i < p.rules.len() && p.rules[i].head == a ==> selected.contains(origin[i]),
    )
}

pub open spec fn reads_inside(r: Instance, s: Set<Term>) -> bool {
    r.positive.subset_of(s) && forall|j: int, k: int|
        0 <= j < r.naf.len() && 0 <= k < r.naf[j].len() ==> r.naf[j][k].subset_of(s)
}

pub open spec fn enumerate(m: Set<Term>, candidates: Set<Term>) -> Set<Term> {
    m.intersect(candidates)
}

pub open spec fn goal_holds(r: Instance, m: Set<Term>) -> bool {
    retained(r, m) && r.positive.subset_of(m)
}

pub open spec fn goal_answers(
    m: Set<Term>,
    domain: Set<int>,
    goals: spec_fn(int) -> Instance,
) -> Set<int> {
    domain.filter(|id: int| goal_holds(goals(id), m))
}

// --- growth layer (D6, TA-T3): typed flow + finite grounding ---
// A value = a scalar or an identity: a constructor symbol (the fixed (Kind, Doc, Sentence, Slot)
// fields; arithmetic outputs = operations too) + its Deps values.
pub ghost enum Value {
    Scalar(int),
    Identity(int, Seq<Value>),
}

pub ghost struct Operation {
    pub symbol: int,
    pub output: int,
    pub inputs: Seq<int>,
}

// Base values + operations (output type ← input types) + the type-flow graph: a growth edge =
// a negative edge output → input (strict), a copy = a positive edge.
pub ghost struct Signature {
    pub base: Set<Value>,
    pub operations: Seq<Operation>,
    pub flow: Graph,
}

pub open spec fn indices(n: nat) -> Set<int> {
    Set::range(0, n as int)
}

pub open spec fn vector_ok<A>(s: Seq<A>, values: Set<A>, n: nat) -> bool {
    s.len() == n && forall|j: int| 0 <= j < s.len() ==> values.contains(s[j])
}

pub open spec fn vectors<A>(values: Set<A>, n: nat) -> Set<Seq<A>>
    decreases n,
{
    if n == 0 {
        Set::empty().insert(Seq::empty())
    } else {
        values.map(
            |last: A| vectors(values, (n - 1) as nat).map(|prefix: Seq<A>| prefix.push(last)),
        ).flatten()
    }
}

pub open spec fn outputs(
    values: Set<Value>,
    operations: Seq<Operation>,
    eval: spec_fn(int, Seq<Value>) -> Value,
) -> Set<Value> {
    indices(operations.len()).map(
        |i: int| vectors(values, operations[i].inputs.len()).map(|args: Seq<Value>| eval(i, args)),
    ).flatten()
}

pub open spec fn universe(
    signature: Signature,
    eval: spec_fn(int, Seq<Value>) -> Value,
    depth: nat,
) -> Set<Value>
    decreases depth,
{
    if depth == 0 {
        signature.base
    } else {
        let previous = universe(signature, eval, (depth - 1) as nat);
        previous.union(outputs(previous, signature.operations, eval))
    }
}

// TA-T3's premise: the flow graph well-formed + without a growth cycle; each operation's inputs
// strictly below its output.
pub open spec fn signature_wf(s: Signature) -> bool {
    &&& graph_wf(s.flow)
    &&& no_negative_cycle(s.flow)
    &&& forall|i: int|
        #![trigger s.operations[i]]
        0 <= i < s.operations.len() ==> {
            let op = s.operations[i];
            &&& s.flow.nodes.contains(op.output)
            &&& forall|j: int|
                0 <= j < op.inputs.len() ==> s.flow.negative.contains((op.output, op.inputs[j]))
        }
}

pub open spec fn type_values(s: Signature, eval: spec_fn(int, Seq<Value>) -> Value, ty: int) -> Set<
    Value,
> {
    universe(s, eval, depth_of(s.flow, ty))
}

pub ghost enum Template {
    Constant(Value),
    Variable(nat),
    Apply(int, Seq<nat>),
}

pub ghost struct GClause {
    pub variables: Seq<int>,
    pub terms: Seq<Template>,
}

pub open spec fn template_wf(s: Signature, c: GClause, t: Template) -> bool {
    match t {
        Template::Constant(v) => s.base.contains(v),
        Template::Variable(v) => v < c.variables.len(),
        Template::Apply(i, deps) => 0 <= i < s.operations.len() && deps.len()
            == s.operations[i].inputs.len() && forall|j: int|
            0 <= j < deps.len() ==> deps[j] < c.variables.len() && c.variables[deps[j] as int]
                == s.operations[i].inputs[j],
    }
}

pub open spec fn clause_wf(s: Signature, c: GClause) -> bool {
    &&& forall|j: int| 0 <= j < c.variables.len() ==> s.flow.nodes.contains(c.variables[j])
    &&& forall|j: int| 0 <= j < c.terms.len() ==> template_wf(s, c, c.terms[j])
}

pub open spec fn valuation_ok(
    s: Signature,
    c: GClause,
    eval: spec_fn(int, Seq<Value>) -> Value,
    valuation: Seq<Value>,
) -> bool {
    valuation.len() == c.variables.len() && forall|j: int|
        0 <= j < valuation.len() ==> type_values(s, eval, c.variables[j]).contains(valuation[j])
}

pub open spec fn substitute(
    t: Template,
    valuation: Seq<Value>,
    eval: spec_fn(int, Seq<Value>) -> Value,
) -> Value {
    match t {
        Template::Constant(v) => v,
        Template::Variable(v) => valuation[v as int],
        Template::Apply(i, deps) => eval(i, deps.map_values(|v: nat| valuation[v as int])),
    }
}

pub open spec fn instantiate(
    c: GClause,
    valuation: Seq<Value>,
    eval: spec_fn(int, Seq<Value>) -> Value,
) -> Seq<Value> {
    c.terms.map_values(|t: Template| substitute(t, valuation, eval))
}

pub open spec fn global_values(s: Signature, eval: spec_fn(int, Seq<Value>) -> Value) -> Set<
    Value,
> {
    universe(s, eval, s.flow.nodes.len())
}

pub open spec fn ground_instances(
    s: Signature,
    clauses: Seq<GClause>,
    eval: spec_fn(int, Seq<Value>) -> Value,
) -> Set<(int, Seq<Value>)> {
    indices(clauses.len()).map(
        |i: int|
            vectors(global_values(s, eval), clauses[i].variables.len()).filter(
                |v: Seq<Value>| valuation_ok(s, clauses[i], eval, v),
            ).map(|v: Seq<Value>| (i, instantiate(clauses[i], v, eval))),
    ).flatten()
}

pub open spec fn all_legal_instances(
    s: Signature,
    clauses: Seq<GClause>,
    eval: spec_fn(int, Seq<Value>) -> Value,
) -> ISet<(int, Seq<Value>)> {
    ISet::new(
        |item: (int, Seq<Value>)|
            exists|v: Seq<Value>|
                0 <= item.0 < clauses.len() && valuation_ok(s, clauses[item.0], eval, v) && item.1
                    == instantiate(clauses[item.0], v, eval),
    )
}

// Positive (envelope) layer with argument structure: flat body goals, heads that may build a
// Skolem identity from Deps variables; derivation depth carries every induction.
pub ghost enum FTerm {
    Constant(Value),
    Variable(nat),
    Construct(int, Seq<nat>),
}

pub ghost struct Goal {
    pub pred: int,
    pub args: Seq<FTerm>,
}

pub ghost struct Rule {
    pub head: Goal,
    pub body: Seq<Goal>,
}

pub ghost struct Fact {
    pub pred: int,
    pub args: Seq<Value>,
}

pub open spec fn value(t: FTerm, val: Seq<Value>) -> Value {
    match t {
        FTerm::Constant(v) => v,
        FTerm::Variable(x) => val[x as int],
        FTerm::Construct(sym, deps) => Value::Identity(
            sym,
            deps.map_values(|x: nat| val[x as int]),
        ),
    }
}

pub open spec fn ground_goal(g: Goal, val: Seq<Value>) -> Fact {
    Fact { pred: g.pred, args: g.args.map_values(|t: FTerm| value(t, val)) }
}

pub open spec fn derived(rules: Seq<Rule>, a: Fact, depth: nat) -> bool
    decreases depth,
{
    if depth == 0 {
        false
    } else {
        exists|i: int, val: Seq<Value>|
            0 <= i < rules.len() && #[trigger] ground_goal(rules[i].head, val) == a && forall|
                j: int,
            |
                #![trigger rules[i].body[j]]
                0 <= j < rules[i].body.len() ==> derived(
                    rules,
                    ground_goal(rules[i].body[j], val),
                    (depth - 1) as nat,
                )
    }
}

pub open spec fn body_derived(rules: Seq<Rule>, i: int, val: Seq<Value>, depth: nat) -> bool {
    forall|j: int|
        #![trigger rules[i].body[j]]
        0 <= j < rules[i].body.len() ==> derived(rules, ground_goal(rules[i].body[j], val), depth)
}

pub open spec fn mentions(t: FTerm, x: nat) -> bool {
    match t {
        FTerm::Constant(_) => false,
        FTerm::Variable(y) => y == x,
        FTerm::Construct(_, deps) => deps.contains(x),
    }
}

pub open spec fn head_var(r: Rule, x: nat) -> bool {
    exists|k: int| 0 <= k < r.head.args.len() && #[trigger] mentions(r.head.args[k], x)
}

pub open spec fn compositional<T>(
    ty: spec_fn(Value) -> T,
    ctor: spec_fn(int, Seq<T>) -> T,
) -> bool {
    forall|sym: int, args: Seq<Value>| #[trigger]
        ty(Value::Identity(sym, args)) == ctor(sym, args.map_values(ty))
}

pub open spec fn term_has<T>(
    types: spec_fn(int, nat) -> Set<T>,
    ty: spec_fn(Value) -> T,
    ctor: spec_fn(int, Seq<T>) -> T,
    i: int,
    t: FTerm,
    c: T,
) -> bool {
    match t {
        FTerm::Constant(v) => c == ty(v),
        FTerm::Variable(x) => types(i, x).contains(c),
        FTerm::Construct(sym, deps) => exists|ts: Seq<T>| #[trigger]
            ctor(sym, ts) == c && ts.len() == deps.len() && forall|d: int|
                0 <= d < deps.len() ==> types(i, deps[d]).contains(ts[d]),
    }
}

// One binder per head variable: the body goal + argument that binds it.
pub open spec fn bound(rules: Seq<Rule>, binder: spec_fn(int, nat) -> (int, int)) -> bool {
    forall|i: int, x: nat|
        0 <= i < rules.len() && #[trigger] head_var(rules[i], x) ==> {
            let j = binder(i, x).0;
            let k = binder(i, x).1;
            &&& 0 <= j < rules[i].body.len()
            &&& 0 <= k < rules[i].body[j].args.len()
            &&& rules[i].body[j].args[k] == FTerm::Variable(x)
        }
}

// may(i, j, q): rule q's head may produce rule i's body goal j; sound over derivable instances.
pub open spec fn may_sound(rules: Seq<Rule>, may: spec_fn(int, int, int) -> bool) -> bool {
    forall|i: int, j: int, q: int, val: Seq<Value>, val2: Seq<Value>|
        0 <= i < rules.len() && 0 <= j < rules[i].body.len() && 0 <= q < rules.len() && (exists|
            d: nat,
        |
            body_derived(rules, i, val, d)) && (exists|d: nat| body_derived(rules, q, val2, d))
            && #[trigger] ground_goal(rules[q].head, val2) == #[trigger] ground_goal(
            rules[i].body[j],
            val,
        ) ==> may(i, j, q)
}

// The source hint: per rule + head variable a type set, closed over every may-producer of its
// binder goal (filtered by `fits`).
pub open spec fn closed_hint<T>(
    rules: Seq<Rule>,
    types: spec_fn(int, nat) -> Set<T>,
    binder: spec_fn(int, nat) -> (int, int),
    may: spec_fn(int, int, int) -> bool,
    ty: spec_fn(Value) -> T,
    ctor: spec_fn(int, Seq<T>) -> T,
    fits: spec_fn(int, nat, T) -> bool,
) -> bool {
    forall|i: int, x: nat, q: int, c: T|
        #![trigger may(i, binder(i, x).0, q), term_has(types, ty, ctor, q, rules[q].head.args[binder(i, x).1], c)]
        0 <= i < rules.len() && head_var(rules[i], x) && 0 <= q < rules.len() && may(
            i,
            binder(i, x).0,
            q,
        ) && binder(i, x).1 < rules[q].head.args.len() && term_has(
            types,
            ty,
            ctor,
            q,
            rules[q].head.args[binder(i, x).1],
            c,
        ) && fits(i, x, c) ==> types(i, x).contains(c)
}

pub open spec fn fits_sound<T>(
    rules: Seq<Rule>,
    fits: spec_fn(int, nat, T) -> bool,
    ty: spec_fn(Value) -> T,
) -> bool {
    forall|i: int, val: Seq<Value>, x: nat, d: nat|
        #![trigger body_derived(rules, i, val, d), fits(i, x, ty(val[x as int]))]
        0 <= i < rules.len() && body_derived(rules, i, val, d) && head_var(rules[i], x) ==> fits(
            i,
            x,
            ty(val[x as int]),
        )
}

pub open spec fn growth_edge<T>(
    rules: Seq<Rule>,
    types: spec_fn(int, nat) -> Set<T>,
    ctor: spec_fn(int, Seq<T>) -> T,
    u: T,
    v: T,
) -> bool {
    exists|i: int, k: int, ts: Seq<T>, d: int|
        #![trigger rules[i].head.args[k], ts[d]]
        0 <= i < rules.len() && 0 <= k < rules[i].head.args.len() && match rules[i].head.args[k] {
            FTerm::Construct(sym, deps) => {
                &&& ts.len() == deps.len()
                &&& forall|e: int| 0 <= e < deps.len() ==> types(i, deps[e]).contains(ts[e])
                &&& u == ctor(sym, ts)
                &&& 0 <= d < deps.len()
                &&& v == ts[d]
            },
            _ => false,
        }
}

// --- MC bridges (TA-MCBRIDGE, TA-QBRIDGE, TA-SELIDS) ---
pub open spec fn naf_item(it: BodyItem) -> bool {
    it is Naf
}

pub open spec fn item_lit(it: BodyItem) -> Term {
    match it {
        BodyItem::Pos(l) => l,
        BodyItem::Naf(_) => Term::Nil,
    }
}

pub open spec fn item_goals(it: BodyItem) -> Seq<Term> {
    match it {
        BodyItem::Pos(_) => Seq::empty(),
        BodyItem::Naf(gs) => gs,
    }
}

// Clause c under θ: its positive literals applied (body order); their schema atoms + the
// built-ins' truth, each literal classified after θ as `model::holds` classifies it.
pub open spec fn pos_lits(c: DocClause, th: Map<nat, Term>) -> Seq<Term> {
    c.body.filter(|it: BodyItem| it is Pos).map_values(
        |it: BodyItem| crate::model::apply(item_lit(it), th),
    )
}

pub open spec fn body_atoms(c: DocClause, th: Map<nat, Term>) -> Set<Term> {
    pos_lits(c, th).filter(|a: Term| !crate::model::builtin(a)).to_set()
}

pub open spec fn builtins_hold(c: DocClause, th: Map<nat, Term>) -> bool {
    forall|k: int|
        #![trigger pos_lits(c, th)[k]]
        0 <= k < pos_lits(c, th).len() && crate::model::builtin(pos_lits(c, th)[k])
            ==> crate::model::holds(ISet::empty(), pos_lits(c, th)[k])
}

pub open spec fn naf_items(c: DocClause) -> Seq<Seq<Term>> {
    c.body.filter(|it: BodyItem| naf_item(it)).map_values(|it: BodyItem| item_goals(it))
}

// σ = a witness valuation of NAF conjunction gs under θ: the instance ground + well-formed, its
// built-ins true; its witness = the instance's schema atoms.
pub open spec fn naf_candidate(gs: Seq<Term>, th: Map<nat, Term>, s: Map<nat, Term>) -> bool {
    let w = crate::model::apply_all(crate::model::apply_all(gs, th), s);
    &&& ground_all(w)
    &&& wf_terms(w)
    &&& forall|k: int|
        0 <= k < w.len() && crate::model::builtin(w[k]) ==> crate::model::holds(
            ISet::empty(),
            #[trigger] w[k],
        )
}

pub open spec fn naf_atoms(gs: Seq<Term>, th: Map<nat, Term>, s: Map<nat, Term>) -> Set<Term> {
    crate::model::apply_all(crate::model::apply_all(gs, th), s).filter(
        |t: Term| !crate::model::builtin(t),
    ).to_set()
}

// An item's witnesses = exactly the candidate witnesses inside `atoms`.
pub open spec fn naf_item_ok(
    item: Seq<Set<Term>>,
    gs: Seq<Term>,
    th: Map<nat, Term>,
    atoms: Set<Term>,
) -> bool {
    forall|w: Set<Term>| #[trigger]
        item.contains(w) <==> (w.subset_of(atoms) && exists|s: Map<nat, Term>| #[trigger]
            naf_candidate(gs, th, s) && w == naf_atoms(gs, th, s))
}

// r = the instance of model clause c under θ, NAF witnesses inside `atoms`.
pub open spec fn instance_ok(
    r: Instance,
    c: DocClause,
    th: Map<nat, Term>,
    atoms: Set<Term>,
) -> bool {
    &&& r.head == crate::model::apply(c.head, th)
    &&& r.positive == body_atoms(c, th)
    &&& r.builtins == builtins_hold(c, th)
    &&& r.naf.len() == naf_items(c).len()
    &&& forall|j: int|
        #![trigger r.naf[j]]
        0 <= j < r.naf.len() ==> naf_item_ok(r.naf[j], naf_items(c)[j], th, atoms)
}

// The model-level positive envelope: the least set closed under every instance of an active
// clause whose built-ins hold + whose schema atoms lie in it (NAF dropped).
pub open spec fn model_env_closed(p: crate::model::Program, x: ISet<Term>) -> bool {
    forall|ci: int, th: Map<nat, Term>| #[trigger]
        crate::model::instance_of(p, ci, th) && builtins_hold(p.clauses[ci], th) && body_atoms(
            p.clauses[ci],
            th,
        ).to_iset().subset_of(x) ==> x.contains(crate::model::apply(p.clauses[ci].head, th))
}

pub open spec fn model_envelope(p: crate::model::Program) -> ISet<Term> {
    ISet::new(|a: Term| forall|x: ISet<Term>| model_env_closed(p, x) ==> #[trigger] x.contains(a))
}

// (g, origin, vals) grounds p: each rule = the instance of an active clause under its valuation;
// every instance live in p's envelope (built-ins hold, schema atoms inside it) appears; g's atoms
// hold the envelope (all-reference envelope inclusion).
pub open spec fn grounds(
    p: crate::model::Program,
    g: GProgram,
    origin: Seq<int>,
    vals: Seq<Map<nat, Term>>,
) -> bool {
    &&& origin.len() == g.rules.len()
    &&& vals.len() == g.rules.len()
    &&& model_envelope(p).subset_of(g.atoms.to_iset())
    &&& forall|i: int|
        #![trigger g.rules[i]]
        0 <= i < g.rules.len() ==> crate::model::instance_of(p, origin[i], vals[i]) && instance_ok(
            g.rules[i],
            p.clauses[origin[i]],
            vals[i],
            g.atoms,
        )
    &&& forall|ci: int, th: Map<nat, Term>| #[trigger]
        crate::model::instance_of(p, ci, th) && builtins_hold(p.clauses[ci], th) && body_atoms(
            p.clauses[ci],
            th,
        ).to_iset().subset_of(model_envelope(p)) ==> exists|i: int|
            0 <= i < g.rules.len() && origin[i] == ci && #[trigger] vals[i] == th
}

// The question's valuations, indexed: each id a valuation of `question_clause(q)` with its goal
// instance over m; complete = every valuation whose goals hold in m appears.
pub open spec fn grounds_question(
    q: crate::model::Question,
    m: Set<Term>,
    domain: Set<int>,
    vals: spec_fn(int) -> Map<nat, Term>,
    goals: spec_fn(int) -> Instance,
) -> bool {
    &&& forall|id: int| #[trigger]
        domain.contains(id) ==> crate::model::valuation(crate::model::question_clause(q), vals(id))
            && instance_ok(goals(id), crate::model::question_clause(q), vals(id), m)
    &&& forall|th: Map<nat, Term>| #[trigger]
        crate::model::valuation(crate::model::question_clause(q), th) && crate::model::body_holds(
            m.to_iset(),
            m.to_iset(),
            crate::model::question_clause(q),
            th,
        ) ==> exists|id: int| #[trigger] domain.contains(id) && vals(id) == th
}

pub open spec fn chosen_ids(chosen: Set<int>) -> ISet<nat> {
    ISet::new(|n: nat| chosen.contains(n as int))
}

// --- D1(a): the core's first-line refusal variants (stderr line 1 = `replay::error_line`) ---
// Every index 0-based: a clause = its docid + its ordinal among its document's `replay::db_of`
// entries, its two records included (mc D9's admission item); a body position indexes
// `DocClause.body` as written: `Item(i)` = positive item i, `Naf(i, j)` = goal j inside NAF item i;
// a source variable prints as its letter in the reading (`v1text::read_v1`) = the document's own
// spelling of every variable occurring twice or more (a source variable always does; a `_`
// singleton reads as its position's letter). A cycle witness = `witness_shape`. The amendment may
// add evidence-protocol first-line variants beside these, never changing them; later stderr
// lines = its per-edge justification alone.
pub ghost struct ClauseRef {
    pub docid: Seq<u8>,
    pub ordinal: nat,
}

pub ghost enum Position {
    Item(nat),
    Naf(nat, nat),
}

pub ghost struct WEdge {
    pub consumer: ClauseRef,
    pub position: Position,
    pub producer: ClauseRef,
    pub negative: bool,
}

pub ghost struct WStep {
    pub clause: ClauseRef,
    pub position: Position,
    pub sources: Seq<nat>,
}

pub ghost enum Refusal {
    Admission(bool, ClauseRef),  // true = shape (mc G1), false = left-to-right safety
    NamespaceCollision(ClauseRef),
    NegativeCycle(Seq<WEdge>),
    GrowthCycle(Seq<WStep>),
}

pub open spec fn clause_lt(a: ClauseRef, b: ClauseRef) -> bool {
    term_lt(clause_term(a), clause_term(b))
}

// A negative-cycle witness: closed (each producer = the next consumer, cyclically), ≥ 1 negative
// edge, simple (each clause once as a consumer), starting at its least consumer (docid, then
// ordinal); which cycle stays the analysis's choice (D5), its rotation does not.
pub open spec fn edges_shape(es: Seq<WEdge>) -> bool {
    &&& es.len() >= 1
    &&& forall|k: int|
        #![trigger es[k]]
        0 <= k < es.len() ==> es[k].producer == es[(k + 1) % (es.len() as int)].consumer
    &&& exists|k: int| 0 <= k < es.len() && #[trigger] es[k].negative
    &&& forall|k: int, m: int|
        0 <= k < m < es.len() ==> #[trigger] es[k].consumer != #[trigger] es[m].consumer
    &&& forall|k: int| 1 <= k < es.len() ==> clause_lt(es[0].consumer, #[trigger] es[k].consumer)
}

// A growth-cycle witness: simple (each clause once), starting at its least clause.
pub open spec fn steps_shape(ss: Seq<WStep>) -> bool {
    &&& ss.len() >= 1
    &&& forall|k: int, m: int|
        0 <= k < m < ss.len() ==> #[trigger] ss[k].clause != #[trigger] ss[m].clause
    &&& forall|k: int| 1 <= k < ss.len() ==> clause_lt(ss[0].clause, #[trigger] ss[k].clause)
}

pub open spec fn witness_shape(r: Refusal) -> bool {
    match r {
        Refusal::NegativeCycle(es) => edges_shape(es),
        Refusal::GrowthCycle(ss) => steps_shape(ss),
        _ => true,
    }
}

pub ghost enum Resource {
    Deadline,
    Memory,
    TermSize,
    NumberSize,
}

pub open spec fn clause_term(c: ClauseRef) -> Term {
    Term::Comp(ascii("clause"@), seq![Term::Atom(c.docid), Term::Int(c.ordinal as int)])
}

pub open spec fn position_term(p: Position) -> Term {
    match p {
        Position::Item(i) => Term::Comp(ascii("item"@), seq![Term::Int(i as int)]),
        Position::Naf(i, j) => Term::Comp(
            ascii("naf"@),
            seq![Term::Int(i as int), Term::Int(j as int)],
        ),
    }
}

pub open spec fn edge_term(e: WEdge) -> Term {
    Term::Comp(
        ascii("edge"@),
        seq![
            clause_term(e.consumer),
            position_term(e.position),
            clause_term(e.producer),
            atom(
                if e.negative {
                    "neg"@
                } else {
                    "pos"@
                },
            ),
        ],
    )
}

pub open spec fn step_term(s: WStep) -> Term {
    Term::Comp(
        ascii("step"@),
        seq![
            clause_term(s.clause),
            position_term(s.position),
            list_term(s.sources.map_values(|x: nat| Term::Var(x))),
        ],
    )
}

pub open spec fn refusal_term(r: Refusal) -> Term {
    match r {
        Refusal::Admission(shape, c) => Term::Comp(
            ascii("admission"@),
            seq![
                atom(
                    if shape {
                        "shape"@
                    } else {
                        "safety"@
                    },
                ),
                clause_term(c),
            ],
        ),
        Refusal::NamespaceCollision(c) => Term::Comp(
            ascii("namespace_collision"@),
            seq![clause_term(c)],
        ),
        Refusal::NegativeCycle(es) => Term::Comp(
            ascii("negative_cycle"@),
            seq![list_term(es.map_values(|e: WEdge| edge_term(e)))],
        ),
        Refusal::GrowthCycle(ss) => Term::Comp(
            ascii("growth_cycle"@),
            seq![list_term(ss.map_values(|s: WStep| step_term(s)))],
        ),
    }
}

pub open spec fn resource_term(k: Resource) -> Term {
    Term::Comp(
        ascii("resource"@),
        seq![
            atom(
                match k {
                    Resource::Deadline => "deadline"@,
                    Resource::Memory => "memory"@,
                    Resource::TermSize => "term_size"@,
                    Resource::NumberSize => "number_size"@,
                },
            ),
        ],
    )
}

// Refused: rc 1, stderr line 1 = error_line("proof", detail). Indeterminate: rc 3, stderr line 1 =
// error_line("indeterminate", resource(kind)).
pub open spec fn refused(r: Refusal) -> Out {
    proof_fail(refusal_term(r))
}

pub open spec fn indeterminate(k: Resource) -> Out {
    reject(3, "indeterminate"@, resource_term(k))
}

} // verus!
