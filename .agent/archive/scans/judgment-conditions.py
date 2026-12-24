"""ACE `If` rules whose condition holds a judgment word (class judgment-condition of docs/m7-gap-taxonomy.md): the
words are read as parts of a hyphenated noun too, so the count = a lower bound of the conditions a clinician judges.
usage: python3 -I .agent/archive/scans/judgment-conditions.py <repo-root> [list]"""
import collections, re, sys
from pathlib import Path

WORD = re.compile(r"outweighs?|appropriate|feasible|needed|sufficient|likely")


def judged(line):
    """The judgment words of a rule's condition; None = the line is no `If` rule."""
    m = re.fullmatch(r"If (.+?) then .+", line.strip())
    return m and [w for w in re.split(r"[^a-z]+", m[1]) if WORD.fullmatch(w)]


assert judged("If a benefit outweighs a risk then a clinician waits.") == ["outweighs"]
assert judged("If a patient waits then a therapy is appropriate.") == []
assert judged("A therapy is appropriate.") is None
root = Path(sys.argv[1])
for guideline in sorted(p for p in (root / "guidelines").iterdir() if (p / "ace").is_dir()):
    rules, held, documents, words = 0, 0, set(), collections.Counter()
    files = sorted((guideline / "ace").glob("*.ace"))
    for f in files:
        for line in f.read_text(encoding="utf-8").splitlines():
            hits = judged(line)
            if hits is None:
                continue
            rules += 1
            if hits:
                held += 1
                documents.add(f.stem)
                words.update(w.removesuffix("s") if w == "outweighs" else w for w in set(hits))
                if sys.argv[2:] == ["list"]:
                    print(f"{f.stem}\t{line}")
    each = ", ".join(f"{w} {n}" for w, n in words.most_common())
    print(f"{guideline.name}: {held} of {rules} If rules in {len(documents)} of {len(files)} documents: {each}")
