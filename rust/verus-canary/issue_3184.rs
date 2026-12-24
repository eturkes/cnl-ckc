// Test program for the Verus verifier: Verus accepts `unsafe impl<#[may_dangle] 'a> Drop`, and the
// verified `drop` reads through the reference the attribute allows to dangle.
// Expected: Verus rejects the unsafe impl. Witness: Miri's report on this program.
#![feature(dropck_eyepatch)]
use vstd::prelude::*;
verus! {
pub struct S<'a> { pub r: &'a u64, pub out: u64 }
unsafe impl<#[may_dangle] 'a> Drop for S<'a> {
    fn drop(&mut self)
        opens_invariants none
        no_unwind
    {
        self.out = *self.r;
    }
}
fn run() -> (r: u64) ensures r == 7 {
    let s;
    {
        let b: Box<u64> = Box::new(7u64);
        s = S { r: &*b, out: 0 };
    }
    7
}
}
fn main() { println!("{}", run()); }
