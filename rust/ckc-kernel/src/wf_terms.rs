use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_subst::apply_all_index;
use crate::wf_chains::Chains;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::{apply, apply_all};
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::{dec_bytes, udec_bytes, var_bytes};
use ckc_spec::wfm::EResource;
use vstd::prelude::*;

verus! {

// A term arena with one node per distinct term (contract wfc D5): a root names its term, so
// comparing two terms = comparing two integers. A call's terms are the arena's suffix; `cut` takes
// them back.
pub struct ETerms {
    pub arena: ETermArena,
    pub ix: Chains,
    pub dim: Vec<EDim>,  // per node: the bytes of its canonical text + its height, bounded so that no
    // walk or line of a shared term outgrows the machine
    pub most: usize,  // the bound of a node's bytes
}

#[derive(Clone, Copy)]
pub struct EDim {
    pub size: usize,
    pub height: usize,
}

// A term of a program, a patient or a question.
pub const MAX_SIZE: usize = 1_048_576;

// A term of the static gate: its literal holds two readings of each reference (`[],[]` for a name of
// one byte), so it outgrows the program's own; no literal within MAX_SIZE reaches this bound.
pub const PAIR_SIZE: usize = 8_388_608;

pub const MAX_HEIGHT: usize = 1_000;

// a + b, stopped one past the bound.
fn capped(a: usize, b: usize) -> (r: usize)
    ensures
        r <= PAIR_SIZE + 1,
{
    if a > PAIR_SIZE || b > PAIR_SIZE || a + b > PAIR_SIZE {
        PAIR_SIZE + 1
    } else {
        a + b
    }
}

// The bytes of an atom's canonical text (v1text: quotes + escapes), stopped one past the bound.
fn atom_size(name: &Vec<u8>) -> (r: usize)
    ensures
        r <= PAIR_SIZE + 1,
{
    if crate::k2_term::atom_bare_exec(name) {
        return capped(name.len(), 0);
    }
    let mut size = 2usize;
    let mut i = 0usize;
    while i < name.len() && size <= PAIR_SIZE
        invariant
            size <= PAIR_SIZE + 1,
        decreases name.len() - i,
    {
        let b = name[i];
        size =
        capped(
            size,
            if b == 0x5c || b == 0x27 || (0x07 <= b && b <= 0x0d) {
                2
            } else if b < 0x20 || b == 0x7f {
                6
            } else {
                1
            },
        );
        i += 1;
    }
    size
}

pub const MAX_DIGITS: usize = 512;

// Opaque: arithmetic modulo 2^64 that no proof reads.
#[verifier::opaque]
pub open spec fn mix(h: u64, x: u64) -> u64 {
    h.wrapping_mul(1099511628211).wrapping_add(x)
}

pub open spec fn mix_bytes(h: u64, s: Seq<u8>) -> u64
    decreases s.len(),
{
    if s.len() == 0 {
        h
    } else {
        mix(mix_bytes(h, s.drop_last()), s.last() as u64)
    }
}

pub open spec fn mix_ids(h: u64, s: Seq<usize>) -> u64
    decreases s.len(),
{
    if s.len() == 0 {
        h
    } else {
        mix(mix_ids(h, s.drop_last()), s.last() as u64)
    }
}

// What a lookup asks for: a term by its kind, name + canonical children.
pub enum EProbe<'a> {
    Var(usize),
    Int(&'a Vec<u8>, bool, Ghost<int>),  // magnitude, negative
    Nil,
    Atom(&'a Vec<u8>),
    Comp(&'a Vec<u8>, &'a Vec<usize>),
}

pub open spec fn magnitude_of(n: int) -> nat {
    if n < 0 {
        (-n) as nat
    } else {
        n as nat
    }
}

pub open spec fn probe_ok(nodes: Seq<ENode>, p: EProbe) -> bool {
    match p {
        EProbe::Int(m, neg, n) => m@ == udec_bytes(magnitude_of(n@)) && neg == (n@ < 0),
        EProbe::Comp(_, kids) => kids@.len() > 0 && forall|j: int|
            0 <= j < kids@.len() ==> #[trigger] kids@[j] < nodes.len(),
        _ => true,
    }
}

pub open spec fn probe_term(nodes: Seq<ENode>, p: EProbe) -> Term {
    match p {
        EProbe::Var(k) => Term::Var(k as nat),
        EProbe::Int(_, _, n) => Term::Int(n@),
        EProbe::Nil => Term::Nil,
        EProbe::Atom(name) => Term::Atom(name@),
        EProbe::Comp(name, kids) => Term::Comp(name@, child_terms(nodes, kids@)),
    }
}

pub open spec fn probe_key(p: EProbe) -> u64 {
    match p {
        EProbe::Var(k) => mix(1, k as u64),
        EProbe::Int(m, neg, _) => mix_bytes(
            if neg {
                2
            } else {
                3
            },
            m@,
        ),
        EProbe::Nil => 4,
        EProbe::Atom(name) => mix_bytes(5, name@),
        EProbe::Comp(name, kids) => mix_ids(mix_bytes(6, name@), kids@),
    }
}

pub open spec fn kind_key(k: ENodeKind) -> u64 {
    match k {
        ENodeKind::Var { key, .. } => mix(1, key as u64),
        ENodeKind::Int { magnitude, negative, .. } => mix_bytes(
            if negative {
                2
            } else {
                3
            },
            magnitude@,
        ),
        ENodeKind::Nil => 4,
        ENodeKind::Atom { name } => mix_bytes(5, name@),
        ENodeKind::Comp { name, child_roots, .. } => mix_ids(mix_bytes(6, name@), child_roots@),
    }
}

pub open spec fn distinct(nodes: Seq<ENode>) -> bool {
    forall|i: int, j: int|
        0 <= i < nodes.len() && 0 <= j < nodes.len() && #[trigger] nodes[i].term@
            == #[trigger] nodes[j].term@ ==> i == j
}

#[verifier::opaque]
pub open spec fn terms_ok(s: &ETerms) -> bool {
    &&& arena_ok(&s.arena)
    &&& s.ix.ok()
    &&& s.ix.key@.len() == s.arena.nodes@.len()
    &&& s.dim@.len() == s.arena.nodes@.len()
    &&& forall|i: int|
        0 <= i < s.arena.nodes@.len() ==> #[trigger] s.ix.key@[i] == kind_key(
            s.arena.nodes@[i].kind,
        )
    &&& distinct(s.arena.nodes@)
}

// A store's arena is well formed + small enough for 32-bit ids.
pub proof fn terms_arena(s: &ETerms)
    requires
        terms_ok(s),
    ensures
        arena_ok(&s.arena),
        s.arena.nodes@.len() <= u32::MAX,
        s.dim@.len() == s.arena.nodes@.len(),
{
    reveal(terms_ok);
    crate::wf_chains::chains_len(&s.ix);
}

// One node per term.
pub proof fn same_node(s: &ETerms, i: int, j: int)
    requires
        terms_ok(s),
        0 <= i < s.arena.nodes@.len(),
        0 <= j < s.arena.nodes@.len(),
        s.arena.nodes@[i].term@ == s.arena.nodes@[j].term@,
    ensures
        i == j,
{
    reveal(terms_ok);
}

pub fn step(h: u64, x: u64) -> (r: u64)
    ensures
        r == mix(h, x),
{
    proof {
        reveal(mix);
    }
    h.wrapping_mul(1099511628211).wrapping_add(x)
}

pub fn hash_bytes(h: u64, s: &Vec<u8>) -> (r: u64)
    ensures
        r == mix_bytes(h, s@),
{
    let mut r = h;
    let mut i = 0usize;
    while i < s.len()
        invariant
            i <= s@.len(),
            r == mix_bytes(h, s@.take(i as int)),
        decreases s.len() - i,
    {
        r = step(r, s[i] as u64);
        proof {
            assert(s@.take(i as int + 1).drop_last() =~= s@.take(i as int));
        }
        i += 1;
    }
    proof {
        assert(s@.take(i as int) =~= s@);
    }
    r
}

pub fn hash_ids(h: u64, s: &Vec<usize>) -> (r: u64)
    ensures
        r == mix_ids(h, s@),
{
    let mut r = h;
    let mut i = 0usize;
    while i < s.len()
        invariant
            i <= s@.len(),
            r == mix_ids(h, s@.take(i as int)),
        decreases s.len() - i,
    {
        r = step(r, s[i] as u64);
        proof {
            assert(s@.take(i as int + 1).drop_last() =~= s@.take(i as int));
        }
        i += 1;
    }
    proof {
        assert(s@.take(i as int) =~= s@);
    }
    r
}

fn key_of(p: &EProbe) -> (k: u64)
    ensures
        k == probe_key(*p),
{
    match p {
        EProbe::Var(k) => step(1, *k as u64),
        EProbe::Int(m, neg, _) => hash_bytes(
            if *neg {
                2
            } else {
                3
            },
            m,
        ),
        EProbe::Nil => 4,
        EProbe::Atom(name) => hash_bytes(5, name),
        EProbe::Comp(name, kids) => hash_ids(hash_bytes(6, name), kids),
    }
}

pub fn ids_equal(a: &Vec<usize>, b: &Vec<usize>) -> (r: bool)
    ensures
        r == (a@ == b@),
{
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0usize;
    while i < a.len()
        invariant
            i <= a@.len(),
            a@.len() == b@.len(),
            forall|k: int| 0 <= k < i ==> a@[k] == b@[k],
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

pub open spec fn kind_is(k: ENodeKind, p: EProbe) -> bool {
    match (k, p) {
        (ENodeKind::Var { key, .. }, EProbe::Var(x)) => key == x,
        (ENodeKind::Int { magnitude, negative, .. }, EProbe::Int(m, neg, _)) => magnitude@ == m@
            && negative == neg,
        (ENodeKind::Nil, EProbe::Nil) => true,
        (ENodeKind::Atom { name }, EProbe::Atom(x)) => name@ == x@,
        (ENodeKind::Comp { name, child_roots, .. }, EProbe::Comp(x, kids)) => name@ == x@
            && child_roots@ == kids@,
        _ => false,
    }
}

fn same_kind(k: &ENodeKind, p: &EProbe) -> (r: bool)
    ensures
        r == kind_is(*k, *p),
{
    match (k, p) {
        (ENodeKind::Var { key, .. }, EProbe::Var(x)) => *key == *x,
        (ENodeKind::Int { magnitude, negative, .. }, EProbe::Int(m, neg, _)) => *negative == *neg
            && crate::k2_engine::vec_equal(magnitude, m),
        (ENodeKind::Nil, EProbe::Nil) => true,
        (ENodeKind::Atom { name }, EProbe::Atom(x)) => crate::k2_engine::vec_equal(name, x),
        (ENodeKind::Comp { name, child_roots, .. }, EProbe::Comp(x, kids)) => ids_equal(
            child_roots,
            kids,
        ) && crate::k2_engine::vec_equal(name, x),
        _ => false,
    }
}

// In a store of distinct terms a node holds the probed term iff its kind is the probe's, and then
// it carries the probe's key.
proof fn probe_decides(nodes: Seq<ENode>, i: int, p: EProbe)
    requires
        0 <= i < nodes.len(),
        node_ok(nodes, i),
        distinct(nodes),
        probe_ok(nodes, p),
    ensures
        kind_is(nodes[i].kind, p) <==> nodes[i].term@ == probe_term(nodes, p),
        kind_is(nodes[i].kind, p) ==> kind_key(nodes[i].kind) == probe_key(p),
{
    reveal(node_ok);
    match (nodes[i].kind, p) {
        (ENodeKind::Int { magnitude, negative, value, .. }, EProbe::Int(m, neg, n)) => {
            let v = nodes[i].term@->Int_0;
            assert(magnitude@ == udec_bytes(magnitude_of(v)));
            if kind_is(nodes[i].kind, p) {
                crate::v1_term_impl::udec_bytes_injective(magnitude_of(v), magnitude_of(n@));
            }
        },
        (ENodeKind::Comp { name, child_roots, .. }, EProbe::Comp(x, kids)) => {
            if nodes[i].term@ == probe_term(nodes, p) {
                let (a, b) = (child_roots@, kids@);
                assert(child_terms(nodes, a) == child_terms(nodes, b));
                assert(child_terms(nodes, a).len() == a.len());
                assert(child_terms(nodes, b).len() == b.len());
                assert forall|k: int| 0 <= k < a.len() implies a[k] == b[k] by {
                    assert(child_terms(nodes, a)[k] == nodes[a[k] as int].term@);
                    assert(child_terms(nodes, b)[k] == nodes[b[k] as int].term@);
                    assert(a[k] < nodes.len() && b[k] < nodes.len());
                }
                assert(a =~= b);
            }
        },
        _ => {},
    }
}

// Entry i of the probed key either is the probed term's node or holds another term.
proof fn probe_entry(s: &ETerms, i: int, p: EProbe)
    requires
        terms_ok(s),
        0 <= i < s.arena.nodes@.len(),
        probe_ok(s.arena.nodes@, p),
    ensures
        kind_is(s.arena.nodes@[i].kind, p) <==> s.arena.nodes@[i].term@ == probe_term(
            s.arena.nodes@,
            p,
        ),
        s.ix.key@[i] != probe_key(p) ==> s.arena.nodes@[i].term@ != probe_term(s.arena.nodes@, p),
{
    reveal(terms_ok);
    assert(node_ok(s.arena.nodes@, i));
    probe_decides(s.arena.nodes@, i, p);
    assert(s.ix.key@[i] == kind_key(s.arena.nodes@[i].kind));
}

// Appending a node with a new term + its key keeps the store.
proof fn terms_ok_push(s0: &ETerms, s1: &ETerms, t: Term)
    requires
        terms_ok(s0),
        arena_ok(&s1.arena),
        s1.ix.ok(),
        s1.dim@.len() == s1.arena.nodes@.len(),
        s1.arena.nodes@ == s0.arena.nodes@.push(s1.arena.nodes@[s0.arena.nodes@.len() as int]),
        s1.arena.nodes@[s0.arena.nodes@.len() as int].term@ == t,
        s1.ix.key@ == s0.ix.key@.push(kind_key(s1.arena.nodes@[s0.arena.nodes@.len() as int].kind)),
        forall|i: int| 0 <= i < s0.arena.nodes@.len() ==> #[trigger] s0.arena.nodes@[i].term@ != t,
    ensures
        terms_ok(s1),
{
    reveal(terms_ok);
    let (a, b) = (s0.arena.nodes@, s1.arena.nodes@);
    assert forall|i: int, j: int|
        0 <= i < b.len() && 0 <= j < b.len() && #[trigger] b[i].term@
            == #[trigger] b[j].term@ implies i == j by {
        if i < a.len() {
            assert(b[i] == a[i]);
        }
        if j < a.len() {
            assert(b[j] == a[j]);
        }
    }
    assert forall|i: int| 0 <= i < b.len() implies #[trigger] s1.ix.key@[i] == kind_key(
        b[i].kind,
    ) by {
        if i < a.len() {
            assert(b[i] == a[i]);
            assert(s0.ix.key@[i] == kind_key(a[i].kind));
        }
    }
}

