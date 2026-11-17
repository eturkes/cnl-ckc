use crate::k2_engine::{EBodyItem, EClause};
use crate::k2_term::{ENodeKind, ETermArena};
use crate::mc_load::EMcProgram;
use ckc_spec::model::{EMcBinding, EMcCertificate, EMcClaim};
use vstd::prelude::*;

verus! {

// Contract mc D5 (amendment spike): the model file + the certificate envelope v1 → the core's
// inputs (model texts, EMcCertificate). Behavior on real bytes first: T2a/T2b + D9's item order
// (envelope vs claim for referential errors) = later rows. Err(n) = the first failing item's
// 1-based line in its file.
// LF-terminated lines, each LF removed; Err(n): line n holds a CR, is blank or lacks its LF.
fn split_lines(b: &Vec<u8>) -> (r: Result<Vec<Vec<u8>>, usize>) {
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut cur: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < b.len()
        invariant
            i <= b@.len(),
            out@.len() + cur@.len() <= i,
        decreases b.len() - i,
    {
        let c = b[i];
        if c == 10u8 {
            if cur.len() == 0 {
                return Err(out.len() + 1);
            }
            out.push(cur);
            cur = Vec::new();
        } else if c == 13u8 {
            return Err(out.len() + 1);
        } else {
            cur.push(c);
        }
        i += 1;
    }
    if cur.len() > 0 {
        return Err(out.len() + 1);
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

// The decimal natural b[a..e] (no leading zero, `0` alone); None = malformed or past u64.
fn nat_at(b: &Vec<u8>, a: usize, e: usize) -> (r: Option<u64>)
    requires
        a <= e <= b@.len(),
{
    if a == e || (b[a] == 48u8 && e - a > 1) {
        return None;
    }
    let mut v: u64 = 0;
    let mut i = a;
    while i < e
        invariant
            a <= i <= e,
            e <= b@.len(),
        decreases e - i,
    {
        let c = b[i];
        if c < 48u8 || c > 57u8 || v > 1844674407370955160u64 {
            return None;
        }
        v = v * 10 + (c - 48u8) as u64;
        i += 1;
    }
    Some(v)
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

// The keys of c's non-local variables (in its head or a positive body item), ascending.
fn clause_nonlocal(arena: &ETermArena, c: &EClause) -> (out: Vec<usize>)
    requires
        crate::k2_term::arena_ok(arena),
        crate::k2_engine::clause_valid(arena.nodes@, c),
{
    let mut outer: Vec<usize> = Vec::new();
    let mut all: Vec<usize> = Vec::new();
    outer.push(c.head);
    all.push(c.head);
    let mut j = 0usize;
    while j < c.body.len()
        invariant
            crate::k2_term::arena_ok(arena),
            crate::k2_engine::clause_valid(arena.nodes@, c),
            j <= c.body@.len(),
            forall|q: int| 0 <= q < outer@.len() ==> #[trigger] outer@[q] < arena.nodes@.len(),
            forall|q: int| 0 <= q < all@.len() ==> #[trigger] all@[q] < arena.nodes@.len(),
        decreases c.body.len() - j,
    {
        proof {
            assert(crate::k2_engine::body_item_valid(arena.nodes@, &c.body@[j as int]));
        }
        match &c.body[j] {
            EBodyItem::Pos { root } => {
                outer.push(*root);
                all.push(*root);
            },
            EBodyItem::Naf { roots } => {
                let mut q = 0usize;
                while q < roots.len()
                    invariant
                        crate::k2_term::arena_ok(arena),
                        crate::k2_engine::clause_valid(arena.nodes@, c),
                        j < c.body@.len(),
                        q <= roots@.len(),
                        crate::k2_engine::roots_valid(arena.nodes@, roots@),
                        forall|z: int|
                            0 <= z < outer@.len() ==> #[trigger] outer@[z] < arena.nodes@.len(),
                        forall|z: int|
                            0 <= z < all@.len() ==> #[trigger] all@[z] < arena.nodes@.len(),
                    decreases roots.len() - q,
                {
                    all.push(roots[q]);
                    q += 1;
                }
            },
        }
        j += 1;
    }
    let mut n = 0usize;
    let mut i = 0usize;
    while i < all.len()
        invariant
            crate::k2_term::arena_ok(arena),
            i <= all@.len(),
            forall|q: int| 0 <= q < all@.len() ==> #[trigger] all@[q] < arena.nodes@.len(),
        decreases all.len() - i,
    {
        match crate::k2_engine::max_var_root(arena, all[i]) {
            Some(m) => {
                if m >= n && m < usize::MAX {
                    n = m + 1;
                }
            },
            None => {},
        }
        i += 1;
    }
    let mut out: Vec<usize> = Vec::new();
    let mut x = 0usize;
    while x < n
        invariant
            crate::k2_term::arena_ok(arena),
            x <= n,
            forall|q: int| 0 <= q < outer@.len() ==> #[trigger] outer@[q] < arena.nodes@.len(),
        decreases n - x,
    {
        let mut hit = false;
        let mut r = 0usize;
        while r < outer.len() && !hit
            invariant
                crate::k2_term::arena_ok(arena),
                r <= outer@.len(),
                forall|q: int| 0 <= q < outer@.len() ==> #[trigger] outer@[q] < arena.nodes@.len(),
            decreases outer.len() - r,
        {
            if crate::k2_engine::occurs_root(arena, x, outer[r]) {
                hit = true;
            }
            r += 1;
        }
        if hit {
            out.push(x);
        }
        x += 1;
    }
    out
}

// The model file → its texts (`.` removed), each decoded into arena: ground, consecutive facts in
// strictly increasing standard order (no duplicates).
pub fn read_model(arena: &mut ETermArena, b: &Vec<u8>) -> (r: Result<Vec<Vec<u8>>, usize>)
    requires
        crate::k2_term::arena_ok(old(arena)),
    ensures
        crate::k2_term::arena_ok(final(arena)),
{
    let lines = match split_lines(b) {
        Ok(l) => l,
        Err(n) => return Err(n),
    };
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut prev: Option<usize> = None;
    let mut k = 0usize;
    while k < lines.len()
        invariant
            crate::k2_term::arena_ok(arena),
            k <= lines@.len(),
            prev matches Some(p) ==> p < arena.nodes@.len() && ckc_spec::term::ground(
                arena@[p as int],
            ),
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
        if !crate::k2_walk::ground_root(arena, root) {
            return Err(k + 1);
        }
        if let Some(p) = prev {
            proof {
                assert(before[p as int] == arena.nodes@[p as int]);
                assert(arena@[p as int] == arena.nodes@[p as int].term@);
            }
            if !crate::k2_term::term_lt(arena, p, root) {
                return Err(k + 1);
            }
        }
        prev = Some(root);
        out.push(t);
        k += 1;
    }
    Ok(out)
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

// '='(v<k+1>, T) at h → (nl[k], T's canonical text).
fn binding_of(arena: &ETermArena, h: usize, k: usize, nl: &Vec<usize>) -> (r: Option<EMcBinding>)
    requires
        crate::k2_term::arena_ok(arena),
        h < arena.nodes@.len(),
        k < nl@.len(),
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
    let nn = nl.len();
    proof {
        assert(k < nn);
    }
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
    Some(EMcBinding { var: nl[k], term: sub(&line, 0, n - 2) })
}

// `[=(v1,T1),=(v2,T2),…]` (keys dense from v1, at most nl.len()) → the bindings.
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
                if k >= nl.len() {
                    return None;
                }
                match binding_of(arena, h, k, nl) {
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

// `<model-line>\t<doc>:<ordinal>\t<valuation>\t<level>` → the core's claim.
fn claim_of(
    arena: &mut ETermArena,
    l: &Vec<u8>,
    model: &Vec<Vec<u8>>,
    maps: &EClauseMaps,
    nclauses: usize,
) -> (r: Option<EMcClaim>)
    requires
        crate::k2_term::arena_ok(old(arena)),
    ensures
        crate::k2_term::arena_ok(final(arena)),
{
    let n = l.len();
    let t1 = match find(l, 9u8, 0) {
        Some(i) => i,
        None => return None,
    };
    let t2 = match find(l, 9u8, t1 + 1) {
        Some(i) => i,
        None => return None,
    };
    let t3 = match find(l, 9u8, t2 + 1) {
        Some(i) => i,
        None => return None,
    };
    match find(l, 9u8, t3 + 1) {
        Some(_) => {
            return None;
        },
        None => {},
    }
    let line = match nat_at(l, 0, t1) {
        Some(v) => v,
        None => return None,
    };
    if line == 0 || line > model.len() as u64 {
        return None;
    }
    let fact = model[(line - 1) as usize].clone();
    let colon = match find(l, 58u8, t1 + 1) {
        Some(i) => i,
        None => return None,
    };
    if colon >= t2 {
        return None;
    }
    let doc = match nat_at(l, t1 + 1, colon) {
        Some(v) => v,
        None => return None,
    };
    let ord = match nat_at(l, colon + 1, t2) {
        Some(v) => v,
        None => return None,
    };
    let level = match nat_at(l, t3 + 1, n) {
        Some(v) => v,
        None => return None,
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
        None => return None,
    };
    Some(EMcClaim { fact, clause, valuation, level })
}

pub fn read_cert(
    arena: &mut ETermArena,
    b: &Vec<u8>,
    model: &Vec<Vec<u8>>,
    maps: &EClauseMaps,
    nclauses: usize,
) -> (r: Result<EMcCertificate, usize>)
    requires
        crate::k2_term::arena_ok(old(arena)),
    ensures
        crate::k2_term::arena_ok(final(arena)),
{
    let lines = match split_lines(b) {
        Ok(l) => l,
        Err(n) => return Err(n),
    };
    let l1: &[u8] = b"ckc-model-certificate v1";
    if lines.len() < 1 || !same(lines[0].as_slice(), l1) {
        return Err(1);
    }
    if lines.len() < 2 {
        return Err(2);
    }
    let identity = match composition_of(&lines[1]) {
        Some(h) => h,
        None => return Err(2),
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
            Some(c) => claims.push(c),
            None => {
                return Err(k + 1);
            },
        }
        k += 1;
    }
    Ok(EMcCertificate { identity, claims })
}

// Spike entry: the composition's clause maps from a scratch load, then both files (+ the
// program's clause count); Err((file, line)): file false = model (line 0 = the documents fail to
// load), true = certificate.
pub fn read_envelope(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    model: &Vec<u8>,
    cert: &Vec<u8>,
) -> (r: Result<(Vec<Vec<u8>>, EMcCertificate, usize), (bool, usize)>) {
    let mut arena = crate::k2_reject::empty_arena();
    let prog = match crate::mc_load::load_program(&mut arena, docs, facts) {
        Ok(p) => p,
        Err(_) => return Err((false, 0)),
    };
    let maps = clause_maps(&arena, &prog);
    let lines = match read_model(&mut arena, model) {
        Ok(l) => l,
        Err(n) => return Err((false, n)),
    };
    let c = match read_cert(&mut arena, cert, &lines, &maps, prog.clauses.len()) {
        Ok(c) => c,
        Err(n) => return Err((true, n)),
    };
    Ok((lines, c, prog.clauses.len()))
}

} // verus!
