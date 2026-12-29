use super::common::*;
use super::front::{Arg, Front, Program, ace};
use super::memo::Sample;
use super::red;
use std::path::Path;
// q12 P4: a green probe compiles under the docid of its stem (red-probe sidecars)
// to exactly its `.expect` pin, which the kernel reader accepts; c1 P4: its optional
// `.proof.expect` pin = the proof-mode payload of the same argv + `proof`.
// Ok(true) = the proof lane ran too.
pub(super) fn run(front: &Front, probe: &Path) -> Result<bool> {
    let n = name(probe);
    let input = ace(probe, "green-probe")?;
    let id = n.strip_suffix(".ace").unwrap_or(&n);
    let mut args = red::args(probe, id)?;
    let out = front.bounded(
        Program::Compiler,
        &args,
        &input,
        &format!("green-probe {n}"),
        Sample::Fresh,
    )?;
    if out.rc != 0 || !out.err.is_empty() {
        return Err(violation(
            "green-exit",
            format!("status {} for probe: {n}", out.rc),
        ));
    }
    if out.out != read(&probe.with_extension("expect"), "green-expect")? {
        return Err(violation(
            "green-expect",
            format!("stdout differs from expect pin for probe: {n}"),
        ));
    }
    if !matches!(
        ckc_kernel::contract::v1_check(&out.out),
        ckc_kernel::EV1Verdict::Ok
    ) {
        return Err(violation(
            "green-check",
            format!("kernel reader rejects probe output: {n}"),
        ));
    }
    let pin = probe.with_extension("proof.expect");
    if !pin.is_file() {
        return Ok(false);
    }
    args.push(Arg::word("proof"));
    let proof = front.bounded(
        Program::Compiler,
        &args,
        &input,
        &format!("green-probe {n} proof"),
        Sample::Fresh,
    )?;
    if proof.rc != 0 || !proof.err.is_empty() {
        return Err(violation(
            "green-exit",
            format!("status {} for proof probe: {n}", proof.rc),
        ));
    }
    if proof.out != read(&pin, "green-expect")? {
        return Err(violation(
            "green-expect",
            format!("stdout differs from proof pin for probe: {n}"),
        ));
    }
    Ok(true)
}
