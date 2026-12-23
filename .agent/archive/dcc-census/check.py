#!/usr/bin/env python3
"""DCC census validator (contract dcc P1). census.tsv = one row per region of the base coverage,
in its order; class A|B|C|none; a candidate (A|B|C) carries re-author|keep, none carries -; every
row a rationale; status = the base coverage status; each re-author region's document (its own ace,
a restates target's, or the document the tip's coverage gives a newly covered region) differs
base → tip; rulings.md names every candidate.
Usage: check.py <repo-root> <base-ref> <tip-ref> [--plants]  (--plants: each planted defect must
fire its violation; rc 0 = every plant fires). rc 0 = consistent."""
import subprocess, sys
from pathlib import Path

G = 'guidelines/cdc-2022-opioid'
HERE = Path(__file__).resolve().parent


def git(root, *a):
    return subprocess.run(['git', '-C', str(root), *a], capture_output=True, text=True)


def coverage(root, ref):
    t = git(root, 'show', f'{ref}:{G}/coverage.tsv').stdout
    return [(c[0], c[4]) for c in (l.split('\t') for l in t.splitlines() if l and not l.startswith('#'))]


def docid(status):
    return status[4:-1] if status.startswith('ace(') else None


def check(root, base, tip, rows, rulings):
    bad = []
    cov_b, cov_t = coverage(root, base), dict(coverage(root, tip))
    base_status = dict(cov_b)
    ids = [r[0] for r in rows]
    if not cov_b:
        return [f'base {base}: no coverage']
    for region in sorted(set(base_status) - set(ids)):
        bad.append(f'{region}: missing region')
    for region in sorted(set(ids) - set(base_status)):
        bad.append(f'{region}: not a base region')
    if [i for i in ids if i in base_status] != [r for r, _ in cov_b if r in set(ids)]:
        bad.append('rows out of coverage order')
    for region, status, cls, disp, why in rows:
        if status != base_status.get(region, status):
            bad.append(f'{region}: status {status!r} vs base {base_status[region]!r}')
        if cls not in ('A', 'B', 'C', 'none'):
            bad.append(f'{region}: class {cls!r}')
        elif cls == 'none' and disp != '-':
            bad.append(f'{region}: none with disposition {disp!r}')
        elif cls != 'none' and disp not in ('re-author', 'keep'):
            bad.append(f'{region}: candidate without disposition')
        if not why.strip():
            bad.append(f'{region}: no rationale')
        if cls != 'none' and region not in rulings:
            bad.append(f'{region}: candidate missing from rulings.md')
        if disp == 're-author':
            doc = docid(status)
            if status.startswith('restates('):
                doc = docid(base_status.get(status[9:-1], ''))
            elif doc is None:
                doc = docid(cov_t.get(region, ''))
            if doc is None or git(root, 'diff', '--quiet', base, tip, '--', f'{G}/ace/{doc}.ace').returncode != 1:
                bad.append(f'{region}: re-author without its document diff')
    return bad


def load():
    rows = [tuple(l.split('\t')) for l in (HERE / 'census.tsv').read_text().splitlines()[1:]]
    return rows, (HERE / 'rulings.md').read_text()


def main():
    root, base, tip = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
    rows, rulings = load()
    if '--plants' in sys.argv[4:]:
        keep = next(i for i, r in enumerate(rows) if r[3] == 'keep' and not r[1].startswith('ace('))
        cand = next(i for i, r in enumerate(rows) if r[2] != 'none')
        plants = {
            'missing region': rows[1:],
            'candidate without disposition': [r[:3] + ('-',) + r[4:] if i == cand else r for i, r in enumerate(rows)],
            're-author without its document diff': [r[:3] + ('re-author',) + r[4:] if i == keep else r for i, r in enumerate(rows)],
        }
        miss = [k for k, p in plants.items() if not any(b.endswith(k) for b in check(root, base, tip, p, rulings))]
        print(f'plants: {len(plants)} planted, {len(plants) - len(miss)} fire' + ''.join(f'\n  silent: {k}' for k in miss))
        sys.exit(1 if miss else 0)
    bad = check(root, base, tip, rows, rulings)
    n = {c: sum(1 for r in rows if r[2] == c) for c in ('A', 'B', 'C', 'none')}
    d = {k: sum(1 for r in rows if r[3] == k) for k in ('re-author', 'keep')}
    print(f'census: regions={len(rows)} A={n["A"]} B={n["B"]} C={n["C"]} none={n["none"]} re-author={d["re-author"]} keep={d["keep"]} violations={len(bad)}')
    for b in bad:
        print(' ', b)
    sys.exit(1 if bad else 0)


main()
