// dyn_supertrait.rs
use vstd::prelude::*;

verus! {

pub trait Sup {
    spec fn get(&self, s: S) -> bool;

    #[verifier::impls_cannot_extend_spec]
    fn lemma(&self, Ghost(s): Ghost<S>)
        ensures
            self.get(s) == !s.f.get(s);
}

pub trait Tr: Sup {}

pub struct S {
    pub f: Box<dyn Tr>,
}

pub struct Z;

impl Sup for Z {
    open spec fn get(&self, s: S) -> bool {
        !s.f.get(s)
    }

    fn lemma(&self, Ghost(s): Ghost<S>) {
    }
}

impl Tr for Z {}

fn main() {
    let s = S { f: Box::new(Z) };
    let r: &dyn Tr = &*s.f;
    r.lemma(Ghost(s));
    assert(false);
}

} // verus!
