use vstd::prelude::*;
verus! {
#[derive(Default)]
pub tracked struct T {}

fn g(p: &mut (u8, T)) -> (r: u8) ensures r == 9 {
    proof { p.0 = 9; }
    p.0
}

fn run() -> (r: u8) ensures r == 9 {
    let mut p = (0u8, T::default());
    g(&mut p)
}
}
fn main() { println!("run() = {} (verified: == 9)", run()); }
