use super::common::*;
use super::inventories::Guideline;
// The ruled spelling of prohibitions + denials (corpus.md Prohibitions; spec Decisions): each of these
// compiles + certifies, yet states less than its passage or reads to a clinician as the other of the two,
// so no later check can tell. A text = its sentences, whatever its line breaks.
fn unruled(ace: &str) -> Option<&'static str> {
    let words = ace.split_whitespace().collect::<Vec<_>>().join(" ");
    words
        .to_lowercase()
        .split_inclusive(['.', '?'])
        .find_map(form)
}
fn form(sentence: &str) -> Option<&'static str> {
    if sentence.contains("it is not recommended that ") {
        return Some("it is not recommended that");
    }
    let every = sentence.split_once("it is false that every ");
    if every.is_some_and(|(_, rest)| rest.contains(" should ")) {
        return Some("it is false that every … should");
    }
    // `avoid` as the action itself, an adverb before it included; not a later verb (`should help … avoid`).
    sentence.split(" should ").skip(1).find_map(|after| {
        let mut verb = after.split(' ').skip_while(|w| w.ends_with("ly"));
        match verb.next()?.trim_end_matches('.') {
            "not" => Some("should not"),
            "avoid" => Some("should avoid"),
            _ => None,
        }
    })
}
pub(super) fn check(g: &Guideline, id: &str) -> Result {
    unruled(&corpus_text(&g.ace(id), "wording")?).map_or(Ok(()), |form| {
        let detail = format!("{id}: `{form}` is no ruled form of a prohibition or a denial");
        Err(violation("wording", detail))
    })
}

#[cfg(test)]
mod tests {
    use super::unruled;

    #[test]
    fn each_unruled_form_is_named() {
        for (ace, form) in [
            (
                "The clinician should not prescribe an opioid.",
                "should not",
            ),
            (
                "If there is a nurse then the nurse should\nnot wait.",
                "should not",
            ),
            (
                "It is not recommended that a clinician waits.",
                "it is not recommended that",
            ),
            (
                "It is false that every clinician should wait.",
                "it is false that every … should",
            ),
            ("A nurse should especially avoid a drug.", "should avoid"),
        ] {
            assert_eq!(unruled(ace), Some(form), "{ace}");
        }
        for ace in [
            "It is recommended that the clinician does not prescribe an opioid.",
            "If there is a clinician then it is false that the clinician should wait.",
            "It is false that every clinician waits. A nurse should wait.",
            "A nurse should wait. A clinician avoids a drug.",
            "A nurse should help a patient avoid a risk.",
        ] {
            assert_eq!(unruled(ace), None, "{ace}");
        }
    }
}
