use super::common::*;
use std::path::Path;
use std::process::Command;
// Repository law a tool decides (.agent/law/late.md `Engineering`: deterministic checks own
// each rule a tool can decide): local + generated paths stay ignored, the spec is the sole
// `@` import, every deferred row states its acceptance check, a rule's header is one its loader
// reads, operational text names no machine path, instruction text spells its signs in one token each,
// human docs + command help carry no filler word, one queue entry is in progress at a time.
const IGNORED: [&str; 7] = [
    "CLAUDE.local.md",
    ".scratch/",
    ".release/",
    ".drafts/",
    ".toolchain/",
    "dist/",
    "rust/target/",
];
// The first of them that git would track, by its own reading of the whole file: a later `!` line
// takes an earlier one back. The machine's own ignore list counts for nothing. A directory is asked
// as itself: a pattern for one file in it answers for that file alone.
fn tracked() -> Result<Option<&'static str>> {
    let bare = ["-c", "core.excludesFile=/dev/null"];
    for path in IGNORED {
        let asked = Command::new("git")
            .args(bare)
            .args(["check-ignore", "--no-index", "-q", path])
            .status()
            .map_err(|_| fail("git", "not executable: git"))?;
        match asked.code() {
            Some(0) => {}
            Some(1) => return Ok(Some(path)),
            _ => return Err(fail("git", format!("check-ignore failed: {path}"))),
        }
    }
    Ok(None)
}
// `@path` outside a code span imports a file wherever it stands.
fn imports(line: &str) -> usize {
    let prose = line.split('`').step_by(2);
    let words = prose.flat_map(|p| p.split(|c: char| c.is_whitespace() || "(,;".contains(c)));
    words.filter(|w| w.len() > 1 && w.starts_with('@')).count()
}
// A rule file opens bare or with `---`, `paths:`, its quoted globs, `---`: the one header shape the
// loader is known to read here, so that no rule stays unloaded over its YAML.
fn header(text: &str) -> std::result::Result<(), String> {
    let mut lines = text.lines();
    if lines.next() != Some("---") {
        return Ok(());
    }
    if lines.next() != Some("paths:") {
        return Err("header without `paths:` on its second line".into());
    }
    for (globs, line) in lines.enumerate() {
        if line == "---" && globs > 0 {
            return Ok(());
        }
        let glob = line.trim_start().strip_prefix("- ").unwrap_or(line);
        let inner = glob.strip_prefix('"').and_then(|g| g.strip_suffix('"'));
        if inner.is_none_or(|g| g.is_empty() || g.contains(['"', '\\'])) {
            return Err(format!("unquoted paths: glob {glob}"));
        }
        if !line.starts_with("  - ") {
            return Err(format!("header line {line}"));
        }
    }
    Err("header that never ends".into())
}
// A machine path opens a word (line start, space, quote, bracket, `=`), unlike a URL's
// `…/home/…` path segment.
fn machine_path(line: &str) -> bool {
    line.match_indices("/home/").any(|(i, _)| {
        line[..i]
            .chars()
            .next_back()
            .is_none_or(|c| c.is_whitespace() || "`'\"(=<[".contains(c))
    })
}
// `.claude/rules/ops.md` Notation: a sign + its one-token spelling. A backtick span + a `>` line
// quote, so they keep the source's bytes.
const SIGNS: [(char, &str); 4] = [('⇒', "→"), ('≥', ">="), ('≤', "<="), ('≈', "~")];
fn costly_sign(line: &str) -> Option<String> {
    let prose = |c| !line.starts_with('>') && line.split('`').step_by(2).any(|p| p.contains(c));
    let (sign, plain) = SIGNS.into_iter().find(|&(c, _)| prose(c))?;
    Some(format!("sign {sign} (write {plain})"))
}
// `CLAUDE.md` `Authoring`: what a human-facing text cuts.
const FILLER: [&str; 4] = ["simply", "robust", "seamlessly", "leverage"];
fn filler(line: &str) -> Option<String> {
    let has = |w: &&str| {
        line.split(|c: char| !c.is_alphanumeric())
            .any(|part| part.eq_ignore_ascii_case(w))
    };
    let word = FILLER.into_iter().find(has)?;
    Some(format!("filler word {word}"))
}
fn scan(paths: &[String], defect: impl Fn(&str) -> Option<String>) -> Result {
    for path in paths {
        let text = corpus_text(Path::new(path), "agent-law")?;
        for (n, line) in text.lines().enumerate() {
            if let Some(why) = defect(line) {
                return Err(law(format!("{path}:{}: {why}", n + 1)));
            }
        }
    }
    Ok(())
}
fn law(detail: String) -> Failure {
    violation("agent-law", detail)
}
pub(super) fn check() -> Result {
    if let Some(path) = tracked()? {
        return Err(law(format!(".gitignore does not ignore {path}")));
    }
    let claude = corpus_text(Path::new("CLAUDE.md"), "agent-law")?;
    let imported: usize = claude.lines().map(imports).sum();
    if claude.lines().next() != Some("@.agent/spec.md") || imported != 1 {
        return Err(law(
            "CLAUDE.md: line 1 must be the sole import `@.agent/spec.md`".into(),
        ));
    }
    let deferred = corpus_text(Path::new(".agent/deferred.md"), "agent-law")?;
    for row in deferred.lines().filter(|l| l.starts_with("- ")) {
        let check = row.split_once(" Accept: ").map(|(_, check)| check.trim());
        if check.is_none_or(str::is_empty) {
            let head: String = row.chars().take(60).collect();
            return Err(law(format!(
                ".agent/deferred.md row without `Accept:`: {head}"
            )));
        }
    }
    let mut instruction: Vec<String> = ["CLAUDE.md", ".agent/spec.md", ".agent/deferred.md"]
        .map(String::from)
        .into();
    // The phase + design law CLAUDE.md sends its reader to, the teammate roles.
    for dir in [".agent/law", ".claude/agents"] {
        for file in entries(Path::new(dir), "agent-law")? {
            instruction.push(show(&file));
        }
    }
    for rule in entries(Path::new(".claude/rules"), "agent-law")? {
        let name = show(&rule);
        if !name.ends_with(".md") {
            continue;
        }
        let text = corpus_text(&rule, "agent-law")?;
        header(&text).map_err(|why| law(format!("{name}: {why}")))?;
        instruction.push(name);
    }
    let mut human = vec!["README.md".to_owned(), "CITATION.cff".to_owned()];
    for doc in entries(Path::new("docs"), "agent-law")? {
        human.push(show(&doc));
    }
    for guideline in entries(Path::new("guidelines"), "agent-law")? {
        let readme = guideline.join("README.md");
        if readme.is_file() {
            human.push(show(&readme));
        }
    }
    let named = |l: &str| machine_path(l).then(|| "names a machine path".to_owned());
    scan(&instruction, named)?;
    scan(&["justfile".to_owned(), "README.md".to_owned()], named)?;
    scan(&instruction, costly_sign)?;
    // Command help: `just --list` shows the recipes' sentences, `ckc --help` the usage.
    human.extend(["justfile", "rust/ckc/src/lib.rs"].map(String::from));
    scan(&human, filler)?;
    let queue = corpus_text(Path::new(".agent/queue.md"), "agent-law")?;
    let active = queue
        .lines()
        .filter(|l| l.starts_with("- ") && l.trim_end().ends_with("| in-progress"))
        .count();
    if active > 1 {
        return Err(law(format!(
            ".agent/queue.md: {active} entries in progress (max 1)"
        )));
    }
    println!("ckc: agent-law ok");
    Ok(())
}
