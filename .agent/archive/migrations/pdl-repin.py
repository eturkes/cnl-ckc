#!/usr/bin/env python3
# Contract pdl fixture re-pin, idempotent: a document page's hidden `ledger_sha256` + a posted one
# stand for the decisions of that document alone. In every tests/ui case a value that is the sha256 of
# one of the case's ledger files becomes the digest of the document's rows in that file (`absent` for
# none); the document = the golden page's path | the request path of the case row. The conflict copy
# follows D7.
# Every other value (the ones that plant a wrong digest) stays + is listed.
# Usage: python3 -I .agent/archive/migrations/pdl-repin.py <repo-root>
import hashlib
import pathlib
import re
import sys

assert len(sys.argv) == 2, "usage: pdl-repin.py <repo-root>"
UI = pathlib.Path(sys.argv[1]).resolve() / "tests/ui"
assert UI.is_dir(), f"no {UI}"
OLD = b"Another decision was recorded for this guideline before this one. "
NEW = b"The decisions on this document changed after this page was loaded. "
FIELD = re.compile(rb'(name="ledger_sha256" value=")([^"]*)(")')
ROW = re.compile(rb"^request [A-Z]+ /g/[^/ ]+/doc/([^/ ?]+)\.html[ ?]")
PAGE = re.compile(r"golden/g/[^/]+/doc/([^/]+)\.html")
POSTED = re.compile(rb"(ledger_sha256=)([0-9a-f]{64})(?![0-9a-f])")


def own(ledger, docid):
    rows = [r for r in ledger.split(b"\n") if r and not r.startswith(b"#") and r.split(b"\t")[0] == docid]
    return hashlib.sha256(b"".join(r + b"\n" for r in rows)).hexdigest().encode() if rows else b"absent"


changed, kept = 0, []
for case in sorted(p for color in ("red", "green") for p in (UI / color).iterdir()):
    ledgers = {hashlib.sha256(b := p.read_bytes()).hexdigest().encode(): b for p in case.rglob("adjudication.tsv") if p.is_file()}
    rows_of = lambda b: {r.split(b"\t")[0] for r in b.split(b"\n") if r and not r.startswith(b"#")}
    done = {own(b, d) for b in ledgers.values() for d in rows_of(b)}

    def value(old, docid, where):
        if old in ledgers:
            return own(ledgers[old], docid)
        if old != b"absent" and old not in done:
            kept.append(f"{where}: {old.decode()[:12]}")
        return old

    # A response golden shows the document that its case row asks for.
    shown = {}
    for line in (case / "case.tsv").read_bytes().split(b"\n"):
        if m := ROW.match(line):
            shown[line.split(b"\t")[3].decode()] = m[1]
    for path in sorted(case.rglob("*")):
        rel = path.relative_to(case)
        if not path.is_file() or rel.parts[0] in ("tree", "worktree", "after"):
            continue
        data = path.read_bytes()
        if rel.name == "case.tsv":
            lines = data.split(b"\n")
            for i, line in enumerate(lines):
                if m := ROW.match(line):
                    lines[i] = POSTED.sub(lambda f: f[1] + value(f[2], m[1], f"{case.name}/{rel}:{i + 1}"), line)
            new = b"\n".join(lines)
        else:
            new = data.replace(OLD, NEW)
            if b"<form" in new:
                m = PAGE.fullmatch(str(rel))
                docid = m[1].encode() if m else shown[str(rel)]
                assert len(FIELD.findall(new)) == 1, path
                new = FIELD.sub(lambda f: f[1] + value(f[2], docid, f"{case.name}/{rel}") + f[3], new)
        if new != data:
            path.write_bytes(new)
            changed += 1
print(f"pdl: {changed} files", *kept, sep="\n  kept ")
