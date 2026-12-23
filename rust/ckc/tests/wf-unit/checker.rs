use super::{EAsk, EMcInput, EWfOutcome, call, load};

pub type Files = Vec<Vec<u8>>;

// Keep every byte, including an unexpected stdout payload or a second diagnostic.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Outcome {
    Verified(usize),
    Admitted,
    Refused(u8, Vec<u8>, Vec<u8>),
    Indeterminate(u8, Vec<u8>, Vec<u8>),
    Query(u8, Vec<u8>, Vec<u8>),
    Document(usize),
    Fact(usize),
}

pub fn observe(o: EWfOutcome) -> Outcome {
    match o {
        EWfOutcome::Verified(n) => Outcome::Verified(n),
        EWfOutcome::Admitted => Outcome::Admitted,
        EWfOutcome::Refused(x) => Outcome::Refused(x.rc, x.out, x.err),
        EWfOutcome::Indeterminate(x) => Outcome::Indeterminate(x.rc, x.out, x.err),
        EWfOutcome::Input(EMcInput::Query(x)) => Outcome::Query(x.rc, x.out, x.err),
        EWfOutcome::Input(EMcInput::Document(i)) => Outcome::Document(i),
        EWfOutcome::Input(EMcInput::Fact(i)) => Outcome::Fact(i),
    }
}

pub fn open(docs: &Files) -> Result<impl FnMut(&Files, &Files, &EAsk) -> Outcome + use<>, Outcome> {
    let mut state = Some(load(docs).map_err(observe)?);
    Ok(move |patients: &Files, facts: &Files, ask: &EAsk| {
        let (next, result) = call(state.take().unwrap(), patients, facts, ask);
        state = Some(next);
        observe(result)
    })
}

pub fn refused(detail: &str) -> Outcome {
    Outcome::Refused(
        1,
        vec![],
        format!("ace_to_pl_error(proof,{detail}).\n").into_bytes(),
    )
}

pub fn indeterminate(detail: &str) -> Outcome {
    Outcome::Indeterminate(
        3,
        vec![],
        format!("ace_to_pl_error(indeterminate,{detail}).\n").into_bytes(),
    )
}
