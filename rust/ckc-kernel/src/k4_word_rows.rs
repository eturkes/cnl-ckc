use crate::k4_bytes::{copy, eq, split, starts_with};
use crate::k4_lexdata::sorted;
use crate::k5_bytes as b;
use crate::k5_highlight::{lower, token_byte, token_end};
use crate::k5_meanings::word_forms_exec;
use ckc_spec::check::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::ascii;
#[cfg(verus_keep_ghost)]
use ckc_spec::{ui as u, vocabulary as v};
use vstd::assert_seqs_equal;
use vstd::prelude::*;
use vstd::slice::slice_subrange;

verus! {

fn stands(s: &[u8], i: usize, j: usize) -> (r: bool)
    requires
        i <= j <= s.len(),
    ensures
        r == v::stands(s@, i as int, j as int),
{
    let opens = i == 0 || !token_byte(s[i - 1]) && !(i > 1 && s[i - 1] == 0x2D && token_byte(
        s[i - 2],
    ));
    opens && token_end(s, j) == j
}

fn spelled(low: &[u8], form: &[u8]) -> (r: bool)
    ensures
        r == v::spelled(low@, form@),
{
    let n = form.len();
    if n > low.len() {
        return false;
    }
    let last = low.len() - n;
    let mut i = 0usize;
    loop
        invariant
            n == form@.len(),
            last + n == low.len(),
            i <= last,
            forall|k: int|
                0 <= k < i ==> !(#[trigger] low@.subrange(k, k + n) == form@ && v::stands(
                    low@,
                    k,
                    k + n,
                )),
        decreases last - i,
    {
        if eq(slice_subrange(low, i, i + n), form) && stands(low, i, i + n) {
            proof {
                assert(low@.subrange(i as int, i + n) == form@);
            }
            return true;
        }
        if i == last {
            return false;
        }
        i += 1;
    }
}

fn spells(low: &[u8], w: &[u8]) -> (r: bool)
    ensures
        r == v::spells(low@, w@),
{
    let forms = word_forms_exec(&lower(w));
    let ghost all = u::word_forms(u::lower(w@));
    let mut k = 0usize;
    while k < forms.len()
        invariant
            k <= forms.len(),
            b::views(forms@) == all,
            all == u::word_forms(u::lower(w@)),
            forall|j: int| 0 <= j < k ==> !v::spelled(low@, #[trigger] all[j]),
        decreases forms.len() - k,
    {
        proof {
            assert(b::views(forms@)[k as int] == forms@[k as int]@);
        }
        if spelled(low, &forms[k]) {
            proof {
                assert(v::spelled(low@, all[k as int]));
            }
            return true;
        }
        k += 1;
    }
    false
}

fn own_row(line: &[u8], docid: &[u8], low: &[u8]) -> (r: bool)
    ensures
        r == v::own_row(line@, docid@, low@),
{
    proof {
        reveal(ascii);
        reveal_byteslit(b"#");
        reveal_strlit("#");
        assert(b"#"@ == ascii("#"@));
        reveal_byteslit(b"supersession");
        reveal_strlit("supersession");
        assert(b"supersession"@ == ascii("supersession"@));
        reveal_byteslit(b"superseded");
        reveal_strlit("superseded");
        assert(b"superseded"@ == ascii("superseded"@));
        reveal_byteslit(b"spacing");
        reveal_strlit("spacing");
        assert(b"spacing"@ == ascii("spacing"@));
        reveal_byteslit(b"window");
        reveal_strlit("window");
        assert(b"window"@ == ascii("window"@));
    }
    let f = split(line, 0x09);
    if f.len() != 3 || starts_with(line, b"#") {
        return false;
    }
    if eq(&f[0], b"supersession") {
        return eq(&f[1], docid);
    }
    if eq(&f[0], b"superseded") || !spells(low, &f[1]) {
        return false;
    }
    let framed = eq(&f[0], b"spacing") || eq(&f[0], b"window");
    !framed || spells(low, &f[2])
}

pub fn word_rows(table: &[u8], docid: &[u8], ace: &[u8]) -> (r: Vec<u8>)
    ensures
        r@ == v::word_rows(table@, docid@, ace@),
{
    let low = lower(ace);
    let ghost own = |l: Seq<u8>| v::own_row(l, docid@, u::lower(ace@));
    let mut lines = split(table, 0x0a);
    let ghost before = lines@;
    lines.pop();
    let ghost all = byte_rows(lines@);
    proof {
        assert_seqs_equal!(all == byte_rows(before).drop_last());
    }
    let mut kept: Vec<Vec<u8>> = Vec::new();
    let mut i = 0usize;
    proof {
        assert_seqs_equal!(byte_rows(kept@) == all.take(0).filter(own));
    }
    while i < lines.len()
        invariant
            i <= lines@.len(),
            low@ == u::lower(ace@),
            all == byte_rows(lines@),
            forall|l: Seq<u8>| #[trigger] own(l) == v::own_row(l, docid@, u::lower(ace@)),
            byte_rows(kept@) == all.take(i as int).filter(own),
        decreases lines.len() - i,
    {
        let yes = own_row(&lines[i], docid, &low);
        proof {
            assert(all[i as int] == lines@[i as int]@);
            assert_seqs_equal!(all.take(i as int + 1) == all.take(i as int).push(all[i as int]));
            all.take(i as int).lemma_filter_push(all[i as int], own);
        }
        if yes {
            let ghost old = kept@;
            kept.push(copy(&lines[i]));
            proof {
                assert_seqs_equal!(byte_rows(kept@) == byte_rows(old).push(all[i as int]));
            }
        }
        i += 1;
    }
    proof {
        assert_seqs_equal!(all.take(i as int) == all);
    }
    let rows = sorted(&kept);
    let lf: &[u8] = b"\n";
    proof {
        let stated = |l: Seq<u8>| v::own_row(l, docid@, u::lower(ace@));
        crate::k4_lexparse::filter_same(all, own, stated);
        assert(all == body_lines(table@));
        reveal_byteslit(b"\n");
        assert_seqs_equal!(lf@ == seq![0x0Au8]);
        assert_seqs_equal!(b::views(rows@) == byte_rows(rows@));
    }
    b::join(&rows, lf)
}

} // verus!