// A compound pushed over this store's nodes keeps the children asked for, since each child is its
// term's only node; so it carries the probe's key.
proof fn pushed_comp_key(s0: &ETerms, b: Seq<ENode>, name: Seq<u8>, kids: Seq<usize>)
    requires
        terms_ok(s0),
        b.len() == s0.arena.nodes@.len() + 1,
        b == s0.arena.nodes@.push(b[s0.arena.nodes@.len() as int]),
        node_ok(b, s0.arena.nodes@.len() as int),
        forall|j: int| 0 <= j < kids.len() ==> #[trigger] kids[j] < s0.arena.nodes@.len(),
        b[s0.arena.nodes@.len() as int].term@ == Term::Comp(
            name,
            child_terms(s0.arena.nodes@, kids),
        ),
    ensures
        kind_key(b[s0.arena.nodes@.len() as int].kind) == mix_ids(mix_bytes(6, name), kids),
{
    let a = s0.arena.nodes@;
    let n = a.len() as int;
    reveal(node_ok);
    if let ENodeKind::Comp { name: nm, child_roots, .. } = b[n].kind {
        let r = child_roots@;
        assert(child_terms(b, r) == child_terms(a, kids));
        assert(child_terms(b, r).len() == r.len() && child_terms(a, kids).len() == kids.len());
        assert forall|j: int| 0 <= j < r.len() implies r[j] == kids[j] by {
            assert(r[j] < n);
            assert(child_terms(b, r)[j] == b[r[j] as int].term@);
            assert(child_terms(a, kids)[j] == a[kids[j] as int].term@);
            assert(b[r[j] as int] == a[r[j] as int]);
            assert(kids[j] < a.len());
            same_node(s0, r[j] as int, kids[j] as int);
        }
        assert(r =~= kids);
        assert(nm@ == name);
    }
}

