use crate::emit::*;
use crate::model::*;
use crate::replay::*;
use crate::term::*;
use crate::v1text::*;
use vstd::prelude::*;

verus! {

// Theorem vocabulary (contract.rs `whole_denial`): one stated denied box, a condition on it + when a stated record is met.
// --- the stated box ---
// r stands directly in box v: v is its context. The extent counts the others, itself apart.
pub open spec fn in_box(r: Term, v: Term) -> bool {
    match r {
        Term::Comp(f, a) => a.len() > 0 && a[0] == v && f != ascii("guideline_extent"@),
        _ => false,
    }
}

// Two records of one predicate that agree on their first `keys` arguments are one record.
pub open spec fn one_each(rs: Set<Term>, name: Seq<char>, arity: nat, keys: nat) -> bool {
    forall|r: Term, q: Term|
        #![trigger rs.contains(r), rs.contains(q)]
        rs.contains(r) && rs.contains(q) && is_comp(r, name, arity) && is_comp(q, name, arity) && (
        forall|k: int| 0 <= k < keys ==> arg(r, k) == arg(q, k)) ==> r == q
}

// t has a record of this predicate in rs (context first, the thing second).
pub open spec fn has_record(rs: Set<Term>, name: Seq<char>, arity: nat, t: Term) -> bool {
    exists|r: Term| #[trigger] rs.contains(r) && is_comp(r, name, arity) && arg(r, 1) == t
}

// What one statement writes in one box: a thing has one noun with its class, one amount, at most
// one unit record; an event one verb, one referent a place; a thing with an amount has its noun; a
// thing has a unit record exactly where its noun is a time unit of the composition (`units`).
pub open spec fn coherent(rs: Set<Term>, units: ISet<Term>) -> bool {
    &&& one_each(rs, "guideline_entity"@, 4, 2)
    &&& one_each(rs, "guideline_cardinality"@, 5, 2)
    &&& one_each(rs, "guideline_unit"@, 3, 2)
    &&& one_each(rs, "guideline_event"@, 3, 2)
    &&& one_each(rs, "guideline_arg"@, 4, 3)
    &&& forall|r: Term| #[trigger]
        rs.contains(r) && is_comp(r, "guideline_cardinality"@, 5) ==> has_record(
            rs,
            "guideline_entity"@,
            4,
            arg(r, 1),
        )
    &&& forall|r: Term| #[trigger]
        rs.contains(r) && is_comp(r, "guideline_entity"@, 4) ==> (units.contains(arg(r, 2))
            <==> has_record(rs, "guideline_unit"@, 3, arg(r, 1)))
}

pub open spec fn extent_record(v: Term, n: int) -> Term {
    lit("guideline_extent"@, seq![v, Term::Int(n)])
}

// Box v as interpretation i holds it: rs = its records, no more of them than its extent states.
pub open spec fn stated_box(i: ISet<Term>, v: Term, rs: Set<Term>, units: ISet<Term>) -> bool {
    &&& forall|r: Term| #[trigger] rs.contains(r) <==> i.contains(r) && in_box(r, v)
    &&& forall|n: int| i.contains(#[trigger] extent_record(v, n)) ==> rs.len() <= n
    &&& coherent(rs, units)
}

// --- the condition ---
// Functors that the passes after the scope's own mint: no scope item carries one.
pub open spec fn later_pass(f: Seq<u8>) -> bool {
    ||| f == ascii("$guideline_extent"@)
    ||| f == ascii("$guideline_bound"@)
    ||| f == ascii("$guideline_measure"@)
    ||| f == ascii("$guideline_scaled"@)
    ||| f == ascii("$guideline_amount"@)
}

// Slots that hold a unit word; the thing it measures stands in the slot before.
pub open spec fn unit_word(f: Seq<u8>, k: int) -> bool {
    ||| k == 1 && f == ascii("$guideline_unit"@)
    ||| k == 2 && (f == ascii("$guideline_recurrence"@) || f == ascii(
        "$guideline_recurrence_window"@,
    ))
    ||| k == 3 && f == ascii("$guideline_interval"@)
    ||| k == 5 && f == ascii("$guideline_recurrence_window"@)
}

// Slots that hold a word; every other slot names a thing or an event.
pub open spec fn word(f: Seq<u8>, k: int) -> bool {
    ||| unit_word(f, k)
    ||| k >= 1 && (f == ascii("object"@) || f == ascii("property"@) || f == ascii(
        "$guideline_qualifier"@,
    ))
    ||| k == 1 && (f == ascii("predicate"@) || f == ascii("modifier_pp"@) || f == ascii(
        "$guideline_interval"@,
    ) || f == ascii("$guideline_order"@))
    ||| (k == 1 || k == 2) && f == ascii("$guideline_grade"@)
    ||| k == 3 && f == ascii("$guideline_frequency"@)
}

// it = the unit record of thing x in box b.
pub open spec fn unit_item(it: Item, b: Term, x: Term) -> bool {
    it matches Item::Anch(c, inner) && c == b && is_comp(inner, "$guideline_unit"@, 2) && arg(
        inner,
        0,
    ) == x
}

// One condition of box b as the scope's passes leave it: words are ground, a unit word is the unit
// of a thing of the same box, a thing whose noun is a time unit has its unit record there, and only
// such a thing is compared across units (`times` = those of the whole rule body).
pub open spec fn given(
    items: Seq<Item>,
    b: Term,
    times: Seq<Term>,
    units: ISet<Term>,
    inner: Term,
) -> bool {
    match inner {
        Term::Comp(f, a) => {
            &&& !later_pass(f)
            &&& forall|k: int|
                0 <= k < a.len() ==> ground(#[trigger] a[k]) || a[k] is Var && !word(f, k)
            &&& forall|k: int|
                0 < k < a.len() && unit_word(f, k) ==> obj_of(items, b, a[k - 1]) is Some
                    && unit_of(items, a[k - 1]) == Option::Some(#[trigger] a[k])
            &&& is_comp(inner, "object"@, 6) ==> {
                &&& times.contains(a[0]) ==> units.contains(a[1])
                &&& units.contains(a[1]) ==> exists|k: int|
                    0 <= k < items.len() && unit_item(#[trigger] items[k], b, a[0])
            }
        },
        _ => false,
    }
}

// b = a denied box of the scope, each condition in it as given.
pub open spec fn denied_condition(
    items: Seq<Item>,
    b: Term,
    times: Seq<Term>,
    units: ISet<Term>,
) -> bool {
    &&& exists|e: int|
        0 <= e < items.len() && denied_box(items, #[trigger] items[e]) && items[e]->Op_2 == b
    &&& forall|k: int|
        0 <= k < items.len() && stands_in(#[trigger] items[k], b) && items[k] is Anch ==> given(
            items,
            b,
            times,
            units,
            items[k]->Anch_1,
        )
}

// --- the claim ---
// Goal j = a goal on box b that reads r.
pub open spec fn reads(goals: Seq<BodyItem>, b: Term, th: Map<nat, Term>, j: int, r: Term) -> bool {
    0 <= j < goals.len() && goals[j] is Pos && arg(goals[j]->Pos_0, 0) == b && apply(
        goals[j]->Pos_0,
        th,
    ) == r
}

// The condition on box b meets r: one of its goals reads r. A bounded time quantity asks for its
// amount across units, so it names no noun: its goal on the amount meets the thing's noun too.
pub open spec fn met(
    goals: Seq<BodyItem>,
    b: Term,
    th: Map<nat, Term>,
    units: ISet<Term>,
    r: Term,
) -> bool {
    ||| exists|j: int| reads(goals, b, th, j, r)
    ||| is_comp(r, "guideline_entity"@, 4) && units.contains(arg(r, 2)) && exists|j: int, q: Term|
     #[trigger]
        reads(goals, b, th, j, q) && is_comp(q, "guideline_cardinality"@, 5) && arg(q, 1) == arg(
            r,
            1,
        )
}

} // verus!
