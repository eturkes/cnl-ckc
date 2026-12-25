// Contract vbd L1–L3 + L5. Differential byte census of word_rows (including the six
// countermodels), digest framing + manifest codec. No environment variables.
use crate::{EBundle, ESrc, contract::*};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Rule {
    Law,
    SplitHyphens,
    Singular,
    ExactCase,
    PrepositionToo,
    PrepositionAlone,
    InFileOrder,
    EveryNotice,
}

// Enumerate spans, not tokens: a single ACE spelling can bind several overlapping
// lemmas. Look outward at *both* edges, then invert the inflections on the span.
fn spells(ace: &[u8], word: &[u8], rule: Rule) -> bool {
    let matches = |a: &[u8], b: &[u8]| {
        if rule == Rule::ExactCase {
            a == b
        } else {
            a.eq_ignore_ascii_case(b)
        }
    };
    let crosses = |a: Option<&u8>, b: Option<&u8>| {
        a.is_some_and(u8::is_ascii_alphanumeric)
            || (rule != Rule::SplitHyphens
                && a == Some(&b'-')
                && b.is_some_and(u8::is_ascii_alphanumeric))
    };
    for start in 0..=ace.len() {
        let mut before = ace[..start].iter().rev();
        if crosses(before.next(), before.next()) {
            continue;
        }
        for extra in 0..=3 {
            let end = start + word.len() + extra;
            if end > ace.len() {
                break;
            }
            let mut after = ace[end..].iter();
            if crosses(after.next(), after.next()) {
                continue;
            }
            let span = &ace[start..end];
            let (base, ending) = span.split_at(word.len());
            let twice = word.last().map(|b| [&[*b][..], b"ed"].concat());
            let hard = word.last().is_some_and(|b| b.eq_ignore_ascii_case(&b'c'));
            if matches(base, word)
                && (ending.is_empty()
                    || (rule != Rule::Singular
                        && ([&b"s"[..], b"es", b"d", b"ed"]
                            .iter()
                            .any(|e| matches(ending, e))
                            || twice.is_some_and(|e| matches(ending, &e))
                            || (hard && matches(ending, b"ked")))))
            {
                return true;
            }
            if rule != Rule::Singular
                && span.len() >= 3
                && (matches(&span[span.len() - 3..], b"ies")
                    || matches(&span[span.len() - 3..], b"ied"))
                && matches(&[&span[..span.len() - 3], b"y"].concat(), word)
            {
                return true;
            }
        }
    }
    false
}

fn reference(table: &[u8], doc: &[u8], ace: &[u8], rule: Rule) -> Vec<u8> {
    // Structural malformation here = comment, incomplete line or field count.
    // Vocabulary grammar (closed values, lemma validity, etc.) is a separate gate.
    let mut rows = Vec::new();
    for part in table.split_inclusive(|&b| b == b'\n') {
        let Some(line) = part.strip_suffix(b"\n") else {
            continue;
        };
        if line.starts_with(b"#") {
            continue;
        }
        let fields: Vec<_> = line.split(|&b| b == b'\t').collect();
        let [kind, word, value] = fields.as_slice() else {
            continue;
        };
        let own = match *kind {
            b"superseded" => false,
            b"supersession" => *word == doc || rule == Rule::EveryNotice,
            b"spacing" | b"window" => match rule {
                Rule::PrepositionAlone => spells(ace, word, rule),
                Rule::PrepositionToo => spells(ace, word, rule) && spells(ace, value, rule),
                _ => spells(ace, value, rule),
            },
            _ => spells(ace, word, rule),
        };
        if own {
            rows.push(line);
        }
    }
    if rule != Rule::InFileOrder {
        rows.sort_unstable();
    }
    rows.join(&b'\n')
}

#[track_caller]
fn compare(table: &[u8], doc: &[u8], ace: &[u8]) {
    assert_eq!(
        check_word_rows(table, doc, ace),
        reference(table, doc, ace, Rule::Law),
        "table={table:?} doc={doc:?} ace={ace:?}"
    );
}

const HEADER: &str = "# format: kind\tlemma\tvalue\n";
const KINDS: [(&str, &str); 17] = [
    ("unit", "day"),
    ("relation", "duration"),
    ("spacing", "interval"),
    ("window", "frame"),
    ("frequency", "period"),
    ("approximation", "about"),
    ("range", "minimum"),
    ("strength", "conditional"),
    ("evidence", "very_low"),
    ("preference", "preferred"),
    ("alternative", "alternative"),
    ("qualifier", "focus"),
    ("scope", "alpha"),
    ("exclusion", "scope"),
    ("supersession", "20240229 https://example.org/ A source"),
    ("superseded", "20240101 https://example.org/ Another source"),
    ("judgment", "clinician"),
];

