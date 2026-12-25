"""Census of the condition lemmas of a guideline (contract jdg P4): every noun, verb, adjective + qualifier word that a
clause body of pl/*.pl states, the number of sentences that state it, its disposition (RULED, else out) → words.tsv.
usage: python3 -I census.py <repo-root> <guideline-id> [--triples]
--triples = the (document, sentence, word) records the table's judgment rows ask for, in emission order: an
independent reading of the compiled clauses, compared with the compiled records."""
import re, sys
from collections import defaultdict
from pathlib import Path

ATOM = r"('(?:[^']|'')*'|[a-z][A-Za-z0-9_]*)"
ARG = r"(?:'(?:[^']|'')*'(?:\((?:[^()']|'(?:[^']|'')*'|\([^()]*\))*\))?|[A-Za-z0-9_]+)"
SLOT = {
    "noun": re.compile(rf"guideline_entity\({ARG},{ARG},{ATOM},"),
    "verb": re.compile(rf"guideline_event\({ARG},{ARG},{ATOM}\)"),
    "adjective": re.compile(rf"guideline_property\({ARG},{ARG},{ATOM},"),
    "qualifier": re.compile(rf"guideline_qualifier\({ARG},{ARG},{ATOM},{ATOM}\)"),
}
IN = {
    "appropriate": "fit", "needed": "need", "feasible": "feasibility", "possible": "feasibility",
    "likely": "expectation", "indicated": "fit", "relevant": "fit", "warranted": "fit",
    "unexpected": "a result against what the clinician expects", "addressable": "feasibility",
    "ineffective": "adequacy", "unsuccessful": "adequacy", "unclear": "benefit + risk that nobody can state",
    "unnecessary": "need", "meaningfully": "adequacy", "possibly": "expectation",
    "outweigh": "benefit against risk", "match": "benefit against risk", "require": "need",
    "warrant": "fit", "suspect": "expectation", "indicate": "what a finding means",
    "need": "need (s57-05 S13 states another sense, the amount a tolerant patient takes: a finding)",
    "appropriate-medical-supervision": "fit", "practicable-clinical-practice-setting": "feasibility",
    "expected-pain-duration": "expectation", "expected-pain-and-function-opioid-benefit": "expectation",
    "clear-opioid-benefit": "graded benefit", "unclear-benefit-risk-balance": "benefit against risk",
    "benefit-risk-favorable-opioid-reduction-goal": "benefit against risk",
    "harmful-opioid-therapy": "graded risk", "ineffective-opioid-therapy": "adequacy",
    "insufficient-nonpharmacologic-approach-response": "adequacy",
    "insufficient-nonpharmacologic-intervention-response": "adequacy", "inadequate-insurance": "adequacy",
    "sufficient-opioid-use-disorder-treatment-capacity": "adequacy",
    "meaningful-functional-goal": "adequacy",
    "meaningful-sustained-function-improvement-over-pre-opioid-baseline": "adequacy",
    "meaningful-sustained-pain-improvement-over-pre-opioid-baseline": "adequacy",
    "undue-travel-burden": "adequacy", "major-implication": "graded risk",
    "high-risk-opioid-regimen": "graded risk", "higher-opioid-use-disorder-or-overdose-risk": "graded risk",
    "high-suicide-risk": "graded risk", "high-near-term-dying-risk": "prognosis",
    "imminent-opioid-regimen-harm-risk": "graded risk",
    "poor-return-to-previous-function-prognosis": "prognosis",
    "potentially-reversible-cause": "prognosis", "potentially-reversible-chronic-pain-cause": "prognosis",
    "very-limited-oral-naltrexone-circumstance": "fit", "opioid-taper-indication": "fit",
    "opioid-discontinuation-indication": "fit", "opioid-dosage-reduction-indication": "fit",
    "opioid-use-disorder-treatment-need": "need", "substance-use-disorder-treatment-need": "need",
    "unexpected-toxicology-result": "a result against what the clinician expects",
    "unexpected-screening-toxicology-test-result": "a result against what the clinician expects",
    "unexpected-toxicology-screening-result": "a result against what the clinician expects",
}
OUT = {
    "contraindicated": "stated by a label or a record", "available": "a resource exists",
    "ready": "the patient's own state", "acute": "current finding", "severe": "current finding",
    "moderate": "current finding", "pregnant": "current finding", "struggle": "what the patient reports",
    "assess": "an act", "determine": "a completed act", "benefit": "what is weighed, without a grade",
    "risk": "what is weighed, without a grade", "opioid-benefit": "what is weighed, without a grade",
    "opioid-risk": "what is weighed, without a grade", "overdose-risk": "what is weighed, without a grade",
    "lost-tolerance-high-dose-return-risk": "a risk without a grade, from a recorded taper or release",
    "continued-opioid-benefit": "what is weighed, without a grade",
    "continued-opioid-risk": "what is weighed, without a grade",
    "benefit-risk-consensus": "an agreement happened",
    "expected-benefit-over-risk-determination": "a determination happened",
    "continued-opioid-benefit-perception": "the patient's belief",
    "unfavorable-continued-opioid-benefit-risk-assessment": "the patients' belief (projection notes, s28-07)",
    "evidence-of-opioid-benefit": "a record exists", "possible-inpatient-admission": "the care setting's own plan",
    "clinically-significant-psychological-distress": "current finding",
    "impending-event-warning-sign": "a finding", "unanticipated-tapering-challenge": "an event",
    "taper-progress-failure-despite-opioid-related-harm": "an event",
}


def bodies(path):
    s = 0
    for line in path.read_text(encoding="utf-8").splitlines():
        if m := re.match(r"% S(\d+): ", line):
            s = int(m[1])
        elif " :- " in line and not line.startswith(":-"):
            yield s, line.split(" :- ", 1)[1]


def main():
    base = Path(sys.argv[1]) / "guidelines" / sys.argv[2]
    stated, per = defaultdict(set), defaultdict(set)
    documents = sorted((base / "pl").glob("*.pl"))
    for f in documents:
        for s, body in bodies(f):
            for kind, r in SLOT.items():
                for m in r.finditer(body):
                    w = m[m.lastindex or 1].strip("'").replace("''", "'")
                    stated[kind, w].add((f.stem, s))
                    per[f.stem, s].add(w)
    if sys.argv[3:] == ["--triples"]:
        rows = [r.split("\t") for r in (base / "vocabulary.tsv").read_text(encoding="utf-8").splitlines()]
        marks = [r[1] for r in rows if r[0] == "judgment"]
        for (d, s), words in sorted(per.items()):
            for w in marks:
                if w in words:
                    print(f"{d}\t{s}\t{w}")
        return
    words = {w for _, w in stated}
    assert not IN.keys() & OUT.keys() and not IN.keys() - words and not OUT.keys() - words, (IN.keys() - words, OUT.keys() - words)
    print("# kind\tlemma\tsentences\tdisposition\treason")
    order = list(SLOT)
    for (kind, w), at in sorted(stated.items(), key=lambda x: (order.index(x[0][0]), x[0][1])):
        ruling = f"in\t{IN[w]}" if w in IN else f"out\t{OUT.get(w, '-')}"
        print(f"{kind}\t{w}\t{len(at)}\t{ruling}")


main()
