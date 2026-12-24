use vstd::prelude::*;

struct PanickingDrop;

impl Drop for PanickingDrop {
    fn drop(&mut self) {
        panic!("unverified Drop panicked");
    }
}

verus! {

#[verifier::external_type_specification]
struct ExPanickingDrop(PanickingDrop);

fn claimed_no_unwind() -> PanickingDrop
    no_unwind
{
    Some(PanickingDrop).unwrap_or(PanickingDrop)
}

fn main()
    no_unwind
{
    let _ = claimed_no_unwind();
}

} // verus!