// The store after a step: the same nodes + a suffix.
pub open spec fn grown(s0: &ETerms, s1: &ETerms) -> bool {
    terms_ok(s1) && s0.arena.nodes@.is_prefix_of(s1.arena.nodes@)
}

pub proof fn grown_refl(s: &ETerms)
    requires
        terms_ok(s),
    ensures
        grown(s, s),
{
    assert(s.arena.nodes@.take(s.arena.nodes@.len() as int) =~= s.arena.nodes@);
}

pub proof fn grown_trans(a: &ETerms, b: &ETerms, c: &ETerms)
    requires
        a.arena.nodes@.is_prefix_of(b.arena.nodes@),
        grown(b, c),
    ensures
        grown(a, c),
{
    crate::k2_load::prefix_chain(a.arena.nodes@, b.arena.nodes@, c.arena.nodes@);
}

// What the store holds at its new node.
pub open spec fn holds_at(s: &ETerms, i: usize, t: Term) -> bool {
    i < s.arena.nodes@.len() && s.arena.nodes@[i as int].term@ == t
}

impl ETerms {
    pub fn new(most: usize) -> (s: ETerms)
        ensures
            terms_ok(&s),
            s.arena.nodes@.len() == 0,
    {
        let s = ETerms {
            arena: ETermArena { nodes: Vec::new() },
            ix: Chains::new(),
            dim: Vec::new(),
            most: if most < PAIR_SIZE {
                most
            } else {
                PAIR_SIZE
            },
        };
        proof {
            reveal(terms_ok);
        }
        s
    }

