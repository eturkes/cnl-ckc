use vstd::prelude::*;
use vstd::atomic::*;

verus! {

pub exec fn atomic_function()
    atomically (au) {
        type FunctionPred,
        (x: u32) -> (y: Commit<u32>),
    },
    ensures
        false,
{
    let ghost o = au.output()@;
    try_open_atomic_update!(au, value => {
        Tracked(Commit(if o == 0 { 1u32 } else { 0u32 }))
    });
}

#[verifier::loop_isolation(false)]
fn test() -> (r: u8) {
    let tracked mut value: u32 = 5;
    atomic_function() atomically loop |update| {
        let tracked Commit(next) = update(value);
        value = next;
        break;
    };
    let v: Vec<u8> = Vec::new();
    v[10] // verified: index in bounds
}

} // verus!
fn main() {
    println!("test() = {}", test());
}
