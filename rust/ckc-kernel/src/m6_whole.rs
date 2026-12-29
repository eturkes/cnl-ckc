// Contract wdt: the whole-denial theorem. Each item that stands in a denied box meets as many
// records as the box's extent counts for it, no two items one record.
#[cfg(verus_keep_ghost)]
use ckc_spec::denial::*;
use ckc_spec::emit::Item;
#[cfg(verus_keep_ghost)]
use ckc_spec::emit::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::replay::*;
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::*;
use ckc_spec::v1text::BodyItem;
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::*;
use vstd::prelude::*;

verus! {

// The theorem's variables.
pub ghost struct Den {
    pub items: Seq<Item>,
    pub out: Seq<Item>,
    pub body: Seq<Item>,
    pub b: Term,
    pub cb: nat,
    pub map: Seq<(Term, Term)>,
    pub sko: Seq<(Term, Term)>,
    pub goals: Seq<BodyItem>,
    pub th: Map<nat, Term>,
    pub i: ISet<Term>,
    pub rs: Set<Term>,
    pub units: ISet<Term>,
}

// Its premises, the refusal unfolded.
spec fn ok(d: Den) -> bool {
    &&& d.out == extended(d.items, d.items)
    &&& !coinciding(d.items, d.b)
    &&& forall|k: int| 0 <= k < d.out.len() ==> d.body.contains(#[trigger] d.out[k])
    &&& denied_condition(d.items, d.b, time_refs(d.body), d.units)
    &&& expand(compared(d.body, d.cb), d.map, d.sko) == Result::<Seq<BodyItem>, Term>::Ok(d.goals)
    &&& forall|j: int|
        0 <= j < d.goals.len() && #[trigger] d.goals[j] is Pos ==> holds(
            d.i,
            apply(d.goals[j]->Pos_0, d.th),
        )
    &&& stated_box(d.i, apply(d.b, d.th), d.rs, d.units)
}

// --- names ---
spec fn tagged(n: Seq<u8>, len: nat, a: u8, b: u8) -> bool {
    n.len() == len && n[10] == a && n[11] == b
}

proof fn record_names()
    ensures
        tagged(ascii("guideline_entity"@), 16, 101, 110),
        tagged(ascii("guideline_extent"@), 16, 101, 120),
        tagged(ascii("guideline_cardinality"@), 21, 99, 97),
        tagged(ascii("guideline_event"@), 15, 101, 118),
        tagged(ascii("guideline_arg"@), 13, 97, 114),
        tagged(ascii("guideline_pp"@), 12, 112, 112),
        tagged(ascii("guideline_property"@), 18, 112, 114),
        tagged(ascii("guideline_interval"@), 18, 105, 110),
        tagged(ascii("guideline_operator"@), 18, 111, 112),
        tagged(ascii("guideline_quotient"@), 18, 113, 117),
        tagged(ascii("guideline_recurrence"@), 20, 114, 101),
        tagged(ascii("guideline_preference"@), 20, 112, 114),
        tagged(ascii("guideline_frequency"@), 19, 102, 114),
        tagged(ascii("guideline_qualifier"@), 19, 113, 117),
        tagged(ascii("guideline_satisfies"@), 19, 115, 97),
        tagged(ascii("guideline_order"@), 15, 111, 114),
        tagged(ascii("guideline_range"@), 15, 114, 97),
        tagged(ascii("guideline_grade"@), 15, 103, 114),
        tagged(ascii("guideline_recurrence_window"@), 27, 114, 101),
        tagged(ascii("guideline_unit"@), 14, 117, 110),
        tagged(ascii("guideline_product"@), 17, 112, 114),
{
    reveal_strlit("guideline_entity");
    reveal_strlit("guideline_extent");
    reveal_strlit("guideline_cardinality");
    reveal_strlit("guideline_event");
    reveal_strlit("guideline_arg");
    reveal_strlit("guideline_pp");
    reveal_strlit("guideline_property");
    reveal_strlit("guideline_interval");
    reveal_strlit("guideline_operator");
    reveal_strlit("guideline_quotient");
    reveal_strlit("guideline_recurrence");
    reveal_strlit("guideline_preference");
    reveal_strlit("guideline_frequency");
    reveal_strlit("guideline_qualifier");
    reveal_strlit("guideline_satisfies");
    reveal_strlit("guideline_order");
    reveal_strlit("guideline_range");
    reveal_strlit("guideline_grade");
    reveal_strlit("guideline_recurrence_window");
    reveal_strlit("guideline_unit");
    reveal_strlit("guideline_product");
}

spec fn dollar(n: Seq<u8>, len: nat, a: u8, b: u8) -> bool {
    n.len() == len && n[0] == 36 && n[11] == a && n[12] == b
}

proof fn item_names()
    ensures
        ascii("object"@).len() == 6,
        ascii("predicate"@).len() == 9,
        ascii("modifier_pp"@).len() == 11,
        ascii("property"@).len() == 8,
        ascii("formula"@).len() == 7,
        dollar(ascii("$guideline_extent"@), 17, 101, 120),
        dollar(ascii("$guideline_interval"@), 19, 105, 110),
        dollar(ascii("$guideline_recurrence"@), 21, 114, 101),
        dollar(ascii("$guideline_preference"@), 21, 112, 114),
        dollar(ascii("$guideline_frequency"@), 20, 102, 114),
        dollar(ascii("$guideline_qualifier"@), 20, 113, 117),
        dollar(ascii("$guideline_order"@), 16, 111, 114),
        dollar(ascii("$guideline_range"@), 16, 114, 97),
        dollar(ascii("$guideline_grade"@), 16, 103, 114),
        dollar(ascii("$guideline_bound"@), 16, 98, 111),
        dollar(ascii("$guideline_recurrence_window"@), 28, 114, 101),
        dollar(ascii("$guideline_unit"@), 15, 117, 110),
        dollar(ascii("$guideline_measure"@), 18, 109, 101),
        dollar(ascii("$guideline_scaled"@), 17, 115, 99),
        dollar(ascii("$guideline_amount"@), 17, 97, 109),
{
    reveal_strlit("object");
    reveal_strlit("predicate");
    reveal_strlit("modifier_pp");
    reveal_strlit("property");
    reveal_strlit("formula");
    reveal_strlit("$guideline_extent");
    reveal_strlit("$guideline_interval");
    reveal_strlit("$guideline_recurrence");
    reveal_strlit("$guideline_preference");
    reveal_strlit("$guideline_frequency");
    reveal_strlit("$guideline_qualifier");
    reveal_strlit("$guideline_order");
    reveal_strlit("$guideline_range");
    reveal_strlit("$guideline_grade");
    reveal_strlit("$guideline_bound");
    reveal_strlit("$guideline_recurrence_window");
    reveal_strlit("$guideline_unit");
    reveal_strlit("$guideline_measure");
    reveal_strlit("$guideline_scaled");
    reveal_strlit("$guideline_amount");
}

// The record that a condition of one literal states.
spec fn rec(f: Seq<u8>) -> Seq<u8> {
    if f == ascii("modifier_pp"@) {
        ascii("guideline_pp"@)
    } else if f == ascii("property"@) {
        ascii("guideline_property"@)
    } else if f == ascii("$guideline_interval"@) {
        ascii("guideline_interval"@)
    } else if f == ascii("$guideline_recurrence"@) {
        ascii("guideline_recurrence"@)
    } else if f == ascii("$guideline_frequency"@) {
        ascii("guideline_frequency"@)
    } else if f == ascii("$guideline_order"@) {
        ascii("guideline_order"@)
    } else if f == ascii("$guideline_range"@) {
        ascii("guideline_range"@)
    } else if f == ascii("$guideline_recurrence_window"@) {
        ascii("guideline_recurrence_window"@)
    } else if f == ascii("$guideline_grade"@) {
        ascii("guideline_grade"@)
    } else if f == ascii("$guideline_preference"@) {
        ascii("guideline_preference"@)
    } else if f == ascii("$guideline_qualifier"@) {
        ascii("guideline_qualifier"@)
    } else {
        ascii("guideline_unit"@)
    }
}

spec fn single(f: Seq<u8>) -> bool {
    ||| f == ascii("modifier_pp"@)
    ||| f == ascii("property"@)
    ||| f == ascii("$guideline_interval"@)
    ||| f == ascii("$guideline_recurrence"@)
    ||| f == ascii("$guideline_frequency"@)
    ||| f == ascii("$guideline_order"@)
    ||| f == ascii("$guideline_range"@)
    ||| f == ascii("$guideline_recurrence_window"@)
    ||| f == ascii("$guideline_grade"@)
    ||| f == ascii("$guideline_preference"@)
    ||| f == ascii("$guideline_qualifier"@)
    ||| f == ascii("$guideline_unit"@)
}

proof fn rec_inj(f: Seq<u8>, g: Seq<u8>)
    requires
        single(f),
        single(g),
        rec(f) == rec(g),
    ensures
        f == g,
{
    record_names();
    item_names();
}

spec fn plural(n: Seq<u8>) -> bool {
    ||| n == ascii("guideline_entity"@)
    ||| n == ascii("guideline_cardinality"@)
    ||| n == ascii("guideline_event"@)
    ||| n == ascii("guideline_arg"@)
    ||| n == ascii("guideline_operator"@)
}

proof fn rec_apart(f: Seq<u8>)
    requires
        single(f),
    ensures
        !plural(rec(f)),
        rec(f) != ascii("guideline_extent"@),
        forall|n: nat| !#[trigger] ckc_spec::compare::is_builtin(rec(f), n),
{
    record_names();
    item_names();
    reveal(ckc_spec::compare::is_builtin);
    reveal(ckc_spec::arith::is_arith);
}

proof fn plural_plain(n: Seq<u8>)
    requires
        plural(n),
    ensures
        n != ascii("guideline_extent"@),
        forall|k: nat| !#[trigger] ckc_spec::compare::is_builtin(n, k),
{
    record_names();
    reveal(ckc_spec::compare::is_builtin);
    reveal(ckc_spec::arith::is_arith);
}

// --- from an item of the scope to the goals ---
proof fn expand_at(xs: Seq<Item>, map: Seq<(Term, Term)>, sko: Seq<(Term, Term)>, k: int)
    requires
        expand(xs, map, sko) is Ok,
        0 <= k < xs.len(),
    ensures
        expand_item(xs[k], map, sko) is Ok,
        forall|j: int|
            0 <= j < expand_item(xs[k], map, sko)->Ok_0.len() ==> expand(
                xs,
                map,
                sko,
            )->Ok_0.contains(#[trigger] expand_item(xs[k], map, sko)->Ok_0[j]),
    decreases xs.len(),
{
    let head = expand_item(xs[0], map, sko)->Ok_0;
    let tail = expand(xs.drop_first(), map, sko)->Ok_0;
    let all = expand(xs, map, sko)->Ok_0;
    assert(all == head + tail);
    if k > 0 {
        expand_at(xs.drop_first(), map, sko, k - 1);
        assert(xs.drop_first()[k - 1] == xs[k]);
    }
    let own = expand_item(xs[k], map, sko)->Ok_0;
    assert forall|j: int| 0 <= j < own.len() implies all.contains(#[trigger] own[j]) by {
        if k == 0 {
            assert(all[j] == own[j]);
        } else {
            let m = choose|m: int| 0 <= m < tail.len() && tail[m] == own[j];
            assert(all[head.len() + m] == own[j]);
        }
    }
}

proof fn compare_at(
    scope: Seq<Item>,
    times: Seq<Term>,
    refs: Seq<Term>,
    cb: nat,
    xs: Seq<Item>,
    k: int,
    j: int,
)
    requires
        0 <= k < xs.len(),
        0 <= j < compare_item(scope, times, refs, cb, xs[k]).len(),
    ensures
        compare_list(scope, times, refs, cb, xs).contains(
            compare_item(scope, times, refs, cb, xs[k])[j],
        ),
    decreases xs.len(),
{
    let head = compare_item(scope, times, refs, cb, xs[0]);
    let tail = compare_list(scope, times, refs, cb, xs.drop_first());
    let all = compare_list(scope, times, refs, cb, xs);
    assert(all == head + tail);
    let w = compare_item(scope, times, refs, cb, xs[k])[j];
    if k == 0 {
        assert(all[j] == w);
    } else {
        compare_at(scope, times, refs, cb, xs.drop_first(), k - 1, j);
        assert(xs.drop_first()[k - 1] == xs[k]);
        let m = choose|m: int| 0 <= m < tail.len() && tail[m] == w;
        assert(all[head.len() + m] == w);
    }
}

spec fn extent_item(scope: Seq<Item>, b: Term) -> Item {
    Item::Anch(b, comp("$guideline_extent"@, seq![Term::Int(extent(scope, b) as int)]))
}

proof fn extended_at(scope: Seq<Item>, xs: Seq<Item>, k: int)
    requires
        0 <= k < xs.len(),
    ensures
        extended(scope, xs).contains(xs[k]),
        denied_box(scope, xs[k]) ==> extended(scope, xs).contains(extent_item(scope, xs[k]->Op_2)),
    decreases xs.len(),
{
    let tail = extended(scope, xs.drop_first());
    let all = extended(scope, xs);
    let n: int = if denied_box(scope, xs[0]) {
        2
    } else {
        1
    };
    assert(all.len() == n + tail.len());
    assert(all[0] == xs[0]);
    assert(denied_box(scope, xs[0]) ==> all[1] == extent_item(scope, xs[0]->Op_2));
    assert forall|m: int| 0 <= m < tail.len() implies all[n + m] == #[trigger] tail[m] by {}
    if k > 0 {
        extended_at(scope, xs.drop_first(), k - 1);
        assert(xs.drop_first()[k - 1] == xs[k]);
        let m = choose|m: int| 0 <= m < tail.len() && tail[m] == xs[k];
        assert(all[n + m] == xs[k]);
        if denied_box(scope, xs[k]) {
            let e = extent_item(scope, xs[k]->Op_2);
            let q = choose|q: int| 0 <= q < tail.len() && tail[q] == e;
            assert(all[n + q] == e);
        }
    }
}

spec fn compared_item(d: Den, it: Item) -> Seq<Item> {
    compare_item(d.body, time_refs(d.body), conv_refs(d.body), d.cb, it)
}

// Every literal of an item of the extended scope is a goal.
proof fn reach(d: Den, it: Item, j: int)
    requires
        ok(d),
        d.out.contains(it),
        0 <= j < compared_item(d, it).len(),
    ensures
        expand_item(compared_item(d, it)[j], d.map, d.sko) is Ok,
        forall|m: int|
            0 <= m < expand_item(compared_item(d, it)[j], d.map, d.sko)->Ok_0.len()
                ==> d.goals.contains(
                #[trigger] expand_item(compared_item(d, it)[j], d.map, d.sko)->Ok_0[m],
            ),
{
    let times = time_refs(d.body);
    let refs = conv_refs(d.body);
    let m = choose|m: int| 0 <= m < d.out.len() && d.out[m] == it;
    assert(d.body.contains(d.out[m]));
    let k = choose|k: int| 0 <= k < d.body.len() && d.body[k] == it;
    compare_at(d.body, times, refs, d.cb, d.body, k, j);
    let cs = compared(d.body, d.cb);
    let w = compared_item(d, it)[j];
    let q = choose|q: int| 0 <= q < cs.len() && cs[q] == w;
    expand_at(cs, d.map, d.sko, q);
}

proof fn reach_condition(d: Den, it: Item, j: int, inner: Term)
    requires
        ok(d),
        d.out.contains(it),
        0 <= j < compared_item(d, it).len(),
        compared_item(d, it)[j] == Item::Anch(d.b, inner),
    ensures
        condition(d.b, inner, d.map, d.sko) is Ok,
        forall|m: int|
            0 <= m < condition(d.b, inner, d.map, d.sko)->Ok_0.len() ==> d.goals.contains(
                BodyItem::Pos(#[trigger] condition(d.b, inner, d.map, d.sko)->Ok_0[m]),
            ),
{
    reach(d, it, j);
    let ts = condition(d.b, inner, d.map, d.sko)->Ok_0;
    let gs = expand_item(compared_item(d, it)[j], d.map, d.sko)->Ok_0;
    assert(gs == pos_all(ts));
    assert forall|m: int| 0 <= m < ts.len() implies d.goals.contains(
        BodyItem::Pos(#[trigger] ts[m]),
    ) by {
        assert(gs[m] == BodyItem::Pos(ts[m]));
    }
}

// --- the stated records ---
spec fn vb(d: Den) -> Term {
    apply(d.b, d.th)
}

// The thing that slot content x names in the stated box.
spec fn val(d: Den, x: Term) -> Term {
    apply(
        match resolve(x, d.map, d.sko) {
            Result::Ok(r) => r,
            Result::Err(_) => x,
        },
        d.th,
    )
}

spec fn seen(d: Den, r: Term) -> bool {
    d.rs.contains(r) && exists|j: int| reads(d.goals, d.b, d.th, j, r)
}

spec fn args_of(r: Term) -> Seq<Term> {
    r->Comp_1
}

proof fn goal_seen(d: Den, name: Seq<u8>, args: Seq<Term>)
    requires
        ok(d),
        d.goals.contains(BodyItem::Pos(Term::Comp(name, args))),
        args.len() > 0,
        args[0] == d.b,
        name != ascii("guideline_extent"@),
        !ckc_spec::compare::is_builtin(name, args.len()),
    ensures
        seen(d, Term::Comp(name, apply_all(args, d.th))),
        apply_all(args, d.th).len() == args.len(),
        apply_all(args, d.th)[0] == vb(d),
        forall|k: int|
            0 <= k < args.len() ==> #[trigger] apply_all(args, d.th)[k] == apply(args[k], d.th),
{
    let t = Term::Comp(name, args);
    let j = choose|j: int| 0 <= j < d.goals.len() && d.goals[j] == BodyItem::Pos(t);
    crate::mc_subst::apply_all_index(args, d.th);
    let r = apply(t, d.th);
    assert(r == Term::Comp(name, apply_all(args, d.th)));
    assert(d.goals[j] is Pos);
    assert(holds(d.i, r));
    assert(!builtin(r));
    assert(d.i.contains(r));
    assert(in_box(r, vb(d)));
    assert(reads(d.goals, d.b, d.th, j, r));
}

spec fn ent(d: Den, t: Term) -> Term {
    choose|r: Term| #[trigger]
        d.rs.contains(r) && is_comp(r, "guideline_entity"@, 4) && arg(r, 1) == t
}

spec fn car(d: Den, t: Term) -> Term {
    choose|r: Term| #[trigger]
        d.rs.contains(r) && is_comp(r, "guideline_cardinality"@, 5) && arg(r, 1) == t
}

spec fn evt(d: Den, t: Term) -> Term {
    choose|r: Term| #[trigger]
        d.rs.contains(r) && is_comp(r, "guideline_event"@, 3) && arg(r, 1) == t
}

spec fn prt(d: Den, t: Term, k: int) -> Term {
    choose|r: Term| #[trigger]
        d.rs.contains(r) && is_comp(r, "guideline_arg"@, 4) && arg(r, 1) == t && arg(r, 2)
            == Term::Int(k)
}

proof fn in_rs(d: Den, r: Term)
    requires
        ok(d),
        d.rs.contains(r),
    ensures
        arg(r, 0) == vb(d),
{
    assert(in_box(r, vb(d)));
}

proof fn is_ent(d: Den, r: Term)
    requires
        ok(d),
        d.rs.contains(r),
        is_comp(r, "guideline_entity"@, 4),
    ensures
        r == ent(d, arg(r, 1)),
{
    let q = ent(d, arg(r, 1));
    assert(d.rs.contains(q) && is_comp(q, "guideline_entity"@, 4) && arg(q, 1) == arg(r, 1));
    in_rs(d, r);
    in_rs(d, q);
    assert(one_each(d.rs, "guideline_entity"@, 4, 2));
    assert forall|k: int| 0 <= k < 2 implies arg(r, k) == arg(q, k) by {}
}

proof fn is_car(d: Den, r: Term)
    requires
        ok(d),
        d.rs.contains(r),
        is_comp(r, "guideline_cardinality"@, 5),
    ensures
        r == car(d, arg(r, 1)),
{
    let q = car(d, arg(r, 1));
    assert(d.rs.contains(q) && is_comp(q, "guideline_cardinality"@, 5) && arg(q, 1) == arg(r, 1));
    in_rs(d, r);
    in_rs(d, q);
    assert(one_each(d.rs, "guideline_cardinality"@, 5, 2));
    assert forall|k: int| 0 <= k < 2 implies arg(r, k) == arg(q, k) by {}
}

proof fn is_evt(d: Den, r: Term)
    requires
        ok(d),
        d.rs.contains(r),
        is_comp(r, "guideline_event"@, 3),
    ensures
        r == evt(d, arg(r, 1)),
{
    let q = evt(d, arg(r, 1));
    assert(d.rs.contains(q) && is_comp(q, "guideline_event"@, 3) && arg(q, 1) == arg(r, 1));
    in_rs(d, r);
    in_rs(d, q);
    assert(one_each(d.rs, "guideline_event"@, 3, 2));
    assert forall|k: int| 0 <= k < 2 implies arg(r, k) == arg(q, k) by {}
}

proof fn is_prt(d: Den, r: Term, m: int)
    requires
        ok(d),
        d.rs.contains(r),
        is_comp(r, "guideline_arg"@, 4),
        arg(r, 2) == Term::Int(m),
    ensures
        r == prt(d, arg(r, 1), m),
{
    let q = prt(d, arg(r, 1), m);
    assert(d.rs.contains(q) && is_comp(q, "guideline_arg"@, 4) && arg(q, 1) == arg(r, 1) && arg(
        q,
        2,
    ) == Term::Int(m));
    in_rs(d, r);
    in_rs(d, q);
    assert(one_each(d.rs, "guideline_arg"@, 4, 3));
    assert forall|k: int| 0 <= k < 3 implies arg(r, k) == arg(q, k) by {}
}

proof fn value_of(d: Den, x: Term)
    ensures
        ground(x) ==> val(d, x) == x && apply(x, d.th) == x,
        resolve(x, d.map, d.sko) is Ok ==> x is Var && val(d, x) == apply(
            resolve(x, d.map, d.sko)->Ok_0,
            d.th,
        ),
        !(x is Var) ==> val(d, x) == apply(x, d.th),
{
    if ground(x) {
        crate::mc_subst::apply_of_ground(x, d.th);
    }
}

// --- one condition ---
proof fn given_at(d: Den, k: int)
    requires
        ok(d),
        0 <= k < d.items.len(),
        d.items[k] is Anch,
        stands_in(d.items[k], d.b),
    ensures
        d.items[k]->Anch_0 == d.b,
        given(d.items, d.b, time_refs(d.body), d.units, d.items[k]->Anch_1),
        d.out.contains(d.items[k]),
{
    extended_at(d.items, d.items, k);
}

spec fn is_time(d: Den, a: Seq<Term>) -> bool {
    is_object_cmp(Term::Comp(ascii("object"@), a)) && time_refs(d.body).contains(a[0])
}

// What the goals of an object read.
spec fn object_facts(d: Den, a: Seq<Term>) -> bool {
    let t = val(d, a[0]);
    let e = ent(d, t);
    let c = car(d, t);
    &&& a[0] is Var
    &&& seen(d, c) && is_comp(c, "guideline_cardinality"@, 5) && arg(c, 1) == t && arg(c, 2) == a[3]
    &&& d.rs.contains(e) && is_comp(e, "guideline_entity"@, 4) && arg(e, 1) == t
    &&& if is_time(d, a) {
        d.units.contains(a[1]) && d.units.contains(arg(e, 2))
    } else {
        &&& seen(d, e) && arg(e, 2) == a[1] && arg(e, 3) == a[2]
        &&& !is_object_cmp(Term::Comp(ascii("object"@), a)) ==> arg(c, 3) == a[4] && arg(c, 4)
            == a[5]
    }
}

proof fn unit_seen(d: Den, k: int, x: Term)
    requires
        ok(d),
        0 <= k < d.items.len(),
        unit_item(d.items[k], d.b, x),
    ensures
        unit_of(d.items, x) is Some,
        has_record(d.rs, "guideline_unit"@, 3, val(d, x)),
{
    given_at(d, k);
    let it = d.items[k];
    let inner = it->Anch_1;
    let a = inner->Comp_1;
    item_names();
    record_names();
    assert(unit_word(inner->Comp_0, 1));
    assert(unit_of(d.items, a[1 - 1]) == Option::Some(a[1]));
    assert(!is_object_cmp(inner));
    let cs = compared_item(d, it);
    let w = cs[0]->Anch_1;
    assert(cs.len() > 0 && cs[0] == Item::Anch(d.b, w) && is_comp(w, "$guideline_unit"@, 2) && arg(
        w,
        0,
    ) == x) by {
        if time_refs(d.body).contains(arg(inner, 0)) {
        } else {
            assert(relink(time_refs(d.body), conv_refs(d.body), d.cb, inner) == inner);
        }
    }
    reach_condition(d, it, 0, w);
    let wa = w->Comp_1;
    let q = resolve(x, d.map, d.sko);
    let ts = condition(d.b, w, d.map, d.sko)->Ok_0;
    assert(q is Ok);
    assert(ts =~= seq![lit("guideline_unit"@, seq![d.b, q->Ok_0, wa[1]])]);
    let args = seq![d.b, q->Ok_0, wa[1]];
    assert(ts[0] == Term::Comp(ascii("guideline_unit"@), args));
    assert(single(ascii("$guideline_unit"@)));
    rec_apart(ascii("$guideline_unit"@));
    assert(rec(ascii("$guideline_unit"@)) == ascii("guideline_unit"@));
    goal_seen(d, ascii("guideline_unit"@), args);
    value_of(d, x);
    let r = Term::Comp(ascii("guideline_unit"@), apply_all(args, d.th));
    assert(d.rs.contains(r) && is_comp(r, "guideline_unit"@, 3) && arg(r, 1) == val(d, x));
}

proof fn object_seen(d: Den, k: int)
    requires
        ok(d),
        0 <= k < d.items.len(),
        d.items[k] is Anch,
        stands_in(d.items[k], d.b),
        is_comp(d.items[k]->Anch_1, "object"@, 6),
    ensures
        object_facts(d, d.items[k]->Anch_1->Comp_1),
{
    given_at(d, k);
    let it = d.items[k];
    let inner = it->Anch_1;
    let a = inner->Comp_1;
    let f = inner->Comp_0;
    item_names();
    let cs = compared_item(d, it);
    let r = a[0];
    let times = time_refs(d.body);
    let refs = conv_refs(d.body);
    assert(word(f, 1) && word(f, 2) && word(f, 3) && word(f, 4) && word(f, 5));
    assert(ground(a[1]) && ground(a[2]) && ground(a[3]) && ground(a[4]) && ground(a[5]));
    value_of(d, a[0]);
    value_of(d, a[1]);
    value_of(d, a[2]);
    value_of(d, a[3]);
    value_of(d, a[4]);
    value_of(d, a[5]);
    let q = resolve(r, d.map, d.sko);
    let t = val(d, r);
    let v0 = cvar(d.cb, refs, r, 0);
    let v1 = cvar(d.cb, refs, r, 1);
    plural_plain(ascii("guideline_entity"@));
    plural_plain(ascii("guideline_cardinality"@));
    if is_object_cmp(inner) && times.contains(r) {
        let w = comp("$guideline_measure"@, seq![r, a[3], v0, v1]);
        assert(cs[0] == Item::Anch(d.b, w));
        reach_condition(d, it, 0, w);
        let args = seq![d.b, q->Ok_0, a[3], v0, v1];
        let ts = condition(d.b, w, d.map, d.sko)->Ok_0;
        assert(q is Ok);
        assert(ts[0] == Term::Comp(ascii("guideline_cardinality"@), args));
        goal_seen(d, ascii("guideline_cardinality"@), args);
        let c = Term::Comp(ascii("guideline_cardinality"@), apply_all(args, d.th));
        assert(is_comp(c, "guideline_cardinality"@, 5));
        assert(arg(c, 1) == t && arg(c, 2) == a[3]);
        is_car(d, c);
        assert(has_record(d.rs, "guideline_entity"@, 4, arg(c, 1)));
        let e = choose|e: Term| #[trigger]
            d.rs.contains(e) && is_comp(e, "guideline_entity"@, 4) && arg(e, 1) == t;
        is_ent(d, e);
        assert(d.units.contains(a[1]));
        let m = choose|m: int|
            0 <= m < d.items.len() && unit_item(#[trigger] d.items[m], d.b, a[0]);
        unit_seen(d, m, a[0]);
        assert(d.units.contains(arg(e, 2)));
        assert(is_time(d, a));
    } else {
        let bound = is_object_cmp(inner);
        let w = if bound {
            comp(
                "$guideline_bound"@,
                seq![r, a[1], a[2], a[3], v0, v1, bound_op(d.body, d.b, inner), a[5]],
            )
        } else {
            inner
        };
        assert(cs[0] == Item::Anch(d.b, w)) by {
            if !bound {
                assert(relink(times, refs, d.cb, inner) == inner);
            }
        }
        reach_condition(d, it, 0, w);
        assert(q is Ok);
        let ts = condition(d.b, w, d.map, d.sko)->Ok_0;
        let ea = seq![d.b, q->Ok_0, a[1], a[2]];
        let ca = if bound {
            seq![d.b, q->Ok_0, a[3], v0, v1]
        } else {
            seq![d.b, q->Ok_0, a[3], a[4], a[5]]
        };
        assert(ts[0] == Term::Comp(ascii("guideline_entity"@), ea));
        assert(ts[1] == Term::Comp(ascii("guideline_cardinality"@), ca));
        goal_seen(d, ascii("guideline_entity"@), ea);
        goal_seen(d, ascii("guideline_cardinality"@), ca);
        let e = Term::Comp(ascii("guideline_entity"@), apply_all(ea, d.th));
        let c = Term::Comp(ascii("guideline_cardinality"@), apply_all(ca, d.th));
        assert(is_comp(e, "guideline_entity"@, 4));
        assert(is_comp(c, "guideline_cardinality"@, 5));
        assert(arg(e, 1) == t && arg(e, 2) == a[1] && arg(e, 3) == a[2]);
        assert(arg(c, 1) == t && arg(c, 2) == a[3]);
        assert(!bound ==> arg(c, 3) == a[4] && arg(c, 4) == a[5]);
        is_ent(d, e);
        is_car(d, c);
        assert(!is_time(d, a));
    }
    assert(inner == Term::Comp(ascii("object"@), a));
}

proof fn parts_at(
    ctx: Term,
    e: Term,
    args: Seq<Term>,
    pos: nat,
    map: Seq<(Term, Term)>,
    sko: Seq<(Term, Term)>,
)
    requires
        participants(ctx, e, args, pos, map, sko) is Ok,
    ensures
        participants(ctx, e, args, pos, map, sko)->Ok_0.len() == args.len(),
        forall|j: int|
            0 <= j < args.len() ==> resolve(args[j], map, sko) is Ok && #[trigger] participants(
                ctx,
                e,
                args,
                pos,
                map,
                sko,
            )->Ok_0[j] == lit(
                "guideline_arg"@,
                seq![ctx, e, Term::Int(pos + j), resolve(args[j], map, sko)->Ok_0],
            ),
    decreases args.len(),
{
    if args.len() > 0 {
        parts_at(ctx, e, args.drop_first(), pos + 1, map, sko);
        let rest = participants(ctx, e, args.drop_first(), pos + 1, map, sko)->Ok_0;
        let all = participants(ctx, e, args, pos, map, sko)->Ok_0;
        assert forall|j: int| 0 <= j < args.len() implies resolve(args[j], map, sko) is Ok
            && #[trigger] all[j] == lit(
            "guideline_arg"@,
            seq![ctx, e, Term::Int(pos + j), resolve(args[j], map, sko)->Ok_0],
        ) by {
            if j > 0 {
                assert(all[j] == rest[j - 1]);
                assert(args.drop_first()[j - 1] == args[j]);
            }
        }
    }
}

spec fn event_facts(d: Den, a: Seq<Term>) -> bool {
    let t = val(d, a[0]);
    let e = evt(d, t);
    &&& 3 <= a.len() <= 5
    &&& a[0] is Var
    &&& ground(a[1])
    &&& seen(d, e) && is_comp(e, "guideline_event"@, 3) && arg(e, 1) == t && arg(e, 2) == a[1]
    &&& forall|k: int|
        2 <= k < a.len() ==> (#[trigger] a[k]) is Var && part_facts(d, t, k - 1, val(d, a[k]))
}

spec fn part_facts(d: Den, t: Term, m: int, v: Term) -> bool {
    let p = prt(d, t, m);
    seen(d, p) && is_comp(p, "guideline_arg"@, 4) && arg(p, 1) == t && arg(p, 2) == Term::Int(m)
        && arg(p, 3) == v
}

spec fn is_event(inner: Term) -> bool {
    inner is Comp && inner->Comp_0 == ascii("predicate"@) && inner->Comp_1.len() >= 3
}

proof fn event_seen(d: Den, k: int)
    requires
        ok(d),
        0 <= k < d.items.len(),
        d.items[k] is Anch,
        stands_in(d.items[k], d.b),
        is_event(d.items[k]->Anch_1),
    ensures
        event_facts(d, d.items[k]->Anch_1->Comp_1),
{
    given_at(d, k);
    let it = d.items[k];
    let inner = it->Anch_1;
    let a = inner->Comp_1;
    let f = inner->Comp_0;
    item_names();
    assert(!is_object_cmp(inner));
    assert(!is_comp(inner, "$guideline_unit"@, 2));
    assert(relink(time_refs(d.body), conv_refs(d.body), d.cb, inner) == inner);
    let cs = compared_item(d, it);
    assert(cs[0] == Item::Anch(d.b, inner));
    reach_condition(d, it, 0, inner);
    let ts = condition(d.b, inner, d.map, d.sko)->Ok_0;
    let q = resolve(a[0], d.map, d.sko);
    assert(q is Ok);
    let e0 = q->Ok_0;
    let ps = participants(d.b, e0, a.skip(2), 1, d.map, d.sko);
    assert(ps is Ok);
    let t = val(d, a[0]);
    value_of(d, a[0]);
    assert(word(f, 1));
    assert(ground(a[1]));
    value_of(d, a[1]);
    plural_plain(ascii("guideline_event"@));
    plural_plain(ascii("guideline_arg"@));
    let ea = seq![d.b, e0, a[1]];
    assert(ts[0] == Term::Comp(ascii("guideline_event"@), ea));
    goal_seen(d, ascii("guideline_event"@), ea);
    let e = Term::Comp(ascii("guideline_event"@), apply_all(ea, d.th));
    assert(is_comp(e, "guideline_event"@, 3) && arg(e, 1) == t && arg(e, 2) == a[1]);
    is_evt(d, e);
    parts_at(d.b, e0, a.skip(2), 1, d.map, d.sko);
    assert forall|k: int| 2 <= k < a.len() implies (#[trigger] a[k]) is Var && part_facts(
        d,
        t,
        k - 1,
        val(d, a[k]),
    ) by {
        assert(a.skip(2)[k - 2] == a[k]);
        value_of(d, a[k]);
        let pa = seq![d.b, e0, Term::Int(k - 1), resolve(a[k], d.map, d.sko)->Ok_0];
        assert(ps->Ok_0[k - 2] == Term::Comp(ascii("guideline_arg"@), pa));
        assert(ts[k - 1] == ps->Ok_0[k - 2]);
        goal_seen(d, ascii("guideline_arg"@), pa);
        let p = Term::Comp(ascii("guideline_arg"@), apply_all(pa, d.th));
        assert(apply(Term::Int(k - 1), d.th) == Term::Int(k - 1));
        assert(is_comp(p, "guideline_arg"@, 4) && arg(p, 1) == t && arg(p, 2) == Term::Int(k - 1)
            && arg(p, 3) == val(d, a[k]));
        is_prt(d, p, k - 1);
    }
}

// The record of a condition of one literal: slot k + 1 holds what slot k names. Only the unit word
// of a converted time quantity is left open.
spec fn shape(d: Den, f: Seq<u8>, a: Seq<Term>, r: Term) -> bool {
    &&& r is Comp
    &&& r->Comp_0 == rec(f)
    &&& args_of(r).len() == a.len() + 1
    &&& forall|k: int|
        0 <= k < a.len() && !unit_word(f, k) ==> args_of(r)[k + 1] == val(d, #[trigger] a[k])
}

spec fn one(d: Den, inner: Term) -> Term {
    choose|r: Term| #[trigger] seen(d, r) && shape(d, inner->Comp_0, inner->Comp_1, r)
}

spec fn slot(d: Den, f: Seq<u8>, k: int, x: Term) -> Term {
    if x is Var && !word(f, k) {
        resolve(x, d.map, d.sko)->Ok_0
    } else {
        x
    }
}

spec fn slots(d: Den, f: Seq<u8>, a: Seq<Term>) -> Seq<Term> {
    seq![d.b] + Seq::new(a.len(), |k: int| slot(d, f, k, a[k]))
}

proof fn condition_single(d: Den, f: Seq<u8>, a: Seq<Term>)
    requires
        condition(d.b, Term::Comp(f, a), d.map, d.sko) is Ok,
        !later_pass(f),
        !(f == ascii("object"@) && a.len() == 6),
        !(f == ascii("predicate"@) && a.len() >= 3),
    ensures
        single(f),
        condition(d.b, Term::Comp(f, a), d.map, d.sko)->Ok_0.len() == 1,
        condition(d.b, Term::Comp(f, a), d.map, d.sko)->Ok_0[0] == Term::Comp(
            rec(f),
            slots(d, f, a),
        ),
{
    item_names();
    let ts = condition(d.b, Term::Comp(f, a), d.map, d.sko)->Ok_0;
    assert(ts[0]->Comp_1 =~= slots(d, f, a));
}

// What the comparison pass leaves of an item that is no bounded object.
spec fn kept(f: Seq<u8>, a: Seq<Term>, w: Term) -> bool {
    &&& w is Comp
    &&& w->Comp_0 == f
    &&& w->Comp_1.len() == a.len()
    &&& forall|k: int| 0 <= k < a.len() && !unit_word(f, k) ==> w->Comp_1[k] == #[trigger] a[k]
}

proof fn relinked(times: Seq<Term>, refs: Seq<Term>, cb: nat, f: Seq<u8>, a: Seq<Term>)
    ensures
        kept(f, a, relink(times, refs, cb, Term::Comp(f, a))),
{
    item_names();
}

proof fn compared_kept(d: Den, f: Seq<u8>, a: Seq<Term>)
    requires
        !is_object_cmp(Term::Comp(f, a)),
    ensures
        compared_item(d, Item::Anch(d.b, Term::Comp(f, a))).len() > 0,
        compared_item(d, Item::Anch(d.b, Term::Comp(f, a)))[0] is Anch,
        compared_item(d, Item::Anch(d.b, Term::Comp(f, a)))[0]->Anch_0 == d.b,
        kept(f, a, compared_item(d, Item::Anch(d.b, Term::Comp(f, a)))[0]->Anch_1),
{
    let times = time_refs(d.body);
    let refs = conv_refs(d.body);
    relinked(times, refs, d.cb, f, a);
    if f == ascii("$guideline_unit"@) {
        assert(unit_word(f, 1));
    }
}

proof fn shaped(d: Den, f: Seq<u8>, a: Seq<Term>, wa: Seq<Term>)
    requires
        kept(f, a, Term::Comp(f, wa)),
        condition(d.b, Term::Comp(f, wa), d.map, d.sko) is Ok,
        forall|k: int| 0 <= k < a.len() ==> ground(#[trigger] a[k]) || a[k] is Var && !word(f, k),
    ensures
        shape(d, f, a, Term::Comp(rec(f), apply_all(slots(d, f, wa), d.th))),
{
    let args = slots(d, f, wa);
    crate::mc_subst::apply_all_index(args, d.th);
    let r = Term::Comp(rec(f), apply_all(args, d.th));
    assert forall|k: int| 0 <= k < a.len() && !unit_word(f, k) implies args_of(r)[k + 1] == val(
        d,
        #[trigger] a[k],
    ) by {
        assert(wa[k] == a[k]);
        assert(args[k + 1] == slot(d, f, k, a[k]));
        assert(args_of(r)[k + 1] == apply(args[k + 1], d.th));
        value_of(d, a[k]);
        if a[k] is Var {
            slot_ok(d, f, wa, k);
        }
    }
}

proof fn single_seen(d: Den, k: int)
    requires
        ok(d),
        0 <= k < d.items.len(),
        d.items[k] is Anch,
        stands_in(d.items[k], d.b),
        !is_comp(d.items[k]->Anch_1, "object"@, 6),
        !is_event(d.items[k]->Anch_1),
    ensures
        ({
            let inner = d.items[k]->Anch_1;
            &&& inner is Comp
            &&& single(inner->Comp_0)
            &&& seen(d, one(d, inner))
            &&& shape(d, inner->Comp_0, inner->Comp_1, one(d, inner))
        }),
{
    given_at(d, k);
    let it = d.items[k];
    let inner = it->Anch_1;
    let a = inner->Comp_1;
    let f = inner->Comp_0;
    assert(it == Item::Anch(d.b, Term::Comp(f, a)));
    compared_kept(d, f, a);
    let w = compared_item(d, it)[0]->Anch_1;
    let wa = w->Comp_1;
    assert(w == Term::Comp(f, wa));
    reach_condition(d, it, 0, w);
    condition_single(d, f, wa);
    let args = slots(d, f, wa);
    let ts = condition(d.b, w, d.map, d.sko)->Ok_0;
    assert(ts[0] == Term::Comp(rec(f), args));
    rec_apart(f);
    goal_seen(d, rec(f), args);
    shaped(d, f, a, wa);
    assert(shape(d, f, a, Term::Comp(rec(f), apply_all(args, d.th))));
}

// A slot that the condition resolves is resolved; the rest it copies.
proof fn slot_ok(d: Den, f: Seq<u8>, a: Seq<Term>, k: int)
    requires
        condition(d.b, Term::Comp(f, a), d.map, d.sko) is Ok,
        0 <= k < a.len(),
        a[k] is Var,
        !word(f, k),
    ensures
        resolve(a[k], d.map, d.sko) is Ok,
{
}

// --- one name, one thing ---
proof fn obj_at(xs: Seq<Item>, b: Term, x: Term)
    requires
        obj_of(xs, b, x) is Some,
    ensures
        exists|k: int|
            0 <= k < xs.len() && #[trigger] xs[k] == Item::Anch(b, obj_of(xs, b, x)->Some_0),
        is_comp(obj_of(xs, b, x)->Some_0, "object"@, 6),
        arg(obj_of(xs, b, x)->Some_0, 0) == x,
    decreases xs.len(),
{
    let o = obj_of(xs, b, x)->Some_0;
    if xs[0] == Item::Anch(b, o) && is_comp(o, "object"@, 6) && arg(o, 0) == x {
    } else {
        obj_at(xs.drop_first(), b, x);
        let k = choose|k: int|
            0 <= k < xs.drop_first().len() && #[trigger] xs.drop_first()[k] == Item::Anch(b, o);
        assert(xs[k + 1] == Item::Anch(b, o));
    }
}

proof fn event_at(xs: Seq<Item>, b: Term, x: Term)
    requires
        event_pred(xs, b, x) is Some,
    ensures
        exists|k: int|
            0 <= k < xs.len() && #[trigger] xs[k] == Item::Anch(b, event_pred(xs, b, x)->Some_0),
        is_pred(event_pred(xs, b, x)->Some_0),
        arg(event_pred(xs, b, x)->Some_0, 0) == x,
    decreases xs.len(),
{
    let o = event_pred(xs, b, x)->Some_0;
    if xs[0] == Item::Anch(b, o) && is_pred(o) && arg(o, 0) == x {
    } else {
        event_at(xs.drop_first(), b, x);
        let k = choose|k: int|
            0 <= k < xs.drop_first().len() && #[trigger] xs.drop_first()[k] == Item::Anch(b, o);
        assert(xs[k + 1] == Item::Anch(b, o));
    }
}

// The noun of a thing that has the unit noun of a composition names its unit in the condition too.
proof fn noun_unit(d: Den, k: int)
    requires
        ok(d),
        0 <= k < d.items.len(),
        d.items[k] is Anch,
        stands_in(d.items[k], d.b),
        is_comp(d.items[k]->Anch_1, "object"@, 6),
        d.units.contains(d.items[k]->Anch_1->Comp_1[1]),
    ensures
        unit_of(d.items, d.items[k]->Anch_1->Comp_1[0]) is Some,
{
    given_at(d, k);
    let a = d.items[k]->Anch_1->Comp_1;
    let m = choose|m: int| 0 <= m < d.items.len() && unit_item(#[trigger] d.items[m], d.b, a[0]);
    unit_seen(d, m, a[0]);
}

proof fn things_same(d: Den, x: Term, y: Term)
    requires
        ok(d),
        val(d, x) == val(d, y),
    ensures
        !things_apart(d.items, d.b, x, y),
{
    if let (Option::Some(o), Option::Some(p)) = (obj_of(d.items, d.b, x), obj_of(d.items, d.b, y)) {
        obj_at(d.items, d.b, x);
        obj_at(d.items, d.b, y);
        let k = choose|k: int|
            0 <= k < d.items.len() && #[trigger] d.items[k] == Item::Anch(d.b, o);
        let m = choose|m: int|
            0 <= m < d.items.len() && #[trigger] d.items[m] == Item::Anch(d.b, p);
        object_seen(d, k);
        object_seen(d, m);
        let oa = o->Comp_1;
        let pa = p->Comp_1;
        assert(o == Term::Comp(ascii("object"@), oa));
        assert(p == Term::Comp(ascii("object"@), pa));
        assert(oa[0] == x && pa[0] == y);
        assert(oa[3] == pa[3]);
        if is_time(d, oa) {
            assert(d.units.contains(pa[1]));
        }
        if is_time(d, pa) {
            assert(d.units.contains(oa[1]));
        }
        if is_time(d, oa) || is_time(d, pa) {
            noun_unit(d, k);
            noun_unit(d, m);
        } else {
            assert(oa[1] == pa[1] && oa[2] == pa[2]);
            if !(is_object_cmp(o) || is_object_cmp(p)) {
                assert(oa[4] == pa[4] && oa[5] == pa[5]);
            }
        }
    }
}

proof fn events_same(d: Den, x: Term, y: Term)
    requires
        ok(d),
        val(d, x) == val(d, y),
    ensures
        !events_apart(d.items, d.b, x, y),
{
    if let (Option::Some(o), Option::Some(p)) = (
        event_pred(d.items, d.b, x),
        event_pred(d.items, d.b, y),
    ) {
        event_at(d.items, d.b, x);
        event_at(d.items, d.b, y);
        let k = choose|k: int|
            0 <= k < d.items.len() && #[trigger] d.items[k] == Item::Anch(d.b, o);
        let m = choose|m: int|
            0 <= m < d.items.len() && #[trigger] d.items[m] == Item::Anch(d.b, p);
        event_seen(d, k);
        event_seen(d, m);
        let oa = o->Comp_1;
        let pa = p->Comp_1;
        assert(oa[0] == x && pa[0] == y);
        assert(oa[1] == pa[1]);
        assert forall|j: int| 2 <= j < oa.len() && j < pa.len() implies !things_apart(
            d.items,
            d.b,
            #[trigger] oa[j],
            pa[j],
        ) by {
            assert(part_facts(d, val(d, x), j - 1, val(d, oa[j])));
            assert(pa[j] is Var);
            assert(part_facts(d, val(d, y), j - 1, val(d, pa[j])));
            things_same(d, oa[j], pa[j]);
        }
    }
}

proof fn same_slot(d: Den, x: Term, y: Term)
    requires
        ok(d),
        val(d, x) == val(d, y),
        ground(x) || x is Var,
        ground(y) || y is Var,
    ensures
        !apart(d.items, d.b, x, y),
{
    value_of(d, x);
    value_of(d, y);
    if x is Var && y is Var {
        things_same(d, x, y);
        events_same(d, x, y);
    }
}

// --- the records of an item ---
spec fn operator_record(d: Den, it: Item) -> Term {
    lit("guideline_operator"@, seq![vb(d), apply(it->Op_2, d.th), Term::Atom(it->Op_3)])
}

spec fn event_records(d: Den, a: Seq<Term>) -> Seq<Term> {
    let t = val(d, a[0]);
    Seq::new(
        (a.len() - 1) as nat,
        |m: int|
            if m == 0 {
                evt(d, t)
            } else {
                prt(d, t, m)
            },
    )
}

spec fn read_by(d: Den, it: Item) -> Set<Term> {
    match it {
        Item::Anch(_, inner) => if is_comp(inner, "object"@, 6) {
            let t = val(d, inner->Comp_1[0]);
            set![ent(d, t), car(d, t)]
        } else if is_event(inner) {
            event_records(d, inner->Comp_1).to_set()
        } else {
            set![one(d, inner)]
        },
        _ => set![operator_record(d, it)],
    }
}

spec fn read_ok(d: Den, r: Term) -> bool {
    d.rs.contains(r) && met(d.goals, d.b, d.th, d.units, r)
}

proof fn operator_seen(d: Den, k: int)
    requires
        ok(d),
        0 <= k < d.items.len(),
        d.items[k] is Op,
        stands_in(d.items[k], d.b),
    ensures
        seen(d, operator_record(d, d.items[k])),
{
    let it = d.items[k];
    extended_at(d.items, d.items, k);
    let cs = compared_item(d, it);
    assert(cs =~= seq![it]);
    reach(d, it, 0);
    let args = seq![d.b, it->Op_2, Term::Atom(it->Op_3)];
    let gs = expand_item(it, d.map, d.sko)->Ok_0;
    assert(gs[0] == BodyItem::Pos(Term::Comp(ascii("guideline_operator"@), args)));
    plural_plain(ascii("guideline_operator"@));
    goal_seen(d, ascii("guideline_operator"@), args);
    assert(apply_all(args, d.th) =~= seq![vb(d), apply(it->Op_2, d.th), Term::Atom(it->Op_3)]);
}

proof fn pair_len(x: Term, y: Term)
    requires
        x != y,
    ensures
        (set![x, y]).len() == 2,
{
    broadcast use vstd::set::group_set_lemmas;

}

proof fn single_len(x: Term)
    ensures
        (set![x]).len() == 1,
{
    broadcast use vstd::set::group_set_lemmas;

}

proof fn item_reads(d: Den, k: int)
    requires
        ok(d),
        0 <= k < d.items.len(),
        stands_in(d.items[k], d.b),
    ensures
        read_by(d, d.items[k]).len() == records(d.items[k]),
        forall|r: Term| #[trigger] read_by(d, d.items[k]).contains(r) ==> read_ok(d, r),
{
    let it = d.items[k];
    item_names();
    record_names();
    match it {
        Item::Anch(_, inner) => {
            given_at(d, k);
            let a = inner->Comp_1;
            if is_comp(inner, "object"@, 6) {
                object_seen(d, k);
                let t = val(d, a[0]);
                let e = ent(d, t);
                let c = car(d, t);
                assert(e != c);
                pair_len(e, c);
                in_rs(d, e);
                in_rs(d, c);
                assert(read_ok(d, c));
                assert(read_ok(d, e)) by {
                    if is_time(d, a) {
                        let j = choose|j: int| reads(d.goals, d.b, d.th, j, c);
                        assert(reads(d.goals, d.b, d.th, j, c));
                    }
                }
            } else if is_event(inner) {
                event_seen(d, k);
                let t = val(d, a[0]);
                let s = event_records(d, a);
                assert forall|i: int, j: int|
                    0 <= i < s.len() && 0 <= j < s.len() && i != j implies s[i] != s[j] by {
                    if i > 0 {
                        assert(a[i + 1] is Var);
                        assert(part_facts(d, t, i, val(d, a[i + 1])));
                    }
                    if j > 0 {
                        assert(a[j + 1] is Var);
                        assert(part_facts(d, t, j, val(d, a[j + 1])));
                    }
                }
                s.unique_seq_to_set();
                assert forall|r: Term| #[trigger] s.to_set().contains(r) implies read_ok(d, r) by {
                    let i = choose|i: int| 0 <= i < s.len() && s[i] == r;
                    if i > 0 {
                        assert(a[i + 1] is Var);
                        assert(part_facts(d, t, i, val(d, a[i + 1])));
                    }
                }
            } else {
                single_seen(d, k);
                single_len(one(d, inner));
            }
        },
        _ => {
            operator_seen(d, k);
            single_len(operator_record(d, it));
        },
    }
}

// --- two items, one record: they coincide ---
proof fn coincide_at(d: Den, i: int, j: int)
    requires
        ok(d),
        0 <= i < d.items.len(),
        0 <= j < d.items.len(),
        i != j,
        stands_in(d.items[i], d.b),
        stands_in(d.items[j], d.b),
        coincide(d.items, d.b, d.items[i], d.items[j]),
        coincide(d.items, d.b, d.items[j], d.items[i]),
    ensures
        false,
{
    if i < j {
        assert(coinciding(d.items, d.b));
    } else {
        assert(coinciding(d.items, d.b));
    }
}

proof fn objects_coincide(d: Den, i: int, j: int)
    requires
        ok(d),
        0 <= i < d.items.len(),
        0 <= j < d.items.len(),
        i != j,
        d.items[i] is Anch,
        d.items[j] is Anch,
        stands_in(d.items[i], d.b),
        stands_in(d.items[j], d.b),
        is_comp(d.items[i]->Anch_1, "object"@, 6),
        is_comp(d.items[j]->Anch_1, "object"@, 6),
        val(d, d.items[i]->Anch_1->Comp_1[0]) == val(d, d.items[j]->Anch_1->Comp_1[0]),
    ensures
        false,
{
    object_seen(d, i);
    object_seen(d, j);
    let x = d.items[i]->Anch_1->Comp_1[0];
    let y = d.items[j]->Anch_1->Comp_1[0];
    same_slot(d, x, y);
    same_slot(d, y, x);
    coincide_at(d, i, j);
}

// Two quantities of the box that name one thing are one quantity.
proof fn one_quantity(d: Den, x: Term, y: Term)
    requires
        ok(d),
        val(d, x) == val(d, y),
        obj_of(d.items, d.b, x) is Some,
        obj_of(d.items, d.b, y) is Some,
    ensures
        x == y,
{
    if x != y {
        obj_at(d.items, d.b, x);
        obj_at(d.items, d.b, y);
        let o = obj_of(d.items, d.b, x)->Some_0;
        let p = obj_of(d.items, d.b, y)->Some_0;
        let k = choose|k: int|
            0 <= k < d.items.len() && #[trigger] d.items[k] == Item::Anch(d.b, o);
        let m = choose|m: int|
            0 <= m < d.items.len() && #[trigger] d.items[m] == Item::Anch(d.b, p);
        objects_coincide(d, k, m);
    }
}

proof fn events_coincide(d: Den, i: int, j: int)
    requires
        ok(d),
        0 <= i < d.items.len(),
        0 <= j < d.items.len(),
        i != j,
        d.items[i] is Anch,
        d.items[j] is Anch,
        stands_in(d.items[i], d.b),
        stands_in(d.items[j], d.b),
        is_event(d.items[i]->Anch_1),
        is_event(d.items[j]->Anch_1),
        val(d, d.items[i]->Anch_1->Comp_1[0]) == val(d, d.items[j]->Anch_1->Comp_1[0]),
    ensures
        false,
{
    event_seen(d, i);
    event_seen(d, j);
    let x = d.items[i]->Anch_1->Comp_1;
    let y = d.items[j]->Anch_1->Comp_1;
    let t = val(d, x[0]);
    assert forall|k: int| 0 <= k < x.len() && k < y.len() implies !apart(
        d.items,
        d.b,
        #[trigger] x[k],
        y[k],
    ) && !apart(d.items, d.b, y[k], x[k]) by {
        if k >= 2 {
            assert(part_facts(d, t, k - 1, val(d, x[k])));
            assert(y[k] is Var);
            assert(part_facts(d, t, k - 1, val(d, y[k])));
        } else if k == 1 {
            assert(x[1] == y[1]);
        }
        same_slot(d, x[k], y[k]);
        same_slot(d, y[k], x[k]);
    }
    item_names();
    coincide_at(d, i, j);
}

proof fn singles_coincide(d: Den, i: int, j: int)
    requires
        ok(d),
        0 <= i < d.items.len(),
        0 <= j < d.items.len(),
        i != j,
        d.items[i] is Anch,
        d.items[j] is Anch,
        stands_in(d.items[i], d.b),
        stands_in(d.items[j], d.b),
        !is_comp(d.items[i]->Anch_1, "object"@, 6),
        !is_comp(d.items[j]->Anch_1, "object"@, 6),
        !is_event(d.items[i]->Anch_1),
        !is_event(d.items[j]->Anch_1),
        one(d, d.items[i]->Anch_1) == one(d, d.items[j]->Anch_1),
    ensures
        false,
{
    single_seen(d, i);
    single_seen(d, j);
    given_at(d, i);
    given_at(d, j);
    let f = d.items[i]->Anch_1->Comp_0;
    let g = d.items[j]->Anch_1->Comp_0;
    rec_inj(f, g);
    let x = d.items[i]->Anch_1->Comp_1;
    let y = d.items[j]->Anch_1->Comp_1;
    let r = one(d, d.items[i]->Anch_1);
    assert(x.len() == y.len());
    item_names();
    assert forall|k: int| 0 <= k < x.len() && k < y.len() implies val(d, #[trigger] x[k]) == val(
        d,
        y[k],
    ) by {
        if unit_word(f, k) {
            assert(!unit_word(f, k - 1));
            assert(val(d, x[k - 1]) == args_of(r)[k]);
            assert(val(d, y[k - 1]) == args_of(r)[k]);
            assert(unit_of(d.items, x[k - 1]) == Option::Some(x[k]));
            assert(unit_of(d.items, y[k - 1]) == Option::Some(y[k]));
            one_quantity(d, x[k - 1], y[k - 1]);
        } else {
            assert(val(d, x[k]) == args_of(r)[k + 1]);
            assert(val(d, y[k]) == args_of(r)[k + 1]);
        }
    }
    assert forall|k: int| 0 <= k < x.len() && k < y.len() implies !apart(
        d.items,
        d.b,
        #[trigger] x[k],
        y[k],
    ) && !apart(d.items, d.b, y[k], x[k]) by {
        assert(ground(y[k]) || y[k] is Var);
        same_slot(d, x[k], y[k]);
        same_slot(d, y[k], x[k]);
    }
    coincide_at(d, i, j);
}

// The kind of record that an item reads.
spec fn kind(it: Item) -> int {
    match it {
        Item::Anch(_, inner) => if is_comp(inner, "object"@, 6) {
            1
        } else if is_event(inner) {
            2
        } else {
            3
        },
        _ => 0,
    }
}

spec fn kind_of(r: Term) -> int {
    let n = r->Comp_0;
    if n == ascii("guideline_operator"@) {
        0
    } else if n == ascii("guideline_entity"@) || n == ascii("guideline_cardinality"@) {
        1
    } else if n == ascii("guideline_event"@) || n == ascii("guideline_arg"@) {
        2
    } else {
        3
    }
}

proof fn read_kind(d: Den, k: int, r: Term)
    requires
        ok(d),
        0 <= k < d.items.len(),
        stands_in(d.items[k], d.b),
        read_by(d, d.items[k]).contains(r),
    ensures
        r is Comp,
        kind_of(r) == kind(d.items[k]),
        kind(d.items[k]) == 0 ==> r == operator_record(d, d.items[k]),
        kind(d.items[k]) == 1 || kind(d.items[k]) == 2 ==> arg(r, 1) == val(
            d,
            d.items[k]->Anch_1->Comp_1[0],
        ),
        kind(d.items[k]) == 3 ==> r == one(d, d.items[k]->Anch_1),
{
    let it = d.items[k];
    record_names();
    match it {
        Item::Anch(_, inner) => {
            let a = inner->Comp_1;
            if is_comp(inner, "object"@, 6) {
                object_seen(d, k);
            } else if is_event(inner) {
                event_seen(d, k);
                let s = event_records(d, a);
                let i = choose|i: int| 0 <= i < s.len() && s[i] == r;
                if i > 0 {
                    assert(a[i + 1] is Var);
                    assert(part_facts(d, val(d, a[0]), i, val(d, a[i + 1])));
                }
            } else {
                single_seen(d, k);
                rec_apart(inner->Comp_0);
            }
        },
        _ => {},
    }
}

proof fn no_share(d: Den, i: int, j: int, r: Term)
    requires
        ok(d),
        0 <= i < d.items.len(),
        0 <= j < d.items.len(),
        i != j,
        stands_in(d.items[i], d.b),
        stands_in(d.items[j], d.b),
        read_by(d, d.items[i]).contains(r),
        read_by(d, d.items[j]).contains(r),
    ensures
        false,
{
    read_kind(d, i, r);
    read_kind(d, j, r);
    let n = kind(d.items[i]);
    if n == 0 {
        let x = operator_record(d, d.items[i]);
        let y = operator_record(d, d.items[j]);
        assert(x->Comp_1[2] == y->Comp_1[2]);
        coincide_at(d, i, j);
    } else if n == 1 {
        objects_coincide(d, i, j);
    } else if n == 2 {
        events_coincide(d, i, j);
    } else {
        singles_coincide(d, i, j);
    }
}

// --- the count ---
spec fn read_from(d: Den, k: int) -> Set<Term>
    decreases d.items.len() - k,
{
    if k >= d.items.len() {
        Set::empty()
    } else if stands_in(d.items[k], d.b) {
        read_by(d, d.items[k]) + read_from(d, k + 1)
    } else {
        read_from(d, k + 1)
    }
}

proof fn read_at(d: Den, k: int, r: Term)
    requires
        0 <= k,
        read_from(d, k).contains(r),
    ensures
        exists|j: int|
            k <= j < d.items.len() && stands_in(#[trigger] d.items[j], d.b) && read_by(
                d,
                d.items[j],
            ).contains(r),
    decreases d.items.len() - k,
{
    if k < d.items.len() {
        if stands_in(d.items[k], d.b) && read_by(d, d.items[k]).contains(r) {
        } else {
            read_at(d, k + 1, r);
        }
    }
}

proof fn read_count(d: Den, k: int)
    requires
        ok(d),
        0 <= k <= d.items.len(),
    ensures
        read_from(d, k).len() == extent(d.items.skip(k), d.b),
    decreases d.items.len() - k,
{
    if k < d.items.len() {
        read_count(d, k + 1);
        let xs = d.items.skip(k);
        assert(xs.drop_first() =~= d.items.skip(k + 1));
        assert(xs[0] == d.items[k]);
        if stands_in(d.items[k], d.b) {
            item_reads(d, k);
            let own = read_by(d, d.items[k]);
            let rest = read_from(d, k + 1);
            assert(own.disjoint(rest)) by {
                assert forall|r: Term| own.contains(r) implies !rest.contains(r) by {
                    if rest.contains(r) {
                        read_at(d, k + 1, r);
                        let j = choose|j: int|
                            k + 1 <= j < d.items.len() && stands_in(#[trigger] d.items[j], d.b)
                                && read_by(d, d.items[j]).contains(r);
                        no_share(d, k, j, r);
                    }
                }
            }
            vstd::set_lib::lemma_set_disjoint_lens(own, rest);
        }
    } else {
        assert(d.items.skip(k).len() == 0);
    }
}

proof fn extent_stated(d: Den)
    requires
        ok(d),
    ensures
        d.rs.len() <= extent(d.items, d.b),
{
    let e = choose|e: int|
        0 <= e < d.items.len() && denied_box(d.items, #[trigger] d.items[e]) && d.items[e]->Op_2
            == d.b;
    extended_at(d.items, d.items, e);
    let it = extent_item(d.items, d.b);
    let n = Term::Int(extent(d.items, d.b) as int);
    let inner = comp("$guideline_extent"@, seq![n]);
    item_names();
    record_names();
    let cs = compared_item(d, it);
    assert(relink(time_refs(d.body), conv_refs(d.body), d.cb, inner) == inner);
    assert(cs[0] == Item::Anch(d.b, inner));
    reach_condition(d, it, 0, inner);
    let ts = condition(d.b, inner, d.map, d.sko)->Ok_0;
    let args = seq![d.b, n];
    let t = Term::Comp(ascii("guideline_extent"@), args);
    assert(ts[0] == t);
    let j = choose|j: int| 0 <= j < d.goals.len() && d.goals[j] == BodyItem::Pos(t);
    assert(d.goals[j] is Pos);
    let r = apply(t, d.th);
    assert(holds(d.i, r));
    crate::mc_subst::apply_all_index(args, d.th);
    assert(apply_all(args, d.th) =~= seq![vb(d), n]);
    reveal(ckc_spec::compare::is_builtin);
    reveal(ckc_spec::arith::is_arith);
    assert(!builtin(r));
    assert(r == extent_record(vb(d), extent(d.items, d.b) as int));
}

proof fn covered(d: Den)
    requires
        ok(d),
    ensures
        forall|r: Term| #[trigger] d.rs.contains(r) ==> met(d.goals, d.b, d.th, d.units, r),
{
    let all = read_from(d, 0);
    read_count(d, 0);
    assert(d.items.skip(0) =~= d.items);
    extent_stated(d);
    assert forall|r: Term| #[trigger] all.contains(r) implies read_ok(d, r) by {
        read_at(d, 0, r);
        let j = choose|j: int|
            0 <= j < d.items.len() && stands_in(#[trigger] d.items[j], d.b) && read_by(
                d,
                d.items[j],
            ).contains(r);
        item_reads(d, j);
    }
    assert(all.subset_of(d.rs));
    vstd::set_lib::lemma_len_subset(all, d.rs);
    vstd::set_lib::lemma_subset_equality(all, d.rs);
}

pub proof fn whole(
    items: Seq<Item>,
    out: Seq<Item>,
    pre: Seq<Item>,
    post: Seq<Item>,
    b: Term,
    cb: nat,
    map: Seq<(Term, Term)>,
    sko: Seq<(Term, Term)>,
    goals: Seq<BodyItem>,
    th: Map<nat, Term>,
    i: ISet<Term>,
    rs: Set<Term>,
    units: ISet<Term>,
)
    requires
        extents(Where::Antecedent, items) == Result::<Seq<Item>, Term>::Ok(out),
        denied_condition(items, b, time_refs(pre + out + post), units),
        expand(compared(pre + out + post, cb), map, sko) == Result::<Seq<BodyItem>, Term>::Ok(
            goals,
        ),
        forall|j: int|
            0 <= j < goals.len() && #[trigger] goals[j] is Pos ==> holds(
                i,
                apply(goals[j]->Pos_0, th),
            ),
        stated_box(i, apply(b, th), rs, units),
    ensures
        forall|r: Term| #[trigger] rs.contains(r) ==> met(goals, b, th, units, r),
{
    let body = pre + out + post;
    let d = Den { items, out, body, b, cb, map, sko, goals, th, i, rs, units };
    let e = choose|e: int|
        0 <= e < items.len() && denied_box(items, #[trigger] items[e]) && items[e]->Op_2 == b;
    assert(!coinciding(items, items[e]->Op_2));
    assert forall|k: int| 0 <= k < out.len() implies body.contains(#[trigger] out[k]) by {
        assert(body[pre.len() + k] == out[k]);
    }
    covered(d);
}

} // verus!