    // The node of the probed term, if the store has one.
    pub fn find(&self, p: &EProbe) -> (r: Option<usize>)
        requires
            terms_ok(self),
            probe_ok(self.arena.nodes@, *p),
        ensures
            match r {
                Some(i) => holds_at(self, i, probe_term(self.arena.nodes@, *p)),
                None => forall|i: int|
                    0 <= i < self.arena.nodes@.len() ==> #[trigger] self.arena.nodes@[i].term@
                        != probe_term(self.arena.nodes@, *p),
            },
    {
        let k = key_of(p);
        let ghost t = probe_term(self.arena.nodes@, *p);
        proof {
            reveal(terms_ok);
        }
        let mut x = self.ix.first(k);
        proof {
            assert forall|j: int|
                x <= j < self.arena.nodes@.len() implies #[trigger] self.arena.nodes@[j].term@
                != t by {
                assert(self.ix.key@[j] != k);
                probe_entry(self, j, *p);
            }
        }
        while x > 0
            invariant
                terms_ok(self),
                self.ix.ok(),
                self.ix.key@.len() == self.arena.nodes@.len(),
                probe_ok(self.arena.nodes@, *p),
                t == probe_term(self.arena.nodes@, *p),
                k == probe_key(*p),
                (x as int) <= self.arena.nodes@.len(),
                x > 0 ==> self.ix.key@[x - 1] == k,
                forall|j: int|
                    x <= j < self.arena.nodes@.len() ==> #[trigger] self.arena.nodes@[j].term@ != t,
            decreases x,
        {
            let i = (x - 1) as usize;
            proof {
                probe_entry(self, i as int, *p);
            }
            if same_kind(&self.arena.nodes[i].kind, p) {
                return Some(i);
            }
            let y = self.ix.after(k, i);
            proof {
                assert forall|j: int|
                    y <= j < self.arena.nodes@.len() implies #[trigger] self.arena.nodes@[j].term@
                    != t by {
                    if j < i {
                        assert(self.ix.key@[j] != k);
                        probe_entry(self, j, *p);
                    }
                }
            }
            x = y;
        }
        None
    }

    // The entry of a node just pushed: its key + its dimensions; None = the store is full, the node
    // taken back.
    fn seal(
        &mut self,
        root: usize,
        k: u64,
        d: EDim,
        Ghost(s0): Ghost<ETerms>,
        Ghost(t): Ghost<Term>,
    ) -> (r: Option<usize>)
        requires
            terms_ok(&s0),
            arena_ok(&old(self).arena),
            root == s0.arena.nodes@.len(),
            old(self).arena.nodes@ == s0.arena.nodes@.push(old(self).arena.nodes@[root as int]),
            old(self).arena.nodes@[root as int].term@ == t,
            k == kind_key(old(self).arena.nodes@[root as int].kind),
            old(self).ix == s0.ix,
            old(self).dim@ == s0.dim@,
            forall|i: int|
                0 <= i < s0.arena.nodes@.len() ==> #[trigger] s0.arena.nodes@[i].term@ != t,
        ensures
            grown(&s0, final(self)),
            r matches Some(i) ==> holds_at(final(self), i, t),
            r is None ==> final(self).arena.nodes@ == s0.arena.nodes@,
    {
        proof {
            reveal(terms_ok);
        }
        let done = self.ix.push(k);
        if !done {
            self.arena.nodes.pop();
            proof {
                assert(self.arena.nodes@ =~= s0.arena.nodes@);
                grown_refl(&s0);
                assert(terms_ok(self));
            }
            return None;
        }
        self.dim.push(d);
        proof {
            terms_ok_push(&s0, self, t);
            assert(s0.arena.nodes@ =~= self.arena.nodes@.take(s0.arena.nodes@.len() as int));
        }
        Some(root)
    }

    // The bytes of a compound's own text: its functor, parentheses + commas, or the brackets, the
    // comma or the bar of a list cell (`[a,b|T]`; an empty tail's own two bytes are the brackets).
    fn frame(&self, name: &Vec<u8>, kids: &Vec<usize>) -> (r: usize)
        requires
            terms_ok(self),
            kids@.len() > 0,
            forall|j: int| 0 <= j < kids@.len() ==> #[trigger] kids@[j] < self.arena.nodes@.len(),
        ensures
            r <= PAIR_SIZE + 1,
    {
        if kids.len() == 2 && name.len() == 3 && name[0] == 0x5b && name[1] == 0x7c && name[2]
            == 0x5d {
            return match &self.arena.nodes[kids[1]].kind {
                ENodeKind::Nil => 0,
                ENodeKind::Comp { name, child_roots, .. } if child_roots.len() == 2 && name.len()
                    == 3 && name[0] == 0x5b && name[1] == 0x7c && name[2] == 0x5d => 1,
                _ => 3,
            };
        }
        capped(atom_size(name), capped(kids.len(), 1))
    }

    // Size + height of a compound over these children; None = past the bounds.
    fn measure(&self, name: &Vec<u8>, kids: &Vec<usize>) -> (r: Option<EDim>)
        requires
            terms_ok(self),
            kids@.len() > 0,
            forall|j: int| 0 <= j < kids@.len() ==> #[trigger] kids@[j] < self.arena.nodes@.len(),
    {
        proof {
            terms_arena(self);
        }
        let (mut size, mut height) = (self.frame(name, kids), 0usize);
        if size > self.most {
            return None;
        }
        let mut j = 0usize;
        while j < kids.len()
            invariant
                self.dim@.len() == self.arena.nodes@.len(),
                forall|j: int|
                    0 <= j < kids@.len() ==> #[trigger] kids@[j] < self.arena.nodes@.len(),
                j <= kids@.len(),
                size <= self.most,
                height < MAX_HEIGHT,
            decreases kids@.len() - j,
        {
            let d = self.dim[kids[j]];
            if d.size > self.most - size || d.height >= MAX_HEIGHT {
                return None;
            }
            size += d.size;
            if d.height > height {
                height = d.height;
            }
            j += 1;
        }
        Some(EDim { size, height: height + 1 })
    }

