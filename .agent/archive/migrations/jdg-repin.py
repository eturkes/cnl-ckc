#!/usr/bin/env python3
# Contract jdg: the declaration block of a compiled document ends with the pair of guideline_judgment/3.
# Re-pins the page cases (tests/ui, tests/ur-ui, tests/sup4-ui): each compiled document + each page that
# shows one gains the pair, the page's line count 2. Other bytes stay. Idempotent.
# usage: python3 -I .agent/archive/migrations/jdg-repin.py <repo-root>
import pathlib
import re
import sys

assert len(sys.argv) == 2, "usage: jdg-repin.py <repo-root>"
TESTS = pathlib.Path(sys.argv[1]).resolve() / "tests"
assert (TESTS / "ui").is_dir(), f"no {TESTS}/ui"
LAST = b":- discontiguous(guideline_evaluation_date/1).\n"
PAIR = b":- multifile(guideline_judgment/3).\n:- discontiguous(guideline_judgment/3).\n"
COUNT = re.compile(rb"(<summary>Compiled Prolog \()(\d+)( lines\))")
changed = 0
for case in ("ui", "ur-ui", "sup4-ui"):
    for path in sorted((TESTS / case).rglob("*")):
        if not path.is_file() or not path.name.endswith((".pl", ".pl.in", ".html")):
            continue
        data = path.read_bytes()
        if LAST not in data or PAIR in data:
            continue
        assert data.count(LAST) == 1, path
        data = data.replace(LAST, LAST + PAIR)
        if path.suffix == ".html":
            data, n = COUNT.subn(lambda m: m[1] + str(int(m[2]) + 2).encode() + m[3], data)
            assert n == 1, path
        path.write_bytes(data)
        changed += 1
print(f"jdg: {changed} files")
