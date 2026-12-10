# Spike plants over a CI producer capture (CDC + dose world): mc D9 / mp D9a stage + item rows, each
# plant → `ckc v1 model-check` → rc + stderr line 1. argv: ckc manifest model certificate out.
import os, subprocess, sys
ckc, man, mpath, cpath, out = sys.argv[1:6]
model = open(mpath, "rb").read()
cert = open(cpath, "rb").read()
ml = model.split(b"\n")[:-1]
cl = cert.split(b"\n")[:-1]
def j(ls):
    return b"".join(l + b"\n" for l in ls)
def cert_with(k, new):  # k = 1-based certificate line
    ls = list(cl); ls[k - 1] = new; return j(ls)
def sub(k, a, b):
    assert a in cl[k - 1], (k, a)
    return cert_with(k, cl[k - 1].replace(a, b, 1))
hexl = cl[1][len(b"composition "):]
flip = hexl[:-1] + (b"0" if hexl[-1:] != b"0" else b"1")
plants = [
    ("control", lambda: (model, cert)),
    ("version v2", lambda: (model, cert_with(1, b"ckc-model-certificate v2"))),
    ("version bare 1", lambda: (model, cert_with(1, b"ckc-model-certificate 1"))),
    ("schema id in version slot", lambda: (model, cert_with(1, b"ckc-model-certificate 2"))),
    ("hex uppercase", lambda: (model, cert_with(2, b"composition " + hexl.upper()))),
    ("identity mismatch", lambda: (model, cert_with(2, b"composition " + flip))),
    ("truncated (no claims)", lambda: (model, j(cl[:2]))),
    ("claim model-line 0", lambda: (model, sub(3, b"1\t1:1", b"0\t1:1"))),
    ("claim model-line past end", lambda: (model, sub(3, b"1\t1:1", b"6475\t1:1"))),
    ("claim model-line leading zero", lambda: (model, sub(3, b"1\t1:1", b"01\t1:1"))),
    ("claim doc past end (999:1)", lambda: (model, sub(3, b"\t1:1\t", b"\t999:1\t"))),
    ("claim ordinal past end (1:99999)", lambda: (model, sub(3, b"\t1:1\t", b"\t1:99999\t"))),
    ("claim extra field", lambda: (model, cert_with(3, cl[2] + b"\tx"))),
    ("claim wrong level (fact at 1)", lambda: (model, sub(3, b"\t[]\t0", b"\t[]\t1"))),
    ("claim level leading zero", lambda: (model, sub(3, b"\t[]\t0", b"\t[]\t00"))),
    ("valuation key order", lambda: (model, sub(228, b"=(v1,", b"=(vX,").replace(b"=(v2,", b"=(v1,", 1).replace(b"=(vX,", b"=(v2,", 1))),
    ("valuation key gap (v1 → v9)", lambda: (model, sub(121, b"=(v1,", b"=(v9,"))),
    ("valuation non-canonical cell", lambda: (model, sub(121, b"[=(v1,'$guideline_id'", b"[=(v1, '$guideline_id'"))),
    ("claim twice (line 3 duplicated)", lambda: (model, j(cl[:3] + [cl[2]] + cl[3:]))),
    ("claim dropped (line 3 removed)", lambda: (model, j(cl[:2] + cl[3:]))),
    ("model out of order (1 ↔ 2)", lambda: (j([ml[1], ml[0]] + ml[2:]), cert)),
    ("model duplicate line 1", lambda: (j([ml[0]] + ml), cert)),
    ("model CR in line 1", lambda: (j([ml[0] + b"\r"] + ml[1:]), cert)),
    ("model missing final LF", lambda: (model[:-1], cert)),
    ("model blank line 2", lambda: (j([ml[0], b""] + ml[1:]), cert)),
    ("model non-canonical spelling", lambda: (j([ml[0].replace(b"(2)", b"( 2)")] + ml[1:]), cert)),
    ("model + certificate both bad", lambda: (j([ml[1], ml[0]] + ml[2:]), cert_with(1, b"x"))),
    ("certificate missing final LF", lambda: (model, cert[:-1])),
    ("valued claim doc past end (999:1, line 121)", lambda: (model, sub(121, b"\t177:12\t", b"\t999:1\t"))),
    ("valued claim ordinal past end (line 121)", lambda: (model, sub(121, b"\t177:12\t", b"\t177:99999\t"))),
    ("more keys than non-locals (line 3)", lambda: (model, sub(3, b"\t[]\t0", b"\t[=(v1,a)]\t0"))),
    ("level past u64", lambda: (model, sub(3, b"\t[]\t0", b"\t[]\t99999999999999999999"))),
    ("model-line index past u64", lambda: (model, sub(3, b"1\t1:1", b"99999999999999999999\t1:1"))),
    ("doc past u64", lambda: (model, sub(3, b"\t1:1\t", b"\t99999999999999999999:1\t"))),
]
os.makedirs(out, exist_ok=True)
for i, (name, make) in enumerate(plants):
    try:
        m, c = make()
    except AssertionError as e:
        print(f"{name:38} anchor-miss {e}")
        continue
    mp, cp = f"{out}/m{i}", f"{out}/c{i}"
    open(mp, "wb").write(m); open(cp, "wb").write(c)
    r = subprocess.run([ckc, "v1", "model-check", man, mp, cp], capture_output=True,
                       env={**os.environ, "TMPDIR": out})
    first = (r.stderr or r.stdout).split(b"\n")[0].decode(errors="replace")
    print(f"{name:38} rc={r.returncode} {first[:150]}")
    os.remove(mp); os.remove(cp)
