# Regenerates tests/v1/sec2-k1-001…016 (contract sec2 F8: a comment payload that a Prolog reader can end
# before its line does) from tests/v1/t-c101 (a document) + t-c102 (a question):
# python3 -I .agent/archive/generators/sec2-comment-cases.py <repo-root> → the case directories + their
# 16 rows of tests/v1/cases.tsv on stdout; a rerun changes nothing. Due after t-c101 | t-c102 change.
import os, sys
root = sys.argv[1]
doc = open(f'{root}/tests/v1/t-c101/input.pl.in', 'rb').read()
qry = open(f'{root}/tests/v1/t-c102/input.pl.in', 'rb').read()
S, Q = b'% S1: A patient', b'% Q1: Which patient'
assert doc.count(S) == 1 and qry.count(Q) == 1
def after(base, mark):
    return base.index(mark) + len(mark)
def eol(base, mark):
    return base.index(b'\n', base.index(mark))
rows = []
def case(n, base, i, insert, what, ok=False):
    name = f'sec2-k1-{n:03d}'
    line = base[:i].count(b'\n') + 1
    col = i - (base[:i].rfind(b'\n') + 1) + 1
    d = f'{root}/tests/v1/{name}'
    os.makedirs(f'{d}/expect', exist_ok=True)
    open(f'{d}/input.pl.in', 'wb').write(base[:i] + insert + base[i:])
    open(f'{d}/input.txt.in', 'w').write(what + '\n')
    open(f'{d}/expect/target.stdout', 'w').write('')
    open(f'{d}/expect/target.stderr', 'w').write('' if ok else f'ace_to_pl_error(check_load,noncanonical({line},{col})).\n')
    rows.append(f'{name}\ttarget\tcheck\t{0 if ok else 2}\t{"-" if ok else 1}\tinput.pl')
src = 't-c101 with %s after "A patient" in its S1 comment'
for n, (b, w) in enumerate([(b'\r', 'CR'), (b'\x0b', 'VT'), (b'\x0c', 'FF'), ('\u2028'.encode(), 'U+2028'), ('\u2029'.encode(), 'U+2029'),
                            (b'\x08', 'BS'), (b'\x00', 'NUL'), (b'\x1b', 'ESC'), (b'\x7f', 'DEL')], 1):
    case(n, doc, after(doc, S), b, src % w)
case(10, qry, after(qry, Q), b'\r', 't-c102 with CR after "Which patient" in its Q1 comment')
case(11, qry, after(qry, Q), '\u2028'.encode(), 't-c102 with U+2028 after "Which patient" in its Q1 comment')
edge = '\t ~ \u00a0 \u2027 \u202f \u2065 \u206a \u00e9 \u732b \U0001f980'.encode()
case(12, doc, after(doc, S), edge, 't-c101 with a TAB + the neighbours of every refused range after "A patient" in its S1 comment: ~, U+00A0, U+2027, U+202F, U+2065, U+206A, then a 2-, 3- + 4-byte letter', ok=True)
case(13, doc, eol(doc, S), b'\r\r', 't-c101 with CR CR at the end of its S1 comment: the first one is not the last byte')
case(14, doc, eol(doc, S), b'\r', 't-c101 with CR as the last byte of its S1 comment (a CRLF line)', ok=True)
case(15, qry, eol(qry, Q), b'\r', 't-c102 with CR as the last byte of its Q1 comment (a CRLF line)', ok=True)
case(16, doc, eol(doc, S), b'\x0b', 't-c101 with VT as the last byte of its S1 comment')
print('\n'.join(rows))
