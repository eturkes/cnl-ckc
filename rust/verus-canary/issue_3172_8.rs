use vstd::prelude::*;

macro_rules! proof { ($($t:tt)*) => { $($t)* } }

#[verus_spec(r => ensures r == 1)]
const fn f() -> usize {
    let mut x = 0;
    proof!{ x = 1; }
    x
}

#[verus_spec(r => ensures r == 0)]
fn g(a: &[u8; f()]) -> usize {
    a.len()
}

fn main() {
    let a = [0u8; f()];
    println!("f() = {}, g(&a) = {} (verified: f() == 1, g == 0)", f(), g(&a));
}
