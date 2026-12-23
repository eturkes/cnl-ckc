use vstd::prelude::*;

verus! {

// Entries keyed by a hash: `next` links each entry to the previous one of its bucket, so an insert
// is O(1) amortized (`grow` relinks every entry) and the newest entries can be taken back (a call's
// suffix). A key only routes: every caller compares the entry it meets, so a collision costs time,
// never an answer.
pub struct Chains {
    pub key: Vec<u64>,
    pub next: Vec<u32>,  // 0 = none | 1 + the largest smaller entry of the same bucket
    pub head: Vec<u32>,  // 0 = none | 1 + the largest entry of the bucket
}

// l = 1 + the largest entry below n of bucket b, 0 when there is none.
pub open spec fn last_of(key: Seq<u64>, nb: nat, n: int, b: int, l: u32) -> bool {
    &&& (l as int) <= n
    &&& l > 0 ==> (key[l - 1] as int) % (nb as int) == b
    &&& forall|j: int| #![trigger key[j]] (l as int) <= j < n ==> (key[j] as int) % (nb as int) != b
}

// Entry numbers fit 32 bits.
pub proof fn chains_len(c: &Chains)
    requires
        c.ok(),
    ensures
        c.key@.len() <= u32::MAX,
{
    reveal(Chains::ok);
}

impl Chains {
    #[verifier::opaque]
    pub open spec fn ok(&self) -> bool {
        &&& 0 < self.head@.len() <= u32::MAX
        &&& self.key@.len() <= u32::MAX
        &&& self.next@.len() == self.key@.len()
        &&& forall|b: int|
            #![trigger self.head@[b]]
            0 <= b < self.head@.len() ==> last_of(
                self.key@,
                self.head@.len(),
                self.key@.len() as int,
                b,
                self.head@[b],
            )
        &&& forall|e: int|
            #![trigger self.next@[e]]
            0 <= e < self.key@.len() ==> last_of(
                self.key@,
                self.head@.len(),
                e,
                (self.key@[e] as int) % (self.head@.len() as int),
                self.next@[e],
            )
    }

    fn table(nb: usize) -> (head: Vec<u32>)
        requires
            nb <= u32::MAX,
        ensures
            head@.len() == nb,
            forall|b: int| 0 <= b < nb ==> head@[b] == 0,
    {
        let mut head: Vec<u32> = Vec::with_capacity(nb);
        while head.len() < nb
            invariant
                head@.len() <= nb,
                forall|b: int| 0 <= b < head@.len() ==> head@[b] == 0,
            decreases nb - head@.len(),
        {
            head.push(0);
        }
        head
    }

    pub fn new() -> (c: Chains)
        ensures
            c.ok(),
            c.key@ == Seq::<u64>::empty(),
    {
        let c = Chains { key: Vec::new(), next: Vec::new(), head: Self::table(16) };
        proof {
            assert(c.key@ =~= Seq::<u64>::empty());
            reveal(Chains::ok);
        }
        c
    }

    // Double the table + relink every entry.
    fn grow(&mut self)
        requires
            old(self).ok(),
            old(self).head@.len() <= 0x4000_0000,
        ensures
            final(self).ok(),
            final(self).key@ == old(self).key@,
    {
        proof {
            reveal(Chains::ok);
        }
        let nb = self.head.len() * 2;
        let mut head = Self::table(nb);
        let n = self.key.len();
        let mut next: Vec<u32> = Vec::with_capacity(n);
        while next.len() < n
            invariant
                n == self.key@.len(),
                n <= u32::MAX,
                self.key@ == old(self).key@,
                0 < nb <= u32::MAX,
                head@.len() == nb,
                next@.len() <= n,
                forall|b: int|
                    #![trigger head@[b]]
                    0 <= b < nb ==> last_of(self.key@, nb as nat, next@.len() as int, b, head@[b]),
                forall|e: int|
                    #![trigger next@[e]]
                    0 <= e < next@.len() ==> last_of(
                        self.key@,
                        nb as nat,
                        e,
                        (self.key@[e] as int) % (nb as int),
                        next@[e],
                    ),
            decreases n - next@.len(),
        {
            let e = next.len();
            let b = (self.key[e] % (nb as u64)) as usize;
            next.push(head[b]);
            head.set(b, e as u32 + 1);
        }
        self.next = next;
        self.head = head;
    }

    // Append entry |key| under k; false = no entry number left (2^32 - 1 entries).
    pub fn push(&mut self, k: u64) -> (r: bool)
        requires
            old(self).ok(),
        ensures
            final(self).ok(),
            r ==> final(self).key@ == old(self).key@.push(k),
            !r ==> final(self).key@ == old(self).key@,
    {
        proof {
            reveal(Chains::ok);
        }
        let n = self.key.len();
        if n >= 0xffff_ffff {
            return false;
        }
        if n >= self.head.len() && self.head.len() <= 0x4000_0000 {
            self.grow();
        }
        let nb = self.head.len();
        let b = (k % (nb as u64)) as usize;
        let ghost (k0, h0, x0) = (self.key@, self.head@, self.next@);
        let l = self.head[b];
        self.key.push(k);
        self.next.push(l);
        self.head.set(b, n as u32 + 1);
        proof {
            let (k1, h1, x1) = (self.key@, self.head@, self.next@);
            assert forall|c: int| #![trigger h1[c]] 0 <= c < nb implies last_of(
                k1,
                nb as nat,
                n as int + 1,
                c,
                h1[c],
            ) by {
                assert(last_of(k0, nb as nat, n as int, c, h0[c]));
                assert forall|j: int| #![trigger k1[j]] (h1[c] as int) <= j < n + 1 implies (
                k1[j] as int) % (nb as int) != c by {
                    if j < n {
                        assert(k1[j] == k0[j]);
                    }
                }
            }
            assert forall|e: int| #![trigger x1[e]] 0 <= e < n + 1 implies last_of(
                k1,
                nb as nat,
                e,
                (k1[e] as int) % (nb as int),
                x1[e],
            ) by {
                if e < n {
                    assert(x1[e] == x0[e] && k1[e] == k0[e]);
                    assert(last_of(k0, nb as nat, e, (k0[e] as int) % (nb as int), x0[e]));
                    assert forall|j: int| #![trigger k1[j]] (x1[e] as int) <= j < e implies (
                    k1[j] as int) % (nb as int) != (k1[e] as int) % (nb as int) by {
                        assert(k1[j] == k0[j]);
                    }
                } else {
                    assert(last_of(k0, nb as nat, n as int, b as int, h0[b as int]));
                    assert forall|j: int| #![trigger k1[j]] (x1[e] as int) <= j < e implies (
                    k1[j] as int) % (nb as int) != b by {
                        assert(k1[j] == k0[j]);
                    }
                }
            }
        }
        true
    }

    // Take back the entries from m on.
    pub fn cut(&mut self, m: usize)
        requires
            old(self).ok(),
            m <= old(self).key@.len(),
        ensures
            final(self).ok(),
            final(self).key@ == old(self).key@.take(m as int),
    {
        let nb = self.head.len();
        let ghost key0 = self.key@;
        proof {
            reveal(Chains::ok);
        }
        while self.key.len() > m
            invariant
                self.ok(),
                nb == self.head@.len(),
                m <= self.key@.len() <= key0.len(),
                self.key@ == key0.take(self.key@.len() as int),
            decreases self.key@.len(),
        {
            proof {
                reveal(Chains::ok);
            }
            let ghost (k0, h0, x0) = (self.key@, self.head@, self.next@);
            let e = self.key.len() - 1;
            let k = self.key[e];
            let b = (k % (nb as u64)) as usize;
            let l = self.next[e];
            self.head.set(b, l);
            self.key.pop();
            self.next.pop();
            proof {
                let (k1, h1, x1) = (self.key@, self.head@, self.next@);
                assert(k1 =~= key0.take(e as int));
                assert forall|c: int| #![trigger h1[c]] 0 <= c < nb implies last_of(
                    k1,
                    nb as nat,
                    e as int,
                    c,
                    h1[c],
                ) by {
                    assert(last_of(k0, nb as nat, e as int + 1, c, h0[c]));
                    assert(last_of(k0, nb as nat, e as int, b as int, x0[e as int]));
                    if c != b {
                        assert(k0[e as int] as int % (nb as int) == b);
                        assert(h0[c] as int != e + 1);
                    }
                    assert forall|j: int| #![trigger k1[j]] (h1[c] as int) <= j < e implies (
                    k1[j] as int) % (nb as int) != c by {
                        assert(k1[j] == k0[j]);
                    }
                }
                assert forall|q: int| #![trigger x1[q]] 0 <= q < e implies last_of(
                    k1,
                    nb as nat,
                    q,
                    (k1[q] as int) % (nb as int),
                    x1[q],
                ) by {
                    assert(x1[q] == x0[q] && k1[q] == k0[q]);
                    assert(last_of(k0, nb as nat, q, (k0[q] as int) % (nb as int), x0[q]));
                    assert forall|j: int| #![trigger k1[j]] (x1[q] as int) <= j < q implies (
                    k1[j] as int) % (nb as int) != (k1[q] as int) % (nb as int) by {
                        assert(k1[j] == k0[j]);
                    }
                }
            }
        }
        proof {
            assert(self.key@ =~= key0.take(m as int));
        }
    }

    // The largest entry below l (an entry count | an entry of k's bucket) with key k: 1 + it, else 0.
    fn scan(&self, k: u64, l: u32) -> (r: u32)
        requires
            self.ok(),
            (l as int) <= self.key@.len(),
        ensures
            r <= l,
            r > 0 ==> self.key@[r - 1] == k,
            forall|j: int|
                #![trigger self.key@[j]]
                (r as int) <= j < l && (self.key@[j] as int) % (self.head@.len() as int) == (
                k as int) % (self.head@.len() as int) && last_of(
                    self.key@,
                    self.head@.len(),
                    l as int,
                    (k as int) % (self.head@.len() as int),
                    l,
                ) ==> self.key@[j] != k,
    {
        let mut x = l;
        proof {
            reveal(Chains::ok);
        }
        while x > 0
            invariant
                self.ok(),
                x <= l,
                (l as int) <= self.key@.len(),
                forall|j: int|
                    #![trigger self.key@[j]]
                    (x as int) <= j < l ==> self.key@[j] != k || (l > 0 && (self.key@[l - 1] as int)
                        % (self.head@.len() as int) != (k as int) % (self.head@.len() as int)),
                x > 0 ==> l > 0 && (self.key@[x - 1] as int) % (self.head@.len() as int) == (
                self.key@[l - 1] as int) % (self.head@.len() as int),
            decreases x,
        {
            proof {
                reveal(Chains::ok);
            }
            let e = (x - 1) as usize;
            if self.key[e] == k {
                return x;
            }
            proof {
                assert(last_of(
                    self.key@,
                    self.head@.len(),
                    e as int,
                    (self.key@[e as int] as int) % (self.head@.len() as int),
                    self.next@[e as int],
                ));
            }
            x = self.next[e];
        }
        x
    }

    // 1 + the newest entry under k, 0 when there is none.
    pub fn first(&self, k: u64) -> (r: u32)
        requires
            self.ok(),
        ensures
            (r as int) <= self.key@.len(),
            r > 0 ==> self.key@[r - 1] == k,
            forall|j: int|
                #![trigger self.key@[j]]
                (r as int) <= j < self.key@.len() ==> self.key@[j] != k,
    {
        proof {
            reveal(Chains::ok);
        }
        let b = (k % (self.head.len() as u64)) as usize;
        let l = self.head[b];
        proof {
            assert(last_of(self.key@, self.head@.len(), self.key@.len() as int, b as int, l));
        }
        self.scan(k, l)
    }

    // 1 + the newest entry under k before entry e (itself under k), 0 when there is none.
    pub fn after(&self, k: u64, e: usize) -> (r: u32)
        requires
            self.ok(),
            e < self.key@.len(),
            self.key@[e as int] == k,
        ensures
            r <= e,
            r > 0 ==> self.key@[r - 1] == k,
            forall|j: int| #![trigger self.key@[j]] (r as int) <= j < e ==> self.key@[j] != k,
    {
        proof {
            reveal(Chains::ok);
        }
        let l = self.next[e];
        proof {
            assert(last_of(
                self.key@,
                self.head@.len(),
                e as int,
                (k as int) % (self.head@.len() as int),
                l,
            ));
        }
        self.scan(k, l)
    }
}

} // verus!
