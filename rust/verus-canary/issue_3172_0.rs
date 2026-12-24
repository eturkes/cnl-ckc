use vstd::prelude::*;
verus! {
fn not255() -> (r: u32)
    ensures r == 0
{
    let a = 255;
    proof {
        let g: u8 = a; // the only constraint on the type of `a`
        assert(!g == 0) by (bit_vector) requires g == 255u8;
    }
    (!a) as u32
}
}
fn main() {
    println!("not255() = {}", not255());
}
