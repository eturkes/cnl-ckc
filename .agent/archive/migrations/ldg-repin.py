#!/usr/bin/env python3
# Contract ldg: the page of a refused name or comment says what to change, + a C1 control in the name is
# refused. Re-pins the tests/ui answers whose detail names the field, by exact copy; `c1-valid` (a C1
# name) becomes the answer of its sibling with DEL. Other bytes stay. Idempotent.
# usage: python3 -I .agent/archive/migrations/ldg-repin.py <repo-root>
import pathlib
import sys

assert len(sys.argv) == 2, "usage: ldg-repin.py <repo-root>"
UI = pathlib.Path(sys.argv[1]).resolve() / "tests/ui"
assert UI.is_dir(), f"no {UI}"
OLD = "The submitted form was not valid. Go back to the document page, reload it, and submit the decision again."
NEW = {
    "reviewer": "The reviewer name is empty, or it holds a tab or a hidden control character. The decision was not recorded. Go back to the document page, type the name again, and submit the decision again.",
    "comment": "The comment holds a line break, a tab or a hidden control character. The decision was not recorded. Go back to the document page, type the comment again on one line, and submit the decision again.",
}
site = lambda copy, field: f"<p>{copy}</p>\n<!-- ui: verdict: invalid {field} -->".encode()
changed = 0


def put(path, data):
    global changed
    if path.read_bytes() != data:
        path.write_bytes(data)
        changed += 1


for path in sorted(UI.rglob("*.stdout.golden")):
    data = path.read_bytes()
    for field, copy in NEW.items():
        data = data.replace(site(OLD, field), site(copy, field))
    put(path, data)
grammar = UI / "red/verdict-field-grammar"
put(grammar / "c1-valid.stdout.golden", (grammar / "reviewer-del.stdout.golden").read_bytes())
print(f"ldg: {changed} files")
