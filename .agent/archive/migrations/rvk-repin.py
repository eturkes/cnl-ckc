#!/usr/bin/env python3
# Contract rvk C3..C5: re-pins the tests/ui answers + pages to the generation whose records cells break a
# long run of characters, whose records page words its linked versions anew + whose record sections carry
# the id record-<docid>. Other bytes stay. Idempotent.
# usage: python3 -I .agent/archive/migrations/rvk-repin.py <repo-root>
import pathlib
import sys

assert len(sys.argv) == 2, "usage: rvk-repin.py <repo-root>"
UI = pathlib.Path(sys.argv[1]).resolve() / "tests/ui"
assert UI.is_dir(), f"no {UI}"
SITES = [
    (b"table.records { table-layout: fixed; }", b"table.records { table-layout: fixed; overflow-wrap: anywhere; }"),
    (
        b"<p>Each version links to the stored version of the text that the reviewer read.</p>",
        b"<p>A version that is a link opens the stored version of the text that the reviewer read.</p>",
    ),
    (b'<section id="', b'<section id="record-'),
    (b"records.html#", b"records.html#record-"),
]
changed = 0
for path in sorted(UI.rglob("*")):
    rows = path.name == "assertions.tsv"  # its page parts stand in hex
    if not path.is_file() or not (rows or path.name.endswith((".html", ".golden"))):
        continue
    data = path.read_bytes()
    if not rows and b"<!doctype html>" not in data:
        continue
    new = data
    for old, to in SITES:
        if rows:
            old, to = old.hex().encode(), to.hex().encode()
        if to not in new:
            new = new.replace(old, to)
    if new != data:
        path.write_bytes(new)
        changed += 1
print(f"rvk: {changed} files")
