// The kernel's one map + one set over the standard library. vstd states what an operation does only
// for a well-formed map whose keys are pairwise distinct under the key order; the type invariants
// hold both, so a caller reads the views alone.
use std::collections::{BTreeMap, BTreeSet};
#[cfg(verus_keep_ghost)]
use vstd::laws_cmp::{obeys_cmp, obeys_cmp_concrete_eq};
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::btree::{btree_map_inv, btree_set_inv};

verus! {

broadcast use {
    vstd::laws_cmp::group_laws_cmp,
    vstd::laws_eq::group_laws_eq,
    vstd::std_specs::btree::group_btree_axioms,
};

pub struct OrdMap<K: Ord, V> {
    m: BTreeMap<K, V>,
}

pub struct OrdSet<K: Ord> {
    m: BTreeSet<K>,
}

pub open spec fn key_type<K: Ord>() -> bool {
    obeys_cmp::<K>() && obeys_cmp_concrete_eq::<K>()
}

impl<K: Ord, V> View for OrdMap<K, V> {
    type V = Map<K, V>;

    closed spec fn view(&self) -> Map<K, V> {
        self.m@
    }
}

impl<K: Ord> View for OrdSet<K> {
    type V = Set<K>;

    closed spec fn view(&self) -> Set<K> {
        self.m@
    }
}

impl<K: Ord, V> OrdMap<K, V> {
    #[verifier::type_invariant]
    spec fn inv(self) -> bool {
        key_type::<K>() && btree_map_inv(&self.m)
    }

    pub fn new() -> (m: Self)
        requires
            key_type::<K>(),
        ensures
            m@ == Map::<K, V>::empty(),
    {
        OrdMap { m: BTreeMap::new() }
    }

    // A std call on a field in place could unwind with the invariant broken, so Verus refuses it.
    fn take(&mut self) -> (m: BTreeMap<K, V>)
        ensures
            key_type::<K>(),
            btree_map_inv(&m),
            m@ == old(self)@,
    {
        proof {
            use_type_invariant(&*self);
        }
        let mut whole = OrdMap { m: BTreeMap::new() };
        core::mem::swap(self, &mut whole);
        proof {
            use_type_invariant(&whole);
        }
        whole.m
    }

    pub fn get(&self, k: &K) -> (r: Option<&V>)
        ensures
            match r {
                Some(v) => self@.contains_key(*k) && *v == self@[*k],
                None => !self@.contains_key(*k),
            },
    {
        proof {
            use_type_invariant(self);
        }
        self.m.get(k)
    }

    pub fn insert(&mut self, k: K, v: V) -> (r: Option<V>)
        ensures
            final(self)@ == old(self)@.insert(k, v),
            match r {
                Some(v) => old(self)@.contains_key(k) && v == old(self)@[k],
                None => !old(self)@.contains_key(k),
            },
    {
        let mut m = self.take();
        let r = m.insert(k, v);
        *self = OrdMap { m };
        r
    }

    pub fn remove(&mut self, k: &K) -> (r: Option<V>)
        ensures
            final(self)@ == old(self)@.remove(*k),
            match r {
                Some(v) => old(self)@.contains_key(*k) && v == old(self)@[*k],
                None => !old(self)@.contains_key(*k),
            },
    {
        let mut m = self.take();
        let r = m.remove(k);
        *self = OrdMap { m };
        r
    }
}

impl<K: Ord> OrdSet<K> {
    #[verifier::type_invariant]
    spec fn inv(self) -> bool {
        key_type::<K>() && btree_set_inv(&self.m)
    }

    pub fn new() -> (s: Self)
        requires
            key_type::<K>(),
        ensures
            s@ == Set::<K>::empty(),
    {
        OrdSet { m: BTreeSet::new() }
    }

    fn take(&mut self) -> (m: BTreeSet<K>)
        ensures
            key_type::<K>(),
            btree_set_inv(&m),
            m@ == old(self)@,
    {
        proof {
            use_type_invariant(&*self);
        }
        let mut whole = OrdSet { m: BTreeSet::new() };
        core::mem::swap(self, &mut whole);
        proof {
            use_type_invariant(&whole);
        }
        whole.m
    }

    pub fn contains(&self, k: &K) -> (r: bool)
        ensures
            r == self@.contains(*k),
    {
        proof {
            use_type_invariant(self);
        }
        self.m.contains(k)
    }

    pub fn insert(&mut self, k: K) -> (r: bool)
        ensures
            final(self)@ == old(self)@.insert(k),
            r == !old(self)@.contains(k),
    {
        let mut m = self.take();
        let r = m.insert(k);
        *self = OrdSet { m };
        r
    }
}

} // verus!
#[cfg(test)]
impl<K: Ord, V> OrdMap<K, V> {
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.m.iter()
    }
}
