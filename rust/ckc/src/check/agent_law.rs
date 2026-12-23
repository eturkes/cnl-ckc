use super::common::*;
use std::path::Path;
// Repository law a tool decides (.agent/law/late.md `Engineering`: deterministic checks own
// each rule a tool can decide): local + generated paths stay ignored, the spec is the sole
// `@` import, every deferred row states its acceptance check, rule globs are quoted,
// operational text names no machine path, instruction text spells its signs in one token each,
// human docs carry no filler word, one queue entry is in progress at a time.
const IGNORED: [&str; 5] = [
    "/CLAUDE.local.md",
    "/.scratch/",
    "/.release/",
    "/.toolchain/",
    "rust/target/",
];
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
    let ignore = corpus_text(Path::new(".gitignore"), "agent-law")?;
    for want in IGNORED {
        if !ignore.lines().any(|l| l == want) {
            return Err(law(format!(".gitignore lacks {want}")));
        }
    }
    let claude = corpus_text(Path::new("CLAUDE.md"), "agent-law")?;
    let imports = claude.lines().filter(|l| l.starts_with('@')).count();
    if claude.lines().next() != Some("@.agent/spec.md") || imports != 1 {
        return Err(law(
            "CLAUDE.md: line 1 must be the sole import `@.agent/spec.md`".into(),
        ));
    }
    let deferred = corpus_text(Path::new(".agent/deferred.md"), "agent-law")?;
    for row in deferred.lines().filter(|l| l.starts_with("- ")) {
        if !row.contains(" Accept: ") {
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
        let mut fences = 0;
        for line in text.lines() {
            if line == "---" {
                fences += 1;
                if fences == 2 {
                    break;
                }
            } else if fences == 1
                && let Some(glob) = line.strip_prefix("  - ")
                && !(glob.len() >= 2 && glob.starts_with('"') && glob.ends_with('"'))
            {
                return Err(law(format!("{name}: unquoted paths: glob {glob}")));
            }
        }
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