#[test]
fn l2_l3_kinds_forms_and_edges() {
    for lemma in [
        "likely",
        "likely--now",
        "likely_now",
        "opioid-therapy",
        "-start",
        "end-",
        "9a2",
        "Y",
        "Try",
        "mimic",
        "C",
        "café",
        "ÅBc",
        "1",
        "a",
    ] {
        let mut first = lemma.to_string();
        if let Some(s) = first.get_mut(..1) {
            s.make_ascii_uppercase();
        }
        let mut spellings = vec![
            lemma.to_string(),
            first,
            lemma.to_ascii_uppercase(),
            format!("{lemma}s"),
            format!("{lemma}es"),
            format!("{lemma}d"),
            format!("{lemma}ed"),
            format!("{lemma}{}ed", lemma.chars().last().unwrap()),
        ];
        if let Some(stem) = lemma.strip_suffix(['y', 'Y']) {
            spellings.push(format!("{stem}ies"));
            spellings.push(format!("{stem}ied"));
        }
        spellings.push(format!("{lemma}ked"));
        for (kind, value) in KINDS {
            let table = format!("{HEADER}{kind}\t{lemma}\t{value}\n");
            for form in &spellings {
                for ace in [
                    form.clone(),
                    format!("{form} {form}"),
                    format!("({form})."),
                    format!("{form}-therapy"),
                    format!("long-{form}"),
                    format!("9{form}"),
                    format!("{form}2"),
                    format!("a--{form}--b"),
                    format!("{form} {value}s"),
                    format!("{value}\n{form}"),
                    value.to_string(),
                ] {
                    compare(table.as_bytes(), b"doc", ace.as_bytes());
                }
            }
            compare(table.as_bytes(), lemma.as_bytes(), b"");
        }
    }
    for byte in 0..=255 {
        for text in [[byte, b'x', byte], [byte, b'-', b'x'], [b'x', b'-', byte]] {
            compare(b"unit\tx\tday\n", b"d", &text);
        }
    }
}

#[test]
fn l2_row_permutations_and_malformed_bytes() {
    // All orders of a mixed bag; all 16 kinds also occur in each position.
    let mut rows: Vec<_> = KINDS
        .iter()
        .map(|(k, v)| format!("{k}\t{k}\t{v}\n"))
        .collect();
    let text = KINDS.map(|(kind, _)| kind).join(" ") + " interval frame";
    for _ in 0..rows.len() {
        rows.rotate_left(1);
        compare(
            format!("{HEADER}{}", rows.concat()).as_bytes(),
            b"supersession",
            text.as_bytes(),
        );
    }
    fn permutations(rows: &mut [String], n: usize) {
        if n == rows.len() {
            let table = rows.concat();
            for ace in [
                b"unit relation spacing interval".as_slice(),
                b"frame window frequency",
                b"",
                b"window spacing",
            ] {
                compare(table.as_bytes(), b"x", ace);
            }
        } else {
            for i in n..rows.len() {
                rows.swap(n, i);
                permutations(rows, n + 1);
                rows.swap(n, i);
            }
        }
    }
    permutations(&mut rows[..5], 0);
    for table in [
        b"".as_slice(),
        HEADER.as_bytes(),
        b"x\n\n#comment\tx\ta\nunit\tx\nunit\tx\tday\tmore\n",
        b"unit\tx\tday",
        b"unit\tx\tday\nunit\tx\tyear",
        b"unit\tx\tday\nunit\tx\tday\n",
        b"unit\t\t\n\t\t\n?\tx\t\xff\nunit\t\xfe\tyear\n",
        b"supersession\tx\tvalue\nsupersession\tX\tvalue\nsuperseded\tx\tvalue\n",
    ] {
        for ace in [b"".as_slice(), b"x", b"\xfe\0x\xff", b"lemma", b"s"] {
            compare(table, b"x", ace);
        }
    }
}

#[test]
fn l3_overlapping_words_and_reference_plants() {
    for word in ["likely--now", "likely_now"] {
        let table = format!("qualifier\tlikely\tfocus\nqualifier\t{word}\tforce");
        assert_eq!(
            check_word_rows(format!("{table}\n").as_bytes(), b"d", word.as_bytes()),
            table.as_bytes()
        );
    }
    let table = b"unit\topioid\tday\nqualifier\tlikely\tfocus\nexclusion\tapply\tscope\nwindow\tin\tframe\nspacing\tevery\tinterval\nsupersession\tother\t20240101 https://example.org/ Title\n";
    let ace = b"opioid-therapy LIKELY applies in intervals";
    let law = b"exclusion\tapply\tscope\nqualifier\tlikely\tfocus\nspacing\tevery\tinterval";
    assert_eq!(reference(table, b"doc", ace, Rule::Law), law);
    for plant in [
        Rule::SplitHyphens,
        Rule::Singular,
        Rule::ExactCase,
        Rule::PrepositionToo,
        Rule::PrepositionAlone,
        Rule::InFileOrder,
        Rule::EveryNotice,
    ] {
        assert_ne!(
            reference(table, b"doc", ace, plant),
            law,
            "surviving plant {plant:?}"
        );
    }
    assert_eq!(check_word_rows(table, b"doc", ace), law);
}

#[test]
fn l1_l5_block_and_codec() {
    let [a, b, c, d, e] = ['a', 'b', 'c', 'd', 'e'].map(|ch| ch.to_string().repeat(64));
    let row = EBundle {
        docid: b"doc".to_vec(),
        ace: a.clone().into_bytes(),
        cov: b.clone().into_bytes(),
        pay: c.clone().into_bytes(),
        voc: d.clone().into_bytes(),
        review: e.clone().into_bytes(),
    };
    let block = format!("bundle v3 doc\nace {a}\ncoverage {b}\npayload {c}\nwords {d}\n");
    assert_eq!(check_bundle_block(&row), block.as_bytes());
    let head = "# format: docid<TAB>ace_sha256<TAB>coverage_row_sha256<TAB>region_payload_sha256<TAB>word_rows_sha256<TAB>review_sha256\n# bundle v3; review_sha256 = sha256 of the labeled component-digest block; regenerate: ckc review-manifest <id>; do not edit.\n";
    let expected = format!("{head}doc\t{a}\t{b}\t{c}\t{d}\t{e}\n");
    assert_eq!(check_print_manifest(&vec![row]), expected.as_bytes());
    let (rows, err) = check_parse_manifest(&ESrc::Bytes(expected.into_bytes()), b"p");
    assert_eq!(err, None);
    assert_eq!(rows.len(), 1);
    assert_eq!(check_bundle_block(&rows[0]), block.as_bytes());
    assert_eq!(rows[0].review, e.as_bytes());
}
