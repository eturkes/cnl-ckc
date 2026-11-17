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

// Witness introduction inside the generic context (keeps the trigger's term
// shape for every instantiation of T).
pub proof fn construct_has<T>(
    types: spec_fn(int, nat) -> Set<T>,
    ty: spec_fn(Value) -> T,
    ctor: spec_fn(int, Seq<T>) -> T,
    i: int,
    sym: int,
    deps: Seq<nat>,
    ts: Seq<T>,
)
    requires
        ts.len() == deps.len(),
        forall|d: int| 0 <= d < deps.len() ==> types(i, deps[d]).contains(ts[d]),
    ensures
        term_has(types, ty, ctor, i, FTerm::Construct(sym, deps), ctor(sym, ts)),
{
    let t = FTerm::Construct(sym, deps);
    assert(t->Construct_0 == sym && t->Construct_1 == deps);
}

pub open spec fn no_filter<T>() -> spec_fn(int, nat, T) -> bool {
    |i: int, x: nat, c: T| true
}

pub proof fn term_sound<T>(
    types: spec_fn(int, nat) -> Set<T>,
    ty: spec_fn(Value) -> T,
    ctor: spec_fn(int, Seq<T>) -> T,
    q: int,
    val: Seq<Value>,
    t: FTerm,
)
    requires
        compositional(ty, ctor),
        forall|x: nat| #[trigger] mentions(t, x) ==> types(q, x).contains(ty(val[x as int])),
    ensures
        term_has(types, ty, ctor, q, t, ty(value(t, val))),
{
    match t {
        FTerm::Constant(v) => {},
        FTerm::Variable(x) => {
            assert(mentions(t, x));
        },
        FTerm::Construct(sym, deps) => {
            let args = deps.map_values(|x: nat| val[x as int]);
            let ts = args.map_values(ty);
            assert(ty(Value::Identity(sym, args)) == ctor(sym, ts));
            assert forall|d: int| 0 <= d < deps.len() implies types(q, deps[d]).contains(ts[d]) by {
                assert(deps.contains(deps[d]));
                assert(mentions(t, deps[d]));
            }
        },
    }
}

// Forwarding soundness: in every derivable instance, each head variable's
// value has a hinted type. Induction on derivation depth through binders,
// copies (Variable heads) + constructors; no finite universe is used.
pub proof fn hint_sound<T>(
    rules: Seq<Rule>,
    types: spec_fn(int, nat) -> Set<T>,
    binder: spec_fn(int, nat) -> (int, int),
    may: spec_fn(int, int, int) -> bool,
    ty: spec_fn(Value) -> T,
    ctor: spec_fn(int, Seq<T>) -> T,
    fits: spec_fn(int, nat, T) -> bool,
    depth: nat,
)
    requires
        compositional(ty, ctor),
        bound(rules, binder),
        may_sound(rules, may),
        fits_sound(rules, fits, ty),
        closed_hint(rules, types, binder, may, ty, ctor, fits),
    ensures
        forall|i: int, val: Seq<Value>, x: nat|
            0 <= i < rules.len() && body_derived(rules, i, val, depth) && head_var(rules[i], x)
                ==> #[trigger] types(i, x).contains(ty(val[x as int])),
    decreases depth,
{
    assert forall|i: int, val: Seq<Value>, x: nat|
        0 <= i < rules.len() && body_derived(rules, i, val, depth) && head_var(
            rules[i],
            x,
        ) implies #[trigger] types(i, x).contains(ty(val[x as int])) by {
        let j = binder(i, x).0;
        let k = binder(i, x).1;
        let a = ground_goal(rules[i].body[j], val);
        assert(rules[i].body[j] == rules[i].body[j]);
        assert(derived(rules, a, depth));
        let (q, val2) = choose|q: int, val2: Seq<Value>|
            0 <= q < rules.len() && #[trigger] ground_goal(rules[q].head, val2) == a && forall|
                jj: int,
            |
                #![trigger rules[q].body[jj]]
                0 <= jj < rules[q].body.len() ==> derived(
                    rules,
                    ground_goal(rules[q].body[jj], val2),
                    (depth - 1) as nat,
                );
        let previous = (depth - 1) as nat;
        assert(body_derived(rules, q, val2, previous));
        hint_sound(rules, types, binder, may, ty, ctor, fits, previous);
        let t = rules[q].head.args[k];
        assert(a.args.len() == rules[i].body[j].args.len());
        assert(ground_goal(rules[q].head, val2).args.len() == rules[q].head.args.len());
        assert forall|y: nat| #[trigger] mentions(t, y) implies types(q, y).contains(
            ty(val2[y as int]),
        ) by {
            assert(head_var(rules[q], y));
        }
        term_sound(types, ty, ctor, q, val2, t);
        assert(ground_goal(rules[q].head, val2).args[k] == value(t, val2));
        assert(a.args[k] == value(rules[i].body[j].args[k], val));
        assert(value(t, val2) == val[x as int]);
        assert(may(i, j, q));
        assert(fits(i, x, ty(val[x as int])));
    }
}

// The k1/forwarding coverage lemma: every concrete growth dependency of a
// derivable instance (constructor output -> one Deps input) is a refined edge
// the checker enumerates from a closed hint.
pub proof fn growth_covered<T>(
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
    hint_sound(rules, types, binder, may, ty, ctor, fits, depth);
    let args = deps.map_values(|x: nat| val[x as int]);
    let ts = args.map_values(ty);
    assert forall|d: int| 0 <= d < deps.len() implies types(i, deps[d]).contains(ts[d]) by {
        assert(deps.contains(deps[d]));
        assert(mentions(rules[i].head.args[k], deps[d]));
        assert(head_var(rules[i], deps[d]));
    }
    assert(ty(Value::Identity(sym, args)) == ctor(sym, ts));
    assert(ts[e] == ty(val[deps[e] as int]));
}

} // verus!
