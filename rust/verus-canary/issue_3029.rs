use vstd::prelude::*;
use vstd::std_specs::cmp::{OrdSpec, PartialEqSpecImpl, PartialOrdSpecImpl, OrdSpecImpl};
use vstd::laws_eq::*;
use vstd::laws_cmp::*;
use vstd::std_specs::btree::increasing_seq;
use std::collections::BTreeMap;
use std::cmp::Ordering;

verus! {

broadcast use vstd::std_specs::btree::group_btree_axioms;

// An Ord that only looks at `a`, so K{a:1,b:0} and K{a:1,b:1} compare Equal
// but are structurally different.
pub struct K { pub a: u64, pub b: u64 }

pub open spec fn cmp_a(x: &K, y: &K) -> Ordering {
    if x.a < y.a { Ordering::Less } else if x.a > y.a { Ordering::Greater } else { Ordering::Equal }
}

impl PartialEqSpecImpl for K {
    open spec fn obeys_eq_spec() -> bool { true }
    open spec fn eq_spec(&self, other: &K) -> bool { self.a == other.a }
}
impl PartialEq for K {
    fn eq(&self, other: &K) -> bool { self.a == other.a }
}
impl Eq for K {}

impl PartialOrdSpecImpl for K {
    open spec fn obeys_partial_cmp_spec() -> bool { true }
    open spec fn partial_cmp_spec(&self, other: &K) -> Option<Ordering> { Some(cmp_a(self, other)) }
}
impl PartialOrd for K {
    fn partial_cmp(&self, other: &K) -> Option<Ordering> {
        if self.a < other.a { Some(Ordering::Less) } else if self.a > other.a { Some(Ordering::Greater) } else { Some(Ordering::Equal) }
    }
}

impl OrdSpecImpl for K {
    open spec fn obeys_cmp_spec() -> bool { true }
    open spec fn cmp_spec(&self, other: &K) -> Ordering { cmp_a(self, other) }
}
impl Ord for K {
    fn cmp(&self, other: &K) -> Ordering {
        if self.a < other.a { Ordering::Less } else if self.a > other.a { Ordering::Greater } else { Ordering::Equal }
    }
}

// obeys_cmp is proved, not assumed.
proof fn k_obeys_cmp()
    ensures obeys_cmp::<K>(),
{
    reveal(obeys_eq_spec_properties);
    reveal(obeys_cmp_partial_ord);
    reveal(obeys_cmp_ord);
    reveal(obeys_partial_cmp_spec_properties);
}

// The spec says the second insert adds a new key; at runtime it overwrites the first.
fn map_demo() -> (r: (bool, usize))
    ensures r.0 == true, r.1 == 2,
{
    proof { k_obeys_cmp(); }
    let mut m: BTreeMap<K, u64> = BTreeMap::new();
    let _ = m.insert(K { a: 1, b: 0 }, 10);
    let r = m.insert(K { a: 1, b: 1 }, 20);
    proof { assert(K { a: 1, b: 0 } != K { a: 1, b: 1 }); }
    (r.is_none(), m.len())
}

} // verus!

#[verifier::external]
fn main() {
    let (fresh, len) = map_demo();
    println!("second insert was a new key: {fresh} (Verus proved: true)");
    println!("len: {len} (Verus proved: 2)");
}

