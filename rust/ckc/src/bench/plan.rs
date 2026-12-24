// The acceptance series' inputs (contract sb2 D3): `bench/sb/acceptance/series.tsv` rows
// `id role instance calls`, the pins of `pins.tsv` + of the annex run manifest's union rows.
use std::collections::BTreeMap;
use std::path::Path;

pub(super) type Res<T> = Result<T, String>;

pub(super) fn text(path: &Path) -> Res<String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}
pub(super) fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').collect())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) enum Part {
    // A call of another patient, so that no scheduled call follows its own patient.
    Reset,
    First,
    Graded,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Call<'a> {
    pub kind: &'a str,
    pub patient: &'a str,
    pub part: Part,
}

// `<kind>:<patient>:<n>` items, comma-separated: n scheduled calls, each after one of another patient.
// A plan holds each call, so n has a cap (contract fz: a wild count took all memory).
const MOST: usize = 1_000;
pub(super) fn calls(spec: &str) -> Res<Vec<Call<'_>>> {
    let mut out = Vec::new();
    for item in spec.split(',') {
        let bad = || format!("calls {item}");
        let [kind, patient, n] = item.split(':').collect::<Vec<_>>()[..] else {
            return Err(bad());
        };
        let n = n.parse::<usize>().map_err(|_| bad())?;
        let others = match patient {
            "own" => ["cancer", "minor"],
            "cancer" => ["minor", "own"],
            _ => return Err(bad()),
        };
        if n == 0 || n > MOST || !["model", "q-one", "q-patient"].contains(&kind) {
            return Err(bad());
        }
        for i in 0..n {
            let part = if i == 0 { Part::First } else { Part::Graded };
            let reset = Part::Reset;
            out.push(Call {
                kind,
                patient: others[i % 2],
                part: reset,
            });
            out.push(Call {
                kind,
                patient,
                part,
            });
        }
    }
    Ok(out)
}

pub(super) struct Row {
    pub id: String,
    pub role: String,
    pub instance: String,
    pub calls: String,
}
pub(super) struct Plan {
    pub rows: Vec<Row>,
    pins: BTreeMap<(String, String), String>,
}
impl Plan {
    // `<repo>` holds the tables; the plan's own rows name every instance once per run.
    pub fn read(repo: &Path) -> Res<Self> {
        let dir = repo.join("bench/sb");
        let mut out = Vec::new();
        for r in rows(&text(&dir.join("acceptance/series.tsv"))?) {
            let [id, role, instance, spec] = r[..] else {
                return Err(format!("series row {}", r.join(" ")));
            };
            calls(spec)?;
            if !["budget", "base", "full", "cold"].contains(&role) {
                return Err(format!("series row {id}"));
            }
            let [id, role, instance, calls] = [id, role, instance, spec].map(String::from);
            out.push(Row {
                id,
                role,
                instance,
                calls,
            });
        }
        let mut pins = BTreeMap::new();
        for r in rows(&text(&dir.join("annex/run-manifest.tsv"))?) {
            if let ["union", instance, kind, _, sha, ..] = r[..] {
                pins.insert((instance.into(), format!("{kind}:own")), sha.into());
            }
        }
        for r in rows(&text(&dir.join("acceptance/pins.tsv"))?) {
            let [instance, what, sha, _] = r[..] else {
                return Err(format!("pins row {}", r.join(" ")));
            };
            pins.insert((instance.into(), what.into()), sha.into());
        }
        Ok(Self { rows: out, pins })
    }
    // The digest a call's answer must have. A `-dc` instance = its plain one with the guard of
    // contract dc: no exclusion fires for the own patient, so both have one model. q-one asks
    // about the guideline's own records, which no patient changes.
    pub fn pin(&self, instance: &str, kind: &str, patient: &str) -> Option<&str> {
        let plain = instance.strip_suffix("-dc").unwrap_or(instance);
        let whose = if kind == "q-one" { "own" } else { patient };
        let what = format!("{kind}:{whose}");
        [instance, plain]
            .iter()
            .find_map(|i| self.pins.get(&((*i).into(), what.clone())))
            .map(String::as_str)
    }
    pub fn composition(&self, instance: &str) -> Option<&str> {
        let key = (instance.to_string(), "composition".to_string());
        self.pins.get(&key).map(String::as_str)
    }
}
