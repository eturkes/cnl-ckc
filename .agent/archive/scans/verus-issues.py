#!/usr/bin/env python3
# Exposure of ckc-kernel/src + ckc-spec/src to the Verus soundness issues that are open upstream at the pinned release: each row = issue, the
# construct its reproducer needs, a positive control. rc 1 = a hit (read it against the issue) or a dead pattern.
# usage: python3 -I .agent/archive/scans/verus-issues.py <repo-root>; rerun + re-list the open issues at every Verus bump
# (gh issue list -R verus-lang/verus --label soundness + a search for `proves false`: most carry no label), rerun at every kernel unit (rust.md).
import pathlib, re, sys

root = pathlib.Path(sys.argv[1])
sources = [root / 'rust' / d / 'src' for d in ('ckc-kernel', 'ckc-spec')]
# Verus never reads what `#[cfg(test)]` holds: the test modules (as lib.rs names them) + each file's test tail.
TEST = '#[cfg(test)]\n'
tests = {d / f'{m}.rs' for d in sources for m in re.findall(re.escape(TEST) + r'mod (\w+);', (d / 'lib.rs').read_text(encoding='utf-8'))}
files = sorted(p for d in sources for p in d.rglob('*.rs') if p not in tests)
def read(p):
    src = p.read_text(encoding='utf-8')
    return src if p.name == 'lib.rs' else src.split(TEST)[0]
LITERAL = re.compile(r'''//[^\n]*|/\*.*?\*/|b?"(?:\\.|[^"\\])*"|b?'(?:\\.[^']{0,8}|[^'\\\n])\'''', re.S)
strip = lambda src: LITERAL.sub(lambda m: '\n' * m[0].count('\n'), src)

TRAIT = r'\btrait\s+\w+', 'pub trait Tr { type X; }'
BLANKET = r'\bimpl\s*<\s*(\w+)[^>]*>\s*[\w:]+(?:<[^>]*>)?\s+for\s+&?\1\b', 'impl<X: T2> T3 for X {'
INVARIANT = r'\w*open_\w*(?:invariant|atomic_update)\w*!|\batomically\b|\b(?:Local|Atomic)Invariant\b|\bopens_invariants\b|\bResolution\b', 'open_local_invariant!(i => x => {});'
rows = [
    ('2036', r'\bdecreases\b[^{]*?\bwhen\b', 'decreases n when n > 0 {'),
    ('3179.1 3545 3556 3557 3667 3671 3771', *TRAIT),
    ('3179.1 3667', *BLANKET),
    ('3179.2', r'\bexec\s+static\b|exec_allows_no_decreases_clause', 'exec static S: u8 = 1;'),
    ('3179.3', r'->\s*(?:\(\s*\w+\s*:\s*)?(?:Option<|\()?impl\b', 'fn f() -> (r: impl Fn(u8)) {'),
    ('3299', r'\basync\b|\.await\b', 'pub async fn f() {}'),
    ('3805 3808 3809', *INVARIANT),
    ('3396 3568 3609 3768 3804', r'\bstate_machine!|\btokenized_state_machine!|\bStorageResource\b', 'tokenized_state_machine!(Slot<T> {'),
    ('3475', r'\bexec_spec\w*!', 'exec_spec! {'),
    ('3545', r'\bfndecl!|\buninterp\b', 'pub uninterp spec fn hide() -> u8;'),
    ('3557', r'\bdyn\b', 'type Assoc = dyn T<u64>;'),
    ('3674 3770', r'\brustc_\w+|VERUS_SPEC__|\bdecl_macro\b', '#[rustc_nounwind]'),
    ('3769', r'\bproof_fn\b', 'let f: proof_fn() = proof_fn|| {};'),
    ('3787', r'(?:[:<(,]|->)\s*!\s*[,;=)>{]|\benum\s+\w+[^{;]*\{\s*\}', 'arbitrary::<!>();'),
    ('3813', r'\bPin\b', 'let f = Pin::<&mut T>::new_unchecked;'),
    ('3814', r'\bBTree(?:Map|Set)\b[^;{]*\bclone\b|\bm\.clone\(', 'let n = self.m.clone();'),
    ('3816', r'\binline_air_stmt\b|\ballow.inline.air\b', 'inline_air_stmt("(assume)");'),
]
texts = [(p.relative_to(root), strip(read(p))) for p in files]
bad = not texts
for issue, pattern, control in rows:
    rx = re.compile(pattern)
    hits = [f'{p}:{t.count(chr(10), 0, m.start()) + 1}: {m[0][:60]!r}' for p, t in texts for m in rx.finditer(t)]
    alive = bool(rx.search(strip(control)))
    bad |= bool(hits) or not alive
    print(f'{issue}\thits={len(hits)}\tcontrol={int(alive)}', *hits[:8], sep='\n\t')
print(f'{len(texts)} files')
sys.exit(bad)
