// One draw produces paired validator/occurrence tables. Each includes
// the Flow boundaries by construction, not by the luck of the seed.
use super::{Answer, Mode, Plant, SMALL, Tree, oracle, prop};
use proptest::collection::vec;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Write;

const CASES: u32 = 8;
const FLOW: &[&str] = &[
    "first",
    "middle",
    "last",
    "adjacent",
    "ace order",
    "repeated",
    "last row",
    "two in row",
    "two rows",
    "mismatch + overlap",
    "both overlaps",
    "non-ASCII",
    "empty field",
    "trailing field",
    "long group",
    "absent",
    "drop",
    "late",
    "last error",
];

#[test]
fn validator() {
    differential(Mode::Validate);
}

#[test]
fn resolver() {
    differential(Mode::Resolve);
}

fn differential(mode: Mode) {
    let counts = RefCell::new(BTreeMap::from_iter(FLOW.iter().map(|&name| (name, 0usize))));
    let mark = |name, holds| {
        if holds {
            *counts.borrow_mut().get_mut(name).unwrap() += 1;
        }
    };
    prop::check(
        CASES,
        (vec(0u8..255, 6..12), 1usize..5, 21usize..50, 2usize..5),
        |(keys, pad, digits, width)| {
            let n = keys.len();
            let src = "éé".repeat(n);
            let word = "𐐀".repeat(width);
            let ace = "λ".repeat(pad) + &word.repeat(n);
            let tree = Tree::new(&src, &ace);
            let test = |label: &str, input: &str| {
                let predict = |plant| {
                    Answer::expected(mode, oracle::read(mode, input, &src, &ace, plant).as_ref())
                };
                let expected = predict(Plant::Clean);
                let actual = tree.invoke(mode, SMALL, input);
                if actual != expected {
                    eprintln!("{mode:?} {label}: {input:?}");
                    actual.compare(&expected, label);
                }
                let success = expected.rc == Some(0);
                assert_eq!(success, label == "valid", "{label}: generator");
                // Use the very same comparison against deliberately wrong oracles.
                let killed = |plant| actual != predict(plant);
                if success {
                    mark("drop", killed(Plant::DropLast));
                    mark("late", killed(Plant::LateInsertion));
                } else if label == "two rows" {
                    mark("last error", killed(Plant::LastError));
                }
            };
            let position = |start, ordinal| match mode {
                Mode::Validate => start,
                Mode::Resolve => ordinal + 1,
            };
            let prefix = "9".repeat(digits - 1);
            let a = format!("{prefix}7");
            let b = format!("{prefix}8");
            let ids = [&a[..], "0", &b[..]];
            let group = |i: usize| {
                if i < 3 {
                    i
                } else {
                    keys[i] as usize % ids.len()
                }
            };
            let mut order: Vec<_> = (1..n - 1).filter(|&i| i != 2).collect();
            order.sort_by_key(|&i| keys[i]);
            order.splice(..0, [2, n - 1, 0]);
            let mut rows = String::new();
            for i in 0..n {
                writeln!(
                    rows,
                    "{}\tsrc\t{}\téé",
                    ids[(group(i) + 1) % 3],
                    position(i * 2, i)
                )
                .unwrap();
            }
            for &i in &order {
                writeln!(
                    rows,
                    "{}\tace\t{}\t{word}",
                    ids[group(i)],
                    position(pad + i * width, i)
                )
                .unwrap();
            }
            test("valid", &rows);
            // A right-to-left insertion sees a sorted suffix. Count the actual
            // relative ranks of all elements with a nonempty suffix.
            for i in 0..n - 1 {
                let suffix = &order[i + 1..];
                let rank = suffix.iter().filter(|&&j| j < order[i]).count();
                mark("first", rank == 0);
                mark("middle", rank > 0 && rank < suffix.len());
                mark("last", rank == suffix.len());
            }
            let parsed = oracle::read(mode, &rows, &src, &ace, Plant::Clean).unwrap();
            mark(
                "adjacent",
                parsed.src.windows(2).any(|w| w[0].end == w[1].start),
            );
            mark("ace order", parsed.ace[0].group != parsed.src[0].group);
            let distinct: std::collections::BTreeSet<_> =
                parsed.ace.iter().map(|s| s.group).collect();
            mark("repeated", parsed.ace.len() > distinct.len());
            mark("non-ASCII", parsed.ace.iter().any(|s| !s.word.is_ascii()));
            mark("long group", distinct.iter().any(|g| g.len() > 20));

            let k = position(0, 0);
            let u = position(pad + width, 1);
            let dup_src = format!("0\tsrc\t{k}\téé\n");
            let dup_ace = format!("0\tace\t{u}\t{word}\n");
            let absent = format!("0\tsrc\t{}\téé\n", position(n * 2, n));
            let bad = format!("0\tsrc\t{k}\tz\n");
            let empty = format!("0\tace\t{u}\t\n");
            let extra = format!("0\tsrc\t{k}\téé\t\n");
            let both = format!("{dup_src}{dup_ace}");
            let mismatch = format!("{dup_src}5\tsrc\t{k}\téé\n");
            let multiple = format!("{bad}1\tace\t01\tx\n");
            for (class, tail) in [
                ("last row", &bad[..]),
                ("absent", &absent),
                ("empty field", &empty),
                ("trailing field", &extra),
                ("two in row", "00\tsrc\t+1\té\n"),
                ("two rows", &multiple),
                ("mismatch + overlap", &mismatch),
                ("both overlaps", &both),
            ] {
                test(class, &format!("{rows}{tail}"));
                mark(class, true);
            }
            test("zero bytes", "");
            test("empty body", "\n");
            test("missing LF", rows.strip_suffix('\n').unwrap());
            test("unpaired", &dup_ace);
            for tail in [
                &dup_src[..],
                &dup_ace,
                "\n",
                "\tsrc\t1\té\n",
                "0\tsrc\t\té\n",
                "0\t\t1\té\n",
                "0\tbad\t1\t\n",
                "0\tbad\t1\té\n",
                "-1\tsrc\t1\té\n",
                "-0\tsrc\t1\té\n",
                "０\tsrc\t1\té\n",
                "0\tsrc\t-1\té\n",
                "0\tsrc\t-0\té\n",
                "0\tsrc\t01\té\n",
                "0\tace\t١\tx\n",
                &format!("0\tace\t{a}\tx\n"),
                &format!("0\tsrc\t{k}\té\n"),
                &format!("0\tsrc\t{}\téé\n", position(n * 2 - 1, n + 1)),
                &format!("0\tsrc\t{}\tééé\n", position(1, 1)),
            ] {
                test("invalid row or overlap", &format!("{rows}{tail}"));
            }
            if mode == Mode::Resolve {
                test("occurrence zero", "0\tsrc\t0\té\n");
            }
            Ok(())
        },
    );
    let counts = counts.into_inner();
    eprintln!("{mode:?}, {CASES} generated families: {counts:?}");
    for (name, n) in counts {
        assert!(n >= CASES as usize, "{mode:?} {name}: {n}");
    }
}
