// Contract rsp P8 + P4: release + BagIt rows against release.rs, 200k-member wall bound. No variables.
use crate::contract::{dist_digest_lines, dist_tagmanifest_lines, release_manifest};
use ckc_spec::release::EMember;
use std::time::{Duration, Instant};

type Table = Vec<(Vec<u8>, Vec<u8>)>;

#[derive(Default)]
struct Case {
    compiler: Vec<u8>,
    lexicon: Vec<u8>,
    staged: Vec<EMember>,
    profiles: Table,
    urls: Table,
    labels: Table,
    tags: Vec<EMember>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Reading {
    Spec,
    StableTies,
    LastProfile,
    PreviousProfile,
}

// sort_members sorts the tail first; insert_member passes every equal path.
fn sorted<'a>(
    ms: impl DoubleEndedIterator<Item = &'a EMember>,
    reading: Reading,
) -> Vec<&'a EMember> {
    let mut out: Vec<&EMember> = vec![];
    for x in ms.rev() {
        let at = out
            .iter()
            .position(|y| x.path < y.path || (reading == Reading::StableTies && x.path == y.path));
        out.insert(at.unwrap_or(out.len()), x);
    }
    out
}

fn digests(ms: &[EMember], tags: bool) -> Vec<u8> {
    let listed = ms
        .iter()
        .filter(|m| !tags || m.path != b"tagmanifest-sha256.txt");
    let mut out = vec![];
    for m in sorted(listed, Reading::Spec) {
        out.extend(&m.sha);
        out.extend(b"  ");
        out.extend(&m.path);
        out.push(b'\n');
    }
    out
}

fn lookup<'a>(table: &'a Table, key: &[u8]) -> &'a [u8] {
    table.iter().find(|(k, _)| k == key).map_or(b"", |(_, v)| v)
}

fn gid_of(m: &EMember) -> &[u8] {
    m.path.split(|&b| b == b'/').nth(1).unwrap_or_default()
}

fn row(out: &mut Vec<u8>, fields: &[&[u8]]) {
    out.extend(fields.join(&b'\t'));
    out.push(b'\n');
}

fn meta(c: &Case) -> Vec<u8> {
    let mut out = b"meta\tschema\tv2\n".to_vec();
    row(&mut out, &[b"meta", b"compiler", &c.compiler]);
    row(&mut out, &[b"meta", b"base-lexicon", &c.lexicon]);
    out.extend(b"meta\tswipl\t11.0.4\n\
        meta\tverify\tsha256sum -c manifest-sha256.txt tagmanifest-sha256.txt\n\
        meta\treplay\tcompile: ckc compile <guideline-id>\n\
        meta\treplay\tcheck: ckc check\n\
        meta\treplay\tload: swipl -q -f none -F none -s data/guidelines/schema.pl -s data/guidelines/<guideline-id>/pl/<docid>.pl\n\
        meta\tgenerated\trelease-manifest.tsv\n\
        meta\tgenerated\tmanifest-sha256.txt\n\
        meta\tgenerated\ttagmanifest-sha256.txt\n");
    out
}

fn reference(c: &Case, reading: Reading) -> Vec<u8> {
    let mut profiles = c.profiles.clone();
    if reading == Reading::LastProfile {
        profiles.reverse();
    }
    let mut payload = vec![];
    let mut sources = vec![];
    for (i, m) in c.staged.iter().enumerate() {
        let gid = gid_of(m);
        let key = if reading == Reading::PreviousProfile && i > 0 {
            gid_of(&c.staged[i - 1])
        } else {
            gid
        };
        let profile = lookup(&profiles, key);
        if profile == b"restricted" {
            continue;
        }
        let path = [b"data/", m.path.as_slice()].concat();
        if profile == b"reconstructable"
            && m.path
                .starts_with(&[b"guidelines/", gid, b"/source/"].concat())
        {
            row(
                &mut sources,
                &[
                    b"source",
                    &path,
                    &m.sha,
                    m.size.to_string().as_bytes(),
                    lookup(&c.urls, gid),
                ],
            );
        } else {
            payload.push(EMember {
                path,
                sha: m.sha.clone(),
                size: m.size,
            });
        }
    }
    let mut out = meta(c);
    for m in sorted(payload.iter().chain(&c.tags), reading) {
        row(
            &mut out,
            &[b"member", &m.path, &m.sha, m.size.to_string().as_bytes()],
        );
    }
    out.extend(sources);
    for (id, class) in &c.labels {
        row(&mut out, &[b"label", id, class]);
    }
    out
}

