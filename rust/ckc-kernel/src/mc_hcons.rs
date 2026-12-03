use ckc_spec::term::Term;
use vstd::prelude::*;

verus! {

// Spike (wip/amend-spike; never merged): the joint freeze's D8 option C — a hash-consed term store,
// one node per distinct term (ids equal ⟺ terms equal), proved standalone over the spec Term. The
// bucket index is a cheap overflow-free key function + copy-and-set inserts: proof cost, not speed.
pub struct EHNode {
    pub comp: bool,
    pub name: Vec<u8>,
    pub kids: Vec<usize>,
    pub term: Ghost<Term>,
}

pub struct EHStore {
    pub nodes: Vec<EHNode>,
    pub buckets: Vec<Vec<usize>>,
}

pub open spec fn kid_terms(nodes: Seq<EHNode>, kids: Seq<usize>) -> Seq<Term> {
    Seq::new(kids.len(), |k: int| nodes[kids[k] as int].term@)
}

pub open spec fn shape(comp: bool, name: Seq<u8>, kts: Seq<Term>) -> Term {
    if comp {
        Term::Comp(name, kts)
    } else {
        Term::Atom(name)
    }
}

pub open spec fn node_ok(nodes: Seq<EHNode>, i: int) -> bool {
    &&& forall|k: int| 0 <= k < nodes[i].kids@.len() ==> (#[trigger] nodes[i].kids@[k] as int) < i
    &&& nodes[i].comp == (nodes[i].kids@.len() > 0)
    &&& nodes[i].term@ == shape(nodes[i].comp, nodes[i].name@, kid_terms(nodes, nodes[i].kids@))
}

pub open spec fn injective(nodes: Seq<EHNode>) -> bool {
    forall|i: int, j: int|
        0 <= i < nodes.len() && 0 <= j < nodes.len() && #[trigger] nodes[i].term@
            == #[trigger] nodes[j].term@ ==> i == j
}

pub open spec fn bidx(nb: nat, comp: bool, name: Seq<u8>, kids: Seq<usize>) -> nat {
    if nb == 0 {
        0
    } else {
        ((if comp {
            1nat
        } else {
            0nat
        }) + name.len() % nb + (if name.len() > 0 {
            (name[0] as nat) % nb
        } else {
            0nat
        }) + kids.len() % nb + (if kids.len() > 0 {
            (kids[0] as nat) % nb
        } else {
            0nat
        })) % nb
    }
}

pub open spec fn store_ok(s: &EHStore) -> bool {
    &&& 0 < s.buckets@.len() < 0x1000_0000
    &&& forall|i: int| 0 <= i < s.nodes@.len() ==> #[trigger] node_ok(s.nodes@, i)
    &&& injective(s.nodes@)
    &&& forall|i: int|
        0 <= i < s.nodes@.len() ==> s.buckets@[#[trigger] bidx(
            s.buckets@.len() as nat,
            s.nodes@[i].comp,
            s.nodes@[i].name@,
            s.nodes@[i].kids@,
        ) as int]@.contains(i as usize)
    &&& forall|b: int, q: int|
        0 <= b < s.buckets@.len() && 0 <= q < s.buckets@[b]@.len() ==> (
        #[trigger] s.buckets@[b]@[q] as int) < s.nodes@.len()
}

fn bucket_of(nb: usize, comp: bool, name: &Vec<u8>, kids: &Vec<usize>) -> (b: usize)
    requires
        0 < nb < 0x1000_0000,
    ensures
        b as nat == bidx(nb as nat, comp, name@, kids@),
        b < nb,
{
    let c: usize = if comp {
        1
    } else {
        0
    };
    let a1 = name.len() % nb;
    let a2: usize = if name.len() > 0 {
        (name[0] as usize) % nb
    } else {
        0
    };
    let a3 = kids.len() % nb;
    let a4: usize = if kids.len() > 0 {
        kids[0] % nb
    } else {
        0
    };
    let s = c + a1 + a2 + a3 + a4;
    s % nb
}

fn bytes_eq(a: &Vec<u8>, b: &Vec<u8>) -> (r: bool)
    ensures
        r == (a@ == b@),
{
    if a.len() != b.len() {
        return false;
    }
    let mut i: usize = 0;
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

fn ids_eq(a: &Vec<usize>, b: &Vec<usize>) -> (r: bool)
    ensures
        r == (a@ == b@),
{
    if a.len() != b.len() {
        return false;
    }
    let mut i: usize = 0;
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

pub fn store_new(nb: usize) -> (s: EHStore)
    requires
        0 < nb < 0x1000_0000,
    ensures
        store_ok(&s),
        s.nodes@.len() == 0,
        s.buckets@.len() == nb,
{
    let mut buckets: Vec<Vec<usize>> = Vec::new();
    let mut i: usize = 0;
    while i < nb
        invariant
            i <= nb,
            buckets@.len() == i,
            forall|b: int| 0 <= b < i ==> (#[trigger] buckets@[b])@.len() == 0,
        decreases nb - i,
    {
        buckets.push(Vec::new());
        i += 1;
    }
    EHStore { nodes: Vec::new(), buckets }
}

// An equal term means an equal key: the kids' ids agree by injectivity.
proof fn key_of_term(nodes: Seq<EHNode>, i: int, comp: bool, name: Seq<u8>, kids: Seq<usize>)
    requires
        0 <= i < nodes.len(),
        node_ok(nodes, i),
        injective(nodes),
        comp == (kids.len() > 0),
        forall|k: int| 0 <= k < kids.len() ==> (#[trigger] kids[k] as int) < nodes.len(),
        nodes[i].term@ == shape(comp, name, kid_terms(nodes, kids)),
    ensures
        nodes[i].comp == comp,
        nodes[i].name@ == name,
        nodes[i].kids@ == kids,
{
    let ki = nodes[i].kids@;
    let a = kid_terms(nodes, ki);
    let bt = kid_terms(nodes, kids);
    if nodes[i].comp != comp {
        if comp {
            assert(shape(comp, name, bt) is Comp);
            assert(shape(nodes[i].comp, nodes[i].name@, a) is Atom);
        } else {
            assert(shape(comp, name, bt) is Atom);
            assert(shape(nodes[i].comp, nodes[i].name@, a) is Comp);
        }
    }
    if comp {
        assert(a == bt);
        assert(a.len() == ki.len());
        assert(bt.len() == kids.len());
        assert forall|k: int| 0 <= k < kids.len() implies ki[k] == kids[k] by {
            assert(a[k] == bt[k]);
            let x = ki[k] as int;
            let y = kids[k] as int;
            assert(x < i);
            assert(nodes[x].term@ == nodes[y].term@);
        }
        assert(ki =~= kids);
    } else {
        assert(ki =~= kids);
    }
}

// Ids decide term equality: the payoff (O(1) in place of a structural walk).
pub fn same_term(s: &EHStore, i: usize, j: usize) -> (r: bool)
    requires
        store_ok(s),
        i < s.nodes@.len(),
        j < s.nodes@.len(),
    ensures
        r == (s.nodes@[i as int].term@ == s.nodes@[j as int].term@),
{
    proof {
        if s.nodes@[i as int].term@ == s.nodes@[j as int].term@ {
            assert(i as int == j as int);
        }
    }
    i == j
}

// The node of the term (comp, name, kids' terms): found when present, else appended.
pub fn cons(s: &mut EHStore, comp: bool, name: Vec<u8>, kids: Vec<usize>) -> (id: usize)
    requires
        store_ok(old(s)),
        comp == (kids@.len() > 0),
        forall|k: int| 0 <= k < kids@.len() ==> (#[trigger] kids@[k] as int) < old(s).nodes@.len(),
    ensures
        store_ok(final(s)),
        old(s).nodes@.is_prefix_of(final(s).nodes@),
        final(s).buckets@.len() == old(s).buckets@.len(),
        final(s).nodes@.len() <= old(s).nodes@.len() + 1,
        id < final(s).nodes@.len(),
        final(s).nodes@[id as int].term@ == shape(comp, name@, kid_terms(old(s).nodes@, kids@)),
        id < old(s).nodes@.len() ==> final(s).nodes@ == old(s).nodes@,
{
    let ghost nodes0 = s.nodes@;
    let ghost name_v = name@;
    let ghost kids_v = kids@;
    let ghost t = shape(comp, name_v, kid_terms(nodes0, kids_v));
    let nb = s.buckets.len();
    let b = bucket_of(nb, comp, &name, &kids);
    let blen = s.buckets[b].len();
    let mut q: usize = 0;
    while q < blen
        invariant
            store_ok(s),
            s.nodes@ == nodes0,
            nb == s.buckets@.len(),
            b < nb,
            b as nat == bidx(nb as nat, comp, name_v, kids_v),
            blen == s.buckets@[b as int]@.len(),
            q <= blen,
            name@ == name_v,
            kids@ == kids_v,
            comp == (kids_v.len() > 0),
            forall|k: int| 0 <= k < kids_v.len() ==> (#[trigger] kids_v[k] as int) < nodes0.len(),
            t == shape(comp, name_v, kid_terms(nodes0, kids_v)),
            forall|r: int|
                0 <= r < q ==> nodes0[#[trigger] s.buckets@[b as int]@[r] as int].term@ != t,
        decreases blen - q,
    {
        let i = s.buckets[b][q];
        proof {
            assert((s.buckets@[b as int]@[q as int] as int) < nodes0.len());
            assert(node_ok(nodes0, i as int));
        }
        let same = s.nodes[i].comp == comp && bytes_eq(&s.nodes[i].name, &name) && ids_eq(
            &s.nodes[i].kids,
            &kids,
        );
        if same {
            return i;
        }
        proof {
            if nodes0[i as int].term@ == t {
                key_of_term(nodes0, i as int, comp, name_v, kids_v);
            }
        }
        q += 1;
    }
    let n = s.nodes.len();
    proof {
        assert(nodes0.len() == n as int);
        assert forall|j: int| 0 <= j < nodes0.len() implies #[trigger] nodes0[j].term@ != t by {
            if nodes0[j].term@ == t {
                assert((j as usize) as int == j);
                assert(node_ok(nodes0, j));
                key_of_term(nodes0, j, comp, name_v, kids_v);
                assert(s.buckets@[bidx(
                    nb as nat,
                    nodes0[j].comp,
                    nodes0[j].name@,
                    nodes0[j].kids@,
                ) as int]@.contains(j as usize));
                let r = choose|r: int|
                    0 <= r < s.buckets@[b as int]@.len() && s.buckets@[b as int]@[r] == j as usize;
                assert(nodes0[s.buckets@[b as int]@[r] as int].term@ != t);
            }
        }
    }
    let ghost buckets0 = s.buckets@;
    let node = EHNode { comp, name, kids, term: Ghost(t) };
    s.nodes.push(node);
    let mut nb2: Vec<usize> = Vec::new();
    let mut r: usize = 0;
    while r < blen
        invariant
            r <= blen,
            b < buckets0.len(),
            blen == buckets0[b as int]@.len(),
            s.buckets@ == buckets0,
            nb2@ == buckets0[b as int]@.subrange(0, r as int),
        decreases blen - r,
    {
        nb2.push(s.buckets[b][r]);
        proof {
            assert(nb2@ =~= buckets0[b as int]@.subrange(0, r as int + 1));
        }
        r += 1;
    }
    nb2.push(n);
    s.buckets.set(b, nb2);
    proof {
        let nodes1 = s.nodes@;
        let bk1 = s.buckets@;
        assert(nodes1 == nodes0.push(nodes1[n as int]));
        assert(nodes1[n as int].term@ == t);
        assert(nodes1[n as int].name@ == name_v);
        assert(nodes1[n as int].kids@ == kids_v);
        assert(nodes1[n as int].comp == comp);
        assert(buckets0[b as int]@.subrange(0, blen as int) =~= buckets0[b as int]@);
        assert(bk1[b as int]@ == buckets0[b as int]@.push(n));
        assert forall|i: int| 0 <= i < nodes1.len() implies #[trigger] node_ok(nodes1, i) by {
            if i < n {
                assert(nodes1[i] == nodes0[i]);
                assert(node_ok(nodes0, i));
                assert(kid_terms(nodes1, nodes0[i].kids@) =~= kid_terms(nodes0, nodes0[i].kids@));
            } else {
                assert(kid_terms(nodes1, kids_v) =~= kid_terms(nodes0, kids_v));
            }
        }
        assert forall|i: int, j: int|
            0 <= i < nodes1.len() && 0 <= j < nodes1.len() && #[trigger] nodes1[i].term@
                == #[trigger] nodes1[j].term@ implies i == j by {
            if i < n && j < n {
                assert(nodes1[i] == nodes0[i] && nodes1[j] == nodes0[j]);
                assert(nodes0[i].term@ == nodes0[j].term@);
            } else if i < n {
                assert(nodes1[i] == nodes0[i]);
                assert(nodes0[i].term@ != t);
            } else if j < n {
                assert(nodes1[j] == nodes0[j]);
                assert(nodes0[j].term@ != t);
            }
        }
        assert forall|i: int| 0 <= i < nodes1.len() implies bk1[#[trigger] bidx(
            nb as nat,
            nodes1[i].comp,
            nodes1[i].name@,
            nodes1[i].kids@,
        ) as int]@.contains(i as usize) by {
            if i < n {
                assert(nodes1[i] == nodes0[i]);
                let bi = bidx(nb as nat, nodes0[i].comp, nodes0[i].name@, nodes0[i].kids@) as int;
                assert(buckets0[bi]@.contains(i as usize));
                let w = choose|w: int|
                    0 <= w < buckets0[bi]@.len() && buckets0[bi]@[w] == i as usize;
                assert(bk1[bi]@[w] == i as usize);
            } else {
                assert(bk1[b as int]@[blen as int] == n);
            }
        }
        assert forall|bb: int, qq: int| 0 <= bb < bk1.len() && 0 <= qq < bk1[bb]@.len() implies (
        #[trigger] bk1[bb]@[qq] as int) < nodes1.len() by {
            if bb == b as int && qq < blen {
                assert(bk1[bb]@[qq] == buckets0[bb]@[qq]);
            }
        }
    }
    n
}

} // verus!
