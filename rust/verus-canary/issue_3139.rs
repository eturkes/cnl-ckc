// hash_requires_false.rs
use core::hash::{Hash, Hasher};
use std::collections::HashMap;
use vstd::prelude::*;

verus! {

#[derive(PartialEq, Eq)]
pub struct K {
    pub a: u8,
}

impl Hash for K {
    fn hash<H: Hasher>(&self, state: &mut H)
        requires
            false,
    {
        let v: Vec<u8> = Vec::new();
        let _ = v[0];
    }
}

fn main() {
    let mut m: HashMap<K, u8> = HashMap::new();
    let _ = m.insert(K { a: 1 }, 2);
}

} // verus!
