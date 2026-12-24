use vstd::prelude::*;
use vstd::contrib::exec_spec::*;
use std::collections::HashMap;

verus! {

fn add_counts() -> (n: usize)
    ensures false,
{
    let a: ExecMultiset<u64> = <ExecMultiset<u64> as ExecSpecMultisetSingleton>::exec_singleton(1u64);
    let mut m: HashMap<u64, usize> = HashMap::new();
    m.insert(1u64, usize::MAX);
    let big = ExecMultiset { m };
    let c = <&ExecMultiset<u64> as ExecSpecMultisetAdd<ExecMultiset<u64>>>::exec_add(&big, &a);
    let n = <&ExecMultiset<u64> as ExecSpecMultisetCount>::exec_count(&c, 1u64);
    proof {
        broadcast use vstd::std_specs::hash::group_hash_axioms;
        broadcast use vstd::std_specs::hash::lemma_hashmap_deepview_dom;
        broadcast use vstd::multiset::group_multiset_axioms;
        assert(big.m@ == map![1u64 => usize::MAX]);
        assert(big.m.deep_view().dom() =~= set![1u64]);
        assert(big.m.deep_view()[1u64] == usize::MAX) by {
            vstd::std_specs::hash::lemma_hashmap_deepview_properties(big.m);
        }
        assert(big.deep_view().count(1u64) == usize::MAX);
        assert(a.deep_view().count(1u64) == 1);
        assert(n == usize::MAX + 1);
    }
    n
}

} // verus!

fn main() {
    let n = add_counts();
    println!("add_counts() returned {} (verified ensures false)", n);
}
