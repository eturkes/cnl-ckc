#!/usr/bin/env python3
"""DC D8 independent churn oracle; Python stdlib, no compiler calls.

Usage: python3 -I dc-churn.py <base-commit> <repo-root> [--capture <tsv>] [--self-test]
Exit 0 = the working products equal the prediction, 1 = an unpredicted change or an input error,
2 = a broken self-test (a plant the oracle failed to catch).

Inputs = the base commit's blobs (`guidelines/*/pl/*.pl`, `guidelines/*/queries/traces/*.pl`,
`guidelines/*/vocabulary.tsv`) + contract dc D2/E1; the working bytes only enter the compare.
Prediction (contract dc D2): per `% S<n>:` block, variant groups = maximal runs of consecutive
clause lines whose bodies agree once a trailing pre-unit scope guard is set aside and each
variable is renamed by first occurrence in the body (a body singleton reads as `_`); a sentence's
body-less lines = its root group; documentary records (schema, document, supersession) stay
outside. A group holding a should|must|may edge head or positive operator goal, and no
`guideline_exclusion/1` head, ends every clause with the scope guard. Traces: a node naming a
newly guarded clause gets the new line's digest + a `naf(guideline_exclusion(Key))` child.
`--capture` = the seed base's obligations, each variant's ordered ground heads
(`<docid>\\t<s>\\t<variant>\\t<i>\\t<head>` per proved head in payload order, gzip or plain; i = 0 + an
empty head = a variant proving none): per sentence the captured variant ids read 1..n, the groups = the variants in
order, each group's clause count = its head count and each clause head one-way matches its ground
head, both ways (a grouped sentence without obligations or the reverse); any difference refuses the
input, never a guess. `--self-test` = contract dc D8's plants, each a real corpus instance graded by
the main path's own comparisons (`check_file` on a temporary working tree, `capture_findings`) after a
positive control reads the real inputs equal: a missed clause, a guard on a non-deontic group, the
wrong Horn arm (the guard moved to a bare arm, else the last guarded arm left bare), a guarded
exclusion clause; with `--capture`, a dropped head, a ground head whose `'$guideline_id'` sentence
moved, every arm of a multi-arm sentence labeled arm 1. A plant read equal, a failed control or a
plant without an instance = rc 2.
"""

from __future__ import annotations

import functools
import gzip
import hashlib
import re
import subprocess
import sys
import tempfile
from pathlib import Path

RECORDS = ("guideline_schema_version(", "guideline_document(", "guideline_supersession(")
DEONTIC = (",should)", ",must)", ",may)")


@functools.lru_cache(maxsize=None)
def git_show(root: Path, rev: str, path: str) -> bytes:
    return subprocess.run(["git", "-C", str(root), "show", f"{rev}:{path}"],
                          check=True, capture_output=True).stdout


@functools.lru_cache(maxsize=None)
def git_ls_all(root: Path, rev: str) -> tuple[str, ...]:
    return tuple(subprocess.run(["git", "-C", str(root), "ls-tree", "-r", "--name-only", rev],
                                check=True, capture_output=True, text=True).stdout.split("\n"))


def git_ls(root: Path, rev: str, pattern: str) -> list[str]:
    rx = re.compile(pattern)
    return [p for p in git_ls_all(root, rev) if rx.fullmatch(p)]


def split_top(text: str, sep: str = ",") -> list[str]:
    """Split on `sep` at depth 0, outside quoted atoms."""
    out, depth, quoted, esc, start = [], 0, False, False, 0
    for i, c in enumerate(text):
        if esc:
            esc = False
        elif quoted and c == "\\":
            esc = True
        elif c == "'":
            quoted = not quoted
        elif not quoted and c in "([":
            depth += 1
        elif not quoted and c in ")]":
            depth -= 1
        elif not quoted and depth == 0 and text.startswith(sep, i):
            out.append(text[start:i].strip())
            start = i + len(sep)
    out.append(text[start:].strip())
    return out


