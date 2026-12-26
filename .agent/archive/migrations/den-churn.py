#!/usr/bin/env python3
# Contract den P0: the corpus churn of the whole-denial revision, read from the printed text alone.
# Each compiled document = its bytes at <base> + the declaration pair + one guideline_extent/2 clause after
# the operator clause of each denied box (an odd number of `-` on the path) + one goal per denied box of a
# body. Each extent is counted from the printed records: a statement's clauses with that context, a body's
# goals with that context + the entity literal that a bounded time quantity leaves out.
# usage: python3 -I .agent/archive/migrations/den-churn.py <repo-root> <base-commit> <guideline-id>
import re
import subprocess
import sys

ROOT, BASE, GID = sys.argv[1:]
PAIR = ":- multifile(guideline_extent/2).\n:- discontiguous(guideline_extent/2).\n"
GOAL = re.compile(r"guideline_extent\(([A-Z][A-Z0-9]*),(\d+)\), |, guideline_extent\(([A-Z][A-Z0-9]*),(\d+)\)(?=\.$|, )")
BUILTIN = ("guideline_satisfies(", "guideline_product(", "guideline_quotient(")


def git(*args):
    return subprocess.run(["git", "-C", ROOT, *args], check=True, capture_output=True, text=True).stdout


def split(text):
    out, depth, quoted, start, i = [], 0, False, 0, 0
    while i < len(text):
        c = text[i]
        if quoted:
            i += c == "\\"
            quoted = c != "'"
        elif c == "'":
            quoted = True
        elif c in "([":
            depth += 1
        elif c in ")]":
            depth -= 1
        elif c == "," and depth == 0:
            out.append(text[start:i].strip())
            start = i + 1
        i += 1
    return out + [text[start:].strip()]


def args(literal):
    return split(literal[literal.index("(") + 1:-1])


def extents(literals):
    records = [(l, args(l)) for l in literals if l.startswith("guideline_") and not l.startswith(BUILTIN)]
    edges = {a[1]: (a[0], a[2]) for l, a in records if l.startswith("guideline_operator(")}

    def denied(box):
        outer, op = edges[box]
        return (op == "-") != (outer != "actual" and denied(outer))

    out = {}
    for box in filter(denied, edges):
        inside = [(l, a) for l, a in records if a[0] == box and not l.startswith("guideline_extent(")]
        named = {a[1] for l, a in inside if l.startswith("guideline_entity(")}
        left_out = [a for l, a in inside if l.startswith("guideline_cardinality(") and a[1] not in named]
        out[box] = len(inside) + len(left_out)
    return out


def alike(a, b):
    # one clause text up to its variable letters: `_` = a variable of its own, a quoted atom = itself
    def shape(text):
        names, fresh = {}, iter(range(10**6))
        def name(m):
            v = m.group(1)
            return m.group(0) if v is None else f"V{names.setdefault(v if v != '_' else next(fresh), len(names))}"
        return re.sub(r"'(?:[^'\\]|\\.)*'|\b(_|[A-Z][A-Z0-9]*)\b", name, text)
    return shape(a) == shape(b)


docs = heads = goals = boxes = 0
for path in git("ls-files", f"guidelines/{GID}/pl").split():
    old, new = git("show", f"{BASE}:{path}"), open(f"{ROOT}/{path}", encoding="utf-8").read()
    assert new.count(PAIR) == 1, path
    kept, block, body = [], [], None

    def close():
        global heads, boxes
        stated = {}
        for i, (h, goals_of) in enumerate(block):
            if h.startswith("guideline_extent("):
                box, n = args(h)
                previous, siblings = block[i - 1]
                assert previous.startswith("guideline_operator("), (path, h)
                assert alike(f"{args(previous)[1]} :- {siblings}", f"{box} :- {goals_of}"), (path, h)
                assert box not in stated, (path, h)
                stated[box] = int(n)
        want = extents([h for h, _ in block])
        assert stated == want, (path, stated, want)
        heads += len(stated)
        block.clear()

    for line in new.replace(PAIR, "").splitlines(keepends=True):
        clause = line.startswith("guideline_") and not line.startswith(("guideline_schema", "guideline_document"))
        head, _, goalstext = line.rstrip("\n").removesuffix(".").partition(" :- ") if clause else (None, None, "")
        shape = re.sub(r"\b(_|[A-Z][A-Z0-9]*)\b", "V", goalstext)
        if not clause or shape != body:
            close()
        body = shape if clause else None
        if not clause:
            kept.append(line)
            continue
        block.append((head, goalstext))
        literals = split(goalstext) if goalstext else []
        stated = sorted((args(l)[0], int(args(l)[1])) for l in literals if l.startswith("guideline_extent("))
        want = sorted(extents(literals).items())
        assert stated == want, (path, line[:160], stated, want)
        goals += bool(stated)
        boxes += len(stated)
        if not head.startswith("guideline_extent("):
            kept.append(GOAL.sub("", line) if stated else line)
    close()
    assert "".join(kept) == old, (path, next((a, b) for a, b in zip(kept, old.splitlines(keepends=True)) if a != b))
    docs += 1
print(f"den-churn: {docs} documents = {BASE} + the pair; {heads} extent clauses; {goals} clauses ask {boxes} extents")
