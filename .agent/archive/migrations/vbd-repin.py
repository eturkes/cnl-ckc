#!/usr/bin/env python3
# Contract vbd: a review digest = bundle v3 (ACE, coverage row, passage, the document's own rows of the
# word table), no compiled clauses. Re-pins every fixture that carries one: manifests, the ledgers + forms
# that cite their digests, the pages, the digests of a document's ledger rows, + the commit ids of the
# cases whose tree becomes a commit; two page sentences name the wider cause; the case of a failed
# derivation gets a fault that the derivation still reads. A planted digest that did not match under v2
# stays as it is. The pairs (old, new) go to tests/frozen-pages/vbd.tsv, for the suites that hold old
# pages as hashes. Idempotent. The row law here = a second reading of the contract, in
# another language than the kernel's.
# usage: python3 -I .agent/archive/migrations/vbd-repin.py <repo-root>
import hashlib
import os
import pathlib
import re
import subprocess
import sys
import tempfile

assert len(sys.argv) == 2, "usage: vbd-repin.py <repo-root>"
ROOT = pathlib.Path(sys.argv[1]).resolve()
TESTS = ROOT / "tests"
assert TESTS.is_dir(), f"no {TESTS}"
OLD_HEAD = (b"<TAB>semantic_clause_sha256<TAB>", b"# bundle v2; ")
NEW_HEAD = (b"<TAB>word_rows_sha256<TAB>", b"# bundle v3; ")
COPY = (
    b"The document or its source changed after ",
    b"The document, its source or the meaning of one of its words changed after ",
)
changed = 0
pairs = set()


def sha(data):
    return hashlib.sha256(data).hexdigest().encode()


def put(path, data):
    global changed
    if path.read_bytes() != data:
        path.write_bytes(data)
        changed += 1


def forms(word):
    w = word.lower()
    return [w, w + b"s", w + b"es"] + ([w[:-1] + b"ies"] if w.endswith(b"y") else [])


# A word of the pages = [0-9A-Za-z]+(-[0-9A-Za-z]+)*; none may run across an end of the form.
def spells(ace, word):
    edge = rb"(?<![0-9a-z])(?<![0-9a-z]-)%s(?![0-9a-z])(?!-[0-9a-z])"
    return any(re.search(edge % re.escape(f), ace.lower()) for f in forms(word))


def word_rows(table, docid, ace):
    rows = []
    for line in table.split(b"\n")[:-1]:
        f = line.split(b"\t")
        if len(f) != 3 or line.startswith(b"#") or f[0] == b"superseded":
            continue
        if f[0] == b"supersession":
            own = f[1] == docid
        else:
            own = spells(ace, f[1]) and (f[0] not in (b"spacing", b"window") or spells(ace, f[2]))
        if own:
            rows.append(line)
    return b"\n".join(sorted(rows))


def block(version, fields):
    labels = [b"ace", b"coverage", b"payload", b"words" if version == 3 else b"clauses"]
    lines = [b"bundle v%d %s" % (version, fields[0])]
    lines += [label + b" " + digest for label, digest in zip(labels, fields[1:5])]
    return b"\n".join(lines) + b"\n"


def read(path):
    return path.read_bytes() if path.is_file() else None


# The manifest's rows under v3 + old digest -> new digest. words(docid) = the fifth column, None = keep.
def manifest(path, words):
    data, moved = path.read_bytes(), {}
    if OLD_HEAD[1] not in data and OLD_HEAD[0] not in data and b"bundle v3" in data:
        return moved
    for old, new in zip(OLD_HEAD, NEW_HEAD):
        data = data.replace(old, new)
    lines = data.split(b"\n")
    for i, line in enumerate(lines):
        f = line.split(b"\t")
        if line.startswith(b"#") or len(f) != 6:
            continue
        whole = sha(block(2, f)) == f[5]
        digest = words(f[0])
        if digest is not None:
            f[4] = digest
        if whole:
            moved[f[5]] = sha(block(3, f))
            f[5] = moved[f[5]]
        lines[i] = b"\t".join(f)
    put(path, b"\n".join(lines))
    return moved


def replace(path, moved):
    data = path.read_bytes()
    for old, new in moved.items():
        data = data.replace(old, new).replace(old.hex().encode(), new.hex().encode())
    put(path, data)


# The fixture of a derivation that fails: a compiled file without its last LF did it under v2.
def underivable(top):
    note = top / "tree/guidelines/alpha/ace/notes.txt"
    if not note.exists():
        note.write_bytes(b"no ACE document\n")
    for path in (top / "tree/guidelines/alpha/pl").glob("*.pl"):
        data = path.read_bytes()
        put(path, data if data.endswith(b"\n") else data + b"\n")
    page = top / "post.stdout.golden"
    old = rb"ckc: adjudication: compiled document lacks final newline: \w+"
    put(page, re.sub(old, b"ckc: guideline: unsupported ace entry: notes.txt", page.read_bytes()))


