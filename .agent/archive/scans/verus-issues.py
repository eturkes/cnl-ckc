#!/usr/bin/env python3
# Exposure of ckc-kernel/src + ckc-spec/src to the Verus soundness issues that are open upstream at the pinned release: each row = issue, the
# construct its reproducer needs, a positive control. rc 1 = a hit (read it against the issue) or a dead pattern.
# usage: python3 -I .agent/archive/scans/verus-issues.py <repo-root>; rerun + re-list the open issues at every Verus bump
# (gh issue list -R verus-lang/verus --label soundness; the newest ones carry no label yet), rerun at every kernel unit (rust.md).
import pathlib, re, sys

root = pathlib.Path(sys.argv[1])
files = sorted(p for d in ('ckc-kernel', 'ckc-spec') for p in (root / 'rust' / d / 'src').rglob('*.rs'))
LITERAL = re.compile(r'''//[^\n]*|/\*.*?\*/|b?"(?:\\.|[^"\\])*"|b?'(?:\\.[^']{0,8}|[^'\\\n])\'''', re.S)
strip = lambda src: LITERAL.sub(lambda m: '\n' * m[0].count('\n'), src)

TRAIT = r'\btrait\s+\w+', 'pub trait Tr { type X; }'
BLANKET = r'\bimpl\s*<\s*(\w+)[^>]*>\s*[\w:]+(?:<[^>]*>)?\s+for\s+&?\1\b', 'impl<X: T2> T3 for X {'
INVARIANT = r'\w*open_\w*(?:invariant|atomic_update)\w*!|\batomically\b|\b(?:Local|Atomic)Invariant\b', 'open_local_invariant!(i => x => {});'
rows = [
    ('2036', r'\bdecreases\b[^{]*?\bwhen\b', 'decreases n when n > 0 {'),
    ('3179.1 3556 3667', *TRAIT),
    ('3179.1 3667', *BLANKET),
    ('3179.2', r'\bexec\s+static\b|exec_allows_no_decreases_clause', 'exec static S: u8 = 1;'),
    ('3179.3', r'->\s*(?:\(\s*\w+\s*:\s*)?(?:Option<|\()?impl\b', 'fn f() -> (r: impl Fn(u8)) {'),
    ('3299', r'\basync\b|\.await\b', 'pub async fn f() {}'),
    ('3808 3809', *INVARIANT),
]
texts = [(p.relative_to(root), strip(p.read_text(encoding='utf-8'))) for p in files]
bad = not texts
for issue, pattern, control in rows:
    rx = re.compile(pattern)
    hits = [f'{p}:{t.count(chr(10), 0, m.start()) + 1}: {m[0][:60]!r}' for p, t in texts for m in rx.finditer(t)]
    alive = bool(rx.search(strip(control)))
    bad |= bool(hits) or not alive
    print(f'{issue}\thits={len(hits)}\tcontrol={int(alive)}', *hits[:8], sep='\n\t')
print(f'{len(texts)} files')
sys.exit(bad)
