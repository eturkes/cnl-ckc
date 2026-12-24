#[cfg(verus_keep_ghost)]
use vstd::arithmetic::div_mod::{lemma_mod_multiples_vanish, lemma_small_mod};
#[cfg(verus_keep_ghost)]
use vstd::arithmetic::mul::lemma_mul_equality_converse;
use vstd::prelude::*;
use vstd::slice::{slice_subrange, slice_to_vec};
#[cfg(verus_keep_ghost)]
use vstd::{assert_seqs_equal, assert_sets_equal};

verus! {

fn ascii_digit(c: char) -> (r: bool)
    ensures
        r == ckc_spec::align::is_ascii_digit(c),
{
    c >= '0' && c <= '9'
}

fn all_ascii_digits(s: &[char]) -> (r: bool)
    ensures
        r == ckc_spec::align::all_ascii_digits(s@),
{
    let mut i = 0usize;
    while i < s.len()
        invariant
            i <= s@.len(),
            forall|j: int| 0 <= j < i ==> ckc_spec::align::is_ascii_digit(s@[j]),
        decreases s.len() - i,
    {
        if !ascii_digit(s[i]) {
            return false;
        }
        i += 1;
    }
    true
}

pub(crate) fn canonical_decimal(s: &[char]) -> (r: bool)
    ensures
        r == ckc_spec::align::is_canonical_decimal(s@),
{
    if s.len() == 0 {
        false
    } else if s.len() > 1 && s[0] == '0' {
        false
    } else {
        all_ascii_digits(s)
    }
}

fn digit_value(c: char) -> (d: usize)
    requires
        ckc_spec::align::is_ascii_digit(c),
    ensures
        d as int == ckc_spec::align::digit_value(c),
        d <= 9,
{
    if c == '0' {
        0
    } else if c == '1' {
        1
    } else if c == '2' {
        2
    } else if c == '3' {
        3
    } else if c == '4' {
        4
    } else if c == '5' {
        5
    } else if c == '6' {
        6
    } else if c == '7' {
        7
    } else if c == '8' {
        8
    } else {
        9
    }
}

proof fn prefix_push<A>(s: Seq<A>, i: int)
    requires
        0 <= i < s.len(),
    ensures
        s.subrange(0, i + 1) == s.subrange(0, i).push(s[i]),
{
    assert_seqs_equal!(s.subrange(0, i + 1) == s.subrange(0, i).push(s[i]));
}

proof fn dec_push(s: Seq<char>, c: char)
    ensures
        ckc_spec::align::dec_value(s.push(c)) == ckc_spec::align::dec_value(s) * 10
            + ckc_spec::align::digit_value(c),
{
    assert_seqs_equal!(s.push(c).drop_last() == s);
    assert(s.push(c).last() == c);
    reveal_with_fuel(ckc_spec::align::dec_value, 2);
}

pub(crate) proof fn digit_bounds(c: char)
    requires
        ckc_spec::align::is_ascii_digit(c),
    ensures
        0 <= ckc_spec::align::digit_value(c),
        ckc_spec::align::digit_value(c) <= 9,
{
}

pub(crate) proof fn all_digits_drop_last(s: Seq<char>)
    requires
        s.len() > 0,
        ckc_spec::align::all_ascii_digits(s),
    ensures
        ckc_spec::align::all_ascii_digits(s.drop_last()),
{
    assert forall|i: int|
        #![auto]
        0 <= i < s.drop_last().len() ==> ckc_spec::align::is_ascii_digit(s.drop_last()[i]) by {
        if 0 <= i < s.drop_last().len() {
            assert(i < s.len());
            assert(s.drop_last()[i] == s[i]);
        }
    }
}

pub(crate) proof fn canonical_drop_last(s: Seq<char>)
    requires
        s.len() > 1,
        ckc_spec::align::is_canonical_decimal(s),
    ensures
        ckc_spec::align::is_canonical_decimal(s.drop_last()),
{
    all_digits_drop_last(s);
    assert(s.drop_last().len() == s.len() - 1);
    if s.drop_last().len() > 1 {
        assert(s.drop_last()[0] == s[0]);
    }
}

pub(crate) proof fn dec_nonnegative(s: Seq<char>)
    requires
        ckc_spec::align::all_ascii_digits(s),
    ensures
        ckc_spec::align::dec_value(s) >= 0,
    decreases s.len(),
{
    reveal_with_fuel(ckc_spec::align::dec_value, 2);
    if s.len() > 0 {
        all_digits_drop_last(s);
        dec_nonnegative(s.drop_last());
        digit_bounds(s.last());
    }
}

pub(crate) proof fn dec_positive(s: Seq<char>)
    requires
        ckc_spec::align::is_canonical_decimal(s),
        s[0] != '0',
    ensures
        ckc_spec::align::dec_value(s) > 0,
    decreases s.len(),
{
    reveal_with_fuel(ckc_spec::align::dec_value, 2);
    digit_bounds(s.last());
    if s.len() == 1 {
        assert(s.last() == s[0]);
        assert(ckc_spec::align::digit_value(s[0]) > 0);
    } else {
        canonical_drop_last(s);
        assert(s.drop_last()[0] == s[0]);
        dec_positive(s.drop_last());
    }
}

proof fn canonical_injective(a: Seq<char>, b: Seq<char>)
    requires
        ckc_spec::align::is_canonical_decimal(a),
        ckc_spec::align::is_canonical_decimal(b),
        ckc_spec::align::dec_value(a) == ckc_spec::align::dec_value(b),
    ensures
        a == b,
    decreases a.len() + b.len(),
{
    assert(a.len() > 0 && b.len() > 0);
    let ap = a.drop_last();
    let bp = b.drop_last();
    let da = ckc_spec::align::digit_value(a.last());
    let db = ckc_spec::align::digit_value(b.last());
    all_digits_drop_last(a);
    all_digits_drop_last(b);
    dec_nonnegative(ap);
    dec_nonnegative(bp);
    digit_bounds(a.last());
    digit_bounds(b.last());
    reveal_with_fuel(ckc_spec::align::dec_value, 2);
    let va = ckc_spec::align::dec_value(ap);
    let vb = ckc_spec::align::dec_value(bp);
    assert(ckc_spec::align::dec_value(a) == va * 10 + da);
    assert(ckc_spec::align::dec_value(b) == vb * 10 + db);
    lemma_mod_multiples_vanish(va, da, 10);
    lemma_mod_multiples_vanish(vb, db, 10);
    lemma_small_mod(da as nat, 10);
    lemma_small_mod(db as nat, 10);
    assert(da % 10 == da);
    assert(db % 10 == db);
    assert(va * 10 == 10 * va) by (nonlinear_arith);
    assert(vb * 10 == 10 * vb) by (nonlinear_arith);
    assert((va * 10 + da) % 10 == da);
    assert((vb * 10 + db) % 10 == db);
    assert(va * 10 + da == vb * 10 + db);
    assert(da == db);
    assert(va * 10 + da == vb * 10 + da);
    assert(va * 10 == vb * 10);
    assert(10 * va == 10 * vb);
    lemma_mul_equality_converse(10, va, vb);
    if a.len() == 1 {
        if b.len() > 1 {
            canonical_drop_last(b);
            assert(bp[0] == b[0]);
            dec_positive(bp);
            assert(false);
        }
        assert(a == seq![a.last()]);
        assert(b == seq![b.last()]);
        assert(a.last() == b.last());
    } else if b.len() == 1 {
        canonical_drop_last(a);
        assert(ap[0] == a[0]);
        dec_positive(ap);
        assert(false);
    } else {
        canonical_drop_last(a);
        canonical_drop_last(b);
        canonical_injective(ap, bp);
        assert(a == ap.push(a.last()));
        assert(b == bp.push(b.last()));
        assert(a.last() == b.last());
    }
}

pub enum EDecimalCmp {
    Less,
    Equal,
    Greater,
}

pub open spec fn decimal_cmp_contract(c: EDecimalCmp, a: Seq<char>, b: Seq<char>) -> bool {
    match c {
        EDecimalCmp::Less => ckc_spec::align::dec_value(a) < ckc_spec::align::dec_value(b),
        EDecimalCmp::Equal => ckc_spec::align::dec_value(a) == ckc_spec::align::dec_value(b),
        EDecimalCmp::Greater => ckc_spec::align::dec_value(a) > ckc_spec::align::dec_value(b),
    }
}

// Digits of a number of `len` digits that stand before the last `left` places.
pub open spec fn upper(len: int, left: int) -> int {
    if len >= left {
        len - left
    } else {
        0
    }
}

proof fn place(s: Seq<char>, left: int)
    requires
        0 < left,
        ckc_spec::align::all_ascii_digits(s),
    ensures
        ckc_spec::align::dec_value(s.take(upper(s.len() as int, left - 1)))
            == ckc_spec::align::dec_value(s.take(upper(s.len() as int, left))) * 10 + if s.len()
            >= left {
            ckc_spec::align::digit_value(s[s.len() - left])
        } else {
            0
        },
{
    reveal_with_fuel(ckc_spec::align::dec_value, 2);
    if s.len() >= left {
        let k = s.len() - left;
        assert_seqs_equal!(s.take(k + 1).drop_last() == s.take(k));
        assert(s.take(k + 1).last() == s[k]);
    } else {
        assert(s.take(0).len() == 0);
    }
}

pub(crate) fn decimal_cmp(a: &[char], b: &[char]) -> (c: EDecimalCmp)
    requires
        ckc_spec::align::all_ascii_digits(a@),
        ckc_spec::align::all_ascii_digits(b@),
    ensures
        decimal_cmp_contract(c, a@, b@),
{
    let mut c = EDecimalCmp::Equal;
    let mut left = if a.len() >= b.len() {
        a.len()
    } else {
        b.len()
    };
    proof {
        assert(a@.take(0).len() == 0 && b@.take(0).len() == 0);
    }
    while left > 0
        invariant
            ckc_spec::align::all_ascii_digits(a@),
            ckc_spec::align::all_ascii_digits(b@),
            decimal_cmp_contract(
                c,
                a@.take(upper(a@.len() as int, left as int)),
                b@.take(upper(b@.len() as int, left as int)),
            ),
        decreases left,
    {
        let da = if a.len() >= left {
            digit_value(a[a.len() - left])
        } else {
            0
        };
        let db = if b.len() >= left {
            digit_value(b[b.len() - left])
        } else {
            0
        };
        proof {
            place(a@, left as int);
            place(b@, left as int);
        }
        c =
        match c {
            EDecimalCmp::Equal => if da < db {
                EDecimalCmp::Less
            } else if da > db {
                EDecimalCmp::Greater
            } else {
                EDecimalCmp::Equal
            },
            other => other,
        };
        left -= 1;
    }
    proof {
        assert_seqs_equal!(a@.take(a@.len() as int) == a@);
        assert_seqs_equal!(b@.take(b@.len() as int) == b@);
    }
    c
}

fn decimal_le(a: &[char], b: &[char]) -> (r: bool)
    requires
        ckc_spec::align::all_ascii_digits(a@),
        ckc_spec::align::all_ascii_digits(b@),
    ensures
        r == (ckc_spec::align::dec_value(a@) <= ckc_spec::align::dec_value(b@)),
{
    match decimal_cmp(a, b) {
        EDecimalCmp::Greater => false,
        _ => true,
    }
}

pub(crate) fn bounded_decimal(s: &[char], bound: usize) -> (r: Option<usize>)
    requires
        ckc_spec::align::is_canonical_decimal(s@),
    ensures
        match r {
            Some(v) => v <= bound && v as int == ckc_spec::align::dec_value(s@),
            None => ckc_spec::align::dec_value(s@) > bound as int,
        },
{
    assert(ckc_spec::align::all_ascii_digits(s@));
    let mut i = 0usize;
    let mut value = 0usize;
    let mut over = false;
    while i < s.len()
        invariant
            i <= s@.len(),
            ckc_spec::align::all_ascii_digits(s@),
            value <= bound,
            !over ==> value as int == ckc_spec::align::dec_value(s@.subrange(0, i as int)),
            over ==> ckc_spec::align::dec_value(s@.subrange(0, i as int)) > bound as int,
        decreases s.len() - i,
    {
        assert(ckc_spec::align::is_ascii_digit(s@[i as int]));
        let d = digit_value(s[i]);
        proof {
            prefix_push(s@, i as int);
            dec_push(s@.subrange(0, i as int), s@[i as int]);
        }
        if over {
            assert(ckc_spec::align::digit_value(s@[i as int]) >= 0);
        } else {
            match value.checked_mul(10) {
                None => {
                    over = true;
                },
                Some(m) => {
                    match m.checked_add(d) {
                        None => {
                            over = true;
                        },
                        Some(next) => {
                            if next > bound {
                                over = true;
                            } else {
                                value = next;
                            }
                        },
                    }
                },
            }
        }
        i += 1;
    }
    proof {
        assert_seqs_equal!(s@.subrange(0, s@.len() as int) == s@);
    }
    if over {
        None
    } else {
        Some(value)
    }
}

pub(crate) fn seq_equal(a: &[char], b: &[char]) -> (r: bool)
    ensures
        r == (a@ == b@),
{
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0usize;
    while i < a.len()
        invariant
            a@.len() == b@.len(),
            i <= a@.len(),
            forall|j: int| 0 <= j < i ==> a@[j] == b@[j],
        decreases a.len() - i,
    {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    proof {
        assert_seqs_equal!(a@ == b@);
    }
    true
}

proof fn side_names_distinct()
    ensures
        "src"@ != "ace"@,
{
    reveal_strlit("src");
    reveal_strlit("ace");
    assert("src"@.len() == 3);
    assert("ace"@.len() == 3);
    assert("src"@[0] == 's');
    assert("ace"@[0] == 'a');
}

fn is_src(s: &[char]) -> (r: bool)
    ensures
        r == (s@ == "src"@),
{
    let mut name = Vec::new();
    name.push('s');
    name.push('r');
    name.push('c');
    proof {
        reveal_strlit("src");
        assert_seqs_equal!(name@ == "src"@);
    }
    seq_equal(s, name.as_slice())
}

fn is_ace(s: &[char]) -> (r: bool)
    ensures
        r == (s@ == "ace"@),
{
    let mut name = Vec::new();
    name.push('a');
    name.push('c');
    name.push('e');
    proof {
        reveal_strlit("ace");
        assert_seqs_equal!(name@ == "ace"@);
    }
    seq_equal(s, name.as_slice())
}

pub enum EViolation {
    MissingTrailingNewline,
    EmptyFile,
    FieldCount { row: usize },
    GroupCanonical { row: usize },
    StartCanonical { row: usize },
    EmptySpan { row: usize },
    SideVocab { row: usize },
    OutOfRange { row: usize },
    SpanMismatch { row: usize },
    NotBothSided,
    OverlapSrc,
    OverlapAce,
}

impl View for EViolation {
    type V = ckc_spec::align::Violation;

    open spec fn view(&self) -> ckc_spec::align::Violation {
        match self {
            EViolation::MissingTrailingNewline => ckc_spec::align::Violation::MissingTrailingNewline,
            EViolation::EmptyFile => ckc_spec::align::Violation::EmptyFile,
            EViolation::FieldCount { row } => ckc_spec::align::Violation::FieldCount {
                row: *row as int,
            },
            EViolation::GroupCanonical { row } => ckc_spec::align::Violation::GroupCanonical {
                row: *row as int,
            },
            EViolation::StartCanonical { row } => ckc_spec::align::Violation::StartCanonical {
                row: *row as int,
            },
            EViolation::EmptySpan { row } => ckc_spec::align::Violation::EmptySpan {
                row: *row as int,
            },
            EViolation::SideVocab { row } => ckc_spec::align::Violation::SideVocab {
                row: *row as int,
            },
            EViolation::OutOfRange { row } => ckc_spec::align::Violation::OutOfRange {
                row: *row as int,
            },
            EViolation::SpanMismatch { row } => ckc_spec::align::Violation::SpanMismatch {
                row: *row as int,
            },
            EViolation::NotBothSided => ckc_spec::align::Violation::NotBothSided,
            EViolation::OverlapSrc => ckc_spec::align::Violation::OverlapSrc,
            EViolation::OverlapAce => ckc_spec::align::Violation::OverlapAce,
        }
    }
}

pub open spec fn option_violation_view(v: Option<EViolation>) -> Option<
    ckc_spec::align::Violation,
> {
    match v {
        Some(x) => Some(x@),
        None => None,
    }
}

pub struct ERawSpan {
    pub start: usize,
    pub end: usize,
    pub group: Vec<char>,
}

impl View for ERawSpan {
    type V = ckc_spec::align::RawSpan;

    open spec fn view(&self) -> ckc_spec::align::RawSpan {
        ckc_spec::align::RawSpan {
            start: self.start as int,
            end: self.end as int,
            group: ckc_spec::align::dec_value(self.group@),
        }
    }
}

pub open spec fn raw_view(s: Seq<ERawSpan>) -> Seq<ckc_spec::align::RawSpan>
    decreases s.len(),
{
    if s.len() == 0 {
        Seq::empty()
    } else {
        seq![s[0]@] + raw_view(s.drop_first())
    }
}

pub open spec fn raw_groups_canonical(s: Seq<ERawSpan>) -> bool {
    forall|i: int| #![auto] 0 <= i < s.len() ==> ckc_spec::align::is_canonical_decimal(s[i].group@)
}

pub enum ERows {
    Err(EViolation),
    Ok { src: Vec<ERawSpan>, ace: Vec<ERawSpan> },
}

pub open spec fn rows_contract(
    r: ERows,
    rows: Seq<Seq<char>>,
    n: int,
    src_text: Seq<char>,
    ace_text: Seq<char>,
) -> bool {
    match r {
        ERows::Err(v) => ckc_spec::align::rows_violation(rows, n, src_text, ace_text) == Some(v@),
        ERows::Ok { src, ace } => {
            &&& ckc_spec::align::rows_violation(rows, n, src_text, ace_text) is None
            &&& raw_view(src@) == ckc_spec::align::side_spans(rows, "src"@)
            &&& raw_view(ace@) == ckc_spec::align::side_spans(rows, "ace"@)
            &&& raw_groups_canonical(src@)
            &&& raw_groups_canonical(ace@)
        },
    }
}

pub open spec fn seqs_view(s: Seq<Vec<char>>) -> Seq<Seq<char>>
    decreases s.len(),
{
    if s.len() == 0 {
        Seq::empty()
    } else {
        seq![s[0]@] + seqs_view(s.drop_first())
    }
}

proof fn seqs_view_concat(a: Seq<Vec<char>>, b: Seq<Vec<char>>)
    ensures
        seqs_view(a + b) == seqs_view(a) + seqs_view(b),
    decreases a.len(),
{
    reveal_with_fuel(seqs_view, 2);
    if a.len() > 0 {
        assert_seqs_equal!((a + b).drop_first() == a.drop_first() + b);
        seqs_view_concat(a.drop_first(), b);
    } else {
        assert(a == Seq::<Vec<char>>::empty());
    }
}

pub(crate) proof fn seqs_view_len(s: Seq<Vec<char>>)
    ensures
        seqs_view(s).len() == s.len(),
    decreases s.len(),
{
    reveal_with_fuel(seqs_view, 2);
    if s.len() > 0 {
        seqs_view_len(s.drop_first());
    }
}

pub(crate) proof fn seqs_view_index(s: Seq<Vec<char>>, i: int)
    requires
        0 <= i < s.len(),
        i < seqs_view(s).len(),
    ensures
        seqs_view(s)[i] == s[i]@,
    decreases i,
{
    reveal_with_fuel(seqs_view, 2);
    if i > 0 {
        seqs_view_len(s.drop_first());
        seqs_view_index(s.drop_first(), i - 1);
        assert(s.drop_first()[i - 1] == s[i]);
    }
}

proof fn raw_view_concat(a: Seq<ERawSpan>, b: Seq<ERawSpan>)
    ensures
        raw_view(a + b) == raw_view(a) + raw_view(b),
    decreases a.len(),
{
    reveal_with_fuel(raw_view, 2);
    if a.len() > 0 {
        assert_seqs_equal!((a + b).drop_first() == a.drop_first() + b);
        raw_view_concat(a.drop_first(), b);
    } else {
        assert(a == Seq::<ERawSpan>::empty());
    }
}

proof fn raw_view_len(s: Seq<ERawSpan>)
    ensures
        raw_view(s).len() == s.len(),
    decreases s.len(),
{
    reveal_with_fuel(raw_view, 2);
    if s.len() > 0 {
        raw_view_len(s.drop_first());
    }
}

proof fn raw_view_index(s: Seq<ERawSpan>, i: int)
    requires
        0 <= i < s.len(),
        i < raw_view(s).len(),
    ensures
        raw_view(s)[i] == s[i]@,
    decreases i,
{
    reveal_with_fuel(raw_view, 2);
    if i > 0 {
        raw_view_len(s.drop_first());
        raw_view_index(s.drop_first(), i - 1);
        assert(s.drop_first()[i - 1] == s[i]);
    }
}

proof fn split_nonempty(s: Seq<char>, sep: char)
    ensures
        ckc_spec::align::split_at_seps(s, sep).len() > 0,
    decreases s.len(),
{
    if s.len() > 0 {
        split_nonempty(s.drop_first(), sep);
    }
}

// One element on in a suffix: the loops below walk an index whose invariant speaks of `skip(i)`.
proof fn skip_first<A>(s: Seq<A>, i: int)
    requires
        0 <= i < s.len(),
    ensures
        s.skip(i).len() > 0,
        s.skip(i)[0] == s[i],
        s.skip(i).drop_first() == s.skip(i + 1),
{
    assert_seqs_equal!(s.skip(i).drop_first() == s.skip(i + 1));
}

proof fn skip_ends<A>(s: Seq<A>)
    ensures
        s.skip(0) == s,
        s.skip(s.len() as int) == Seq::<A>::empty(),
{
    assert_seqs_equal!(s.skip(0) == s);
    assert_seqs_equal!(s.skip(s.len() as int) == Seq::<A>::empty());
}

// The pieces of a text whose first piece already holds `cur`.
pub open spec fn glue(cur: Seq<char>, rest: Seq<Seq<char>>) -> Seq<Seq<char>> {
    seq![cur + rest[0]] + rest.drop_first()
}

proof fn split_step(s: Seq<char>, sep: char, i: int, cur: Seq<char>)
    requires
        0 <= i < s.len(),
    ensures
        glue(cur, ckc_spec::align::split_at_seps(s.skip(i), sep)) == if s[i] == sep {
            seq![cur] + glue(Seq::empty(), ckc_spec::align::split_at_seps(s.skip(i + 1), sep))
        } else {
            glue(cur.push(s[i]), ckc_spec::align::split_at_seps(s.skip(i + 1), sep))
        },
{
    skip_first(s, i);
    let next = ckc_spec::align::split_at_seps(s.skip(i + 1), sep);
    split_nonempty(s.skip(i + 1), sep);
    let here = ckc_spec::align::split_at_seps(s.skip(i), sep);
    if s[i] == sep {
        assert(here == seq![Seq::<char>::empty()] + next);
        assert_seqs_equal!(here.drop_first() == next);
        assert_seqs_equal!(cur + here[0] == cur);
        assert_seqs_equal!(Seq::<char>::empty() + next[0] == next[0]);
        assert_seqs_equal!(glue(Seq::empty(), next) == next);
    } else {
        assert(here == seq![seq![s[i]] + next[0]] + next.drop_first());
        assert_seqs_equal!(here.drop_first() == next.drop_first());
        assert_seqs_equal!(cur + here[0] == cur.push(s[i]) + next[0]);
    }
}

proof fn seqs_view_push(s: Seq<Vec<char>>, x: Vec<char>)
    ensures
        seqs_view(s.push(x)) == seqs_view(s).push(x@),
{
    assert_seqs_equal!(s.push(x) == s + seq![x]);
    seqs_view_concat(s, seq![x]);
    reveal_with_fuel(seqs_view, 2);
    assert_seqs_equal!(seqs_view(seq![x]) == seq![x@]);
}

pub(crate) fn split_at_seps(s: &[char], sep: char) -> (out: Vec<Vec<char>>)
    ensures
        seqs_view(out@) == ckc_spec::align::split_at_seps(s@, sep),
{
    let mut out: Vec<Vec<char>> = Vec::new();
    let mut cur: Vec<char> = Vec::new();
    let mut i = 0usize;
    let ghost whole = ckc_spec::align::split_at_seps(s@, sep);
    proof {
        skip_ends(s@);
        split_nonempty(s@, sep);
        assert_seqs_equal!(cur@ + whole[0] == whole[0]);
        assert_seqs_equal!(seqs_view(out@) + glue(cur@, whole) == whole);
    }
    while i < s.len()
        invariant
            i <= s@.len(),
            whole == seqs_view(out@) + glue(
                cur@,
                ckc_spec::align::split_at_seps(s@.skip(i as int), sep),
            ),
        decreases s.len() - i,
    {
        proof {
            split_step(s@, sep, i as int, cur@);
        }
        if s[i] == sep {
            let ghost before = out@;
            let ghost rest = glue(
                Seq::empty(),
                ckc_spec::align::split_at_seps(s@.skip(i as int + 1), sep),
            );
            proof {
                seqs_view_push(before, cur);
                assert_seqs_equal!(
                    seqs_view(before) + (seq![cur@] + rest) == seqs_view(before).push(cur@) + rest
                );
            }
            out.push(cur);
            cur = Vec::new();
        } else {
            cur.push(s[i]);
        }
        i += 1;
    }
    proof {
        skip_ends(s@);
        let last = ckc_spec::align::split_at_seps(s@.skip(i as int), sep);
        assert(last == seq![Seq::<char>::empty()]);
        assert_seqs_equal!(cur@ + last[0] == cur@);
        assert_seqs_equal!(glue(cur@, last) == seq![cur@]);
        seqs_view_push(out@, cur);
        assert_seqs_equal!(seqs_view(out@) + seq![cur@] == seqs_view(out@).push(cur@));
    }
    out.push(cur);
    out
}

fn row_violation(row: &[char], n: usize, src: &[char], ace: &[char]) -> (r: Option<EViolation>)
    ensures
        option_violation_view(r) == ckc_spec::align::row_violation(row@, n as int, src@, ace@),
{
    let fields = split_at_seps(row, '\t');
    proof {
        seqs_view_len(fields@);
    }
    if fields.len() != 4 {
        return Some(EViolation::FieldCount { row: n });
    }
    proof {
        seqs_view_index(fields@, 0);
        seqs_view_index(fields@, 1);
        seqs_view_index(fields@, 2);
        seqs_view_index(fields@, 3);
    }
    if !canonical_decimal(fields[0].as_slice()) {
        return Some(EViolation::GroupCanonical { row: n });
    }
    if !canonical_decimal(fields[2].as_slice()) {
        return Some(EViolation::StartCanonical { row: n });
    }
    if fields[3].len() == 0 {
        return Some(EViolation::EmptySpan { row: n });
    }
    let src_side = is_src(fields[1].as_slice());
    let ace_side = is_ace(fields[1].as_slice());
    if !src_side && !ace_side {
        return Some(EViolation::SideVocab { row: n });
    }
    let text = if src_side {
        src
    } else {
        ace
    };
    let start = match bounded_decimal(fields[2].as_slice(), text.len()) {
        None => return Some(EViolation::OutOfRange { row: n }),
        Some(v) => v,
    };
    if fields[3].len() > text.len() - start {
        return Some(EViolation::OutOfRange { row: n });
    }
    let end = start + fields[3].len();
    let got = slice_subrange(text, start, end);
    if !seq_equal(got, fields[3].as_slice()) {
        return Some(EViolation::SpanMismatch { row: n });
    }
    None
}

proof fn raw_view_push(s: Seq<ERawSpan>, x: ERawSpan)
    ensures
        raw_view(s.push(x)) == raw_view(s).push(x@),
{
    assert_seqs_equal!(s.push(x) == s + seq![x]);
    raw_view_concat(s, seq![x]);
    reveal_with_fuel(raw_view, 2);
    assert_seqs_equal!(raw_view(seq![x]) == seq![x@]);
}

// Row i's part of one side's spans.
pub open spec fn side_part(row: Seq<char>, side: Seq<char>) -> Seq<ckc_spec::align::RawSpan> {
    let fields = ckc_spec::align::split_at_seps(row, '\t');
    if fields.len() == 4 && fields[1] == side {
        seq![
            ckc_spec::align::RawSpan {
                start: ckc_spec::align::dec_value(fields[2]),
                end: ckc_spec::align::dec_value(fields[2]) + fields[3].len(),
                group: ckc_spec::align::dec_value(fields[0]),
            },
        ]
    } else {
        Seq::empty()
    }
}

proof fn side_step(
    rows: Seq<Seq<char>>,
    i: int,
    side: Seq<char>,
    acc: Seq<ckc_spec::align::RawSpan>,
)
    requires
        0 <= i < rows.len(),
    ensures
        acc + ckc_spec::align::side_spans(rows.skip(i), side) == acc + side_part(rows[i], side)
            + ckc_spec::align::side_spans(rows.skip(i + 1), side),
{
    skip_first(rows, i);
    let rest = ckc_spec::align::side_spans(rows.skip(i + 1), side);
    assert_seqs_equal!(
        ckc_spec::align::side_spans(rows.skip(i), side) == side_part(rows[i], side) + rest
    );
    assert_seqs_equal!(
        acc + (side_part(rows[i], side) + rest) == acc + side_part(rows[i], side) + rest
    );
}

// The span a row without violation states, and whether its side is the source.
fn row_span(row: &[char], n: usize, src: &[char], ace: &[char]) -> (r: (bool, ERawSpan))
    requires
        ckc_spec::align::row_violation(row@, n as int, src@, ace@) is None,
    ensures
        ckc_spec::align::is_canonical_decimal(r.1.group@),
        side_part(row@, "src"@) == if r.0 {
            seq![r.1@]
        } else {
            Seq::empty()
        },
        side_part(row@, "ace"@) == if r.0 {
            Seq::empty()
        } else {
            seq![r.1@]
        },
{
    let fields = split_at_seps(row, '\t');
    proof {
        side_names_distinct();
        seqs_view_len(fields@);
        seqs_view_index(fields@, 0);
        seqs_view_index(fields@, 1);
        seqs_view_index(fields@, 2);
        seqs_view_index(fields@, 3);
    }
    let src_side = is_src(fields[1].as_slice());
    let text = if src_side {
        src
    } else {
        ace
    };
    let start = match bounded_decimal(fields[2].as_slice(), text.len()) {
        Some(v) => v,
        None => {
            assert(false);
            0
        },
    };
    let end = start + fields[3].len();
    (src_side, ERawSpan { start, end, group: slice_to_vec(fields[0].as_slice()) })
}

fn rows_scan(rows: &[Vec<char>], n: usize, src_text: &[char], ace_text: &[char]) -> (r: ERows)
    requires
        n >= 1,
        n as int - 1 + rows@.len() <= usize::MAX as int,
    ensures
        rows_contract(r, seqs_view(rows@), n as int, src_text@, ace_text@),
{
    let ghost all = seqs_view(rows@);
    let mut src: Vec<ERawSpan> = Vec::new();
    let mut ace: Vec<ERawSpan> = Vec::new();
    let mut i = 0usize;
    proof {
        seqs_view_len(rows@);
        skip_ends(all);
        assert_seqs_equal!(
            raw_view(src@) + ckc_spec::align::side_spans(all, "src"@)
                == ckc_spec::align::side_spans(all, "src"@)
        );
        assert_seqs_equal!(
            raw_view(ace@) + ckc_spec::align::side_spans(all, "ace"@)
                == ckc_spec::align::side_spans(all, "ace"@)
        );
    }
    while i < rows.len()
        invariant
            n >= 1,
            n as int - 1 + rows@.len() <= usize::MAX as int,
            i <= rows@.len(),
            all == seqs_view(rows@),
            all.len() == rows@.len(),
            ckc_spec::align::rows_violation(all, n as int, src_text@, ace_text@)
                == ckc_spec::align::rows_violation(
                all.skip(i as int),
                n as int + i as int,
                src_text@,
                ace_text@,
            ),
            ckc_spec::align::side_spans(all, "src"@) == raw_view(src@)
                + ckc_spec::align::side_spans(all.skip(i as int), "src"@),
            ckc_spec::align::side_spans(all, "ace"@) == raw_view(ace@)
                + ckc_spec::align::side_spans(all.skip(i as int), "ace"@),
            raw_groups_canonical(src@),
            raw_groups_canonical(ace@),
        decreases rows.len() - i,
    {
        proof {
            seqs_view_index(rows@, i as int);
            skip_first(all, i as int);
        }
        let row = rows[i].as_slice();
        if let Some(v) = row_violation(row, n + i, src_text, ace_text) {
            return ERows::Err(v);
        }
        let (src_side, span) = row_span(row, n + i, src_text, ace_text);
        proof {
            side_step(all, i as int, "src"@, raw_view(src@));
            side_step(all, i as int, "ace"@, raw_view(ace@));
            assert_seqs_equal!(raw_view(src@) + Seq::empty() == raw_view(src@));
            assert_seqs_equal!(raw_view(ace@) + Seq::empty() == raw_view(ace@));
        }
        if src_side {
            proof {
                raw_view_push(src@, span);
                assert_seqs_equal!(raw_view(src@) + seq![span@] == raw_view(src@).push(span@));
            }
            src.push(span);
        } else {
            proof {
                raw_view_push(ace@, span);
                assert_seqs_equal!(raw_view(ace@) + seq![span@] == raw_view(ace@).push(span@));
            }
            ace.push(span);
        }
        i += 1;
    }
    proof {
        skip_ends(all);
        assert_seqs_equal!(raw_view(src@) + Seq::empty() == raw_view(src@));
        assert_seqs_equal!(raw_view(ace@) + Seq::empty() == raw_view(ace@));
    }
    ERows::Ok { src, ace }
}

fn group_equal(a: &[char], b: &[char]) -> (r: bool)
    requires
        ckc_spec::align::is_canonical_decimal(a@),
        ckc_spec::align::is_canonical_decimal(b@),
    ensures
        r == (ckc_spec::align::dec_value(a@) == ckc_spec::align::dec_value(b@)),
{
    let same = seq_equal(a, b);
    proof {
        if ckc_spec::align::dec_value(a@) == ckc_spec::align::dec_value(b@) {
            canonical_injective(a@, b@);
        }
    }
    same
}

fn contains_group(needle: &[char], spans: &[ERawSpan]) -> (r: bool)
    requires
        ckc_spec::align::is_canonical_decimal(needle@),
        raw_groups_canonical(spans@),
    ensures
        r == ckc_spec::align::groups_of(raw_view(spans@)).contains(
            ckc_spec::align::dec_value(needle@),
        ),
{
    let ghost all = raw_view(spans@);
    let ghost value = ckc_spec::align::dec_value(needle@);
    let mut i = 0usize;
    proof {
        raw_view_len(spans@);
        skip_ends(all);
    }
    while i < spans.len()
        invariant
            i <= spans@.len(),
            all == raw_view(spans@),
            all.len() == spans@.len(),
            value == ckc_spec::align::dec_value(needle@),
            ckc_spec::align::is_canonical_decimal(needle@),
            raw_groups_canonical(spans@),
            ckc_spec::align::groups_of(all).contains(value) == ckc_spec::align::groups_of(
                all.skip(i as int),
            ).contains(value),
        decreases spans.len() - i,
    {
        proof {
            raw_view_index(spans@, i as int);
            skip_first(all, i as int);
        }
        if group_equal(needle, spans[i].group.as_slice()) {
            return true;
        }
        i += 1;
    }
    proof {
        skip_ends(all);
    }
    false
}

fn all_groups_in(left: &[ERawSpan], right: &[ERawSpan]) -> (r: bool)
    requires
        raw_groups_canonical(left@),
        raw_groups_canonical(right@),
    ensures
        r == ckc_spec::align::groups_of(raw_view(left@)).subset_of(
            ckc_spec::align::groups_of(raw_view(right@)),
        ),
{
    let ghost all = raw_view(left@);
    let ghost held = ckc_spec::align::groups_of(raw_view(right@));
    let mut i = 0usize;
    proof {
        raw_view_len(left@);
        skip_ends(all);
    }
    while i < left.len()
        invariant
            i <= left@.len(),
            all == raw_view(left@),
            all.len() == left@.len(),
            held == ckc_spec::align::groups_of(raw_view(right@)),
            raw_groups_canonical(left@),
            raw_groups_canonical(right@),
            ckc_spec::align::groups_of(all).subset_of(held) == ckc_spec::align::groups_of(
                all.skip(i as int),
            ).subset_of(held),
        decreases left.len() - i,
    {
        let ghost here = ckc_spec::align::groups_of(all.skip(i as int));
        let ghost group = ckc_spec::align::dec_value(left@[i as int].group@);
        proof {
            raw_view_index(left@, i as int);
            skip_first(all, i as int);
            assert(here == ckc_spec::align::groups_of(all.skip(i as int + 1)).insert(group));
            assert(here.contains(group));
        }
        if !contains_group(left[i].group.as_slice(), right) {
            return false;
        }
        i += 1;
    }
    proof {
        skip_ends(all);
    }
    true
}

fn groups_equal(src: &[ERawSpan], ace: &[ERawSpan]) -> (r: bool)
    requires
        raw_groups_canonical(src@),
        raw_groups_canonical(ace@),
    ensures
        r == (ckc_spec::align::groups_of(raw_view(src@)) == ckc_spec::align::groups_of(
            raw_view(ace@),
        )),
{
    if !all_groups_in(src, ace) {
        false
    } else if !all_groups_in(ace, src) {
        false
    } else {
        proof {
            assert_sets_equal!(
                ckc_spec::align::groups_of(raw_view(src@))
                    == ckc_spec::align::groups_of(raw_view(ace@))
            );
        }
        true
    }
}

fn raw_le(a: &ERawSpan, b: &ERawSpan) -> (r: bool)
    requires
        ckc_spec::align::is_canonical_decimal(a.group@),
        ckc_spec::align::is_canonical_decimal(b.group@),
    ensures
        r == ckc_spec::align::raw_le(a@, b@),
{
    if a.start < b.start {
        true
    } else if a.start > b.start {
        false
    } else if a.end < b.end {
        true
    } else if a.end > b.end {
        false
    } else {
        decimal_le(a.group.as_slice(), b.group.as_slice())
    }
}

// Insertion before the first span that is not smaller.
proof fn insert_raw_at(x: ckc_spec::align::RawSpan, s: Seq<ckc_spec::align::RawSpan>, i: int)
    requires
        0 <= i <= s.len(),
        forall|j: int| 0 <= j < i ==> !ckc_spec::align::raw_le(x, #[trigger] s[j]),
        i == s.len() || ckc_spec::align::raw_le(x, s[i]),
    ensures
        ckc_spec::align::insert_raw(x, s) == s.insert(i, x),
    decreases i,
{
    reveal_with_fuel(ckc_spec::align::insert_raw, 2);
    if i == 0 {
        assert_seqs_equal!(s.insert(0, x) == seq![x] + s);
    } else {
        assert(!ckc_spec::align::raw_le(x, s[0]));
        assert forall|j: int| 0 <= j < i - 1 implies !ckc_spec::align::raw_le(
            x,
            #[trigger] s.drop_first()[j],
        ) by {
            assert(s.drop_first()[j] == s[j + 1]);
        }
        insert_raw_at(x, s.drop_first(), i - 1);
        assert_seqs_equal!(s.insert(i, x) == seq![s[0]] + s.drop_first().insert(i - 1, x));
    }
}

proof fn raw_view_insert(s: Seq<ERawSpan>, i: int, x: ERawSpan)
    requires
        0 <= i <= s.len(),
        raw_groups_canonical(s),
        ckc_spec::align::is_canonical_decimal(x.group@),
    ensures
        raw_view(s.insert(i, x)) == raw_view(s).insert(i, x@),
        raw_groups_canonical(s.insert(i, x)),
{
    let grown = s.insert(i, x);
    raw_view_len(s);
    raw_view_len(grown);
    assert forall|j: int| 0 <= j < grown.len() implies #[trigger] raw_view(grown)[j] == raw_view(
        s,
    ).insert(i, x@)[j] && ckc_spec::align::is_canonical_decimal(grown[j].group@) by {
        raw_view_index(grown, j);
        if j < i {
            raw_view_index(s, j);
            assert(grown[j] == s[j]);
        } else if j > i {
            raw_view_index(s, j - 1);
            assert(grown[j] == s[j - 1]);
        }
    }
    assert forall|j: int|
        #![auto]
        0 <= j < grown.len() implies ckc_spec::align::is_canonical_decimal(grown[j].group@) by {
        assert(raw_view(grown)[j] == raw_view(s).insert(i, x@)[j]);
    }
    assert_seqs_equal!(raw_view(grown) == raw_view(s).insert(i, x@));
}

fn insert_raw(x: ERawSpan, mut s: Vec<ERawSpan>) -> (out: Vec<ERawSpan>)
    requires
        ckc_spec::align::is_canonical_decimal(x.group@),
        raw_groups_canonical(s@),
    ensures
        raw_view(out@) == ckc_spec::align::insert_raw(x@, raw_view(s@)),
        raw_groups_canonical(out@),
{
    let ghost all = raw_view(s@);
    let mut i = 0usize;
    proof {
        raw_view_len(s@);
    }
    while i < s.len()
        invariant
            i <= s@.len(),
            all == raw_view(s@),
            all.len() == s@.len(),
            ckc_spec::align::is_canonical_decimal(x.group@),
            raw_groups_canonical(s@),
            forall|j: int| 0 <= j < i ==> !ckc_spec::align::raw_le(x@, #[trigger] all[j]),
        ensures
            i <= s@.len(),
            i == s@.len() || ckc_spec::align::raw_le(x@, all[i as int]),
        decreases s.len() - i,
    {
        proof {
            raw_view_index(s@, i as int);
        }
        if raw_le(&x, &s[i]) {
            break;
        }
        i += 1;
    }
    proof {
        insert_raw_at(x@, all, i as int);
        raw_view_insert(s@, i as int, x);
    }
    s.insert(i, x);
    s
}

fn sort_raw(mut s: Vec<ERawSpan>) -> (out: Vec<ERawSpan>)
    requires
        raw_groups_canonical(s@),
    ensures
        raw_view(out@) == ckc_spec::align::sort_raw(raw_view(s@)),
        raw_groups_canonical(out@),
{
    let ghost all = s@;
    let ghost view = raw_view(all);
    let mut out: Vec<ERawSpan> = Vec::new();
    proof {
        raw_view_len(all);
        skip_ends(view);
        assert_seqs_equal!(all.take(all.len() as int) == all);
        assert(raw_view(out@) == Seq::<ckc_spec::align::RawSpan>::empty());
    }
    while s.len() > 0
        invariant
            s@.len() <= all.len(),
            s@ == all.take(s@.len() as int),
            view == raw_view(all),
            view.len() == all.len(),
            raw_groups_canonical(all),
            raw_groups_canonical(out@),
            raw_view(out@) == ckc_spec::align::sort_raw(view.skip(s@.len() as int)),
        decreases s.len(),
    {
        let ghost k = s@.len() - 1;
        proof {
            raw_view_index(all, k);
            skip_first(view, k);
            assert(s@.last() == all[k]);
        }
        let x = s.pop().unwrap();
        proof {
            assert_seqs_equal!(all.take(k + 1).drop_last() == all.take(k));
            assert(x@ == view[k]);
        }
        out = insert_raw(x, out);
    }
    proof {
        skip_ends(view);
    }
    out
}

pub open spec fn raw_overlap_at(s: Seq<ERawSpan>, i: int, j: int) -> bool
    recommends
        0 <= i < s.len(),
        0 <= j < s.len(),
{
    s[i].start < s[j].end && s[j].start < s[i].end
}

fn spans_intersect(a: &ERawSpan, b: &ERawSpan) -> (r: bool)
    ensures
        r == (a@.start < b@.end && b@.start < a@.end),
{
    a.start < b.end && b.start < a.end
}

fn has_overlap(spans: &[ERawSpan]) -> (r: bool)
    ensures
        r == ckc_spec::align::has_overlap(raw_view(spans@)),
{
    proof {
        raw_view_len(spans@);
    }
    let mut i = 0usize;
    while i < spans.len()
        invariant
            i <= spans@.len(),
            raw_view(spans@).len() == spans@.len(),
            forall|x: int, y: int|
                #![auto]
                0 <= x < y < spans@.len() && x < i ==> !raw_overlap_at(spans@, x, y),
        decreases spans.len() - i,
    {
        let mut j = i + 1;
        while j < spans.len()
            invariant
                i < spans@.len(),
                i < j <= spans@.len(),
                raw_view(spans@).len() == spans@.len(),
                forall|x: int, y: int|
                    #![auto]
                    0 <= x < y < spans@.len() && x < i ==> !raw_overlap_at(spans@, x, y),
                forall|y: int| #![auto] i < y < j ==> !raw_overlap_at(spans@, i as int, y),
            decreases spans.len() - j,
        {
            if spans_intersect(&spans[i], &spans[j]) {
                proof {
                    raw_view_index(spans@, i as int);
                    raw_view_index(spans@, j as int);
                    assert(ckc_spec::align::has_overlap(raw_view(spans@)));
                }
                return true;
            }
            j += 1;
        }
        i += 1;
    }
    proof {
        if ckc_spec::align::has_overlap(raw_view(spans@)) {
            let (x, y): (int, int) = choose|x: int, y: int|
                0 <= x < raw_view(spans@).len() && 0 <= y < raw_view(spans@).len() && x != y
                    && raw_view(spans@)[x].start < raw_view(spans@)[y].end && raw_view(
                    spans@,
                )[y].start < raw_view(spans@)[x].end;
            raw_view_index(spans@, x);
            raw_view_index(spans@, y);
            if x < y {
                assert(raw_overlap_at(spans@, x, y));
                assert(false);
            } else {
                assert(raw_overlap_at(spans@, y, x));
                assert(false);
            }
        }
    }
    false
}

fn digit_char(d: usize) -> (c: char)
    requires
        d <= 9,
    ensures
        c == ckc_spec::align::digit_char(d as int),
{
    if d == 0 {
        '0'
    } else if d == 1 {
        '1'
    } else if d == 2 {
        '2'
    } else if d == 3 {
        '3'
    } else if d == 4 {
        '4'
    } else if d == 5 {
        '5'
    } else if d == 6 {
        '6'
    } else if d == 7 {
        '7'
    } else if d == 8 {
        '8'
    } else {
        '9'
    }
}

pub(crate) fn decimal_chars(n: usize) -> (out: Vec<char>)
    ensures
        out@ == ckc_spec::align::dec_str(n as int),
    decreases n,
{
    if n < 10 {
        let mut out = Vec::new();
        out.push(digit_char(n));
        proof {
            reveal_with_fuel(ckc_spec::align::dec_str, 2);
        }
        out
    } else {
        let q = n / 10;
        let r = n % 10;
        assert(q < n);
        assert(r <= 9);
        let mut out = decimal_chars(q);
        out.push(digit_char(r));
        proof {
            reveal_with_fuel(ckc_spec::align::dec_str, 2);
        }
        out
    }
}

fn lit_missing_trailing_newline() -> (out: Vec<char>)
    ensures
        out@ == "missing trailing newline"@,
{
    let out =
        vec![
        'm', 'i', 's', 's', 'i', 'n', 'g', ' ', 't', 'r', 'a', 'i', 'l', 'i', 'n', 'g',
        ' ', 'n', 'e', 'w', 'l', 'i', 'n', 'e',
    ];
    proof {
        reveal_strlit("missing trailing newline");
        assert_seqs_equal!(out@ == "missing trailing newline"@);
    }
    out
}

fn lit_empty_file() -> (out: Vec<char>)
    ensures
        out@ == "empty file"@,
{
    let out = vec!['e', 'm', 'p', 't', 'y', ' ', 'f', 'i', 'l', 'e'];
    proof {
        reveal_strlit("empty file");
        assert_seqs_equal!(out@ == "empty file"@);
    }
    out
}

fn lit_row() -> (out: Vec<char>)
    ensures
        out@ == "row "@,
{
    let out = vec!['r', 'o', 'w', ' '];
    proof {
        reveal_strlit("row ");
        assert_seqs_equal!(out@ == "row "@);
    }
    out
}

fn lit_colon_space() -> (out: Vec<char>)
    ensures
        out@ == ": "@,
{
    let out = vec![':', ' '];
    proof {
        reveal_strlit(": ");
        assert_seqs_equal!(out@ == ": "@);
    }
    out
}

fn lit_field_count() -> (out: Vec<char>)
    ensures
        out@ == "expected 4 tab-separated fields"@,
{
    let out =
        vec!['e', 'x', 'p', 'e', 'c', 't', 'e', 'd', ' ', '4', ' ', 't', 'a', 'b', '-', 's', 'e', 'p', 'a', 'r', 'a', 't', 'e', 'd', ' ', 'f', 'i', 'e', 'l', 'd', 's'];
    proof {
        reveal_strlit("expected 4 tab-separated fields");
        assert_seqs_equal!(out@ == "expected 4 tab-separated fields"@);
    }
    out
}

fn lit_group_canonical() -> (out: Vec<char>)
    ensures
        out@ == "group must be a canonical decimal"@,
{
    let out =
        vec!['g', 'r', 'o', 'u', 'p', ' ', 'm', 'u', 's', 't', ' ', 'b', 'e', ' ', 'a', ' ', 'c', 'a', 'n', 'o', 'n', 'i', 'c', 'a', 'l', ' ', 'd', 'e', 'c', 'i', 'm', 'a', 'l'];
    proof {
        reveal_strlit("group must be a canonical decimal");
        assert_seqs_equal!(out@ == "group must be a canonical decimal"@);
    }
    out
}

fn lit_start_canonical() -> (out: Vec<char>)
    ensures
        out@ == "start must be a canonical decimal"@,
{
    let out =
        vec!['s', 't', 'a', 'r', 't', ' ', 'm', 'u', 's', 't', ' ', 'b', 'e', ' ', 'a', ' ', 'c', 'a', 'n', 'o', 'n', 'i', 'c', 'a', 'l', ' ', 'd', 'e', 'c', 'i', 'm', 'a', 'l'];
    proof {
        reveal_strlit("start must be a canonical decimal");
        assert_seqs_equal!(out@ == "start must be a canonical decimal"@);
    }
    out
}

fn lit_empty_span() -> (out: Vec<char>)
    ensures
        out@ == "empty span"@,
{
    let out = vec!['e', 'm', 'p', 't', 'y', ' ', 's', 'p', 'a', 'n'];
    proof {
        reveal_strlit("empty span");
        assert_seqs_equal!(out@ == "empty span"@);
    }
    out
}

fn lit_side_vocab() -> (out: Vec<char>)
    ensures
        out@ == "side must be src or ace"@,
{
    let out =
        vec!['s', 'i', 'd', 'e', ' ', 'm', 'u', 's', 't', ' ', 'b', 'e', ' ', 's', 'r', 'c', ' ', 'o', 'r', ' ', 'a', 'c', 'e'];
    proof {
        reveal_strlit("side must be src or ace");
        assert_seqs_equal!(out@ == "side must be src or ace"@);
    }
    out
}

fn lit_out_of_range() -> (out: Vec<char>)
    ensures
        out@ == "span out of range"@,
{
    let out =
        vec!['s', 'p', 'a', 'n', ' ', 'o', 'u', 't', ' ', 'o', 'f', ' ', 'r', 'a', 'n', 'g', 'e'];
    proof {
        reveal_strlit("span out of range");
        assert_seqs_equal!(out@ == "span out of range"@);
    }
    out
}

fn lit_span_mismatch() -> (out: Vec<char>)
    ensures
        out@ == "span does not match the text at start"@,
{
    let out =
        vec!['s', 'p', 'a', 'n', ' ', 'd', 'o', 'e', 's', ' ', 'n', 'o', 't', ' ', 'm', 'a', 't', 'c', 'h', ' ', 't', 'h', 'e', ' ', 't', 'e', 'x', 't', ' ', 'a', 't', ' ', 's', 't', 'a', 'r', 't'];
    proof {
        reveal_strlit("span does not match the text at start");
        assert_seqs_equal!(out@ == "span does not match the text at start"@);
    }
    out
}

fn lit_not_both_sided() -> (out: Vec<char>)
    ensures
        out@ == "every group needs both a src span and an ace span"@,
{
    let out =
        vec!['e', 'v', 'e', 'r', 'y', ' ', 'g', 'r', 'o', 'u', 'p', ' ', 'n', 'e', 'e', 'd', 's', ' ', 'b', 'o', 't', 'h', ' ', 'a', ' ', 's', 'r', 'c', ' ', 's', 'p', 'a', 'n', ' ', 'a', 'n', 'd', ' ', 'a', 'n', ' ', 'a', 'c', 'e', ' ', 's', 'p', 'a', 'n'];
    proof {
        reveal_strlit("every group needs both a src span and an ace span");
        assert_seqs_equal!(out@ == "every group needs both a src span and an ace span"@);
    }
    out
}

fn lit_overlap_src() -> (out: Vec<char>)
    ensures
        out@ == "overlapping src spans"@,
{
    let out =
        vec!['o', 'v', 'e', 'r', 'l', 'a', 'p', 'p', 'i', 'n', 'g', ' ', 's', 'r', 'c', ' ', 's', 'p', 'a', 'n', 's'];
    proof {
        reveal_strlit("overlapping src spans");
        assert_seqs_equal!(out@ == "overlapping src spans"@);
    }
    out
}

fn lit_overlap_ace() -> (out: Vec<char>)
    ensures
        out@ == "overlapping ace spans"@,
{
    let out =
        vec!['o', 'v', 'e', 'r', 'l', 'a', 'p', 'p', 'i', 'n', 'g', ' ', 'a', 'c', 'e', ' ', 's', 'p', 'a', 'n', 's'];
    proof {
        reveal_strlit("overlapping ace spans");
        assert_seqs_equal!(out@ == "overlapping ace spans"@);
    }
    out
}

pub(crate) fn concat_chars(mut left: Vec<char>, mut right: Vec<char>) -> (out: Vec<char>)
    ensures
        out@ == left@ + right@,
{
    left.append(&mut right);
    left
}

pub(crate) fn row_prefix(n: usize) -> (out: Vec<char>)
    ensures
        out@ == ckc_spec::align::row_prefix(n as int),
{
    let out = concat_chars(lit_row(), decimal_chars(n));
    let out = concat_chars(out, lit_colon_space());
    proof {
        reveal(ckc_spec::align::row_prefix);
    }
    out
}

fn render_violation(v: EViolation) -> (out: Vec<char>)
    ensures
        out@ == ckc_spec::align::render(v@),
{
    match v {
        EViolation::MissingTrailingNewline => lit_missing_trailing_newline(),
        EViolation::EmptyFile => lit_empty_file(),
        EViolation::FieldCount { row } => concat_chars(row_prefix(row), lit_field_count()),
        EViolation::GroupCanonical { row } => concat_chars(row_prefix(row), lit_group_canonical()),
        EViolation::StartCanonical { row } => concat_chars(row_prefix(row), lit_start_canonical()),
        EViolation::EmptySpan { row } => concat_chars(row_prefix(row), lit_empty_span()),
        EViolation::SideVocab { row } => concat_chars(row_prefix(row), lit_side_vocab()),
        EViolation::OutOfRange { row } => concat_chars(row_prefix(row), lit_out_of_range()),
        EViolation::SpanMismatch { row } => concat_chars(row_prefix(row), lit_span_mismatch()),
        EViolation::NotBothSided => lit_not_both_sided(),
        EViolation::OverlapSrc => lit_overlap_src(),
        EViolation::OverlapAce => lit_overlap_ace(),
    }
}

pub open spec fn first_contract(
    r: ERows,
    align: Seq<char>,
    src_text: Seq<char>,
    ace_text: Seq<char>,
) -> bool {
    match r {
        ERows::Err(v) => ckc_spec::align::first_violation(align, src_text, ace_text) == Some(v@),
        ERows::Ok { src, ace } => {
            let rows = ckc_spec::align::split_at_seps(align.drop_last(), '\n');
            &&& ckc_spec::align::first_violation(align, src_text, ace_text) is None
            &&& raw_view(src@) == ckc_spec::align::side_spans(rows, "src"@)
            &&& raw_view(ace@) == ckc_spec::align::side_spans(rows, "ace"@)
            &&& raw_groups_canonical(src@)
            &&& raw_groups_canonical(ace@)
        },
    }
}

fn first_scan(align: &[char], src_text: &[char], ace_text: &[char]) -> (r: ERows)
    ensures
        first_contract(r, align@, src_text@, ace_text@),
{
    proof {
        reveal_strlit("src");
        reveal_strlit("ace");
        side_names_distinct();
    }
    if align.len() == 0 || align[align.len() - 1] != '\n' {
        return ERows::Err(EViolation::MissingTrailingNewline);
    }
    let body = slice_subrange(align, 0, align.len() - 1);
    proof {
        assert_seqs_equal!(body@ == align@.drop_last());
    }
    if body.len() == 0 {
        return ERows::Err(EViolation::EmptyFile);
    }
    let rows = split_at_seps(body, '\n');
    let _row_count = rows.len();
    assert(rows@.len() == _row_count as int);
    assert(rows@.len() <= usize::MAX as int);
    match rows_scan(rows.as_slice(), 1, src_text, ace_text) {
        ERows::Err(v) => ERows::Err(v),
        ERows::Ok { src, ace } => {
            if !groups_equal(src.as_slice(), ace.as_slice()) {
                ERows::Err(EViolation::NotBothSided)
            } else if has_overlap(src.as_slice()) {
                ERows::Err(EViolation::OverlapSrc)
            } else if has_overlap(ace.as_slice()) {
                ERows::Err(EViolation::OverlapAce)
            } else {
                ERows::Ok { src, ace }
            }
        },
    }
}

pub open spec fn raw_group_values(s: Seq<ERawSpan>) -> Seq<int>
    decreases s.len(),
{
    if s.len() == 0 {
        Seq::empty()
    } else {
        seq![s[0]@.group] + raw_group_values(s.drop_first())
    }
}

proof fn raw_group_values_len(s: Seq<ERawSpan>)
    ensures
        raw_group_values(s).len() == s.len(),
    decreases s.len(),
{
    reveal_with_fuel(raw_group_values, 2);
    if s.len() > 0 {
        raw_group_values_len(s.drop_first());
    }
}

proof fn raw_group_values_index(s: Seq<ERawSpan>, i: int)
    requires
        0 <= i < s.len(),
    ensures
        i < raw_group_values(s).len(),
        raw_group_values(s)[i] == s[i]@.group,
    decreases i,
{
    raw_group_values_len(s);
    reveal_with_fuel(raw_group_values, 2);
    if i > 0 {
        raw_group_values_index(s.drop_first(), i - 1);
        assert(s.drop_first()[i - 1] == s[i]);
    }
}

fn copy_raw_span(x: &ERawSpan) -> (out: ERawSpan)
    ensures
        out@ == x@,
        out.group@ == x.group@,
{
    let group = slice_to_vec(x.group.as_slice());
    ERawSpan { start: x.start, end: x.end, group }
}

fn copy_raw_spans(spans: &[ERawSpan]) -> (out: Vec<ERawSpan>)
    requires
        raw_groups_canonical(spans@),
    ensures
        raw_view(out@) == raw_view(spans@),
        raw_groups_canonical(out@),
{
    let mut out: Vec<ERawSpan> = Vec::new();
    let mut i = 0usize;
    while i < spans.len()
        invariant
            i <= spans@.len(),
            out@.len() == i,
            raw_groups_canonical(spans@),
            raw_groups_canonical(out@),
            forall|j: int| 0 <= j < i ==> (#[trigger] out@[j])@ == spans@[j]@,
        decreases spans.len() - i,
    {
        out.push(copy_raw_span(&spans[i]));
        i += 1;
    }
    proof {
        raw_view_len(out@);
        raw_view_len(spans@);
        assert forall|j: int| 0 <= j < out@.len() implies raw_view(out@)[j] == raw_view(
            spans@,
        )[j] by {
            raw_view_index(out@, j);
            raw_view_index(spans@, j);
            assert(out@[j]@ == spans@[j]@);
        }
        assert_seqs_equal!(raw_view(out@) == raw_view(spans@));
    }
    out
}

proof fn groups_of_push(s: Seq<ckc_spec::align::RawSpan>, x: ckc_spec::align::RawSpan)
    ensures
        ckc_spec::align::groups_of(s.push(x)) == ckc_spec::align::groups_of(s).insert(x.group),
    decreases s.len(),
{
    reveal_with_fuel(ckc_spec::align::groups_of, 2);
    if s.len() == 0 {
        assert_seqs_equal!(s.push(x).drop_first() == Seq::empty());
    } else {
        groups_of_push(s.drop_first(), x);
        assert_seqs_equal!(s.push(x).drop_first() == s.drop_first().push(x));
        assert_sets_equal!(
            ckc_spec::align::groups_of(s.push(x))
                == ckc_spec::align::groups_of(s).insert(x.group)
        );
    }
}

proof fn raw_group_values_push(s: Seq<ERawSpan>, x: ERawSpan)
    ensures
        raw_group_values(s.push(x)) == raw_group_values(s).push(x@.group),
    decreases s.len(),
{
    reveal_with_fuel(raw_group_values, 2);
    if s.len() == 0 {
        assert_seqs_equal!(s.push(x).drop_first() == Seq::empty());
        assert_seqs_equal!(raw_group_values(s.push(x)) == raw_group_values(s).push(x@.group));
    } else {
        raw_group_values_push(s.drop_first(), x);
        assert_seqs_equal!(s.push(x).drop_first() == s.drop_first().push(x));
        assert_seqs_equal!(raw_group_values(s.push(x)) == raw_group_values(s).push(x@.group));
    }
}

// The first span of each group, in row order: the kept spans are the groups seen.
fn group_order(spans: &[ERawSpan]) -> (out: Vec<ERawSpan>)
    requires
        raw_groups_canonical(spans@),
    ensures
        raw_group_values(out@) == ckc_spec::align::groups_in_order(raw_view(spans@), Set::empty()),
        raw_groups_canonical(out@),
{
    let ghost all = raw_view(spans@);
    let ghost whole = ckc_spec::align::groups_in_order(all, Set::empty());
    let mut out: Vec<ERawSpan> = Vec::new();
    let mut i = 0usize;
    proof {
        raw_view_len(spans@);
        skip_ends(all);
        assert(ckc_spec::align::groups_of(raw_view(out@)) == Set::<int>::empty());
        assert_seqs_equal!(raw_group_values(out@) + whole == whole);
    }
    while i < spans.len()
        invariant
            i <= spans@.len(),
            all == raw_view(spans@),
            all.len() == spans@.len(),
            raw_groups_canonical(spans@),
            raw_groups_canonical(out@),
            whole == raw_group_values(out@) + ckc_spec::align::groups_in_order(
                all.skip(i as int),
                ckc_spec::align::groups_of(raw_view(out@)),
            ),
        decreases spans.len() - i,
    {
        proof {
            raw_view_index(spans@, i as int);
            skip_first(all, i as int);
        }
        if !contains_group(spans[i].group.as_slice(), out.as_slice()) {
            let kept = copy_raw_span(&spans[i]);
            proof {
                let seen = ckc_spec::align::groups_of(raw_view(out@));
                let group = all[i as int].group;
                let rest = ckc_spec::align::groups_in_order(
                    all.skip(i as int + 1),
                    seen.insert(group),
                );
                raw_view_push(out@, kept);
                groups_of_push(raw_view(out@), kept@);
                raw_group_values_push(out@, kept);
                assert_seqs_equal!(
                    raw_group_values(out@) + (seq![group] + rest)
                        == raw_group_values(out@).push(group) + rest
                );
            }
            out.push(kept);
        }
        i += 1;
    }
    proof {
        skip_ends(all);
        assert_seqs_equal!(raw_group_values(out@) + Seq::empty() == raw_group_values(out@));
    }
    out
}

fn group_index(order: &[ERawSpan], group: &[char]) -> (index: usize)
    requires
        raw_groups_canonical(order@),
        ckc_spec::align::is_canonical_decimal(group@),
    ensures
        index as int == ckc_spec::align::index_in(
            raw_group_values(order@),
            ckc_spec::align::dec_value(group@),
        ),
        index <= order.len(),
{
    let ghost all = raw_group_values(order@);
    let ghost value = ckc_spec::align::dec_value(group@);
    let mut i = 0usize;
    proof {
        raw_group_values_len(order@);
        skip_ends(all);
    }
    while i < order.len()
        invariant
            i <= order@.len(),
            all == raw_group_values(order@),
            all.len() == order@.len(),
            value == ckc_spec::align::dec_value(group@),
            raw_groups_canonical(order@),
            ckc_spec::align::is_canonical_decimal(group@),
            ckc_spec::align::index_in(all, value) == i + ckc_spec::align::index_in(
                all.skip(i as int),
                value,
            ),
        decreases order.len() - i,
    {
        proof {
            raw_group_values_index(order@, i as int);
            skip_first(all, i as int);
        }
        if group_equal(group, order[i].group.as_slice()) {
            return i;
        }
        i += 1;
    }
    proof {
        skip_ends(all);
    }
    i
}

pub open spec fn out_view(s: Seq<ckc_spec::align::ESpan>) -> Seq<ckc_spec::align::OutSpan>
    decreases s.len(),
{
    if s.len() == 0 {
        Seq::empty()
    } else {
        seq![s[0]@] + out_view(s.drop_first())
    }
}

proof fn out_view_len(s: Seq<ckc_spec::align::ESpan>)
    ensures
        out_view(s).len() == s.len(),
    decreases s.len(),
{
    reveal_with_fuel(out_view, 2);
    if s.len() > 0 {
        out_view_len(s.drop_first());
    }
}

proof fn out_view_push(s: Seq<ckc_spec::align::ESpan>, x: ckc_spec::align::ESpan)
    ensures
        out_view(s.push(x)) == out_view(s).push(x@),
{
    out_view_map(s);
    out_view_map(s.push(x));
    assert_seqs_equal!(out_view(s.push(x)) == out_view(s).push(x@));
}

fn to_out_spans(spans: &[ERawSpan], order: &[ERawSpan]) -> (out: Vec<ckc_spec::align::ESpan>)
    requires
        raw_groups_canonical(spans@),
        raw_groups_canonical(order@),
    ensures
        out_view(out@) == ckc_spec::align::to_out(raw_view(spans@), raw_group_values(order@)),
{
    let ghost all = raw_view(spans@);
    let ghost groups = raw_group_values(order@);
    let mut out: Vec<ckc_spec::align::ESpan> = Vec::new();
    let mut i = 0usize;
    proof {
        raw_view_len(spans@);
        skip_ends(all);
        assert_seqs_equal!(
            out_view(out@) + ckc_spec::align::to_out(all, groups)
                == ckc_spec::align::to_out(all, groups)
        );
    }
    while i < spans.len()
        invariant
            i <= spans@.len(),
            all == raw_view(spans@),
            all.len() == spans@.len(),
            groups == raw_group_values(order@),
            raw_groups_canonical(spans@),
            raw_groups_canonical(order@),
            ckc_spec::align::to_out(all, groups) == out_view(out@) + ckc_spec::align::to_out(
                all.skip(i as int),
                groups,
            ),
        decreases spans.len() - i,
    {
        let index = group_index(order, spans[i].group.as_slice());
        let span = ckc_spec::align::ESpan {
            start: spans[i].start as u64,
            end: spans[i].end as u64,
            index: index as u64,
        };
        proof {
            raw_view_index(spans@, i as int);
            skip_first(all, i as int);
            out_view_push(out@, span);
            assert_seqs_equal!(
                out_view(out@) + (seq![span@] + ckc_spec::align::to_out(all.skip(i as int + 1), groups))
                    == out_view(out@).push(span@)
                    + ckc_spec::align::to_out(all.skip(i as int + 1), groups)
            );
        }
        out.push(span);
        i += 1;
    }
    proof {
        skip_ends(all);
        assert_seqs_equal!(out_view(out@) + Seq::empty() == out_view(out@));
    }
    out
}

fn out_le(a: &ckc_spec::align::ESpan, b: &ckc_spec::align::ESpan) -> (r: bool)
    ensures
        r == ckc_spec::align::out_le(a@, b@),
{
    if a.start < b.start {
        true
    } else if a.start > b.start {
        false
    } else if a.end < b.end {
        true
    } else if a.end > b.end {
        false
    } else {
        a.index <= b.index
    }
}

proof fn insert_out_at(x: ckc_spec::align::OutSpan, s: Seq<ckc_spec::align::OutSpan>, i: int)
    requires
        0 <= i <= s.len(),
        forall|j: int| 0 <= j < i ==> !ckc_spec::align::out_le(x, #[trigger] s[j]),
        i == s.len() || ckc_spec::align::out_le(x, s[i]),
    ensures
        ckc_spec::align::insert_out(x, s) == s.insert(i, x),
    decreases i,
{
    reveal_with_fuel(ckc_spec::align::insert_out, 2);
    if i == 0 {
        assert_seqs_equal!(s.insert(0, x) == seq![x] + s);
    } else {
        assert(!ckc_spec::align::out_le(x, s[0]));
        assert forall|j: int| 0 <= j < i - 1 implies !ckc_spec::align::out_le(
            x,
            #[trigger] s.drop_first()[j],
        ) by {
            assert(s.drop_first()[j] == s[j + 1]);
        }
        insert_out_at(x, s.drop_first(), i - 1);
        assert_seqs_equal!(s.insert(i, x) == seq![s[0]] + s.drop_first().insert(i - 1, x));
    }
}

fn insert_out(x: ckc_spec::align::ESpan, mut s: Vec<ckc_spec::align::ESpan>) -> (out: Vec<
    ckc_spec::align::ESpan,
>)
    ensures
        out_view(out@) == ckc_spec::align::insert_out(x@, out_view(s@)),
{
    let ghost all = out_view(s@);
    let mut i = 0usize;
    proof {
        out_view_map(s@);
    }
    while i < s.len()
        invariant
            i <= s@.len(),
            all.len() == s@.len(),
            forall|j: int| 0 <= j < s@.len() ==> #[trigger] all[j] == s@[j]@,
            forall|j: int| 0 <= j < i ==> !ckc_spec::align::out_le(x@, #[trigger] all[j]),
        ensures
            i <= s@.len(),
            i == s@.len() || ckc_spec::align::out_le(x@, all[i as int]),
        decreases s.len() - i,
    {
        if out_le(&x, &s[i]) {
            break;
        }
        i += 1;
    }
    proof {
        insert_out_at(x@, all, i as int);
        out_view_map(s@.insert(i as int, x));
        assert_seqs_equal!(out_view(s@.insert(i as int, x)) == all.insert(i as int, x@));
    }
    s.insert(i, x);
    s
}

fn sort_out(mut s: Vec<ckc_spec::align::ESpan>) -> (out: Vec<ckc_spec::align::ESpan>)
    ensures
        out_view(out@) == ckc_spec::align::sort_out(out_view(s@)),
{
    let ghost all = s@;
    let ghost view = out_view(all);
    let mut out: Vec<ckc_spec::align::ESpan> = Vec::new();
    proof {
        out_view_map(all);
        skip_ends(view);
        assert_seqs_equal!(all.take(all.len() as int) == all);
        assert(out_view(out@) == Seq::<ckc_spec::align::OutSpan>::empty());
    }
    while s.len() > 0
        invariant
            s@.len() <= all.len(),
            s@ == all.take(s@.len() as int),
            view.len() == all.len(),
            forall|j: int| 0 <= j < all.len() ==> #[trigger] view[j] == all[j]@,
            out_view(out@) == ckc_spec::align::sort_out(view.skip(s@.len() as int)),
        decreases s.len(),
    {
        let ghost k = s@.len() - 1;
        proof {
            skip_first(view, k);
            assert(s@.last() == all[k]);
        }
        let x = s.pop().unwrap();
        proof {
            assert_seqs_equal!(all.take(k + 1).drop_last() == all.take(k));
            assert(x@ == view[k]);
        }
        out = insert_out(x, out);
    }
    proof {
        skip_ends(view);
    }
    out
}

proof fn out_map_drop_first(s: Seq<ckc_spec::align::ESpan>)
    requires
        s.len() > 0,
    ensures
        s.drop_first().map_values(|e: ckc_spec::align::ESpan| e@) == s.map_values(
            |e: ckc_spec::align::ESpan| e@,
        ).drop_first(),
{
    assert_seqs_equal!(
        s.drop_first().map_values(|e: ckc_spec::align::ESpan| e@)
            == s.map_values(|e: ckc_spec::align::ESpan| e@).drop_first()
    );
}

proof fn out_view_map(s: Seq<ckc_spec::align::ESpan>)
    ensures
        out_view(s) == s.map_values(|e: ckc_spec::align::ESpan| e@),
    decreases s.len(),
{
    reveal_with_fuel(out_view, 2);
    if s.len() > 0 {
        out_map_drop_first(s);
        out_view_map(s.drop_first());
        assert_seqs_equal!(
            out_view(s) == s.map_values(|e: ckc_spec::align::ESpan| e@)
        );
    }
}

pub open spec fn model_from_raw(
    src: Seq<ckc_spec::align::RawSpan>,
    ace: Seq<ckc_spec::align::RawSpan>,
) -> ckc_spec::align::AlignModel {
    let order = ckc_spec::align::groups_in_order(ckc_spec::align::sort_raw(ace), Set::empty());
    ckc_spec::align::AlignModel {
        src: ckc_spec::align::sort_out(ckc_spec::align::to_out(src, order)),
        ace: ckc_spec::align::sort_out(ckc_spec::align::to_out(ace, order)),
        count: order.len() as int,
    }
}

fn model_from_spans(src: Vec<ERawSpan>, ace: Vec<ERawSpan>) -> (model: ckc_spec::align::EModel)
    requires
        raw_groups_canonical(src@),
        raw_groups_canonical(ace@),
    ensures
        model@ == model_from_raw(raw_view(src@), raw_view(ace@)),
{
    let sorted_ace = sort_raw(copy_raw_spans(ace.as_slice()));
    let order = group_order(sorted_ace.as_slice());
    proof {
        raw_group_values_len(order@);
    }
    let count = order.len() as u64;
    let src_sorted = sort_out(to_out_spans(src.as_slice(), order.as_slice()));
    let ace_sorted = sort_out(to_out_spans(ace.as_slice(), order.as_slice()));
    proof {
        out_view_map(src_sorted@);
        out_view_map(ace_sorted@);
        reveal(model_from_raw);
    }
    ckc_spec::align::EModel { src: src_sorted, ace: ace_sorted, count }
}

pub(crate) fn align_check_impl(align: &[char], src: &[char], ace: &[char]) -> (r:
    ckc_spec::align::ECheck)
    ensures
        r@ == ckc_spec::align::align_outcome(align@, src@, ace@),
{
    let checked = first_scan(align, src, ace);
    match checked {
        ERows::Err(v) => {
            let detail = render_violation(v);
            proof {
                reveal(first_contract);
                reveal(ckc_spec::align::align_outcome);
            }
            ckc_spec::align::ECheck::Err(detail)
        },
        ERows::Ok { src: src_spans, ace: ace_spans } => {
            let model = model_from_spans(src_spans, ace_spans);
            proof {
                reveal(first_contract);
                reveal(model_from_raw);
                reveal(ckc_spec::align::model_of);
                reveal(ckc_spec::align::align_outcome);
            }
            ckc_spec::align::ECheck::Ok(model)
        },
    }
}

} // verus!
