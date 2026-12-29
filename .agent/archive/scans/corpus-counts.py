#!/usr/bin/env python3
"""Counts of one guideline's committed documents that prose + test pins state: corpus-counts.py <root> <id>."""
import re
import sys
from pathlib import Path

base = Path(sys.argv[1], "guidelines", sys.argv[2])
TIME = re.compile(r"guideline_(interval|recurrence|frequency|order|recurrence_window|range)\(")
RECORD = re.compile(r"guideline_judgment\('([^']*)',(\d+),")
docs = {
    p.stem: [l for l in p.read_text().splitlines() if l and not l.startswith((":-", "%"))]
    for p in sorted((base / "pl").glob("*.pl"))
}
clauses = [l for ls in docs.values() for l in ls]
rules = [l for l in clauses if " :- " in l]
records = [m.groups() for l in clauses if (m := RECORD.match(l))]
absences = {
    p.stem: n
    for p in (base / "ace").glob("*.ace")
    if (n := len(re.findall(r"\b(?:does|is) not provably\b", p.read_text())))
}


def holding(test):
    return sum(any(test(l) for l in ls) for ls in docs.values())


for name, value in {
    "documents": len(docs),
    "with a time annotation": holding(TIME.search),
    "with a value comparison": holding(lambda l: "guideline_satisfies(" in l),
    "with a time unit": holding(lambda l: "guideline_unit(" in l),
    "clauses": len(clauses),
    "rule clauses": len(rules),
    "guarded rule clauses": sum("\\+ guideline_exclusion(" in l for l in rules),
    "judgment records": len(records),
    "judgment sentences": len(set(records)),
    "judgment documents": len({d for d, _ in records}),
    "absence conditions": sum(absences.values()),
    "documents with an absence condition": len(absences),
}.items():
    print(f"{value:>7}  {name}")