    // The node of a compound over nodes of this store: found, else appended.
    pub fn comp(&mut self, name: &Vec<u8>, kids: Vec<usize>) -> (r: Result<usize, EResource>)
        requires
            terms_ok(old(self)),
            kids@.len() > 0,
            forall|j: int|
                0 <= j < kids@.len() ==> #[trigger] kids@[j] < old(self).arena.nodes@.len(),
        ensures
            grown(old(self), final(self)),
            r matches Ok(i) ==> holds_at(
                final(self),
                i,
                Term::Comp(name@, child_terms(old(self).arena.nodes@, kids@)),
            ),
    {
        let p = EProbe::Comp(name, &kids);
        proof {
            grown_refl(self);
        }
        if let Some(i) = self.find(&p) {
            return Ok(i);
        }
        let k = key_of(&p);
        let ghost s0 = *self;
        let ghost t = probe_term(self.arena.nodes@, p);
        let d = match self.measure(name, &kids) {
            Some(d) => d,
            None => return Err(EResource::TermSize),
        };
        let nm = vstd::slice::slice_to_vec(name.as_slice());
        proof {
            terms_arena(self);
        }
        let ghost (kn, kd) = (name@, kids@);
        let root = push_comp(&mut self.arena, nm, kids);
        proof {
            pushed_comp_key(&s0, self.arena.nodes@, kn, kd);
        }
        match self.seal(root, k, d, Ghost(s0), Ghost(t)) {
            Some(i) => Ok(i),
            None => Err(EResource::Work),
        }
    }

    // The compound with the functor of node `like` over other children of the same number.
    pub fn comp_like(&mut self, like: usize, kids: Vec<usize>) -> (r: Result<usize, EResource>)
        requires
            terms_ok(old(self)),
            like < old(self).arena.nodes@.len(),
            old(self).arena.nodes@[like as int].term@ is Comp,
            kids@.len() > 0,
            forall|j: int|
                0 <= j < kids@.len() ==> #[trigger] kids@[j] < old(self).arena.nodes@.len(),
        ensures
            grown(old(self), final(self)),
            r matches Ok(i) ==> holds_at(
                final(self),
                i,
                Term::Comp(
                    old(self).arena.nodes@[like as int].term@->Comp_0,
                    child_terms(old(self).arena.nodes@, kids@),
                ),
            ),
    {
        proof {
            terms_arena(self);
            assert(node_ok(self.arena.nodes@, like as int));
            reveal(node_ok);
            grown_refl(self);
        }
        let nm = match &self.arena.nodes[like].kind {
            ENodeKind::Comp { name, .. } => {
                if let Some(i) = self.find(&EProbe::Comp(name, &kids)) {
                    return Ok(i);
                }
                vstd::slice::slice_to_vec(name.as_slice())
            },
            _ => {
                proof {
                    assert(false);
                }
                return Err(EResource::Work);
            },
        };
        self.comp(&nm, kids)
    }

    pub fn var(&mut self, x: usize) -> (r: Result<usize, EResource>)
        requires
            terms_ok(old(self)),
        ensures
            grown(old(self), final(self)),
            r matches Ok(i) ==> holds_at(final(self), i, Term::Var(x as nat)),
    {
        let p = EProbe::Var(x);
        proof {
            grown_refl(self);
        }
        if let Some(i) = self.find(&p) {
            return Ok(i);
        }
        let k = key_of(&p);
        let ghost s0 = *self;
        proof {
            terms_arena(self);
        }
        let spelling = crate::k2_engine::var_spelling(x);
        let size = capped(spelling.len(), 0);
        let root = push_var(&mut self.arena, x, spelling);
        proof {
            assert(node_ok(self.arena.nodes@, root as int));
            reveal(node_ok);
        }
        match self.seal(root, k, EDim { size, height: 0 }, Ghost(s0), Ghost(Term::Var(x as nat))) {
            Some(i) => Ok(i),
            None => Err(EResource::Work),
        }
    }

    pub fn nil(&mut self) -> (r: Result<usize, EResource>)
        requires
            terms_ok(old(self)),
        ensures
            grown(old(self), final(self)),
            r matches Ok(i) ==> holds_at(final(self), i, Term::Nil),
    {
        let p = EProbe::Nil;
        proof {
            grown_refl(self);
        }
        if let Some(i) = self.find(&p) {
            return Ok(i);
        }
        let k = key_of(&p);
        let ghost s0 = *self;
        proof {
            terms_arena(self);
        }
        let root = push_nil(&mut self.arena);
        proof {
            assert(node_ok(self.arena.nodes@, root as int));
            reveal(node_ok);
        }
        match self.seal(root, k, EDim { size: 2, height: 0 }, Ghost(s0), Ghost(Term::Nil)) {
            Some(i) => Ok(i),
            None => Err(EResource::Work),
        }
    }

    pub fn atom(&mut self, name: &Vec<u8>) -> (r: Result<usize, EResource>)
        requires
            terms_ok(old(self)),
        ensures
            grown(old(self), final(self)),
            r matches Ok(i) ==> holds_at(final(self), i, Term::Atom(name@)),
    {
        let p = EProbe::Atom(name);
        proof {
            grown_refl(self);
        }
        if let Some(i) = self.find(&p) {
            return Ok(i);
        }
        let size = atom_size(name);
        if size > self.most {
            return Err(EResource::TermSize);
        }
        let k = key_of(&p);
        let ghost s0 = *self;
        proof {
            terms_arena(self);
        }
        let nm = vstd::slice::slice_to_vec(name.as_slice());
        let root = push_atom(&mut self.arena, nm);
        proof {
            assert(node_ok(self.arena.nodes@, root as int));
            reveal(node_ok);
        }
        match self.seal(root, k, EDim { size, height: 0 }, Ghost(s0), Ghost(Term::Atom(name@))) {
            Some(i) => Ok(i),
            None => Err(EResource::Work),
        }
    }