VAR = re.compile(r"(?<![A-Za-z0-9_'])([A-Z][A-Za-z0-9_]*|_)(?![A-Za-z0-9_(])")


def tokens_outside_quotes(text: str) -> list[tuple[int, int, str]]:
    """Variable tokens (start, end, name) outside quoted atoms."""
    spans, quoted, esc, start = [], False, False, 0
    plain = []
    for i, c in enumerate(text):
        if esc:
            esc = False
        elif quoted and c == "\\":
            esc = True
        elif c == "'":
            if not quoted:
                plain.append((start, i))
            quoted = not quoted
            if not quoted:
                start = i + 1
    if not quoted:
        plain.append((start, len(text)))
    for a, b in plain:
        for m in VAR.finditer(text, a, b):
            spans.append((m.start(), m.end(), m.group(1)))
    return spans


def split_clause(line: str) -> tuple[str, str | None]:
    body_at = None
    quoted, esc, depth = False, False, 0
    for i, c in enumerate(line):
        if esc:
            esc = False
        elif quoted and c == "\\":
            esc = True
        elif c == "'":
            quoted = not quoted
        elif not quoted and c in "([":
            depth += 1
        elif not quoted and c in ")]":
            depth -= 1
        elif not quoted and depth == 0 and line.startswith(" :- ", i):
            body_at = i
            break
    assert line.endswith("."), line[:80]
    if body_at is None:
        return line[:-1], None
    return line[:body_at], line[body_at + 4:-1]


def is_guard(goal: str) -> bool:
    return goal.startswith("\\+ guideline_exclusion(") and goal.endswith(")")


def body_key(body: str | None) -> str | None:
    """A body's identity up to renaming; a body singleton reads as `_`; a trailing guard aside."""
    if body is None:
        return None
    goals = split_top(body)
    if goals and is_guard(goals[-1]):
        goals = goals[:-1]
    text = ", ".join(goals)
    toks = tokens_outside_quotes(text)
    counts: dict[str, int] = {}
    for _, _, name in toks:
        if name != "_":
            counts[name] = counts.get(name, 0) + 1
    names: dict[str, str] = {}
    out, last = [], 0
    for a, b, name in toks:
        out.append(text[last:a])
        if name == "_" or counts[name] == 1:
            out.append("_")
        else:
            names.setdefault(name, f"V{len(names)}")
            out.append(names[name])
        last = b
    out.append(text[last:])
    return "".join(out)


def deontic_term(goal: str) -> bool:
    return goal.startswith("guideline_operator(") and goal.endswith(DEONTIC)


def guard_line(line: str, guard: str) -> str:
    head, body = split_clause(line)
    if body is not None and is_guard(split_top(body)[-1]):
        return line
    return f"{head} :- {guard}." if body is None else f"{head} :- {body}, {guard}."


def predict_document(text: str, guard: str) -> tuple[str, dict, list]:
    """(predicted text, {old line: new line}, groups[(s, [lines], deontic, exclusion)])"""
    lines = text.split("\n")
    out, changed, groups = [], {}, []
    s, block = 0, []

    def flush():
        nonlocal block
        runs, key = [], object()
        for ln in block:
            k = body_key(split_clause(ln)[1])
            if not runs or k != key:
                runs.append([])
                key = k
            runs[-1].append(ln)
        for run in runs:
            heads = [split_clause(ln)[0] for ln in run]
            body = split_clause(run[0])[1]
            goals = [] if body is None else split_top(body)
            excl = any(h.startswith("guideline_exclusion(") for h in heads)
            deon = any(deontic_term(h) for h in heads) or any(deontic_term(g) for g in goals)
            groups.append((s, run, deon, excl))
            for ln in run:
                new = guard_line(ln, guard) if deon and not excl else ln
                if new != ln:
                    changed[ln] = new
                out.append(new)
        block = []

    for ln in lines:
        m = re.match(r"% S(\d+):", ln)
        if m:
            flush()
            s = int(m.group(1))
            out.append(ln)
        elif ln.startswith("guideline_") and not ln.startswith(RECORDS) and s > 0:
            block.append(ln)
        else:
            flush()
            out.append(ln)
    flush()
    return "\n".join(out), changed, groups


LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"


def var_name(n: int) -> str:
    return LETTERS[n % 26] + ("" if n < 26 else str(n // 26))


def read_v1_line(line: str) -> str:
    """sgw: each `_` → the letter of its variable number among the line's variables."""
    toks = tokens_outside_quotes(line)
    seen: dict[str, int] = {}
    n = 0
    out, last = [], 0
    for a, b, name in toks:
        out.append(line[last:a])
        if name == "_":
            out.append(var_name(n))
            n += 1
        else:
            if name not in seen:
                seen[name] = n
                n += 1
            out.append(name)
        last = b
    out.append(line[last:])
    return "".join(out)


def digest(line: str) -> str:
    return hashlib.sha256((read_v1_line(line) + "\n").encode()).hexdigest()


def matching(text: str, i: int) -> int:
    """text[i] = an opening bracket → the index of its partner (quoted atoms skipped)."""
    depth, quoted, esc = 0, False, False
    for j in range(i, len(text)):
        c = text[j]
        if esc:
            esc = False
        elif quoted:
            if c == "\\":
                esc = True
            elif c == "'":
                quoted = False
        elif c == "'":
            quoted = True
        elif c in "([":
            depth += 1
        elif c in ")]":
            depth -= 1
            if depth == 0:
                return j
    raise ValueError("unbalanced trace term")


NODE = re.compile(r"clause\(sentence\([^)]*\),clause_sha256\(('?)([0-9a-f]{64})\1\),\[")


def predict_trace(text: str, by_digest: dict[str, str], key_atom: str) -> str:
    """A node naming a newly guarded clause: the new line's digest + the guard's NAF child last."""
    child = f"naf(guideline_exclusion({key_atom}))"
    edits = []
    for m in NODE.finditer(text):
        new_line = by_digest.get(m.group(2))
        if new_line is None:
            continue
        lb = m.end() - 1
        rb = matching(text, lb)
        new = digest(new_line)
        edits.append((m.start(1), m.end(2) + len(m.group(1)), f"'{new}'" if new[0].isdigit() else new))
        edits.append((rb, rb, child if rb == lb + 1 else "," + child))
    for a, b, s in sorted(edits, reverse=True):
        text = text[:a] + s + text[b:]
    return text


def scope_key(table: bytes) -> str | None:
    for row in table.decode().split("\n"):
        f = row.split("\t")
        if len(f) == 3 and f[0] == "scope":
            k = f[2]
            return k if re.fullmatch(r"[a-z][a-z0-9_]*", k) else "'" + k + "'"
    return None


TOKEN = re.compile(r"""\s*(?:(?P<q>'(?:[^'\\]|\\.)*')|(?P<v>[A-Z_][A-Za-z0-9_]*)|(?P<n>-?[0-9]+(?:\.[0-9]+)?)"""
                   r"""|(?P<a>[a-z][A-Za-z0-9_]*|\[\]|\{\}|[-+*/\\^<>=~:.?@#&$]+)|(?P<p>[()\[\],|]))""")


def parse_term(text: str):
    """A writeq term → ('a', name) | ('n', text) | ('v', name) | ('c', name, args); lists = '[|]' cells."""
    toks, at = [], 0
    while at < len(text):
        m = TOKEN.match(text, at)
        if m is None or m.end() == at:
            raise ValueError(f"untokenizable term at {at}: {text[at:at + 40]!r}")
        kind = m.lastgroup
        val = m.group(kind)
        if kind == "q" and re.fullmatch(r"[a-z][A-Za-z0-9_]*", val[1:-1]):
            kind, val = "a", val[1:-1]
        toks.append((kind, val, m.start(kind), m.end(kind)))
        at = m.end()
    pos = 0

    def take(v=None):
        nonlocal pos
        tok = toks[pos]
        if v is not None and tok[1] != v:
            raise ValueError(f"expected {v!r} got {tok[1]!r} in {text[:60]!r}")
        pos += 1
        return tok

    def term():
        kind, val, _, end = take()
        if kind == "p" and val == "[":
            if toks[pos][1] == "]":
                take("]")
                return ("a", "[]")
            items = [term()]
            while toks[pos][1] == ",":
                take(",")
                items.append(term())
            tail = ("a", "[]")
            if toks[pos][1] == "|":
                take("|")
                tail = term()
            take("]")
            for item in reversed(items):
                tail = ("c", "[|]", [item, tail])
            return tail
        if kind in ("a", "q") and pos < len(toks) and toks[pos][1] == "(" and toks[pos][2] == end:
            take("(")
            args = [term()]
            while toks[pos][1] == ",":
                take(",")
                args.append(term())
            take(")")
            return ("c", val, args)
        if kind in ("a", "q"):
            return ("a", val)
        if kind in ("n", "v"):
            return (kind, val)
        raise ValueError(f"unexpected {val!r} in {text[:60]!r}")

    out = term()
    if pos != len(toks):
        raise ValueError(f"trailing tokens in {text[:60]!r}")
    return out


def ground(t) -> bool:
    return t[0] != "v" and (t[0] != "c" or all(ground(a) for a in t[2]))


def matches(pattern, term, env: dict) -> bool:
    """One-way match: the clause head (variables bind consistently, `_` anything) onto a ground head."""
    if pattern[0] == "v":
        if pattern[1] == "_":
            return True
        if pattern[1] in env:
            return env[pattern[1]] == term
        env[pattern[1]] = term
        return True
    if pattern[0] != term[0] or pattern[1] != term[1]:
        return False
    if pattern[0] == "c":
        return len(pattern[2]) == len(term[2]) and all(matches(p, t, env) for p, t in zip(pattern[2], term[2]))
    return True


def cross_check(runs: list[list[str]], variants: list[tuple[str, list]]) -> str | None:
    """The grouped runs of one sentence vs its captured (variant id, ordered ground heads) list: None =
    equal, else the first difference; the ids must read 1..n in payload order (one obligation each)."""
    ids = [v for v, _ in variants]
    if ids != [str(n) for n in range(1, len(ids) + 1)]:
        return f"captured variant ids {ids} != 1..{len(ids)}"
    if len(runs) != len(variants):
        return f"{len(runs)} groups != {len(variants)} captured variants"
    for k, (run, (_, heads)) in enumerate(zip(runs, variants), 1):
        if len(run) != len(heads):
            return f"variant {k}: {len(run)} clauses != {len(heads)} captured heads"
        for j, (line, head) in enumerate(zip(run, heads), 1):
            if not matches(parse_term(split_clause(line)[0]), head, {}):
                return f"variant {k} head {j}: the clause head does not match the captured ground head"
    return None


def moved(t):
    """A ground head whose first `'$guideline_id'` sentence number moved by one (the head plant)."""
    if t[0] != "c":
        return None
    if t[1] == "'$guideline_id'" and len(t[2]) == 5 and t[2][2][0] == "n":
        return ("c", t[1], t[2][:2] + [("n", str(int(t[2][2][1]) + 1))] + t[2][3:])
    for i, a in enumerate(t[2]):
        m = moved(a)
        if m is not None:
            return ("c", t[1], t[2][:i] + [m] + t[2][i + 1:])
    return None


def check_file(root: Path, rel: str, pred: str) -> str | None:
    """The one product comparison (main path + plants): the working file at root/rel vs its prediction."""
    work = (root / rel).read_text() if (root / rel).exists() else None
    return None if work == pred else f"{rel}: working bytes != prediction"


def load_capture(path: Path) -> tuple[dict, list[str]]:
    """(sentence → [(variant id, ordered ground heads)], load findings): rows in payload order, one
    obligation = one maximal run of rows sharing a variant id, heads i = 1..n (or one i = 0 row)."""
    cap: dict[tuple[str, int], list[tuple[str, list]]] = {}
    findings: list[str] = []
    text = gzip.decompress(path.read_bytes()).decode() if path.suffix == ".gz" else path.read_text()
    for n, row in enumerate(text.split("\n"), 1):
        if not row:
            continue
        f = row.split("\t")
        if len(f) != 5 or not f[1].isdigit() or not f[3].isdigit():
            findings.append(f"capture line {n}: not <docid> <s> <variant> <i> <head>")
            continue
        d, s, variant, i, head = f[0], int(f[1]), f[2], int(f[3]), f[4]
        variants = cap.setdefault((d, s), [])
        if not variants or variants[-1][0] != variant or (i == 1 and variants[-1][1]) or i == 0:
            variants.append((variant, []))
        heads = variants[-1][1]
        if i == 0:
            if head:
                findings.append(f"capture line {n}: i = 0 with a head")
            continue
        if i != len(heads) + 1:
            findings.append(f"capture line {n}: {d} S{s} variant {variant} head {i} after {len(heads)}")
            continue
        t = parse_term(head)
        if not ground(t):
            findings.append(f"capture line {n}: nonground head")
            continue
        heads.append(t)
    return cap, findings


def capture_findings(grouping: dict, cap: dict) -> list[str]:
    """Both ways: every grouped sentence = its captured obligations (cross_check), and no other."""
    out = []
    for k in sorted(set(grouping) | set(cap)):
        if k not in cap:
            out.append(f"{k[0]} S{k[1]}: grouped, not captured")
        elif k not in grouping:
            out.append(f"{k[0]} S{k[1]}: captured, not grouped")
        elif diff := cross_check(grouping[k], cap[k]):
            out.append(f"{k[0]} S{k[1]}: grouping vs capture: {diff}")
    return out


def strip_guard(line: str) -> str:
    head, body = split_clause(line)
    goals = [] if body is None else split_top(body)
    if not goals or not is_guard(goals[-1]):
        return line
    return f"{head}." if len(goals) == 1 else f"{head} :- {', '.join(goals[:-1])}."


def plants(docs: list[tuple[str, str, list]], guard: dict[str, str]) -> dict[str, tuple[str, str, int]]:
    """Contract dc D8's product plants on real corpus instances: name → (pl, planted text, sentence)."""
    def edit(pred: str, lines: list[str], f) -> str:
        out = pred.split("\n")
        for ln in lines:
            out[out.index(ln)] = f(ln)
        return "\n".join(out)

    found: dict[str, tuple[str, str, int]] = {}
    for pl, pred, groups in docs:
        g = guard[pl]
        by_s: dict[int, list] = {}
        for s, run, deon, excl in groups:
            by_s.setdefault(s, []).append((run, deon, excl))
        for s, runs in sorted(by_s.items()):
            new = lambda run: [guard_line(ln, g) for ln in run]
            for run, deon, excl in runs:
                if deon and not excl and "missed" not in found:
                    found["missed"] = (pl, edit(pred, new(run)[:1], strip_guard), s)
                bare = [ln for ln in run if guard_line(ln, g) != ln]
                if not deon and not excl and bare and "non-deontic" not in found:
                    found["non-deontic"] = (pl, edit(pred, bare[:1], lambda ln: guard_line(ln, g)), s)
                if excl and "exclusion" not in found:
                    found["exclusion"] = (pl, edit(pred, run[:1], lambda ln: guard_line(ln, g)), s)
            # A sentence's arms (≥ 2 non-exclusion variant groups): the guard moved to a bare arm, or
            # (CDC holds only all-deontic splits) the last guarded arm left bare = a boundary error.
            arms = [(run, deon) for run, deon, excl in runs if not excl]
            on = [run for run, deon in arms if deon]
            off = [run for run, deon in arms if not deon]
            if len(arms) > 1 and on and "horn-arm" not in found:
                moved_arm = edit(pred, new(on[-1]), strip_guard)
                if off:
                    moved_arm = edit(moved_arm, off[0], lambda ln: guard_line(ln, g))
                found["horn-arm"] = (pl, moved_arm, s)
    return found


GID_S = re.compile(r"('\$guideline_id'\([a-z]+,(?:'(?:[^'\\]|\\.)*'|[a-z][A-Za-z0-9_]*),)([0-9]+),")


def capture_plants(text: str) -> dict[str, tuple[str, str]]:
    """Capture plants on real rows: name → (planted capture text, the `<doc> S<s>` it must name)."""
    rows = text.split("\n")
    cells = [r.split("\t") for r in rows]
    out: dict[str, tuple[str, str]] = {}
    first = next((i for i, c in enumerate(cells) if len(c) == 5 and c[3] == "1"), None)
    if first is not None:
        d, s, v = cells[first][:3]
        last = max(i for i, c in enumerate(cells) if len(c) == 5 and c[:3] == [d, s, v])
        out["capture-count"] = ("\n".join(rows[:last] + rows[last + 1:]), f"{d} S{s}")
        m = GID_S.search(cells[first][4])
        if m:
            head = cells[first][4][:m.start(2)] + str(int(m.group(2)) + 1) + cells[first][4][m.end(2):]
            out["capture-head"] = ("\n".join(rows[:first] + ["\t".join(cells[first][:4] + [head])] + rows[first + 1:]), f"{d} S{s}")
    multi = next(((c[0], c[1]) for c in cells if len(c) == 5 and c[2] == "2"), None)
    if multi:
        relabeled = ["\t".join(c[:2] + ["1"] + c[3:]) if len(c) == 5 and (c[0], c[1]) == multi else r for r, c in zip(rows, cells)]
        out["capture-variant"] = ("\n".join(relabeled), f"{multi[0]} S{multi[1]}")
    return out


def grade(base: str, repo: Path, tree: Path, capture: Path | None) -> tuple[dict, list[str], dict]:
    """The whole oracle: base blobs from `repo`, working products from `tree` → (stats, findings, context)."""
    bad, stats = [], {"documents": 0, "groups": 0, "deontic": 0, "exclusion": 0, "guarded_before": 0, "added": 0}
    docs: list[tuple[str, str, list]] = []
    guards: dict[str, str] = {}
    grouping: dict[tuple[str, int], list[list[str]]] = {}
    paths: list[str] = []
    cap_rows: dict = {}
    if capture:
        cap_rows, findings = load_capture(capture)
        bad += findings
    for table_path in git_ls(repo, base, r"guidelines/[^/]+/vocabulary\.tsv"):
        gdir = table_path.rsplit("/", 1)[0]
        key = scope_key(git_show(repo, base, table_path))
        if key is None:
            continue
        guard = f"\\+ guideline_exclusion({key})"
        by_digest: dict[str, str] = {}
        known: set[str] = set()
        for pl in git_ls(repo, base, re.escape(gdir) + r"/pl/[^/]+\.pl"):
            text = git_show(repo, base, pl).decode()
            pred, changed, groups = predict_document(text, guard)
            docs.append((pl, pred, groups))
            guards[pl] = guard
            paths.append(pl)
            docid = Path(pl).stem
            stats["documents"] += 1
            stats["groups"] += len(groups)
            stats["deontic"] += sum(1 for g in groups if g[2] and not g[3])
            stats["exclusion"] += sum(1 for g in groups if g[3])
            stats["guarded_before"] += text.count("\\+ guideline_exclusion(")
            stats["added"] += len(changed)
            for s, run, _, _ in groups:
                grouping.setdefault((docid, s), []).append(run)
            for old, new in changed.items():
                by_digest[digest(old)] = new
            known.update(digest(ln) for ln in text.split("\n") if ln.startswith("guideline_"))
            if msg := check_file(tree, pl, pred):
                bad.append(msg)
        for tr in git_ls(repo, base, re.escape(gdir) + r"/queries/traces/[^/]+\.pl"):
            text = git_show(repo, base, tr).decode()
            paths.append(tr)
            # The digest emulation (sgw reading) must name a base clause line at every node.
            stray = [m.group(2) for m in NODE.finditer(text) if m.group(2) not in known]
            if stray:
                bad.append(f"{tr}: {len(stray)} trace nodes name no base clause line (digest emulation)")
            pred = predict_trace(text, by_digest, key)
            if msg := check_file(tree, tr, pred):
                bad.append(msg)
    if capture:
        bad += capture_findings(grouping, cap_rows)
    return stats, bad, {"docs": docs, "guards": guards, "paths": paths}


def self_test(base: str, repo: Path, tree: Path, capture: Path | None, ctx: dict) -> list[tuple[str, str]]:
    """Every plant reruns the whole oracle (`grade`) on a planted working tree or capture; a plant counts
    once the planted target is named and an unplanted control run leaves every target unnamed."""
    out = []
    found = plants(ctx["docs"], ctx["guards"])
    with tempfile.TemporaryDirectory(prefix="dc-churn-plants-") as tmp:
        copy = Path(tmp) / "tree"
        for rel in ctx["paths"]:
            if (tree / rel).exists():
                (copy / rel).parent.mkdir(parents=True, exist_ok=True)
                (copy / rel).write_bytes((tree / rel).read_bytes())
        targets = {pl for pl, _, _ in found.values()}
        control = grade(base, repo, copy, None)[1]
        out.append(("control", "FAILED " + ", ".join(sorted(t for t in targets if any(b.startswith(t + ":") for b in control)))
                    if any(b.startswith(t + ":") for t in targets for b in control) else f"ok ({len(targets)} targets unnamed)"))
        for name in ["missed", "non-deontic", "horn-arm", "exclusion"]:
            if name not in found:
                out.append((name, "no instance"))
                continue
            pl, planted, s = found[name]
            (copy / pl).write_text(planted)
            named = any(b.startswith(pl + ":") for b in grade(base, repo, copy, None)[1])
            (copy / pl).write_bytes((tree / pl).read_bytes())
            out.append((name, f"{'caught' if named else 'MISSED'} {pl} S{s}"))
        if capture:
            text = gzip.decompress(capture.read_bytes()).decode() if capture.suffix == ".gz" else capture.read_text()
            cplants = capture_plants(text)
            control = grade(base, repo, tree, capture)[1]
            hit = [w for _, w in cplants.values() if any(w in b for b in control)]
            out.append(("capture-control", f"FAILED {hit}" if hit else f"ok ({len(cplants)} targets unnamed)"))
            for name in ["capture-count", "capture-head", "capture-variant"]:
                if name not in cplants:
                    out.append((name, "no instance"))
                    continue
                planted, want = cplants[name]
                path = Path(tmp) / "capture.tsv"
                path.write_text(planted)
                named = any(want in b for b in grade(base, repo, tree, path)[1])
                out.append((name, f"{'caught' if named else 'MISSED'} {want}"))
    return out


def main(argv: list[str]) -> int:
    base, root = argv[1], Path(argv[2]).resolve()
    capture = Path(argv[argv.index("--capture") + 1]) if "--capture" in argv else None
    stats, bad, ctx = grade(base, root, root, capture)
    print("dc-churn: " + " ".join(f"{k}={v}" for k, v in stats.items()))
    for b in bad:
        print("dc-churn: " + b)
    if "--self-test" in argv:
        verdicts = self_test(base, root, root, capture, ctx)
        for name, verdict in verdicts:
            print(f"dc-churn: plant {name} {verdict}")
        if any(not v.startswith(("caught", "ok")) for _, v in verdicts):
            return 2
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