def files(top):
    return sorted(p for p in top.rglob("*") if p.is_file() and not p.is_symlink())


# sha256 of each document's own rows in a ledger, by document (contract pdl).
def own_rows(data):
    rows = {}
    for line in data.split(b"\n")[:-1]:
        if not line.startswith(b"#"):
            key = line.split(b"\t")[0]
            rows[key] = rows.get(key, b"") + line + b"\n"
    return {key: sha(value) for key, value in rows.items()}


def commit(tree):
    env = dict(os.environ, GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_SYSTEM="/dev/null")
    env |= {f"GIT_{who}_{k}": v for who in ("AUTHOR", "COMMITTER") for k, v in
            {"NAME": "fixture", "EMAIL": "fixture@localhost", "DATE": "2026-01-01T00:00:00+00:00"}.items()}
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(["cp", "-r", f"{tree}/.", tmp], check=True)
        sidecar = tree.parent / "empty-dirs.txt"
        git = lambda *a: subprocess.run(["git", *a], cwd=tmp, env=env, check=True, capture_output=True).stdout
        git("init", "-q", "-b", "main")
        git("add", "-A")
        git("commit", "-q", "-m", "fixture corpus")
        return git("rev-parse", "HEAD").strip()


def case(top):
    if top.name == "verdict-manifest-derivation":
        underivable(top)
    ledgers = [p for p in files(top) if p.name == "adjudication.tsv"]
    before = {p: (sha(p.read_bytes()), own_rows(p.read_bytes())) for p in ledgers}
    git = (top / "worktree").is_dir()
    old_commit = commit(top / "tree") if git else None
    moved = {}
    for path in files(top):
        if path.name != "review-manifest.tsv":
            continue
        guideline = path.parent.parent
        # An overlay (worktree/, after/) holds only the files that it changes.
        parts = list(guideline.relative_to(top).parts)
        layers = [top.joinpath(layer, *parts[1:]) for layer in dict.fromkeys([parts[0], "worktree", "tree"])]

        def find(name):
            return next((data for layer in layers if (data := read(layer / name)) is not None), None)

        def words(docid):
            ace = find(f"ace/{docid.decode(errors='replace')}.ace")
            return None if ace is None else sha(word_rows(find("vocabulary.tsv") or b"", docid, ace))

        moved |= manifest(path, words)
    for path in files(top):
        if path.name != "review-manifest.tsv":
            replace(path, moved)
    rows = {}
    for path in ledgers:
        data, (whole, parts) = path.read_bytes(), before[path]
        after = own_rows(data)
        rows |= {old: after[key] for key, old in parts.items() if after[key] != old}
        if sha(data) != whole:
            rows[whole] = sha(data)
    if git:
        rows[old_commit] = commit(top / "tree")
    for path in files(top):
        if rows and "/tree/" not in str(path):
            replace(path, rows)
        if path.name.endswith((".golden", ".html")):
            put(path, path.read_bytes().replace(*COPY))
        elif path.name == "assertions.tsv":
            put(path, path.read_bytes().replace(*(c.hex().encode() for c in COPY)))
    pairs.update((old, new) for old, new in (moved | rows).items() if old != new)


tops = [p for kind in ("green", "red") for p in sorted((TESTS / "ui" / kind).glob("*")) if p.is_dir()]
for extra in ("ur-ui/browser", "sup4-ui/mobile"):
    tops += [TESTS / extra] if (TESTS / extra).is_dir() else []
tops += sorted(p for p in (TESTS / "sup4-ui/fixtures").glob("*") if p.is_dir())
for top in tops:
    case(top)
# Manifests without a guideline: the fifth column stays, the digest over it moves.
for top in sorted((TESTS / "adjudication").glob("*")):
    path = top / "manifest.tsv"
    if path.is_file():
        moved = manifest(path, lambda _: None)
        for other in files(top):
            if other != path:
                replace(other, moved)
                put(other, other.read_bytes().replace(b"semantic_clause_sha256", b"word_rows_sha256"))
for path in sorted((ROOT / "rust/ckc-fuzz/corpus/manifest").glob("*")):
    manifest(path, lambda _: None)
frozen = TESTS / "frozen-pages"
if pairs and frozen.is_dir():
    rows = sorted(old + b"\t" + new + b"\n" for old, new in pairs)
    (frozen / "vbd.tsv").write_bytes(b"# digest before contract vbd<TAB>after\n" + b"".join(rows))
print(f"vbd: {changed} files")
