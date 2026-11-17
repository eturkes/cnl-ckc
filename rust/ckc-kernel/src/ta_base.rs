use ckc_spec::ta::*;
use ckc_spec::term::Term;
use vstd::prelude::*;

verus! {

// Spike names over the production definitions + the spike helpers ta.rs leaves out.
pub type Atom = Term;

pub type Program = GProgram;

pub open spec fn immediate(p: Program, m: Set<Atom>, x: Set<Atom>) -> Set<Atom> {
    p.atoms.filter(
        |a: Atom|
            exists|i: int|
                0 <= i < p.rules.len() && p.rules[i].head == a && retained(p.rules[i], m)
                    && p.rules[i].positive.subset_of(x),
    )
}

pub open spec fn founded(p: Program, m: Set<Atom>, level: spec_fn(Atom) -> nat) -> bool {
    forall|a: Atom|
        m.contains(a) ==> exists|i: int|
            0 <= i < p.rules.len() && p.rules[i].head == a && retained(p.rules[i], m)
                && p.rules[i].positive.subset_of(m) && forall|b: Atom|
                p.rules[i].positive.contains(b) ==> level(b) < level(a)
}

} // verus!
