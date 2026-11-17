use ckc_spec::model::*;
use ckc_spec::mp::*;
use ckc_spec::replay::*;
use vstd::prelude::*;

verus! {

// Contract mp (staged core): the kernel rows behind `contract::mp_*`.
// Seed (rust.md kernel unit flow): each `assert(false)` = one open obligation.
pub fn model_check_impl(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    model: &Vec<Vec<u8>>,
    cert: &EMcCertificate,
) -> (r: Result<EOut, EMcInput>)
    ensures
        r matches Result::Ok(o) ==> d2_row(o@) && (o.rc == 0 ==> model_check_verified(
            bytes_seq(docs@),
            bytes_seq(facts@),
            patient as nat,
            identity@,
            bytes_seq(model@),
            cert@,
            o@,
        )),
{
    proof {
        assert(false);
    }
    Result::Err(EMcInput::Document(0))
}

pub fn model_impl(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    model: &Vec<Vec<u8>>,
    cert: &EMcCertificate,
) -> (r: Result<EOut, EMcInput>)
    ensures
        r matches Result::Ok(o) ==> d2_row(o@) && (o.rc == 0 ==> model_verified(
            bytes_seq(docs@),
            bytes_seq(facts@),
            patient as nat,
            identity@,
            bytes_seq(model@),
            cert@,
            o@,
        )),
{
    proof {
        assert(false);
    }
    Result::Err(EMcInput::Document(0))
}

pub fn answer_impl(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    slice: &Vec<usize>,
    model: &Vec<Vec<u8>>,
    cert: &EMcCertificate,
    query: &ESrc,
    qsha: &[u8],
) -> (r: Result<EOut, EMcInput>)
    ensures
        r matches Result::Ok(o) ==> d2_row(o@) && (o.rc == 0 ==> answers_verified(
            bytes_seq(docs@),
            bytes_seq(facts@),
            patient as nat,
            identity@,
            slice_set(slice@),
            bytes_seq(model@),
            cert@,
            query@,
            qsha@,
            o@,
        )),
{
    proof {
        assert(false);
    }
    Result::Err(EMcInput::Document(0))
}

pub fn indeterminate_impl(k: &EResource) -> (o: EOut)
    ensures
        o@ == mp_out(MpOutcome::Indeterminate(k@)),
{
    proof {
        assert(false);
    }
    EOut { rc: 3, out: Vec::new(), err: Vec::new() }
}

pub fn producer_impl(k: &EProducerKind) -> (o: EOut)
    ensures
        o@ == mp_out(MpOutcome::Producer(k@)),
{
    proof {
        assert(false);
    }
    EOut { rc: 3, out: Vec::new(), err: Vec::new() }
}

} // verus!
