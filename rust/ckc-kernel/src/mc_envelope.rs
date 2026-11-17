use crate::k2_engine::{EBodyItem, EClause};
use crate::k2_term::{ENodeKind, ETermArena};
use crate::mc_load::EMcProgram;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::term_lt;
use ckc_spec::model::{EMcBinding, EMcCertificate, EMcClaim};
#[cfg(verus_keep_ghost)]
use ckc_spec::model::{bytes_seq, model_file, strictly_sorted, term_decodes, terms_decode};
use ckc_spec::term::Term;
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

// The decimal natural b[a..e] (no leading zero, `0` alone): Ok; Err(false) = malformed;
// Err(true) = well-formed past u64 (mc D9: indeterminate(size), never a refusal).
fn nat_at(b: &Vec<u8>, a: usize, e: usize) -> (r: Result<u64, bool>)
    requires
        a <= e <= b@.len(),
{
    if a == e || (b[a] == 48u8 && e - a > 1) {
        return Err(false);
    }
    let mut v: u64 = 0;
    let mut big = false;
    let mut i = a;
    while i < e
        invariant
            a <= i <= e,
            e <= b@.len(),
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
            v = v * 10 + d;
        }
        i += 1;
    }
    if big {
        Err(true)
    } else {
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
        r matches Some(i) ==> a <= i < l@.len(),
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
fn key_bytes(n: usize) -> (out: Vec<u8>) {
    let mut digits: Vec<u8> = Vec::new();
    let mut m = n;
    if m == 0 {
        digits.push(48u8);
    }
    while m > 0
        decreases m,
    {
        digits.push(48u8 + (m % 10) as u8);
        m = m / 10;
    }
    let mut out: Vec<u8> = Vec::new();
    out.push(118u8);
    let mut i = digits.len();
    while i > 0
        invariant
            i <= digits@.len(),
        decreases i,
    {
        i -= 1;
        out.push(digits[i]);
    }
    out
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
    let mut offs: Vec<usize> = Vec::new();
    let mut counts: Vec<usize> = Vec::new();
    let mut nonlocal: Vec<Vec<usize>> = Vec::new();
    let mut g = 0usize;
    while g < prog.clauses.len()
        invariant
            crate::k2_term::arena_ok(arena),
            crate::mc_load::mc_program_ok(arena.nodes@, prog),
            g <= prog.clauses@.len(),
            offs@.len() == counts@.len(),
        decreases prog.clauses.len() - g,
    {
        let d = prog.doc[g];
        if d == offs.len() {
            offs.push(g);
            counts.push(0);
        }
        if d < counts.len() {
            let c = counts[d];
            if c < usize::MAX {
                counts.set(d, c + 1);
            }
        }
        proof {
            assert(crate::k2_engine::clause_valid(arena.nodes@, &prog.clauses@[g as int]));
        }
        nonlocal.push(clause_nonlocal(arena, &prog.clauses[g]));
        g += 1;
    }
    EClauseMaps { offs, counts, nonlocal }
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
fn composition_of(l: &Vec<u8>) -> (r: Option<Vec<u8>>) {
    let p: &[u8] = b"composition ";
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
    Some(sub(l, 12, 76))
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

// '='(v<k+1>, T) at h → (var, T's canonical text).
fn binding_of(arena: &ETermArena, h: usize, k: usize, var: usize) -> (r: Option<EMcBinding>)
    requires
        crate::k2_term::arena_ok(arena),
        h < arena.nodes@.len(),
        k < usize::MAX,
{
    proof {
        assert(crate::k2_term::node_ok(arena.nodes@, h as int));
    }
    let (kr, vr) = match &arena.nodes[h].kind {
        ENodeKind::Comp { name, child_roots, .. } => {
            if name.len() != 1 || name[0] != 61u8 || child_roots.len() != 2 {
                return None;
            }
            (child_roots[0], child_roots[1])
        },
        _ => {
            return None;
        },
    };
    let want = key_bytes(k + 1);
    let ok = match &arena.nodes[kr].kind {
        ENodeKind::Atom { name } => same(name.as_slice(), want.as_slice()),
        _ => false,
    };
    if !ok {
        return None;
    }
    let line = crate::k2_term::term_line(arena, vr);
    let n = line.len();
    if n < 2 {
        return None;
    }
    Some(EMcBinding { var, term: sub(&line, 0, n - 2) })
}

// `[=(v1,T1),=(v2,T2),…]` (keys dense from v1) → the bindings: key k ↦ nl[k − 1]; a key past nl
// (or a clause out of range: nl empty) ↦ a variable no clause has (usize::MAX − k), so the claim
// stage refuses it (mc D9's referential row), never the envelope.
fn valuation_of(arena: &mut ETermArena, f: &Vec<u8>, nl: &Vec<usize>) -> (r: Option<
    Vec<EMcBinding>,
>)
    requires
        crate::k2_term::arena_ok(old(arena)),
    ensures
        crate::k2_term::arena_ok(final(arena)),
{
    let root = match crate::mc_term::decode_term(arena, f.as_slice()) {
        Some(r) => r,
        None => return None,
    };
    let mut out: Vec<EMcBinding> = Vec::new();
    let mut cur = root;
    let mut k = 0usize;
    loop
        invariant
            crate::k2_term::arena_ok(arena),
            cur < arena.nodes@.len(),
            root < arena.nodes@.len(),
            k + cur <= root,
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
                Some((child_roots[0], child_roots[1]))
            },
            _ => {
                return None;
            },
        };
        match cell {
            None => {
                return Some(out);
            },
            Some((h, t)) => {
                let var = if k < nl.len() {
                    nl[k]
                } else {
                    usize::MAX - k
                };
                match binding_of(arena, h, k, var) {
                    Some(b) => out.push(b),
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

// `<model-line>\t<doc>:<ordinal>\t<valuation>\t<level>` → the core's claim, fields in mc D9's
// order (model line, doc:ordinal, valuation, level); Err(true) = a natural past u64.
fn claim_of(
    arena: &mut ETermArena,
    l: &Vec<u8>,
    model: &Vec<Vec<u8>>,
    maps: &EClauseMaps,
    nclauses: usize,
) -> (r: Result<EMcClaim, bool>)
    requires
        crate::k2_term::arena_ok(old(arena)),
    ensures
        crate::k2_term::arena_ok(final(arena)),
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
    let valuation = match valuation_of(arena, &val, &nl) {
        Some(v) => v,
        None => return Err(false),
    };
    let level = match nat_at(l, t3 + 1, n) {
        Ok(v) => v,
        Err(big) => return Err(big),
    };
    Ok(EMcClaim { fact, clause, valuation, level })
}

// Err((line, big)): the first failing certificate line; big = a natural past u64 there.
pub fn read_cert(
    arena: &mut ETermArena,
    b: &Vec<u8>,
    model: &Vec<Vec<u8>>,
    maps: &EClauseMaps,
    nclauses: usize,
) -> (r: Result<EMcCertificate, (usize, bool)>)
    requires
        crate::k2_term::arena_ok(old(arena)),
    ensures
        crate::k2_term::arena_ok(final(arena)),
{
    let lines = match split_lines(b) {
        Ok(l) => l,
        Err(n) => return Err((n, false)),
    };
    let l1: &[u8] = b"ckc-model-certificate v1";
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
    let mut claims: Vec<EMcClaim> = Vec::new();
    let mut k = 2usize;
    while k < lines.len()
        invariant
            crate::k2_term::arena_ok(arena),
            2 <= k <= lines@.len(),
        decreases lines.len() - k,
    {
        match claim_of(arena, &lines[k], model, maps, nclauses) {
            Ok(c) => claims.push(c),
            Err(big) => {
                return Err((k + 1, big));
            },
        }
        k += 1;
    }
    Ok(EMcCertificate { identity, claims })
}

// Spike entry: the composition's clause maps from a scratch load, then both files (+ the
// program's clause count); Err((file, line, big)): file false = model (line 0 = the documents
// fail to load), true = certificate; big = a natural past u64 (mc D9: indeterminate(size)).
pub fn read_envelope(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    model: &Vec<u8>,
    cert: &Vec<u8>,
) -> (r: Result<(Vec<Vec<u8>>, EMcCertificate, usize), (bool, usize, bool)>) {
    let mut arena = crate::k2_reject::empty_arena();
    let prog = match crate::mc_load::load_program(&mut arena, docs, facts) {
        Ok(p) => p,
        Err(_) => return Err((false, 0, false)),
    };
    let maps = clause_maps(&arena, &prog);
    let lines = match read_model(&mut arena, model) {
        Ok((l, _)) => l,
        Err(n) => return Err((false, n, false)),
    };
    let c = match read_cert(&mut arena, cert, &lines, &maps, prog.clauses.len()) {
        Ok(c) => c,
        Err((n, big)) => return Err((true, n, big)),
    };
    Ok((lines, c, prog.clauses.len()))
}

} // verus!