    pub fn int(
        &mut self,
        spelling: &Vec<u8>,
        magnitude: &Vec<u8>,
        negative: bool,
        Ghost(n): Ghost<int>,
    ) -> (r: Result<usize, EResource>)
        requires
            terms_ok(old(self)),
            negative == (n < 0),
            spelling@ == dec_bytes(n),
            magnitude@ == udec_bytes(magnitude_of(n)),
        ensures
            grown(old(self), final(self)),
            r matches Ok(i) ==> holds_at(final(self), i, Term::Int(n)),
    {
        let p = EProbe::Int(magnitude, negative, Ghost(n));
        proof {
            grown_refl(self);
        }
        if magnitude.len() > MAX_DIGITS {
            return Err(EResource::NumberSize);
        }
        if let Some(i) = self.find(&p) {
            return Ok(i);
        }
        let k = key_of(&p);
        let ghost s0 = *self;
        proof {
            terms_arena(self);
        }
        let size = capped(spelling.len(), 0);
        let sp = vstd::slice::slice_to_vec(spelling.as_slice());
        let mg = vstd::slice::slice_to_vec(magnitude.as_slice());
        let root = push_int(&mut self.arena, sp, mg, negative, Ghost(n));
        proof {
            assert(node_ok(self.arena.nodes@, root as int));
            reveal(node_ok);
            assert(kind_key(self.arena.nodes@[root as int].kind) == k) by {
                let v = self.arena.nodes@[root as int].kind;
                assert(v->magnitude@ == udec_bytes(magnitude_of(n)));
            }
        }
        match self.seal(root, k, EDim { size, height: 0 }, Ghost(s0), Ghost(Term::Int(n))) {
            Some(i) => Ok(i),
            None => Err(EResource::Work),
        }
    }

    // Take back the nodes from m on.
    pub fn cut(&mut self, m: usize)
        requires
            terms_ok(old(self)),
            m <= old(self).arena.nodes@.len(),
        ensures
            terms_ok(final(self)),
            final(self).arena.nodes@ == old(self).arena.nodes@.take(m as int),
    {
        let ghost s0 = *self;
        proof {
            reveal(terms_ok);
        }
        self.ix.cut(m);
        self.arena.nodes.truncate(m);
        self.dim.truncate(m);
        proof {
            let (a, b) = (s0.arena.nodes@, self.arena.nodes@);
            assert(b =~= a.take(m as int));
            assert forall|i: int| 0 <= i < b.len() implies node_ok(b, i) by {
                assert(node_ok(a, i));
                node_ok_take(a, m as int, i);
            }
            assert forall|i: int| 0 <= i < b.len() implies #[trigger] self.ix.key@[i] == kind_key(
                b[i].kind,
            ) by {
                assert(s0.ix.key@[i] == kind_key(a[i].kind));
            }
            assert forall|i: int, j: int|
                0 <= i < b.len() && 0 <= j < b.len() && #[trigger] b[i].term@
                    == #[trigger] b[j].term@ implies i == j by {
                assert(a[i].term@ == a[j].term@);
            }
        }
    }
}

// A node reads earlier nodes alone, so it stands in every prefix that holds it.
proof fn node_ok_take(a: Seq<ENode>, m: int, i: int)
    requires
        0 <= i < m <= a.len(),
        node_ok(a, i),
    ensures
        node_ok(a.take(m), i),
{
    reveal(node_ok);
    let b = a.take(m);
    assert(b[i] == a[i]);
    if let ENodeKind::Comp { child_roots, .. } = b[i].kind {
        let r = child_roots@;
        assert forall|j: int| 0 <= j < r.len() implies #[trigger] r[j] < b.len() by {
            assert(r[j] < i);
        }
        assert(child_terms(b, r) =~= child_terms(a, r)) by {
            assert forall|j: int| 0 <= j < r.len() implies child_terms(b, r)[j] == child_terms(
                a,
                r,
            )[j] by {
                assert(r[j] < i);
                assert(b[r[j] as int] == a[r[j] as int]);
            }
        }
    }
}

// Every bound variable's node holds its value; the value may hold variables of the new numbering.
pub open spec fn map_ok(nodes: Seq<ENode>, sub: Seq<Option<usize>>, th: Map<nat, Term>) -> bool {
    &&& forall|k: nat| #[trigger] th.contains_key(k) <==> (k < sub.len() && sub[k as int] is Some)
    &&& forall|k: nat| #[trigger]
        th.contains_key(k) ==> {
            &&& sub[k as int]->Some_0 < nodes.len()
            &&& nodes[sub[k as int]->Some_0 as int].term@ == th[k]
        }
}

pub proof fn map_grow(a: Seq<ENode>, b: Seq<ENode>, sub: Seq<Option<usize>>, th: Map<nat, Term>)
    requires
        a.is_prefix_of(b),
        map_ok(a, sub, th),
    ensures
        map_ok(b, sub, th),
{
    assert forall|k: nat| #[trigger] th.contains_key(k) implies {
        &&& sub[k as int]->Some_0 < b.len()
        &&& b[sub[k as int]->Some_0 as int].term@ == th[k]
    } by {
        assert(b[sub[k as int]->Some_0 as int] == a[sub[k as int]->Some_0 as int]);
    }
}

pub open spec fn vars_in(t: Term, th: Map<nat, Term>) -> bool {
    forall|x: nat| #[trigger] occurs(x, t) ==> th.contains_key(x)
}

// Children built so far = the images of the source's first q arguments.
spec fn built_ok(
    nodes: Seq<ENode>,
    built: Seq<usize>,
    args: Seq<Term>,
    th: Map<nat, Term>,
    q: int,
) -> bool {
    &&& built.len() == q
    &&& forall|j: int|
        0 <= j < q ==> (#[trigger] built[j]) < nodes.len() && nodes[built[j] as int].term@ == apply(
            args[j],
            th,
        )
}

