use crate::k2_engine::{EBodyItem, EClause};
use crate::k2_term::{ENodeKind, ETermArena};
use crate::mc_load::EMcProgram;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::list_term;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::term_lt;
use ckc_spec::model::WireClaim;
use ckc_spec::model::{EMcBinding, EMcCertificate, EMcClaim};
#[cfg(verus_keep_ghost)]
use ckc_spec::model::{binding_term, binding_terms, cert_file, key_atom, wire_line, wire_lines};
#[cfg(verus_keep_ghost)]
use ckc_spec::model::{bytes_seq, model_file, strictly_sorted, term_decodes, terms_decode};
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::{ascii, cons_name, term_bytes, udec_bytes};
use vstd::prelude::*;

verus! {

// Contract mc D5 (amendment spike): the model file + the certificate envelope v1 → the core's
// inputs (model texts, EMcCertificate). Behavior on real bytes first: T2a/T2b + D9's item order
// (envelope vs claim for referential errors) = later rows. Err(n) = the first failing item's
// 1-based line in its file.
pub open spec fn lines_file(ls: Seq<Seq<u8>>) -> Seq<u8>
    decreases ls.len(),
{
    if ls.len() == 0 {
        Seq::empty()
    } else {
        lines_file(ls.drop_last()) + ls.last() + seq![10u8]
    }
}

pub open spec fn plain(l: Seq<u8>) -> bool {
    forall|j: int| 0 <= j < l.len() ==> l[j] != 10u8 && l[j] != 13u8
}

// LF-terminated lines, each LF removed; Err(n): line n holds a CR, is blank or lacks its LF.
fn split_lines(b: &Vec<u8>) -> (r: Result<Vec<Vec<u8>>, usize>)
    ensures
        r matches Ok(ls) ==> {
            &&& b@ == lines_file(bytes_seq(ls@))
            &&& forall|k: int|
                0 <= k < ls@.len() ==> (#[trigger] ls@[k])@.len() > 0 && plain(ls@[k]@)
        },
{
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut cur: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < b.len()
        invariant
            i <= b@.len(),
            out@.len() + cur@.len() <= i,
            b@.take(i as int) == lines_file(bytes_seq(out@)) + cur@,
            plain(cur@),
            forall|k: int|
                0 <= k < out@.len() ==> (#[trigger] out@[k])@.len() > 0 && plain(out@[k]@),
        decreases b.len() - i,
    {
        let c = b[i];
        let ghost o0 = out@;
        let ghost c0 = cur@;
        proof {
            assert(b@.take(i + 1) =~= b@.take(i as int).push(c));
        }
        if c == 10u8 {
            if cur.len() == 0 {
                return Err(out.len() + 1);
            }
            out.push(cur);
            cur = Vec::new();
            proof {
                assert(bytes_seq(out@).drop_last() =~= bytes_seq(o0));
                assert(bytes_seq(out@).last() == c0);
                assert(b@.take(i + 1) =~= lines_file(bytes_seq(out@)) + cur@);
                assert forall|k: int| 0 <= k < out@.len() implies (#[trigger] out@[k])@.len() > 0
                    && plain(out@[k]@) by {
                    if k < o0.len() {
                        assert(out@[k] == o0[k]);
                    }
                }
            }
        } else if c == 13u8 {
            return Err(out.len() + 1);
        } else {
            cur.push(c);
            proof {
                assert(cur@ =~= c0.push(c));
                assert(b@.take(i + 1) =~= lines_file(bytes_seq(out@)) + cur@);
                assert forall|j: int| 0 <= j < cur@.len() implies cur@[j] != 10u8 && cur@[j]
                    != 13u8 by {
                    if j < c0.len() {
                        assert(cur@[j] == c0[j]);
                    }
                }
            }
        }
        i += 1;
    }
    if cur.len() > 0 {
        return Err(out.len() + 1);
    }
    proof {
        assert(b@.take(b@.len() as int) =~= b@);
        assert(b@ =~= lines_file(bytes_seq(out@)));
    }
    Ok(out)
}

// b[a..e] copied.
fn sub(b: &Vec<u8>, a: usize, e: usize) -> (out: Vec<u8>)
    requires
        a <= e <= b@.len(),
    ensures
        out@ == b@.subrange(a as int, e as int),
{
    let mut out: Vec<u8> = Vec::new();
    let mut i = a;
    while i < e
        invariant
            a <= i <= e,
            e <= b@.len(),
            out@ == b@.subrange(a as int, i as int),
        decreases e - i,
    {
        out.push(b[i]);
        proof {
            assert(b@.subrange(a as int, i + 1) =~= b@.subrange(a as int, i as int).push(
                b@[i as int],
            ));
        }
        i += 1;
    }
    out
}

// The decimal natural b[a..e] (no leading zero, `0` alone): Ok(v) ⇒ the field = udec_bytes(v);
// Err(false) = malformed; Err(true) = well-formed past u64 (mc D9: indeterminate(size)).
fn nat_at(b: &Vec<u8>, a: usize, e: usize) -> (r: Result<u64, bool>)
    requires
        a <= e <= b@.len(),
    ensures
        r matches Ok(v) ==> b@.subrange(a as int, e as int) == udec_bytes(v as nat),
{
    if a == e || (b[a] == 48u8 && e - a > 1) {
        return Err(false);
    }
    let mut v: u64 = 0;
    let mut big = false;
    let mut i = a;
    while i < e
        invariant
            a < e <= b@.len(),
            a <= i <= e,
            !(b@[a as int] == 48u8 && e - a > 1),
            forall|j: int| a <= j < i ==> ckc_spec::v1text::is_digit_b(#[trigger] b@[j]),
            !big ==> v as nat == crate::v1_term_impl::decimal_value(
                b@.subrange(a as int, i as int),
            ),
        decreases e - i,
    {
        let c = b[i];
        if c < 48u8 || c > 57u8 {
            return Err(false);
        }
        let d = (c - 48u8) as u64;
        if big || v > 1844674407370955161u64 || (v == 1844674407370955161u64 && d > 5) {
            big = true;
        } else {
            proof {
                let s1 = b@.subrange(a as int, i + 1);
                assert(s1.drop_last() =~= b@.subrange(a as int, i as int));
                assert(s1.last() == c);
                assert(crate::v1_term_impl::decimal_value(s1) == crate::v1_term_impl::decimal_value(
                    s1.drop_last(),
                ) * 10 + crate::v1_term_impl::decimal_digit(c));
            }
            v = v * 10 + d;
        }
        i += 1;
    }
    if big {
        Err(true)
    } else {
        proof {
            let s = b@.subrange(a as int, e as int);
            assert(crate::v1_term_impl::canonical_decimal(s)) by {
                assert forall|j: int| 0 <= j < s.len() implies ckc_spec::v1text::is_digit_b(
                    s[j],
                ) by {
                    assert(s[j] == b@[a + j]);
                }
            }
            crate::v1_term_impl::canonical_decimal_roundtrip(s);
        }
        Ok(v)
    }
}

fn same(a: &[u8], b: &[u8]) -> (r: bool)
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
        assert(a@ =~= b@);
    }
    true
}

// The first index ≥ a holding byte c.
fn find(l: &Vec<u8>, c: u8, a: usize) -> (r: Option<usize>)
    ensures
        r matches Some(i) ==> a <= i < l@.len() && l@[i as int] == c,
{
    let mut i = a;
    while i < l.len()
        invariant
            a <= i,
        decreases l.len() - i,
    {
        if l[i] == c {
            return Some(i);
        }
        i += 1;
    }
    None
}

// `v<n>`, n in decimal.
fn key_bytes(n: u64) -> (out: Vec<u8>)
    ensures
        out@ == seq![118u8] + udec_bytes(n as nat),
{
    let mut out: Vec<u8> = Vec::new();
    out.push(118u8);
    let d = crate::k5_bytes::nat_bytes(n);
    crate::k5_bytes::append(&mut out, d.as_slice());
    proof {
        assert(out@ =~= seq![118u8] + udec_bytes(n as nat));
    }
    out
}

// list_term with an open tail: the exec list walk extends its prefix one cell at a time.
pub open spec fn list_with_tail(ts: Seq<Term>, tail: Term) -> Term
    decreases ts.len(),
{
    if ts.len() == 0 {
        tail
    } else {
        Term::Comp(cons_name(), seq![ts[0], list_with_tail(ts.drop_first(), tail)])
    }
}

proof fn list_tail_nil(ts: Seq<Term>)
    ensures
        list_with_tail(ts, Term::Nil) == list_term(ts),
    decreases ts.len(),
{
    if ts.len() > 0 {
        list_tail_nil(ts.drop_first());
    }
}

proof fn list_tail_push(ts: Seq<Term>, h: Term, t: Term)
    ensures
        list_with_tail(ts.push(h), t) == list_with_tail(ts, Term::Comp(cons_name(), seq![h, t])),
    decreases ts.len(),
{
    let c = Term::Comp(cons_name(), seq![h, t]);
    if ts.len() > 0 {
        assert(ts.push(h).drop_first() =~= ts.drop_first().push(h));
        assert(ts.push(h)[0] == ts[0]);
        list_tail_push(ts.drop_first(), h, t);
        assert(list_with_tail(ts.push(h), t) == Term::Comp(
            cons_name(),
            seq![ts[0], list_with_tail(ts.drop_first().push(h), t)],
        ));
        assert(list_with_tail(ts, c) == Term::Comp(
            cons_name(),
            seq![ts[0], list_with_tail(ts.drop_first(), c)],
        ));
    } else {
        assert(ts.push(h).drop_first() =~= Seq::<Term>::empty());
        assert(ts.push(h)[0] == h);
        assert(list_with_tail(ts.push(h).drop_first(), t) == t);
        assert(list_with_tail(ts.push(h), t) == Term::Comp(
            cons_name(),
            seq![h, list_with_tail(ts.push(h).drop_first(), t)],
        ));
        assert(seq![h, t] =~= seq![h, list_with_tail(ts.push(h).drop_first(), t)]);
    }
}

proof fn lines_file_append(a: Seq<Seq<u8>>, b: Seq<Seq<u8>>)
    ensures
        lines_file(a + b) == lines_file(a) + lines_file(b),
    decreases b.len(),
{
    if b.len() == 0 {
        assert(a + b =~= a);
        assert(lines_file(a) + Seq::<u8>::empty() =~= lines_file(a));
    } else {
        assert((a + b).drop_last() =~= a + b.drop_last());
        assert((a + b).last() == b.last());
        lines_file_append(a, b.drop_last());
        assert(lines_file(a + b) =~= lines_file(a) + lines_file(b));
    }
}

// Clause coordinates (mc D5): per document its first original ClauseId + clause count (the
// direct facts = document docs.len(), the envelope's docs.len() + 1); per ClauseId its non-local
// keys ascending = whole-clause first-occurrence order (the reader numbers keys that way).
pub struct EClauseMaps {
    pub offs: Vec<usize>,
    pub counts: Vec<usize>,
    pub nonlocal: Vec<Vec<usize>>,
}

pub fn clause_maps(arena: &ETermArena, prog: &EMcProgram) -> (out: EClauseMaps)
    requires
        crate::k2_term::arena_ok(arena),
        crate::mc_load::mc_program_ok(arena.nodes@, prog),
{
    let mut maps = EClauseMaps { offs: Vec::new(), counts: Vec::new(), nonlocal: Vec::new() };
    maps_extend(arena, prog, &mut maps, 0);
    maps
}

// The coordinates of clauses g0.. appended (S6: a call's suffix over the base's maps, which the
// epoch truncates back). Untrusted data: a claim's coordinates only pick the clause instance the
// checker then checks, so no invariant ties them to the program.
pub fn maps_extend(arena: &ETermArena, prog: &EMcProgram, maps: &mut EClauseMaps, g0: usize)
    requires
        crate::k2_term::arena_ok(arena),
        crate::mc_load::mc_program_ok(arena.nodes@, prog),
{
    let mut g = g0;
    while g < prog.clauses.len()
        invariant
            crate::k2_term::arena_ok(arena),
            crate::mc_load::mc_program_ok(arena.nodes@, prog),
        decreases prog.clauses.len() - g,
    {
        let d = prog.doc[g];
        if d == maps.offs.len() {
            maps.offs.push(g);
            maps.counts.push(0);
        }
        if d < maps.counts.len() {
            let c = maps.counts[d];
            if c < usize::MAX {
                maps.counts.set(d, c + 1);
            }
        }
        proof {
            assert(crate::k2_engine::clause_valid(arena.nodes@, &prog.clauses@[g as int]));
        }
        maps.nonlocal.push(clause_nonlocal(arena, &prog.clauses[g]));
        g += 1;
    }
}

// The keys of c's non-local variables, ascending: in its head or a positive body item, or in a
// negation + any other body item (ckc-spec `nonlocal`).
fn clause_nonlocal(arena: &ETermArena, c: &EClause) -> (out: Vec<usize>)
    requires
        crate::k2_term::arena_ok(arena),
        crate::k2_engine::clause_valid(arena.nodes@, c),
{
    let mut outer: Vec<usize> = Vec::new();
    let mut nafs: Vec<Vec<usize>> = Vec::new();
    outer.push(c.head);
    let mut n = 0usize;
    let mut j = 0usize;
    while j < c.body.len()
        invariant
            crate::k2_term::arena_ok(arena),
            crate::k2_engine::clause_valid(arena.nodes@, c),
            j <= c.body@.len(),
            forall|q: int| 0 <= q < outer@.len() ==> #[trigger] outer@[q] < arena.nodes@.len(),
            forall|q: int|
                0 <= q < nafs@.len() ==> crate::k2_engine::roots_valid(
                    arena.nodes@,
                    (#[trigger] nafs@[q])@,
                ),
        decreases c.body.len() - j,
    {
        proof {
            assert(crate::k2_engine::body_item_valid(arena.nodes@, &c.body@[j as int]));
        }
        match &c.body[j] {
            EBodyItem::Pos { root } => {
                outer.push(*root);
            },
            EBodyItem::Naf { roots } => {
                nafs.push(roots.clone());
            },
        }
        j += 1;
    }
    let mut q = 0usize;
    while q < outer.len()
        invariant
            crate::k2_term::arena_ok(arena),
            q <= outer@.len(),
            forall|z: int| 0 <= z < outer@.len() ==> #[trigger] outer@[z] < arena.nodes@.len(),
        decreases outer.len() - q,
    {
        n = bump(arena, outer[q], n);
        q += 1;
    }
    let mut g = 0usize;
    while g < nafs.len()
        invariant
            crate::k2_term::arena_ok(arena),
            g <= nafs@.len(),
            forall|z: int|
                0 <= z < nafs@.len() ==> crate::k2_engine::roots_valid(
                    arena.nodes@,
                    (#[trigger] nafs@[z])@,
                ),
        decreases nafs.len() - g,
    {
        let rs = &nafs[g];
        let mut r = 0usize;
        while r < rs.len()
            invariant
                crate::k2_term::arena_ok(arena),
                g < nafs@.len(),
                rs == &nafs@[g as int],
                crate::k2_engine::roots_valid(arena.nodes@, rs@),
                r <= rs@.len(),
            decreases rs.len() - r,
        {
            n = bump(arena, rs[r], n);
            r += 1;
        }
        g += 1;
    }
    let mut out: Vec<usize> = Vec::new();
    let mut x = 0usize;
    while x < n
        invariant
            crate::k2_term::arena_ok(arena),
            x <= n,
            forall|z: int| 0 <= z < outer@.len() ==> #[trigger] outer@[z] < arena.nodes@.len(),
            forall|z: int|
                0 <= z < nafs@.len() ==> crate::k2_engine::roots_valid(
                    arena.nodes@,
                    (#[trigger] nafs@[z])@,
                ),
        decreases n - x,
    {
        let mut hit = any_occurs(arena, x, &outer);
        let mut seen = 0usize;
        let mut g2 = 0usize;
        while g2 < nafs.len() && !hit
            invariant
                crate::k2_term::arena_ok(arena),
                g2 <= nafs@.len(),
                seen <= g2,
                forall|z: int|
                    0 <= z < nafs@.len() ==> crate::k2_engine::roots_valid(
                        arena.nodes@,
                        (#[trigger] nafs@[z])@,
                    ),
            decreases nafs.len() - g2,
        {
            if any_occurs(arena, x, &nafs[g2]) {
                seen += 1;
                if seen >= 2 {
                    hit = true;
                }
            }
            g2 += 1;
        }
        if hit {
            out.push(x);
        }
        x += 1;
    }
    out
}

// max(n, 1 + the largest key in arena@[root]).
fn bump(arena: &ETermArena, root: usize, n: usize) -> (out: usize)
    requires
        crate::k2_term::arena_ok(arena),
        root < arena.nodes@.len(),
{
    match crate::k2_engine::max_var_root(arena, root) {
        Some(m) => if m >= n && m < usize::MAX {
            m + 1
        } else {
            n
        },
        None => n,
    }
}

// Key x occurs in some term of roots.
fn any_occurs(arena: &ETermArena, x: usize, roots: &Vec<usize>) -> (out: bool)
    requires
        crate::k2_term::arena_ok(arena),
        crate::k2_engine::roots_valid(arena.nodes@, roots@),
{
    let mut r = 0usize;
    while r < roots.len()
        invariant
            crate::k2_term::arena_ok(arena),
            crate::k2_engine::roots_valid(arena.nodes@, roots@),
            r <= roots@.len(),
        decreases roots.len() - r,
    {
        if crate::k2_engine::occurs_root(arena, x, roots[r]) {
            return true;
        }
        r += 1;
    }
    false
}

// The model file → its texts (`.` removed) + their facts (ghost), each decoded into arena;
// consecutive facts strictly increasing in standard order (no duplicates). T2b: an accepted file =
// the canonical encoding of its texts (term_decodes = canonical spelling).
pub fn read_model(arena: &mut ETermArena, b: &Vec<u8>) -> (r: Result<
    (Vec<Vec<u8>>, Ghost<Seq<Term>>),
    usize,
>)
    requires
        crate::k2_term::arena_ok(old(arena)),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        r matches Ok((texts, ms)) ==> {
            &&& b@ == model_file(bytes_seq(texts@))
            &&& terms_decode(bytes_seq(texts@), ms@)
            &&& strictly_sorted(ms@)
        },
{
    let lines = match split_lines(b) {
        Ok(l) => l,
        Err(n) => return Err(n),
    };
    let ghost ls = bytes_seq(lines@);
    let mut out: Vec<Vec<u8>> = Vec::new();
    let ghost mut ms: Seq<Term> = Seq::empty();
    let mut prev: Option<usize> = None;
    let mut k = 0usize;
    proof {
        assert(ls.take(0) =~= Seq::<Seq<u8>>::empty());
        assert(bytes_seq(out@) =~= Seq::<Seq<u8>>::empty());
    }
    while k < lines.len()
        invariant
            crate::k2_term::arena_ok(arena),
            ls == bytes_seq(lines@),
            b@ == lines_file(ls),
            k <= lines@.len(),
            out@.len() == k,
            ms.len() == k,
            model_file(bytes_seq(out@)) == lines_file(ls.take(k as int)),
            terms_decode(bytes_seq(out@), ms),
            strictly_sorted(ms),
            prev is None ==> k == 0,
            prev matches Some(p) ==> {
                &&& k > 0
                &&& p < arena.nodes@.len()
                &&& arena@[p as int] == ms.last()
            },
        decreases lines.len() - k,
    {
        let l = &lines[k];
        let n = l.len();
        if n < 2 || l[n - 1] != 46u8 {
            return Err(k + 1);
        }
        let t = sub(l, 0, n - 1);
        let ghost before = arena.nodes@;
        let root = match crate::mc_term::decode_term(arena, t.as_slice()) {
            Some(r) => r,
            None => return Err(k + 1),
        };
        let ghost x = arena@[root as int];
        if let Some(p) = prev {
            proof {
                assert(before[p as int] == arena.nodes@[p as int]);
                assert(arena@[p as int] == ms.last());
                assert(term_decodes(bytes_seq(out@)[k - 1], ms[k - 1]));
            }
            if !crate::k2_term::term_lt(arena, p, root) {
                return Err(k + 1);
            }
        }
        let ghost o0 = out@;
        let ghost m0 = ms;
        prev = Some(root);
        out.push(t);
        proof {
            ms = ms.push(x);
            assert(l@ =~= t@.push(46u8));
            assert(ls.take(k + 1).drop_last() =~= ls.take(k as int));
            assert(ls.take(k + 1).last() == l@);
            assert(bytes_seq(out@).drop_last() =~= bytes_seq(o0));
            assert(bytes_seq(out@).last() == t@);
            assert(model_file(bytes_seq(out@)) =~= lines_file(ls.take(k + 1)));
            assert forall|q: int| 0 <= q < bytes_seq(out@).len() implies term_decodes(
                #[trigger] bytes_seq(out@)[q],
                ms[q],
            ) by {
                if q < k {
                    assert(bytes_seq(out@)[q] == bytes_seq(o0)[q]);
                    assert(ms[q] == m0[q]);
                }
            }
            assert forall|q: int| 0 <= q < ms.len() - 1 implies term_lt(
                #[trigger] ms[q],
                ms[q + 1],
            ) by {
                if q < k - 1 {
                    assert(ms[q] == m0[q] && ms[q + 1] == m0[q + 1]);
                }
            }
        }
        k += 1;
    }
    proof {
        assert(ls.take(ls.len() as int) =~= ls);
    }
    Ok((out, Ghost(ms)))
}

// `composition <64 lowercase hex>` → the hex bytes.
fn composition_of(l: &Vec<u8>) -> (r: Option<Vec<u8>>)
    ensures
        r matches Some(h) ==> l@ == ascii("composition "@) + h@,
{
    let p: &[u8] = b"composition ";
    proof {
        reveal_byteslit(b"composition ");
        reveal_strlit("composition ");
        reveal(ckc_spec::v1text::ascii);
        assert(p@ == ascii("composition "@));
    }
    if l.len() != 76 || !same(sub(l, 0, 12).as_slice(), p) {
        return None;
    }
    let mut i = 12usize;
    while i < 76
        invariant
            l@.len() == 76,
            12 <= i <= 76,
        decreases 76 - i,
    {
        let c = l[i];
        if !((48u8 <= c && c <= 57u8) || (97u8 <= c && c <= 102u8)) {
            return None;
        }
        i += 1;
    }
    let h = sub(l, 12, 76);
    proof {
        assert(l@ =~= l@.subrange(0, 12) + l@.subrange(12, 76));
    }
    Some(h)
}

// doc:ordinal (1-based) → the original ClauseId; out of range → nclauses (the claim stage
// refuses it: mc D9's referential row).
fn clause_id(maps: &EClauseMaps, doc: u64, ord: u64, nclauses: usize) -> (g: usize) {
    if doc == 0 || ord == 0 || doc > maps.offs.len() as u64 || doc > maps.counts.len() as u64 {
        return nclauses;
    }
    let d = (doc - 1) as usize;
    if ord > maps.counts[d] as u64 {
        return nclauses;
    }
    let o = maps.offs[d];
    let k = (ord - 1) as usize;
    if o > usize::MAX - k {
        return nclauses;
    }
    o + k
}

// '='(v<k+1>, T) at h → (var, T's canonical text) + T (ghost).
fn binding_of(arena: &ETermArena, h: usize, k: usize, var: usize) -> (r: Option<
    (EMcBinding, Ghost<Term>),
>)
    requires
        crate::k2_term::arena_ok(arena),
        h < arena.nodes@.len(),
        k < usize::MAX,
    ensures
        r matches Some((bd, cell)) ==> {
            &&& arena@[h as int] == binding_term((k + 1) as nat, cell@)
            &&& bd.var == var
            &&& bd.term@ == term_bytes(cell@)
        },
{
    proof {
        assert(crate::k2_term::node_ok(arena.nodes@, h as int));
    }
    let (kr, vr) = match &arena.nodes[h].kind {
        ENodeKind::Comp { name, child_roots, .. } => {
            if name.len() != 1 || name[0] != 61u8 || child_roots.len() != 2 {
                return None;
            }
            proof {
                assert(name@ =~= seq![61u8]);
                assert(arena@[h as int] == Term::Comp(
                    seq![61u8],
                    seq![arena@[child_roots@[0] as int], arena@[child_roots@[1] as int]],
                )) by {
                    assert(crate::k2_term::child_terms(arena.nodes@, child_roots@) =~= seq![
                        arena@[child_roots@[0] as int],
                        arena@[child_roots@[1] as int],
                    ]);
                }
            }
            (child_roots[0], child_roots[1])
        },
        _ => {
            return None;
        },
    };
    let want = key_bytes((k + 1) as u64);
    proof {
        assert(crate::k2_term::node_ok(arena.nodes@, kr as int));
    }
    let ok = match &arena.nodes[kr].kind {
        ENodeKind::Atom { name } => {
            let same_key = same(name.as_slice(), want.as_slice());
            proof {
                if same_key {
                    assert(arena@[kr as int] == key_atom((k + 1) as nat));
                }
            }
            same_key
        },
        _ => false,
    };
    if !ok {
        return None;
    }
    let line = crate::k2_term::term_line(arena, vr);
    let n = line.len();
    proof {
        reveal_strlit(".\n");
        reveal(ckc_spec::v1text::ascii);
        assert(ascii(".\n"@).len() == 2);
    }
    if n < 2 {
        return None;
    }
    let text = sub(&line, 0, n - 2);
    proof {
        assert(text@ =~= term_bytes(arena@[vr as int]));
    }
    Some((EMcBinding { var, term: text }, Ghost(arena@[vr as int])))
}

// `[=(v1,T1),=(v2,T2),…]` (keys dense from v1) → the bindings + the cells (ghost): f = the
// canonical bytes of that list; key k ↦ nl[k − 1]; a key past nl (or a clause out of range: nl
// empty) ↦ a variable no clause has (usize::MAX − k), so the claim stage refuses it (mc D9's
// referential row), never the envelope.
fn valuation_of(arena: &mut ETermArena, f: &Vec<u8>, nl: &Vec<usize>) -> (r: Option<
    (Vec<EMcBinding>, Ghost<Seq<Term>>),
>)
    requires
        crate::k2_term::arena_ok(old(arena)),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        r matches Some((bs, cells)) ==> {
            &&& f@ == term_bytes(list_term(binding_terms(cells@)))
            &&& bs@.len() == cells@.len()
            &&& forall|k: int|
                0 <= k < bs@.len() ==> (#[trigger] bs@[k]).term@ == term_bytes(cells@[k])
                    && bs@[k].var == if k < nl@.len() {
                    nl@[k]
                } else {
                    (usize::MAX - k) as usize
                }
        },
{
    let root = match crate::mc_term::decode_term(arena, f.as_slice()) {
        Some(r) => r,
        None => return None,
    };
    let mut out: Vec<EMcBinding> = Vec::new();
    let ghost mut cells: Seq<Term> = Seq::empty();
    let mut cur = root;
    let mut k = 0usize;
    proof {
        assert(binding_terms(cells) =~= Seq::<Term>::empty());
    }
    loop
        invariant
            crate::k2_term::arena_ok(arena),
            cur < arena.nodes@.len(),
            root < arena.nodes@.len(),
            k + cur <= root,
            f@ == term_bytes(arena@[root as int]),
            cells.len() == k,
            out@.len() == k,
            arena@[root as int] == list_with_tail(binding_terms(cells), arena@[cur as int]),
            forall|q: int|
                0 <= q < out@.len() ==> (#[trigger] out@[q]).term@ == term_bytes(cells[q])
                    && out@[q].var == if q < nl@.len() {
                    nl@[q]
                } else {
                    (usize::MAX - q) as usize
                },
        decreases cur,
    {
        proof {
            assert(crate::k2_term::node_ok(arena.nodes@, cur as int));
        }
        let cell: Option<(usize, usize)> = match &arena.nodes[cur].kind {
            ENodeKind::Nil => None,
            ENodeKind::Comp { name, child_roots, .. } => {
                if name.len() != 3 || name[0] != 0x5bu8 || name[1] != 0x7cu8 || name[2] != 0x5du8
                    || child_roots.len() != 2 {
                    return None;
                }
                proof {
                    assert(name@ =~= cons_name());
                    assert(crate::k2_term::child_terms(arena.nodes@, child_roots@) =~= seq![
                        arena@[child_roots@[0] as int],
                        arena@[child_roots@[1] as int],
                    ]);
                }
                Some((child_roots[0], child_roots[1]))
            },
            _ => {
                return None;
            },
        };
        match cell {
            None => {
                proof {
                    assert(arena@[cur as int] == Term::Nil);
                    list_tail_nil(binding_terms(cells));
                }
                return Some((out, Ghost(cells)));
            },
            Some((h, t)) => {
                let var = if k < nl.len() {
                    nl[k]
                } else {
                    usize::MAX - k
                };
                match binding_of(arena, h, k, var) {
                    Some((b, c)) => {
                        let ghost c0 = cells;
                        let ghost o0 = out@;
                        out.push(b);
                        proof {
                            cells = cells.push(c@);
                            assert(cells.drop_last() =~= c0);
                            assert(binding_terms(cells) == binding_terms(c0).push(
                                binding_term((k + 1) as nat, c@),
                            ));
                            list_tail_push(binding_terms(c0), arena@[h as int], arena@[t as int]);
                            assert forall|q: int| 0 <= q < out@.len() implies (
                            #[trigger] out@[q]).term@ == term_bytes(cells[q]) && out@[q].var == if q
                                < nl@.len() {
                                nl@[q]
                            } else {
                                (usize::MAX - q) as usize
                            } by {
                                if q < k {
                                    assert(out@[q] == o0[q]);
                                    assert(cells[q] == c0[q]);
                                }
                            }
                        }
                    },
                    None => {
                        return None;
                    },
                }
                k += 1;
                cur = t;
            },
        }
    }
}

// `<model-line>\t<doc>:<ordinal>\t<valuation>\t<level>` → the core's claim + its wire value
// (ghost: the line = wire_line(w)); fields in mc D9's order (model line, doc:ordinal, valuation,
// level); Err(true) = a natural past u64.
fn claim_of(
    arena: &mut ETermArena,
    l: &Vec<u8>,
    model: &Vec<Vec<u8>>,
    maps: &EClauseMaps,
    nclauses: usize,
) -> (r: Result<(EMcClaim, Ghost<WireClaim>), bool>)
    requires
        crate::k2_term::arena_ok(old(arena)),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        r matches Ok((c, w)) ==> l@ == wire_line(w@),
{
    let n = l.len();
    let t1 = match find(l, 9u8, 0) {
        Some(i) => i,
        None => return Err(false),
    };
    let t2 = match find(l, 9u8, t1 + 1) {
        Some(i) => i,
        None => return Err(false),
    };
    let t3 = match find(l, 9u8, t2 + 1) {
        Some(i) => i,
        None => return Err(false),
    };
    match find(l, 9u8, t3 + 1) {
        Some(_) => {
            return Err(false);
        },
        None => {},
    }
    let line = match nat_at(l, 0, t1) {
        Ok(v) => v,
        Err(big) => return Err(big),
    };
    if line == 0 || line > model.len() as u64 {
        return Err(false);
    }
    let fact = model[(line - 1) as usize].clone();
    let colon = match find(l, 58u8, t1 + 1) {
        Some(i) => i,
        None => return Err(false),
    };
    if colon >= t2 {
        return Err(false);
    }
    let doc = match nat_at(l, t1 + 1, colon) {
        Ok(v) => v,
        Err(big) => return Err(big),
    };
    let ord = match nat_at(l, colon + 1, t2) {
        Ok(v) => v,
        Err(big) => return Err(big),
    };
    let clause = clause_id(maps, doc, ord, nclauses);
    let nl: Vec<usize> = if clause < maps.nonlocal.len() {
        maps.nonlocal[clause].clone()
    } else {
        Vec::new()
    };
    let val = sub(l, t2 + 1, t3);
    let (valuation, cells) = match valuation_of(arena, &val, &nl) {
        Some(v) => v,
        None => return Err(false),
    };
    let level = match nat_at(l, t3 + 1, n) {
        Ok(v) => v,
        Err(big) => return Err(big),
    };
    let ghost w = WireClaim {
        line: line as nat,
        doc: doc as nat,
        ord: ord as nat,
        cells: cells@,
        level: level as nat,
    };
    proof {
        let ls = l@;
        assert(ls =~= ls.subrange(0, t1 as int) + seq![9u8] + ls.subrange(t1 + 1, colon as int)
            + seq![58u8] + ls.subrange(colon + 1, t2 as int) + seq![9u8] + ls.subrange(
            t2 + 1,
            t3 as int,
        ) + seq![9u8] + ls.subrange(t3 + 1, n as int));
        assert(ls =~= wire_line(w));
    }
    Ok((EMcClaim { fact, clause, valuation, level }, Ghost(w)))
}

// Err((line, big)): the first failing certificate line; big = a natural past u64 there. T2b:
// Ok ⇒ b = cert_file(identity, ws) over the claims' wire values (ghost).
pub fn read_cert(
    arena: &mut ETermArena,
    b: &Vec<u8>,
    model: &Vec<Vec<u8>>,
    maps: &EClauseMaps,
    nclauses: usize,
) -> (r: Result<(EMcCertificate, Ghost<Seq<WireClaim>>), (usize, bool)>)
    requires
        crate::k2_term::arena_ok(old(arena)),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        r matches Ok((c, ws)) ==> b@ == cert_file(c.identity@, ws@),
{
    let lines = match split_lines(b) {
        Ok(l) => l,
        Err(n) => return Err((n, false)),
    };
    let l1: &[u8] = b"ckc-model-certificate v1";
    proof {
        reveal_byteslit(b"ckc-model-certificate v1");
        reveal_strlit("ckc-model-certificate v1");
        reveal(ckc_spec::v1text::ascii);
        assert(l1@ == ascii("ckc-model-certificate v1"@));
    }
    if lines.len() < 1 || !same(lines[0].as_slice(), l1) {
        return Err((1, false));
    }
    if lines.len() < 2 {
        return Err((2, false));
    }
    let identity = match composition_of(&lines[1]) {
        Some(h) => h,
        None => return Err((2, false)),
    };
    let ghost ls = bytes_seq(lines@);
    let mut claims: Vec<EMcClaim> = Vec::new();
    let ghost mut ws: Seq<WireClaim> = Seq::empty();
    let mut k = 2usize;
    proof {
        assert(ls.subrange(2, 2) =~= Seq::<Seq<u8>>::empty());
        assert(wire_lines(ws) =~= Seq::<u8>::empty());
    }
    while k < lines.len()
        invariant
            crate::k2_term::arena_ok(arena),
            ls == bytes_seq(lines@),
            2 <= k <= lines@.len(),
            ws.len() == k - 2,
            lines_file(ls.subrange(2, k as int)) == wire_lines(ws),
        decreases lines.len() - k,
    {
        match claim_of(arena, &lines[k], model, maps, nclauses) {
            Ok((c, w)) => {
                let ghost w0 = ws;
                claims.push(c);
                proof {
                    ws = ws.push(w@);
                    assert(ls.subrange(2, k + 1).drop_last() =~= ls.subrange(2, k as int));
                    assert(ls.subrange(2, k + 1).last() == lines@[k as int]@);
                    assert(ws.drop_last() =~= w0);
                    assert(lines_file(ls.subrange(2, k + 1)) == wire_lines(ws));
                }
            },
            Err(big) => {
                return Err((k + 1, big));
            },
        }
        k += 1;
    }
    proof {
        let head = seq![ls[0], ls[1]];
        assert(ls =~= head + ls.subrange(2, ls.len() as int));
        lines_file_append(head, ls.subrange(2, ls.len() as int));
        let one = seq![ls[0]];
        assert(head.drop_last() =~= one);
        assert(head.last() == ls[1]);
        assert(one.drop_last() =~= Seq::<Seq<u8>>::empty());
        assert(one.last() == ls[0]);
        assert(lines_file(Seq::<Seq<u8>>::empty()) == Seq::<u8>::empty());
        assert(lines_file(one) == lines_file(Seq::<Seq<u8>>::empty()) + ls[0] + seq![10u8]);
        assert(lines_file(one) =~= ls[0] + seq![10u8]);
        assert(lines_file(head) == lines_file(one) + ls[1] + seq![10u8]);
        assert(lines_file(head) =~= ls[0] + seq![10u8] + ls[1] + seq![10u8]);
        assert(b@ =~= cert_file(identity@, ws));
    }
    Ok((EMcCertificate { identity, claims }, Ghost(ws)))
}

// The envelope over a loaded composition (S6 4b): the clause maps extended over clauses g0..
// (the epoch truncates them back), then both files read in a scratch arena — their outputs are
// owned bytes, so no root of that arena escapes and the composition's arena never grows; T2b of
// the model file carried out.
pub fn read_env(
    arena: &ETermArena,
    prog: &EMcProgram,
    maps: &mut EClauseMaps,
    g0: usize,
    model: &Vec<u8>,
    cert: &Vec<u8>,
) -> (r: Result<(Vec<Vec<u8>>, EMcCertificate), crate::contract::EEnvelopeFail>)
    requires
        crate::k2_term::arena_ok(arena),
        crate::mc_load::mc_program_ok(arena.nodes@, prog),
    ensures
        !(r matches Err(crate::contract::EEnvelopeFail::Input(_))),
        r matches Ok((lines, c)) ==> model@ == model_file(bytes_seq(lines@)),
{
    maps_extend(arena, prog, maps, g0);
    let mut scratch = crate::k2_reject::empty_arena();
    let lines = match read_model(&mut scratch, model) {
        Ok((l, _)) => l,
        Err(n) => return Err(
            crate::contract::EEnvelopeFail::Envelope { certificate: false, line: n },
        ),
    };
    let c = match read_cert(&mut scratch, cert, &lines, maps, prog.clauses.len()) {
        Ok((c, _)) => c,
        Err((_, true)) => return Err(crate::contract::EEnvelopeFail::NumberSize),
        Err((n, false)) => return Err(
            crate::contract::EEnvelopeFail::Envelope { certificate: true, line: n },
        ),
    };
    Ok((lines, c))
}

// Spike entry (the cold path): a scratch load of the composition, then the envelope over it (+ the
// program's clause count).
pub fn read_envelope(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    model: &Vec<u8>,
    cert: &Vec<u8>,
) -> (r: Result<(Vec<Vec<u8>>, EMcCertificate, usize), crate::contract::EEnvelopeFail>)
    ensures
        r matches Ok((lines, c, n)) ==> model@ == model_file(bytes_seq(lines@)),
{
    let mut arena = crate::k2_reject::empty_arena();
    let prog = match crate::mc_load::load_program(&mut arena, docs, facts) {
        Ok(p) => p,
        Err(e) => return Err(crate::contract::EEnvelopeFail::Input(e)),
    };
    let mut maps = EClauseMaps { offs: Vec::new(), counts: Vec::new(), nonlocal: Vec::new() };
    match read_env(&arena, &prog, &mut maps, 0, model, cert) {
        Ok((lines, c)) => Ok((lines, c, prog.clauses.len())),
        Err(e) => Err(e),
    }
}

} // verus!
