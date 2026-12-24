use crate::align_impl as a;
use ckc_spec::align::*;
use vstd::assert_seqs_equal;
use vstd::prelude::*;
use vstd::slice::{slice_subrange, slice_to_vec};

verus! {

pub struct Span {
    pub start: usize,
    pub end: usize,
    pub group: Vec<char>,
    pub span: Vec<char>,
}

impl View for Span {
    type V = ResSpan;

    open spec fn view(&self) -> ResSpan {
        ResSpan {
            start: self.start as int,
            end: self.end as int,
            group: dec_value(self.group@),
            span: self.span@,
        }
    }
}

pub open spec fn spans(v: Seq<Span>) -> Seq<ResSpan> {
    v.map_values(|s: Span| s@)
}

pub open spec fn valid(v: Seq<Span>) -> bool {
    forall|i: int| 0 <= i < v.len() ==> is_canonical_decimal(v[i].group@)
}

pub open spec fn groups(v: Seq<Vec<char>>) -> Seq<int> {
    v.map_values(|s: Vec<char>| dec_value(s@))
}

pub open spec fn canon(v: Seq<Vec<char>>) -> bool {
    forall|i: int| 0 <= i < v.len() ==> is_canonical_decimal(v[i]@)
}

pub fn canonical_int(s: &[char]) -> (r: bool)
    ensures
        r == is_canonical_int(s@),
{
    if a::canonical_decimal(s) {
        return true;
    }
    if s.len() <= 1 || s[0] != '-' {
        return false;
    }
    let tail = slice_subrange(s, 1, s.len());
    proof {
        assert_seqs_equal!(tail@ == s@.drop_first());
        reveal_strlit("0");
        assert_seqs_equal!(seq!['0'] == "0"@);
    }
    a::canonical_decimal(tail) && !a::seq_equal(tail, &crate::resolve_text::digit_zero())
}

pub proof fn nonzero(s: Seq<char>)
    requires
        is_canonical_decimal(s),
        s != "0"@,
    ensures
        dec_value(s) > 0,
{
    reveal_strlit("0");
    if s[0] == '0' {
        assert_seqs_equal!(s == "0"@);
    }
    a::dec_positive(s);
}

pub proof fn canonical_print(s: Seq<char>)
    requires
        is_canonical_decimal(s),
    ensures
        dec_str(dec_value(s)) == s,
    decreases s.len(),
{
    a::all_digits_drop_last(s);
    a::dec_nonnegative(s.drop_last());
    a::digit_bounds(s.last());
    reveal_with_fuel(dec_value, 2);
    let p = dec_value(s.drop_last());
    let d = digit_value(s.last());
    assert(digit_char(d) == s.last());
    if s.len() == 1 {
        assert(s.drop_last().len() == 0);
        assert(p == 0);
        reveal_with_fuel(dec_str, 2);
        assert_seqs_equal!(s == seq![s.last()]);
    } else {
        a::canonical_drop_last(s);
        a::dec_positive(s.drop_last());
        canonical_print(s.drop_last());
        vstd::arithmetic::div_mod::lemma_div_multiples_vanish_fancy(p, d, 10);
        vstd::arithmetic::div_mod::lemma_mod_multiples_vanish(p, d, 10);
        vstd::arithmetic::div_mod::lemma_small_mod(d as nat, 10);
        assert(p * 10 == 10 * p) by (nonlinear_arith);
        reveal_with_fuel(dec_str, 2);
        assert_seqs_equal!(s == s.drop_last().push(s.last()));
    }
}

pub proof fn too_many(text: Seq<char>, span: Seq<char>, n: int, i: int)
    requires
        span.len() > 0,
        0 <= i <= text.len(),
        n > text.len() - i,
    ensures
        nth_start(text, span, n, i) == -1,
    decreases text.len() - i,
{
    reveal_with_fuel(nth_start, 2);
    if i + span.len() <= text.len() {
        if text.subrange(i, i + span.len()) == span {
            too_many(text, span, n - 1, i + span.len());
        } else {
            too_many(text, span, n, i + 1);
        }
    }
}

pub fn nth(text: &[char], span: &[char], n: usize, i: usize) -> (r: Option<usize>)
    requires
        span.len() > 0,
        n > 0,
        i <= text.len(),
    ensures
        match r {
            Some(k) => k as int == nth_start(text@, span@, n as int, i as int) && k + span.len()
                <= text.len(),
            None => nth_start(text@, span@, n as int, i as int) == -1,
        },
{
    let mut left = n;
    let mut at = i;
    while span.len() <= text.len() - at
        invariant
            span.len() > 0,
            left > 0,
            at <= text.len(),
            nth_start(text@, span@, n as int, i as int) == nth_start(
                text@,
                span@,
                left as int,
                at as int,
            ),
        decreases text.len() - at,
    {
        if a::seq_equal(slice_subrange(text, at, at + span.len()), span) {
            if left == 1 {
                return Some(at);
            }
            left -= 1;
            at += span.len();
        } else {
            at += 1;
        }
    }
    None
}

pub fn chars_le_exec(x: &[char], y: &[char]) -> (r: bool)
    ensures
        r == chars_le(x@, y@),
{
    let mut i = 0usize;
    proof {
        assert_seqs_equal!(x@.skip(0) == x@);
        assert_seqs_equal!(y@.skip(0) == y@);
    }
    while i < x.len()
        invariant
            i <= x.len(),
            i <= y.len(),
            chars_le(x@, y@) == chars_le(x@.skip(i as int), y@.skip(i as int)),
        decreases x.len() - i,
    {
        if i == y.len() {
            return false;
        }
        if x[i] < y[i] {
            return true;
        }
        if x[i] > y[i] {
            return false;
        }
        proof {
            assert_seqs_equal!(x@.skip(i as int).drop_first() == x@.skip(i as int + 1));
            assert_seqs_equal!(y@.skip(i as int).drop_first() == y@.skip(i as int + 1));
        }
        i += 1;
    }
    true
}

pub fn less(x: &Span, y: &Span) -> (r: bool)
    requires
        is_canonical_decimal(x.group@),
        is_canonical_decimal(y.group@),
    ensures
        r == res_le(x@, y@),
{
    if x.start != y.start {
        return x.start < y.start;
    }
    if x.end != y.end {
        return x.end < y.end;
    }
    match a::decimal_cmp(&x.group, &y.group) {
        a::EDecimalCmp::Less => true,
        a::EDecimalCmp::Greater => false,
        a::EDecimalCmp::Equal => chars_le_exec(&x.span, &y.span),
    }
}

pub fn clone_span(x: &Span) -> (r: Span)
    ensures
        r@ == x@,
        r.group@ == x.group@,
{
    Span {
        start: x.start,
        end: x.end,
        group: slice_to_vec(x.group.as_slice()),
        span: slice_to_vec(x.span.as_slice()),
    }
}

proof fn insert_at(x: ResSpan, s: Seq<ResSpan>, i: nat)
    requires
        i <= s.len(),
        forall|j: int| 0 <= j < i ==> !res_le(x, s[j]),
        i == s.len() || res_le(x, s[i as int]),
    ensures
        insert_res(x, s) == s.take(i as int) + seq![x] + s.skip(i as int),
    decreases i,
{
    reveal_with_fuel(insert_res, 2);
    if i > 0 {
        insert_at(x, s.drop_first(), (i - 1) as nat);
        assert_seqs_equal!(s.take(i as int)==seq![s[0]]+s.drop_first().take(i as int-1));
        assert_seqs_equal!(s.skip(i as int)==s.drop_first().skip(i as int-1));
    }
}

pub fn insert(x: Span, mut s: Vec<Span>) -> (r: Vec<Span>)
    requires
        is_canonical_decimal(x.group@),
        valid(s@),
    ensures
        spans(r@) == insert_res(x@, spans(s@)),
        valid(r@),
        r.len() == s.len() + 1,
{
    let mut i = 0usize;
    while i < s.len() && !less(&x, &s[i])
        invariant
            i <= s.len(),
            valid(s@),
            is_canonical_decimal(x.group@),
            forall|j: int| 0 <= j < i ==> !res_le(x@, s@[j]@),
        decreases s.len() - i,
    {
        i += 1;
    }
    let ghost before = s@;
    s.insert(i, x);
    proof {
        insert_at(x@, spans(before), i as nat);
        assert_seqs_equal!(spans(s@)==spans(before).take(i as int)+seq![x@]+spans(before).skip(i as int));
        assert forall|j: int| 0 <= j < s.len() implies is_canonical_decimal(s@[j].group@) by {
            if j < i {
                assert(s@[j] === before[j]);
            } else if j == i {
                assert(s@[j] === x);
            } else {
                assert(s@[j] === before[j - 1]);
            }
        }
    }
    s
}

pub fn sorted(s: &Vec<Span>) -> (r: Vec<Span>)
    requires
        valid(s@),
    ensures
        spans(r@) == sort_res(spans(s@)),
        valid(r@),
        r.len() == s.len(),
{
    let mut r = Vec::new();
    let mut i = s.len();
    while i > 0
        invariant
            i <= s.len(),
            valid(s@),
            valid(r@),
            r.len() == s.len() - i,
            spans(r@) == sort_res(spans(s@).skip(i as int)),
        decreases i,
    {
        let x = clone_span(&s[i - 1]);
        r = insert(x, r);
        proof {
            assert_seqs_equal!(spans(s@).skip(i as int-1).drop_first()==spans(s@).skip(i as int));
            reveal_with_fuel(sort_res, 2);
        }
        i -= 1;
    }
    proof {
        assert_seqs_equal!(spans(s@).skip(0)==spans(s@));
    }
    r
}

pub fn contains_group(v: &Vec<Vec<char>>, key: &[char]) -> (r: bool)
    requires
        canon(v@),
        is_canonical_decimal(key@),
    ensures
        r == groups(v@).contains(dec_value(key@)),
{
    let mut i = 0usize;
    while i < v.len()
        invariant
            i <= v.len(),
            canon(v@),
            is_canonical_decimal(key@),
            forall|j: int| 0 <= j < i ==> dec_value(v@[j]@) != dec_value(key@),
        decreases v.len() - i,
    {
        match a::decimal_cmp(&v[i], key) {
            a::EDecimalCmp::Equal => {
                proof {
                    assert(groups(v@)[i as int] == dec_value(key@));
                }
                return true;
            },
            _ => {},
        }
        i += 1;
    }
    false
}

pub fn group_list_exec(s: &Vec<Span>, i: usize, mut acc: Vec<Vec<char>>) -> (r: Vec<Vec<char>>)
    requires
        i <= s.len(),
        valid(s@),
        canon(acc@),
    ensures
        groups(r@) == group_list(spans(s@).skip(i as int), groups(acc@)),
        canon(r@),
        r.len() <= acc.len() + s.len() - i,
{
    let ghost whole = group_list(spans(s@).skip(i as int), groups(acc@));
    let ghost most = acc.len() + s.len() - i;
    let mut at = i;
    while at < s.len()
        invariant
            at <= s.len(),
            valid(s@),
            canon(acc@),
            acc.len() + s.len() - at <= most,
            whole == group_list(spans(s@).skip(at as int), groups(acc@)),
        decreases s.len() - at,
    {
        proof {
            assert_seqs_equal!(spans(s@).skip(at as int).drop_first()==spans(s@).skip(at as int+1));
        }
        if !contains_group(&acc, &s[at].group) {
            let g = slice_to_vec(s[at].group.as_slice());
            proof {
                assert_seqs_equal!(groups(acc@.push(g))==groups(acc@).push(dec_value(g@)));
            }
            acc.push(g);
        }
        at += 1;
    }
    acc
}

pub fn groups_subset(x: &Vec<Vec<char>>, y: &Vec<Vec<char>>) -> (r: bool)
    requires
        canon(x@),
        canon(y@),
    ensures
        r == (forall|i: int|
            0 <= i < groups(x@).len() ==> groups(y@).contains(#[trigger] groups(x@)[i])),
{
    let mut i = 0usize;
    while i < x.len()
        invariant
            i <= x.len(),
            canon(x@),
            canon(y@),
            forall|j: int| 0 <= j < i ==> groups(y@).contains(#[trigger] groups(x@)[j]),
        decreases x.len() - i,
    {
        if !contains_group(y, &x[i]) {
            proof {
                assert(groups(x@)[i as int] == dec_value(x@[i as int]@));
                assert(!groups(y@).contains(groups(x@)[i as int]));
            }
            return false;
        }
        i += 1;
    }
    true
}

pub fn same(x: &Vec<Vec<char>>, y: &Vec<Vec<char>>) -> (r: bool)
    requires
        canon(x@),
        canon(y@),
    ensures
        r == same_groups(groups(x@), groups(y@)),
{
    groups_subset(x, y) && groups_subset(y, x)
}

pub fn side(name: &[char], s: &Vec<Span>, i: usize, prev: usize) -> (r: Result<
    Vec<char>,
    Vec<char>,
>)
    requires
        i <= s.len(),
        valid(s@),
    ensures
        match r {
            Ok(t) => side_out(name@, spans(s@).skip(i as int), prev as int) == Ok(t@),
            Err(e) => side_out(name@, spans(s@).skip(i as int), prev as int) == Err(e@),
        },
{
    let ghost all = spans(s@);
    let ghost whole = side_out(name@, all.skip(i as int), prev as int);
    let mut out: Vec<char> = Vec::new();
    let mut at = i;
    let mut end = prev;
    proof {
        match whole {
            Ok(t) => {
                assert_seqs_equal!(out@ + t == t);
            },
            Err(_) => {},
        }
    }
    while at < s.len()
        invariant
            at <= s.len(),
            valid(s@),
            all == spans(s@),
            whole == side_out(name@, all.skip(i as int), prev as int),
            whole == after(out@, side_out(name@, all.skip(at as int), end as int)),
        decreases s.len() - at,
    {
        let x = &s[at];
        proof {
            assert_seqs_equal!(all.skip(at as int).drop_first()==all.skip(at as int+1));
            assert(all.skip(at as int)[0] == x@);
        }
        if x.start < end {
            let mut e = a::concat_chars(crate::resolve_text::overlap(), slice_to_vec(name));
            e = a::concat_chars(e, crate::resolve_text::offset());
            e = a::concat_chars(e, a::decimal_chars(x.start));
            proof {
                reveal_with_fuel(side_out, 2);
                assert(side_out(name@, all.skip(at as int), end as int) == Err::<
                    Seq<char>,
                    Seq<char>,
                >(e@));
            }
            return Err(e);
        }
        let mut row = slice_to_vec(x.group.as_slice());
        proof {
            canonical_print(x.group@);
        }
        row.push('\t');
        row = a::concat_chars(row, slice_to_vec(name));
        row.push('\t');
        row = a::concat_chars(row, a::decimal_chars(x.start));
        row.push('\t');
        row = a::concat_chars(row, slice_to_vec(x.span.as_slice()));
        row.push('\n');
        proof {
            reveal_strlit("\t");
            reveal_strlit("\n");
            assert_seqs_equal!(row@ == dec_str(x@.group) + "\t"@ + name@ + "\t"@ + dec_str(x@.start) + "\t"@ + x@.span + "\n"@);
            match side_out(name@, all.skip(at as int + 1), x.end as int) {
                Ok(t) => {
                    assert_seqs_equal!(out@ + (row@ + t) == (out@ + row@) + t);
                },
                Err(_) => {},
            }
        }
        out = a::concat_chars(out, row);
        end = x.end;
        at += 1;
    }
    proof {
        assert_seqs_equal!(out@ + Seq::empty() == out@);
    }
    Ok(out)
}

// The outcome of a side whose rows so far wrote `text`.
pub open spec fn after(text: Seq<char>, rest: Result<Seq<char>, Seq<char>>) -> Result<
    Seq<char>,
    Seq<char>,
> {
    match rest {
        Ok(t) => Ok(text + t),
        Err(e) => Err(e),
    }
}

} // verus!
