// macro_item_ignored.rs
use vstd::prelude::*;

verus! {

pub trait Small {
    fn get(&self) -> (r: u8)
        ensures
            r < 10,
    ;
}

pub struct S;

macro_rules! impl_small {
    ($t:ty) => {
        impl Small for $t {
            fn get(&self) -> u8 {
                200
            }
        }
    };
}

impl_small!(S);

fn read<T: Small>(t: &T) -> u8 {
    let r = t.get();
    let a = [0u8;10];
    a[r as usize]
}

fn main() {
    let _ = read(&S);
}

} // verus!