proof fn built_grow(
    a: Seq<ENode>,
    b: Seq<ENode>,
    built: Seq<usize>,
    args: Seq<Term>,
    th: Map<nat, Term>,
    q: int,
)
    requires
        a.is_prefix_of(b),
        built_ok(a, built, args, th, q),
    ensures
        built_ok(b, built, args, th, q),
{
    assert forall|j: int| 0 <= j < q implies (#[trigger] built[j]) < b.len()
        && b[built[j] as int].term@ == apply(args[j], th) by {
        assert(b[built[j] as int] == a[built[j] as int]);
    }
}

proof fn built_done(
    nodes: Seq<ENode>,
    built: Seq<usize>,
    f: Seq<u8>,
    args: Seq<Term>,
    th: Map<nat, Term>,
)
    requires
        built_ok(nodes, built, args, th, args.len() as int),
    ensures
        Term::Comp(f, child_terms(nodes, built)) == apply(Term::Comp(f, args), th),
{
    apply_all_index(args, th);
    assert(child_terms(nodes, built) =~= apply_all(args, th));
}

impl ETerms {
    // The instance of a node's term: every variable of it bound.
    pub fn inst(
        &mut self,
        root: usize,
        sub: &Vec<Option<usize>>,
        Ghost(th): Ghost<Map<nat, Term>>,
    ) -> (r: Result<usize, EResource>)
        requires
            terms_ok(old(self)),
            root < old(self).arena.nodes@.len(),
            map_ok(old(self).arena.nodes@, sub@, th),
            vars_in(old(self).arena.nodes@[root as int].term@, th),
        ensures
            grown(old(self), final(self)),
            r matches Ok(i) ==> holds_at(
                final(self),
                i,
                apply(old(self).arena.nodes@[root as int].term@, th),
            ),
        decreases root,
    {
        let ghost a = self.arena.nodes@;
        let ghost t = a[root as int].term@;
        proof {
            terms_arena(self);
            grown_refl(self);
            assert(node_ok(a, root as int));
            reveal(node_ok);
        }
        if crate::k2_walk::ground_root(&self.arena, root) {
            proof {
                crate::mc_subst::apply_of_ground(t, th);
            }
            return Ok(root);
        }
        let n = match &self.arena.nodes[root].kind {
            ENodeKind::Var { key, .. } => {
                let k = *key;
                proof {
                    assert(occurs(k as nat, t));
                    assert(th.contains_key(k as nat));
                }
                return match sub[k] {
                    Some(i) => Ok(i),
                    None => Err(EResource::Work),
                };
            },
            ENodeKind::Comp { child_roots, .. } => child_roots.len(),
            _ => {
                proof {
                    assert(ckc_spec::term::ground(t));
                }
                return Ok(root);
            },
        };
        let ghost args = t->Comp_1;
        let mut built: Vec<usize> = Vec::with_capacity(n);
        let mut q = 0usize;
        while q < n
            invariant
                a == old(self).arena.nodes@,
                terms_ok(self),
                a.is_prefix_of(self.arena.nodes@),
                root < a.len(),
                node_ok(a, root as int),
                a[root as int].term@ == t,
                t is Comp,
                args == t->Comp_1,
                n == args.len(),
                map_ok(self.arena.nodes@, sub@, th),
                vars_in(t, th),
                q <= n,
                built_ok(self.arena.nodes@, built@, args, th, q as int),
            decreases n - q,
        {
            let ghost before = self.arena.nodes@;
            proof {
                reveal(node_ok);
                assert(before[root as int] == a[root as int]);
            }
            let c = match &self.arena.nodes[root].kind {
                ENodeKind::Comp { child_roots, .. } => child_roots[q],
                _ => return Err(EResource::Work),
            };
            proof {
                let ghost rs = a[root as int].kind->child_roots@;
                assert(rs[q as int] == c);
                assert(c < root);
                assert(child_terms(a, rs)[q as int] == a[c as int].term@);
                assert(before[c as int] == a[c as int]);
                assert forall|x: nat| #[trigger] occurs(x, args[q as int]) implies th.contains_key(
                    x,
                ) by {
                    crate::mc_subst::occurs_in_arg(t->Comp_0, args, q as int, x);
                }
            }
            let i = match self.inst(c, sub, Ghost(th)) {
                Ok(i) => i,
                Err(e) => {
                    proof {
                        crate::k2_load::prefix_chain(a, before, self.arena.nodes@);
                    }
                    return Err(e);
                },
            };
            proof {
                crate::k2_load::prefix_chain(a, before, self.arena.nodes@);
                map_grow(before, self.arena.nodes@, sub@, th);
                built_grow(before, self.arena.nodes@, built@, args, th, q as int);
            }
            built.push(i);
            q += 1;
        }
        let ghost before = *self;
        proof {
            assert(before.arena.nodes@[root as int] == a[root as int]);
            assert(args.len() > 0) by {
                reveal(node_ok);
                assert(ckc_spec::term::wf_term(t));
            }
            built_done(self.arena.nodes@, built@, t->Comp_0, args, th);
        }
        let r = self.comp_like(root, built);
        proof {
            crate::k2_load::prefix_chain(a, before.arena.nodes@, self.arena.nodes@);
        }
        r
    }

    // The image of another arena's term, its variables read through `sub`; a term nested deeper than
    // `fuel` is refused before the walk outgrows the stack.
    pub fn import(
        &mut self,
        src: &ETermArena,
        root: usize,
        sub: &Vec<Option<usize>>,
        Ghost(th): Ghost<Map<nat, Term>>,
        fuel: usize,
    ) -> (r: Result<usize, EResource>)
        requires
            terms_ok(old(self)),
            root_ok(src, root),
            map_ok(old(self).arena.nodes@, sub@, th),
            vars_in(src@[root as int], th),
        ensures
            grown(old(self), final(self)),
            r matches Ok(i) ==> holds_at(final(self), i, apply(src@[root as int], th)),
        decreases fuel,
    {
        let ghost a = self.arena.nodes@;
        let ghost t = src@[root as int];
        proof {
            grown_refl(self);
            assert(node_ok(src.nodes@, root as int));
            reveal(node_ok);
        }
        if fuel == 0 {
            return Err(EResource::TermSize);
        }
        match &src.nodes[root].kind {
            ENodeKind::Var { key, .. } => {
                let k = *key;
                proof {
                    assert(occurs(k as nat, t));
                    assert(th.contains_key(k as nat));
                }
                match sub[k] {
                    Some(i) => Ok(i),
                    None => Err(EResource::Work),
                }
            },
            ENodeKind::Int { spelling, magnitude, negative, value } => self.int(
                spelling,
                magnitude,
                *negative,
                *value,
            ),
            ENodeKind::Nil => self.nil(),
            ENodeKind::Atom { name } => self.atom(name),
            ENodeKind::Comp { name, child_roots, .. } => {
                let ghost args = child_terms(src.nodes@, child_roots@);
                proof {
                    assert(t == Term::Comp(name@, args));
                    assert(args.len() > 0);
                }
                let mut built: Vec<usize> = Vec::with_capacity(child_roots.len());
                let mut q = 0usize;
                while q < child_roots.len()
                    invariant
                        a == old(self).arena.nodes@,
                        terms_ok(self),
                        a.is_prefix_of(self.arena.nodes@),
                        root_ok(src, root),
                        fuel > 0,
                        t == Term::Comp(name@, args),
                        args == child_terms(src.nodes@, child_roots@),
                        child_roots_valid(src.nodes@, child_roots@),
                        map_ok(self.arena.nodes@, sub@, th),
                        vars_in(t, th),
                        q <= child_roots@.len(),
                        built_ok(self.arena.nodes@, built@, args, th, q as int),
                    decreases child_roots@.len() - q,
                {
                    let ghost before = self.arena.nodes@;
                    proof {
                        assert(args[q as int] == src@[child_roots@[q as int] as int]);
                        assert forall|x: nat| #[trigger]
                            occurs(x, args[q as int]) implies th.contains_key(x) by {
                            crate::mc_subst::occurs_in_arg(name@, args, q as int, x);
                        }
                    }
                    let i = match self.import(src, child_roots[q], sub, Ghost(th), fuel - 1) {
                        Ok(i) => i,
                        Err(e) => {
                            proof {
                                crate::k2_load::prefix_chain(a, before, self.arena.nodes@);
                            }
                            return Err(e);
                        },
                    };
                    proof {
                        crate::k2_load::prefix_chain(a, before, self.arena.nodes@);
                        map_grow(before, self.arena.nodes@, sub@, th);
                        built_grow(before, self.arena.nodes@, built@, args, th, q as int);
                    }
                    built.push(i);
                    q += 1;
                }
                let ghost before = self.arena.nodes@;
                proof {
                    built_done(self.arena.nodes@, built@, name@, args, th);
                }
                let r = self.comp(name, built);
                proof {
                    crate::k2_load::prefix_chain(a, before, self.arena.nodes@);
                }
                r
            },
        }
    }
}

