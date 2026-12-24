use vstd::prelude::*;
verus! {
pub spec const C: bool = (-7i8 % 2i8) == 1i8;
fn g(y: u8) -> (r: u8) requires y == 1 ensures r == 1 { y }
}
#[verifier::verify]
fn f() -> u8 {
    let y: u8 = if C { 1 } else { 2 };
    g(y)
}
fn main() { println!("f() = {}", f()); }
