// A composition as the engine reads it (contract kca D1): the witness facts of one obligation ahead
// of the composition's own clauses, both borrowed, so no replay copies a clause.
use crate::k2_engine::EClause;
use vstd::prelude::*;

verus! {

pub struct EDb<'a> {
    front: &'a Vec<EClause>,
    rest: &'a Vec<EClause>,
    total: usize,
}

impl<'a> View for EDb<'a> {
    type V = Seq<EClause>;

    open spec fn view(&self) -> Seq<EClause> {
        self.ahead() + self.own()
    }
}

// The sum without a precondition: two lists past one machine word together would end the run in the
// units' own capacity check, where a copied list of both would end it.
fn total_of(a: usize, b: usize) -> (n: usize)
    ensures
        n == a + b,
{
    if let Some(n) = a.checked_add(b) {
        return n;
    }
    let mut units: Vec<()> = Vec::new();
    while units.len() < a
        invariant
            units@.len() <= a,
        decreases a - units@.len(),
    {
        units.push(());
    }
    let mut i = 0usize;
    while i < b
        invariant
            i <= b,
            units@.len() == a + i,
        decreases b - i,
    {
        units.push(());
        i += 1;
    }
    units.len()
}

impl<'a> EDb<'a> {
    #[verifier::type_invariant]
    spec fn inv(self) -> bool {
        self.total == self.front@.len() + self.rest@.len()
    }

    // The clauses ahead of the composition: no index covers them.
    pub closed spec fn ahead(self) -> Seq<EClause> {
        self.front@
    }

    // The composition's own clauses.
    pub closed spec fn own(self) -> Seq<EClause> {
        self.rest@
    }

    pub fn new(front: &'a Vec<EClause>, rest: &'a Vec<EClause>) -> (db: EDb<'a>)
        ensures
            db.ahead() == front@,
            db.own() == rest@,
    {
        EDb { front, rest, total: total_of(front.len(), rest.len()) }
    }

    pub fn len(&self) -> (n: usize)
        ensures
            n == self@.len(),
    {
        proof {
            use_type_invariant(self);
        }
        self.total
    }

    pub fn ahead_len(&self) -> (n: usize)
        ensures
            n == self.ahead().len(),
    {
        self.front.len()
    }

    pub fn at(&self, i: usize) -> (c: &EClause)
        requires
            i < self@.len(),
        ensures
            *c == self@[i as int],
    {
        if i < self.front.len() {
            &self.front[i]
        } else {
            &self.rest[i - self.front.len()]
        }
    }
}

} // verus!
