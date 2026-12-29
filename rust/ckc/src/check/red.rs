use super::common::*;
use super::front::{Arg, Front, Program, ace};
use super::inventories::RedProbe;
use super::memo::Sample;
use std::path::Path;
// c1 D5 + D11: argv = `[question] <tree> <id> <vocabulary|-> <ulex|->` from the
// `<probe>.vocabulary.tsv` + `<probe>.ulex` sidecars (`<stem>--query-…` = question
// mode); a `<probe>.argv` sidecar names the whole tail (`@TREE@`, `@ID@`, `@TABLE@`,
// `@ULEX@` = the stage, the id and the sidecar paths) so every argv shape is pinnable.
pub(super) fn args(probe: &Path, id: &str) -> Result<Vec<Arg>> {
    let table = probe.with_extension("vocabulary.tsv");
    let forced = probe.with_extension("argv");
    let lexicon = probe.with_extension("ulex");
    if forced.is_file() {
        // One line, one space between words: what the file shows is the argv.
        let tail = text(&forced, "red-probe")?;
        let words = tail.strip_suffix('\n').unwrap_or_default().split(' ');
        if words
            .clone()
            .any(|w| w.is_empty() || w.contains(char::is_whitespace))
        {
            let detail = format!("argv is not one space-separated line: {}", show(&forced));
            return Err(violation("red-probe", detail));
        }
        return Ok(words
            .map(|t| match t {
                "@TREE@" => Arg::Tree,
                "@ID@" => Arg::word(id),
                "@TABLE@" => Arg::File(table.clone()),
                "@ULEX@" => Arg::File(lexicon.clone()),
                other => Arg::word(other),
            })
            .collect());
    }
    let mut args = if name(probe).contains("--query-") {
        vec![Arg::word("question")]
    } else {
        vec![]
    };
    args.extend([
        Arg::Tree,
        Arg::word(id),
        Arg::slot(table.is_file().then_some(&*table)),
        Arg::slot(lexicon.is_file().then_some(&*lexicon)),
    ]);
    Ok(args)
}
pub(super) fn run(front: &Front, probe: &RedProbe) -> Result {
    let n = name(&probe.path);
    let input = ace(&probe.path, "red-probe")?;
    let args = args(&probe.path, "red-probe")?;
    let out = front.bounded(
        Program::Compiler,
        &args,
        &input,
        &format!("red-probe {n}"),
        Sample::Fresh,
    )?;
    if out.rc != probe.rc {
        return Err(violation(
            "red-exit",
            format!("status {} for probe: {n}", out.rc),
        ));
    }
    if !out.out.is_empty() {
        return Err(violation(
            "red-stdout",
            format!("non-empty stdout for probe: {n}"),
        ));
    }
    if out.err.iter().filter(|b| **b == b'\n').count() != 1 || !out.err.ends_with(b"\n") {
        return Err(violation(
            "red-stderr",
            format!("stderr is not one LF line for probe: {n}"),
        ));
    }
    let pin = probe.path.with_extension("expect");
    if !pin.is_file() {
        return Err(violation(
            "red-expect",
            format!("missing expect pin for probe: {n}"),
        ));
    }
    if out.err != read(&pin, "red-expect")? {
        return Err(violation(
            "red-expect",
            format!("stderr differs from expect pin for probe: {n}"),
        ));
    }
    let stderr = String::from_utf8_lossy(&out.err);
    if !stderr.starts_with(&format!("ace_to_pl_error({},", probe.class)) {
        return Err(violation(
            "red-class",
            format!("stderr class mismatch for probe: {n}"),
        ));
    }
    if !stderr.ends_with(").\n") {
        return Err(violation(
            "red-stderr",
            format!("stderr lacks canonical term suffix for probe: {n}"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forced_argv_is_one_line_of_single_spaces() {
        let dir = std::env::temp_dir().join(format!("ckc-red-argv-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let probe = dir.join("x.ace");
        let accepted = |tail: &str| {
            std::fs::write(probe.with_extension("argv"), tail).unwrap();
            args(&probe, "red-probe").is_ok()
        };
        assert!(accepted("v1 @TREE@ red-probe - -\n"));
        for tail in [
            "v1\n@TREE@ red-probe - -\n",
            "v1\t@TREE@ red-probe - -\n",
            "v1  @TREE@ red-probe - -\n",
            "v1 @TREE@ red-probe - - \n",
            "v1 @TREE@ red-probe - -",
            "\n",
            "",
        ] {
            assert!(!accepted(tail), "{tail:?}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
