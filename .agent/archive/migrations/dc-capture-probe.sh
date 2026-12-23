#!/usr/bin/env bash
# Regeneration of `.agent/archive/migrations/dc-capture-f861dd21.tsv.gz` (contract dc D8 capture v2): run from
# `rust/` of a checkout at the seed base f861dd21 (this file copied in; the pinned toolchain via `just
# tools`); it patches the checkout so `ckc compile` keeps its scratch (probe-only, never committed),
# compiles the CDC corpus (products must stay byte-identical), parses the 492 proof payloads into
# `<docid>\t<s>\t<variant>\t<i>\t<head>` rows and prints them gzip -9 -n | base64 between
# `probe: capture-begin` / `probe: capture-end` with the TSV sha256 + every payload sha256;
# `base64 -d | gunzip` of the marked block = the TSV (sha256 f04bb554…). Ran as GitHub-runner probe
# 43276464557 (base ckc sha256 d40aa6f7…).
set -uo pipefail
exec 3>&1
tm() { # tm <label> <cmd>…: rc passed through; "probe: <label> rc= wall= [maxrss=]"
  local label=$1 t0 r; shift; t0=$(date +%s.%N)
  if [ -x /usr/bin/time ]; then /usr/bin/time -f 'maxrss=%M KB user=%U s' -o /tmp/tm "$@"; r=$?; else : > /tmp/tm; "$@"; r=$?; fi
  echo "probe: $label rc=$r wall=$(awk -v a="$t0" -v b="$(date +%s.%N)" 'BEGIN { printf "%.1f", b - a }') s $(tail -n 1 /tmp/tm)" >&3
  return $r
}
(cd .. && just swipl) > /tmp/swipl.log 2>&1; echo "probe: swipl rc=$?"
python3 - <<'EOF'
import pathlib
p = pathlib.Path('ckc/src/check/process.rs'); s = p.read_text()
old = '        fs::remove_dir_all(&self.0).ok();\n'
assert s.count(old) == 1, 'process.rs anchor'
p.write_text(s.replace(old, '        if std::env::var_os("PROBE_KEEP").is_none() { fs::remove_dir_all(&self.0).ok(); }\n'))
EOF
echo "probe: patch rc=$?"
cargo build --release --locked --offline -p ckc 2>&1 | tail -n 3; echo "probe: build rc=${PIPESTATUS[0]}"
cd .. || exit 2
export PATH="$PWD/.toolchain/bin:$PATH" CKC_TOOLCHAIN=$PWD/.toolchain
B=$PWD/rust/target/release/ckc
G=guidelines/cdc-2022-opioid
echo "probe: head=$(git rev-parse HEAD) nproc=$(nproc) ckc_sha256=$(sha256sum "$B" | cut -c1-64)"
tm compile env PROBE_KEEP=1 "$B" compile cdc-2022-opioid > /tmp/compile.log 2>&1
tail -n 2 /tmp/compile.log
echo "probe: changed-after-compile $(git status --porcelain -- guidelines | wc -l)"
m=$(compgen -G '.goal.tmp.*/compile-manifest' | head -n 1)
S=$(dirname "$m")
A=/tmp/cap; mkdir -p "$A/py"; cp "$S"/*.proof "$A/py/"
python3 - "$A" > "$A/capture.tsv" <<'EOF'
import pathlib, sys

def split_top(text):
    out, depth, quoted, esc, start = [], 0, False, False, 0
    for i, c in enumerate(text):
        if esc:
            esc = False
        elif quoted and c == '\\':
            esc = True
        elif c == "'":
            quoted = not quoted
        elif not quoted and c in '([':
            depth += 1
        elif not quoted and c in ')]':
            depth -= 1
        elif not quoted and depth == 0 and c == ',':
            out.append(text[start:i]); start = i + 1
    out.append(text[start:])
    return out

head = "'$guideline_proof'("
for f in sorted(pathlib.Path(sys.argv[1], 'py').glob('*.proof')):
    for line in f.read_text().split('\n'):
        if not line:
            continue
        assert line.startswith(head) and line.endswith(').'), (f.name, line[:80])
        doc, s, variant, witness, prove = split_top(line[len(head):-2])
        assert variant.startswith('variant(') and prove.startswith('prove([') and prove.endswith('])'), line[:80]
        heads = prove[len('prove(['):-2]
        items = [] if heads == '' else split_top(heads)
        if not items:  # an obligation proving no head keeps one row (i = 0, empty head)
            print(f"{doc.strip(chr(39))}\t{s}\t{variant[len('variant('):-1]}\t0\t")
        for i, h in enumerate(items, 1):
            assert '\t' not in h and '\n' not in h
            print(f"{doc.strip(chr(39))}\t{s}\t{variant[len('variant('):-1]}\t{i}\t{h}")
EOF
echo "probe: capture rc=$? rows=$(wc -l < "$A/capture.tsv") sha256=$(sha256sum "$A/capture.tsv" | cut -c1-64)"
echo "probe: capture-begin"; gzip -9 -n < "$A/capture.tsv" | base64 -w 76; echo "probe: capture-end"
echo "probe: payloads-begin"; (cd "$A/py" && sha256sum -- *.proof); echo "probe: payloads-end"
for f in "$A"/py/*.proof; do id=$(basename "$f" .proof); printf '%s\t%s\n' "$PWD/$G/pl/$id.pl" "$f"; done > "$A/m-base"
tm aggregate-base "$B" v1 aggregate-check "$A/m-base" > /tmp/agg.out 2>&1; echo "probe: aggregate-base $(head -c 200 /tmp/agg.out)"
tm queries "$B" queries cdc-2022-opioid > /tmp/queries.log 2>&1; tail -n 2 /tmp/queries.log
echo "probe: changed-after-queries $(git status --porcelain -- guidelines | wc -l)"
tm certify "$B" certify cdc-2022-opioid > /tmp/certify.log 2>&1; tail -n 2 /tmp/certify.log