// A copy of a store's term in a scratch arena, for the arithmetic that appends its results there.
pub fn copy_out(src: &ETermArena, root: usize, dst: &mut ETermArena) -> (r: usize)
    requires
        root_ok(src, root),
        arena_ok(old(dst)),
    ensures
        arena_ok(final(dst)),
        old(dst).nodes@.is_prefix_of(final(dst).nodes@),
        r < final(dst).nodes@.len(),
        final(dst)@[r as int] == src@[root as int],
    decreases root,
{
    let ghost d0 = dst.nodes@;
    let ghost t = src@[root as int];
    proof {
        assert(node_ok(src.nodes@, root as int));
        reveal(node_ok);
        assert(d0.take(d0.len() as int) =~= d0);
    }
    let r = match &src.nodes[root].kind {
        ENodeKind::Var { key, spelling, .. } => push_var(
            dst,
            *key,
            vstd::slice::slice_to_vec(spelling.as_slice()),
        ),
        ENodeKind::Int { spelling, magnitude, negative, value } => push_int(
            dst,
            vstd::slice::slice_to_vec(spelling.as_slice()),
            vstd::slice::slice_to_vec(magnitude.as_slice()),
            *negative,
            *value,
        ),
        ENodeKind::Nil => push_nil(dst),
        ENodeKind::Atom { name } => push_atom(dst, vstd::slice::slice_to_vec(name.as_slice())),
        ENodeKind::Comp { name, child_roots, .. } => {
            let ghost args = child_terms(src.nodes@, child_roots@);
            let mut built: Vec<usize> = Vec::with_capacity(child_roots.len());
            let mut q = 0usize;
            while q < child_roots.len()
                invariant
                    arena_ok(dst),
                    d0.is_prefix_of(dst.nodes@),
                    root_ok(src, root),
                    child_roots_before(child_roots@, root as int),
                    child_roots_valid(src.nodes@, child_roots@),
                    args == child_terms(src.nodes@, child_roots@),
                    q <= child_roots@.len(),
                    built@.len() == q,
                    forall|j: int|
                        0 <= j < q ==> (#[trigger] built@[j]) < dst.nodes@.len()
                            && dst.nodes@[built@[j] as int].term@ == args[j],
                decreases child_roots@.len() - q,
            {
                let ghost before = dst.nodes@;
                let c = copy_out(src, child_roots[q], dst);
                proof {
                    crate::k2_load::prefix_chain(d0, before, dst.nodes@);
                    assert forall|j: int| 0 <= j < q implies (#[trigger] built@[j])
                        < dst.nodes@.len() && dst.nodes@[built@[j] as int].term@ == args[j] by {
                        assert(dst.nodes@[built@[j] as int] == before[built@[j] as int]);
                    }
                }
                built.push(c);
                q += 1;
            }
            let ghost before = dst.nodes@;
            proof {
                assert(child_terms(dst.nodes@, built@) =~= args);
                assert(ckc_spec::term::wf_term(t));
            }
            let r = push_comp(dst, vstd::slice::slice_to_vec(name.as_slice()), built);
            proof {
                assert(before.is_prefix_of(dst.nodes@)) by {
                    assert(dst.nodes@.take(before.len() as int) =~= before);
                }
                crate::k2_load::prefix_chain(d0, before, dst.nodes@);
            }
            return r;
        },
    };
    proof {
        assert(dst.nodes@.take(d0.len() as int) =~= d0);
    }
    r
}

} // verus!
