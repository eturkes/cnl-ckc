#!/usr/bin/env python3
# Contract wdt P2: each weakening of the denial law in ckc-spec/src/emit.rs breaks the whole-denial theorem (ckc-kernel m6_whole).
# Each plant goes into a copy of rust/ and `cargo verus focus --verify-module m6_whole` runs there (~3 min each, one shared target).
# rc 0 = the unplanted copy verifies + every plant leaves a proof of m6_whole failed; rc 1 = a verdict of the other color; rc 2 = no
# verdict: a plant whose anchor is gone (restate it on the new text), a build error, a spent resource limit, a red run without that proof.
# usage: python3 -I .agent/archive/scans/denial-plants.py <repo-root> [<plant>...]; rust.md exports on the environment; rerun after a change of
# emit.rs § denied boxes, denial.rs or m6_whole.rs.
import os, pathlib, re, shutil, subprocess, sys, tempfile

root = pathlib.Path(sys.argv[1]).resolve()
SPEC = 'ckc-spec/src/emit.rs'
PLANTS = [
    ('none', None, None),
    # hour + day quantities: told apart by unit, met by one stated length
    ('bounded-time', '''            &&& !(bounded && unit_of(items, x) is Some && unit_of(items, y) is Some)
''', ''),
    # at least 2 + at least 3 apples: told apart by count, met by one stated amount
    ('bounded-count', '''                1 <= k < (if bounded {
                    4int
''', '''                1 <= k < (if bounded {
                    6int
'''),
    # eats + eats a meal: told apart by arity, met by one stated event
    ('event-arity', 'p[1] != q[1] || exists|', 'p.len() != q.len() || p[1] != q[1] || exists|'),
    ('operators', '(Item::Op(_, _, _, f), Item::Op(_, _, _, g)) => f == g,', '(Item::Op(_, _, _, f), Item::Op(_, _, _, g)) => false,'),
    ('refusal', 'if w is Antecedent && exists|i: int|', 'if false && w is Antecedent && exists|i: int|'),
    ('overcount', '''if name == ascii("object"@) && args.len() == 6 {
            2
''', '''if name == ascii("object"@) && args.len() == 6 {
            3
'''),
]
# The color of a run + its count: green = every proof holds, red = proofs of m6_whole failed + nothing else went wrong.
def verdict(rc, output):
    result = re.search(r'^verification results:: (\d+ verified, (\d+) errors?)', output, re.M)
    if result is None:
        return None, ''
    errors = re.findall(r'^error(?:\[\w+\])?: (.*)\n +--> (\S+?):', output, re.M)
    failed = [m for m, where in errors if where.endswith('ckc-kernel/src/m6_whole.rs') and 'esource limit' not in m]
    color = None
    if rc == 0 and result[2] == '0' and not errors:
        color = 'green'
    elif rc != 0 and result[2] != '0' and len(failed) == len(errors) == int(result[2]):
        color = 'red'
    return color, result[1]

wanted = set(sys.argv[2:]) or {p[0] for p in PLANTS}
work = pathlib.Path(tempfile.mkdtemp(prefix='denial-plants-', dir=os.environ.get('TMPDIR')))
failed = []
try:
    tracked = subprocess.run(['git', '-C', root, 'ls-files', '-z', 'rust'], check=True, capture_output=True, text=True).stdout.split('\0')
    for name in filter(None, tracked):
        if not name.startswith('rust/vendor/'):
            (work / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(root / name, work / name)
    (work / 'rust/vendor').symlink_to(root / 'rust/vendor')
    spec = work / 'rust' / SPEC
    law = spec.read_text(encoding='utf-8')
    command = ['cargo', 'verus', 'focus', '-p', 'ckc-kernel', '--locked', '--offline', '--', '--triggers-mode', 'silent', '--verify-module', 'm6_whole']
    for name, old, new in PLANTS:
        if name not in wanted:
            continue
        if old is not None and law.count(old) != 1:
            print(f'denial-plants: {name}: anchor found {law.count(old)} times', file=sys.stderr)
            sys.exit(2)
        spec.write_text(law if old is None else law.replace(old, new), encoding='utf-8')
        run = subprocess.run(command, cwd=work / 'rust', env=dict(os.environ, CARGO_TARGET_DIR=str(work / 'target')), capture_output=True, text=True)
        color, count = verdict(run.returncode, run.stdout + run.stderr)
        if color is None:
            print(f'denial-plants: {name}: no verdict, rc {run.returncode}', (run.stdout + run.stderr)[-4000:], sep='\n', file=sys.stderr)
            sys.exit(2)
        print(f'denial-plants: {name}\t{color}\t{count}', flush=True)
        if (color == 'green') != (old is None):
            failed.append(name)
finally:
    shutil.rmtree(work)
print('denial-plants:', f'unexpected: {", ".join(failed)}' if failed else 'ok')
sys.exit(1 if failed else 0)
