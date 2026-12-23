use ckc_spec::model::*;
use ckc_spec::term::Term;
use vstd::prelude::*;

verus! {

pub proof fn lemma_apply_all_len(ts: Seq<Term>, th: Map<nat, Term>)
    ensures
        apply_all(ts, th).len() == ts.len(),
    decreases ts.len(),
{
    if ts.len() > 0 {
        lemma_apply_all_len(ts.drop_first(), th);
    }
}

// A valuation keeps a built-in's name + arity.
pub proof fn lemma_builtin_apply(l: Term, th: Map<nat, Term>)
    requires
        builtin(l),
    ensures
        builtin(apply(l, th)),
{
    if let Term::Comp(_, args) = l {
        lemma_apply_all_len(args, th);
    }
}

} // verus!
