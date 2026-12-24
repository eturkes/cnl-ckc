// map_len_never_returns.rs
use vstd::prelude::*;
use vstd::std_specs::iter::IteratorSpec;

verus! {

#[verifier::exec_allows_no_decreases_clause]
fn diverge()
    ensures
        false,
{
    let b: bool = true;
    while b
        invariant
            b,
    {
    }
}

fn main() {
    let v: Vec<u32> = vec![1, 2];
    let it = v.into_iter();
    let ghost g = it;
    let f = |x: u32| -> (y: u32)
        ensures
            false,
        {
            diverge();
            x
        };
    let ghost gf = f;
    let m = it.map(f);
    let ghost gm = m;
    let n = m.len();
    if n > 0 {
        proof {
            assert(call_ensures(gf, (g.remaining()[0],), gm.remaining()[0]));
            assert(false);
        }
        let e: Vec<u8> = Vec::new();
        let _ = e[0];
    }
}

} // verus!
