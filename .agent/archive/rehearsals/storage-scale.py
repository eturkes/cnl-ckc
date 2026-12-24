#!/usr/bin/env python3
"""Plant the storage of N guidelines (contract sto P1): this repository + N - 1 copies of the CDC guideline.

  python3 -I .agent/archive/rehearsals/storage-scale.py <repo-root> <dest> <n> <commit>...

<dest> = a new bare repository: <repo-root>'s history, then one commit a named <commit> (oldest first), which
holds every copy as the guideline stood there. A copy = the guideline's bytes under a permutation of its own:
of the letters + digits in a text, of all 256 values in a binary file. A permutation keeps every repeat and
frequency inside a copy, so the copy compresses like the guideline, while two copies share no text that git
could store once: the sizes are the ones of N guidelines of the CDC guideline's size with nothing in common.
No law of `ckc check` holds in a copy.
"""
import pathlib
import random
import string
import subprocess
import sys

root, dest, n, revisions = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4:]
GUIDELINE = "guidelines/cdc-2022-opioid"


def git(*args, cwd=root, **kw):
    return subprocess.run(["git", *args], cwd=cwd, check=True, stdout=subprocess.PIPE, **kw).stdout


def tables(k):
    rng, text = random.Random(k), bytearray(range(256))
    for alphabet in (string.ascii_lowercase, string.ascii_uppercase, string.digits):
        for a, b in zip(alphabet, rng.sample(alphabet, len(alphabet))):
            text[ord(a)] = ord(b)
    return bytes(text), bytes(rng.sample(range(256), 256))


git("clone", "-q", "--bare", "--single-branch", str(root), str(dest))
git("config", "uploadpack.allowFilter", "true", cwd=dest)
git("config", "uploadpack.allowAnySHA1InWant", "true", cwd=dest)
parent = git("rev-parse", "HEAD", cwd=dest).decode().strip()
subs = [tables(k) for k in range(1, n)]
stored = {}
feed = subprocess.Popen(["git", "fast-import", "--quiet", "--done"], cwd=dest, stdin=subprocess.PIPE)
put = feed.stdin.write
mark = 0
for step, revision in enumerate(revisions, 1):
    rows = [line.split("\t") for line in git("ls-tree", "-r", revision, "--", GUIDELINE).decode().splitlines()]
    changed, now = [], set()
    for meta, path in rows:
        oid, name = meta.split()[2], path[len(GUIDELINE) + 1:]
        now.add(name)
        if stored.get(name, (None, 0))[0] == oid:
            continue
        data = git("cat-file", "blob", oid)
        for k, (text, binary) in enumerate(subs):
            out = data.translate(binary if name.endswith(".pdf") else text)
            put(b"blob\nmark :%d\ndata %d\n" % (mark + 1 + k, len(out)))
            put(out)
            put(b"\n")
        changed.append((name, mark + 1))
        stored[name] = (oid, mark + 1)
        mark += len(subs)
    message = f"plant: {n} guidelines at {revision}".encode()
    put(b"commit refs/heads/planted\nmark :%d\ncommitter plant <plant@localhost> %d +0000\ndata %d\n%s\n" % (10**9 + step, 1700000000 + step, len(message), message))
    put(b"from %s\n" % (parent.encode() if step == 1 else b":%d" % (10**9 + step - 1)))
    for name in [x for x in stored if x not in now]:
        for k in range(len(subs)):
            put(f"D guidelines/copy-{k + 1:04d}/{name}\n".encode())
        del stored[name]
    for name, first in changed:
        for k in range(len(subs)):
            put(f"M 100644 :{first + k} guidelines/copy-{k + 1:04d}/{name}\n".encode())
    print(f"storage-scale: {revision} {len(changed)} of {len(rows)} files a copy", flush=True)
put(b"done\n")
feed.stdin.close()
if feed.wait() != 0:
    sys.exit("storage-scale: git fast-import failed")
git("symbolic-ref", "HEAD", "refs/heads/planted", cwd=dest)
print(f"storage-scale: ok {n} guidelines {len(revisions)} revisions")
