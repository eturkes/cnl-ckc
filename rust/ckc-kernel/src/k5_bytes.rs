pub use crate::k4_bytes::{eq as equal, split};
use ckc_spec::check as ck;
#[cfg(verus_keep_ghost)]
pub use ckc_spec::check::byte_rows as views;
use ckc_spec::ui as u;
use vstd::prelude::*;
use vstd::slice::slice_to_vec;
use vstd::string::StringSliceAdditionalSpecFns;

verus! {

pub fn literal(s: &str) -> (out: Vec<u8>)
    ensures
        out@ == u::lit(s@),
{
    slice_to_vec(s.as_bytes())
}

pub fn append(out: &mut Vec<u8>, s: &[u8])
    ensures
        final(out)@ == old(out)@ + s@,
{
    out.extend_from_slice(s);
    assert(final(out)@ =~= old(out)@ + s@);
}

pub fn cat(mut a: Vec<u8>, b: &[u8]) -> (out: Vec<u8>)
    ensures
        out@ == a@ + b@,
{
    append(&mut a, b);
    a
}

pub fn starts(s: &[u8], p: &[u8]) -> (yes: bool)
    ensures
        yes == ck::starts(s@, p@),
{
    if p.len() > s.len() {
        false
    } else {
        equal(&s[0..p.len()], p)
    }
}

pub fn ends(s: &[u8], p: &[u8]) -> (yes: bool)
    ensures
        yes == ck::ends(s@, p@),
{
    if p.len() > s.len() {
        false
    } else {
        equal(&s[s.len() - p.len()..s.len()], p)
    }
}

pub fn nat_bytes(n: u64) -> (out: Vec<u8>)
    ensures
        out@ == ck::nat_bytes(n as nat),
    decreases n,
{
    if n < 10 {
        let mut out = Vec::new();
        out.push(48 + n as u8);
        proof {
            reveal_with_fuel(ckc_spec::v1text::udec_bytes, 2);
            reveal(ckc_spec::v1text::digit_byte);
        }
        out
    } else {
        let mut out = nat_bytes(n / 10);
        out.push(48 + (n % 10) as u8);
        proof {
            reveal_with_fuel(ckc_spec::v1text::udec_bytes, 2);
            reveal(ckc_spec::v1text::digit_byte);
        }
        out
    }
}

pub fn escape(s: &[u8], attr: bool) -> (out: Vec<u8>)
    ensures
        out@ == u::escape(s@, attr),
{
    let mut out = Vec::new();
    let mut i = 0;
    proof {
        assert(s@.skip(0) =~= s@);
    }
    while i < s.len()
        invariant
            i <= s.len(),
            out@ + u::escape(s@.skip(i as int), attr) == u::escape(s@, attr),
        decreases s.len() - i,
    {
        let ghost tail = s@.skip(i as int);
        let c = s[i];
        if c == 38 {
            let b = literal("&amp;");
            append(&mut out, &b);
        } else if c == 60 {
            let b = literal("&lt;");
            append(&mut out, &b);
        } else if c == 62 {
            let b = literal("&gt;");
            append(&mut out, &b);
        } else if attr && c == 34 {
            let b = literal("&quot;");
            append(&mut out, &b);
        } else if attr && c == 39 {
            let b = literal("&#x27;");
            append(&mut out, &b);
        } else {
            out.push(c);
        }
        proof {
            assert(tail.drop_first() =~= s@.skip(i as int + 1));
        }
        i += 1;
    }
    out
}

pub fn at(xs: &Vec<Vec<u8>>, i: usize) -> (out: Vec<u8>)
    ensures
        out@ == u::at(views(xs@), i as int),
{
    if i < xs.len() {
        slice_to_vec(&xs[i])
    } else {
        Vec::new()
    }
}

pub fn join(xs: &Vec<Vec<u8>>, sep: &[u8]) -> (out: Vec<u8>)
    ensures
        out@ == u::join(views(xs@), sep@),
{
    let mut out = Vec::new();
    let mut i = 0;
    proof {
        assert(views(xs@).skip(0) =~= views(xs@));
    }
    while i < xs.len()
        invariant
            i <= xs.len(),
            u::join(views(xs@), sep@) == out@ + (if 0 < i < xs.len() {
                sep@
            } else {
                Seq::empty()
            }) + u::join(views(xs@).skip(i as int), sep@),
        decreases xs.len() - i,
    {
        let ghost tail = views(xs@).skip(i as int);
        if i > 0 {
            append(&mut out, sep);
        }
        append(&mut out, &xs[i]);
        proof {
            assert(tail.drop_first() =~= views(xs@).skip(i as int + 1));
        }
        i += 1;
    }
    out
}

pub fn raw_rows(s: &[u8]) -> (out: Vec<Vec<u8>>)
    ensures
        views(out@) == u::raw_rows(s@),
{
    let xs = split(s, 10);
    let mut out = Vec::new();
    let mut i = 0;
    while i < xs.len()
        invariant
            i <= xs.len(),
            views(xs@) == ck::split_on(s@, 10),
            views(out@) == views(xs@).take(i as int).filter(|r: Seq<u8>| r.len() > 0 && r[0] != 35),
        decreases xs.len() - i,
    {
        let x = &xs[i];
        if x.len() > 0 && x[0] != 35 {
            out.push(slice_to_vec(x));
        }
        proof {
            let ghost before = views(xs@).take(i as int);
            assert(views(xs@).take(i as int + 1) =~= before.push(x@));
            before.lemma_filter_push(x@, |r: Seq<u8>| r.len() > 0 && r[0] != 35);
        }
        i += 1;
    }
    proof {
        assert(views(xs@).take(i as int) =~= views(xs@));
    }
    out
}

} // verus!
