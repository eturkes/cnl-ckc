#!/usr/bin/env python3
# Contract frm: the reviewer pages answer under `Referrer-Policy: same-origin`. Re-pins that header line
# in every tests/ui golden; other bytes stay. Idempotent.
# usage: python3 -I .agent/archive/migrations/frm-repin.py <repo-root>
import pathlib
import sys

assert len(sys.argv) == 2, "usage: frm-repin.py <repo-root>"
UI = pathlib.Path(sys.argv[1]).resolve() / "tests/ui"
assert UI.is_dir(), f"no {UI}"
OLD, NEW = b"\nReferrer-Policy: no-referrer\n", b"\nReferrer-Policy: same-origin\n"
changed = 0
for path in sorted(UI.rglob("*.stdout.golden")):
    data = path.read_bytes()
    if data.startswith(b"HTTP ") and OLD in data:
        path.write_bytes(data.replace(OLD, NEW, 1))
        changed += 1
print(f"frm: {changed} files")