impl Case {
    fn manifest(&self) -> Vec<u8> {
        release_manifest(
            &self.compiler,
            &self.lexicon,
            &self.staged,
            &self.profiles,
            &self.urls,
            &self.labels,
            &self.tags,
        )
    }

    #[track_caller]
    fn check(&self) -> Vec<u8> {
        let got = self.manifest();
        same("release_manifest", &got, &reference(self, Reading::Spec));
        for ms in [&self.staged, &self.tags] {
            same(
                "dist_digest_lines",
                &dist_digest_lines(ms),
                &digests(ms, false),
            );
            same(
                "dist_tagmanifest_lines",
                &dist_tagmanifest_lines(ms),
                &digests(ms, true),
            );
        }
        got
    }
}

#[track_caller]
fn same(name: &str, got: &[u8], want: &[u8]) {
    if got != want {
        let i = got.iter().zip(want).take_while(|(a, b)| a == b).count();
        let excerpt = |s: &[u8]| {
            s[i.saturating_sub(24)..s.len().min(i + 64)]
                .escape_ascii()
                .to_string()
        };
        panic!(
            "{name} byte {i}: got {}, want {}",
            excerpt(got),
            excerpt(want)
        );
    }
}

fn members(paths: &[&[u8]], start: usize) -> Vec<EMember> {
    paths
        .iter()
        .enumerate()
        .map(|(i, path)| {
            // A digest is unique, but not a monotone secondary key.
            let id = ((i + start) as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            EMember {
                path: path.to_vec(),
                sha: format!("{id:064x}").into_bytes(),
                size: [0, 9, 10, 99, 100, u64::MAX, u64::MAX - 1][i % 7],
            }
        })
        .collect()
}

fn shuffle<T>(xs: &mut [T], seed: &mut u32) {
    for i in (1..xs.len()).rev() {
        *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        xs.swap(i, (*seed >> 8) as usize % (i + 1));
    }
}

fn interleaved(n: usize) -> impl Iterator<Item = usize> {
    (0..n).map(move |i| if i % 2 == 0 { i / 2 } else { n - 1 - i / 2 })
}

#[test]
fn generated_orders() {
    let pool: &[&[u8]] = &[
        b"",
        b"a",
        b"a\0",
        b"a\x80",
        b"a\x7f",
        b"a/b",
        b"\xff",
        b"\x80",
        b"\0",
        b"\t\n",
        b"z",
        b"tagmanifest-sha256.txt",
    ];
    let mut seed = 0x5253_5008;
    for n in (0..=16).chain([31, 32, 33, 63, 64, 65, 127, 128, 129, 255, 256, 257]) {
        let mut paths: Vec<_> = pool.iter().copied().cycle().take(n).collect();
        paths.sort();
        let alternating = interleaved(n).map(|i| paths[i]).collect::<Vec<_>>();
        let descending = paths.iter().copied().rev().collect::<Vec<_>>();
        let mut mixed = paths.clone();
        shuffle(&mut mixed, &mut seed);
        for order in [paths, descending, alternating, mixed] {
            let mut c = Case {
                staged: members(&order, 0),
                ..Case::default()
            };
            c.check();
            c.tags = std::mem::take(&mut c.staged);
            c.check();
        }
    }
}

#[test]
fn equal_paths_in_one_half_and_across_halves() {
    for copies in [2, 3, 7, 16] {
        let mut paths: Vec<&[u8]> = vec![b"a"; copies];
        paths.extend(std::iter::repeat_n(b"z".as_slice(), copies));
        let split = interleaved(paths.len())
            .map(|i| paths[i])
            .collect::<Vec<_>>();
        for order in [paths, split] {
            let mut c = Case {
                staged: members(&order, 0),
                ..Case::default()
            };
            c.check();
            c.tags = members(&[b"data/a", b"data/z", b"data/a"], order.len());
            c.check();
        }
    }
}

#[test]
fn tagmanifest_excludes_only_itself() {
    let mut c = Case::default();
    let name = b"tagmanifest-sha256.txt";
    for paths in [
        &[name.as_slice()][..],
        &[name, name],
        &[
            name,
            b"tagmanifest-sha256.txt/",
            b"manifest-sha256.txt",
            name,
            b"data/tagmanifest-sha256.txt",
            b"tagmanifest-sha256.tx",
        ],
    ] {
        c.tags = members(paths, 0);
        c.check();
    }
}

fn table(pairs: &[(&[u8], &[u8])]) -> Table {
    pairs
        .iter()
        .map(|(k, v)| (k.to_vec(), v.to_vec()))
        .collect()
}

fn rights() -> Case {
    let staged = members(
        &[
            b"no-slash",
            b"guidelines/schema.pl",
            b"guidelines/g/pl/b",
            b"guidelines/g/source/z",
            b"guidelines/ga/source/a",
            b"guidelines/g-a/source/z",
            b"guidelines/g-a/source",
            b"guidelines/ga/pl/a",
            b"guidelines/g/sourcex/a",
            b"guidelines/g/source/",
            b"guidelines/g/source/a",
            b"guidelines/g/source/z",
            b"guidelines/gb/source/a",
            b"guidelines/other/source/b",
            b"guidelines/g-a/source/a",
            b"guidelines/g/source",
            b"other/g/source/a",
            b"other/ga/source/b",
            b"guidelines/gab/source/c",
            b"guidelines//source/a",
            b"guidelines/",
            b"",
            b"guidelines/\xff/source/\x80",
        ],
        0,
    );
    Case {
        compiler: b"cc\xff".to_vec(),
        lexicon: b"lex\0".to_vec(),
        profiles: table(&[
            (b"ga", b"restricted"),
            (b"g", b"reconstructable"),
            (b"g-a", b"reconstructable"),
            (b"gb", b"redistributable"),
            (b"", b"restricted"),
            (b"\xff", b"reconstructable"),
            (b"g", b"restricted"),
        ]),
        urls: table(&[
            (b"g", b"url-g"),
            (b"\xff", b"url-\xfe"),
            (b"g", b"other-g"),
            (b"", b"url-empty"),
        ]),
        labels: table(&[
            (b"z", b"unreviewed"),
            (b"a", b"accepted"),
            (b"z", b""),
            (b"", b"\xff"),
        ]),
        tags: members(
            &[b"data/guidelines/g/pl/b", b"NOTICE", b"bagit.txt"],
            staged.len(),
        ),
        staged,
    }
}

#[test]
fn partition_lookups_and_row_order() {
    let mut c = rights();
    c.check();
    let mut seed = 0x5253_5002;
    for empty in [
        b"reconstructable".as_slice(),
        b"restricted",
        b"redistributable",
    ] {
        c.profiles.iter_mut().find(|(k, _)| k.is_empty()).unwrap().1 = empty.to_vec();
        for _ in 0..64 {
            shuffle(&mut c.staged, &mut seed);
            shuffle(&mut c.profiles, &mut seed);
            shuffle(&mut c.urls, &mut seed);
            shuffle(&mut c.labels, &mut seed);
            c.check();
        }
    }
}

#[test]
fn self_plants_disagree() {
    let c = rights();
    let got = c.check();
    for plant in [
        Reading::StableTies,
        Reading::LastProfile,
        Reading::PreviousProfile,
    ] {
        assert!(got != reference(&c, plant), "survived plant: {plant:?}");
    }
}

#[test]
fn manifest_time_and_rows() {
    const N: usize = 200_000;
    for (name, order) in [
        ("ascending", (0..N).collect::<Vec<_>>()),
        ("descending", (0..N).rev().collect()),
        ("interleaved", interleaved(N).collect()),
    ] {
        let staged = order
            .into_iter()
            .map(|i| EMember {
                path: format!("guidelines/g/pl/{i:084}").into_bytes(),
                sha: format!("{i:064x}").into_bytes(),
                size: i as u64,
            })
            .collect();
        let c = Case {
            staged,
            profiles: table(&[(b"g", b"redistributable")]),
            ..Case::default()
        };
        let start = Instant::now();
        let got = c.manifest();
        let elapsed = start.elapsed();
        eprintln!("rsp {name}: {N} members in {elapsed:?}");
        assert!(elapsed <= Duration::from_secs(20), "{name}: {elapsed:?}");
        // Known ordinal order: compare every byte without a quadratic reference run.
        let rest = got
            .strip_prefix(meta(&c).as_slice())
            .expect("manifest header");
        let mut rows = rest.split_inclusive(|&b| b == b'\n');
        for i in 0..N {
            let expected = format!("member\tdata/guidelines/g/pl/{i:084}\t{i:064x}\t{i}\n");
            assert_eq!(rows.next(), Some(expected.as_bytes()), "{name} row {i}");
        }
        assert!(rows.next().is_none(), "extra {name} row");
    }
}
