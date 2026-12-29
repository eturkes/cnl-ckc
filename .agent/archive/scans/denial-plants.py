#!/usr/bin/env python3
# Contract wdt P2: each weakening of the denial law in ckc-spec/src/emit.rs breaks the whole-denial theorem (ckc-kernel m6_whole).
# Each plant goes into a copy of rust/ and `cargo verus focus --verify-module m6_whole` runs there (~3 min each, one shared target).
# rc 0 = the unplanted copy verifies + every plant fails to; a plant whose anchor is gone = rc 2 (restate it on the new text).
# usage: python3 -I .agent/archive/scans/denial-plants.py <repo-root> [<plant>...]; rust.md exports on the environment; rerun after a change of
# emit.rs § denied boxes, denial.rs or m6_whole.rs.
import os, pathlib, shutil, subprocess, sys, tempfile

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
        result = next((l for l in (run.stdout + run.stderr).splitlines() if l.startswith('verification results::')), None)
        if result is None:
            print(f'denial-plants: {name}: no verification result', (run.stdout + run.stderr)[-2000:], sep='\n', file=sys.stderr)
            sys.exit(2)
        green = run.returncode == 0
        print(f'denial-plants: {name}\t{"green" if green else "red"}\t{result.removeprefix("verification results:: ")}', flush=True)
        if green != (old is None):
            failed.append(name)
finally:
    shutil.rmtree(work)
print('denial-plants:', f'unexpected: {", ".join(failed)}' if failed else 'ok')
sys.exit(1 if failed else 0)
