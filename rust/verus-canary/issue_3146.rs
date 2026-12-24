// proof_decl_macro_statement.rs
use vstd::prelude::*;

macro_rules! bump {
    ($x:ident) => {
        $x = 1;
    };
}

#[verus_spec(r =>
    ensures
        r == 1,
)]
fn f() -> u32 {
    let mut x: u32 = 0;
    proof_decl! {
        bump!(x);
    }
    x
}

#[verus_spec]
fn main() {
    vstd::pervasive::print_u64(f() as u64);
}
