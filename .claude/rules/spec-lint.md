---
paths:
  - ".agent/spec-lint"
  - "rust/ckc/src/check/agent_spec.rs"
  - "rust/ckc/src/check/agent_law.rs"
---

# Spec shape + repository law checks

Repository law = `ckc check` agent-law (`check/agent_law.rs`; firing = the `agent-law-*` rows of `tests/check-mutants/`): local + generated paths ignored (`git check-ignore`: a later pattern that takes one back counts), each rule's header `paths:` over quoted list items, `@.agent/spec.md` the sole import (inside a line too), `Accept:` + a check on each deferred row, no machine path, one-token signs in instruction text (`ops.md` Notation; a backtick span + a `>` line quote, so they keep any sign), no filler word (`CLAUDE.md` `Authoring`) in `README.md`, `CITATION.cff`, `docs/`, the guideline READMEs + both help texts (`justfile`, `rust/ckc/src/lib.rs`), one queue entry in progress.

`.agent/spec-lint` = the template's copy (each refresh overwrites it) = the first step of `just check` (`spec-lint: ok`); `ckc check` agent-spec re-checks sections + `Tasks` grammar (firing = `check_mutants` plants) over the lines spec-lint reads: both skip fenced blocks by Markdown's rule (<= 3 leading spaces; >= 3 backticks with no backtick after them, or tildes; a closer repeats the opener's character, at least as long, nothing after it; `check/agent_spec.rs` `unfenced`) → a fence-rule change lands in both. Parity firing = the unit test `fenced_lines_read_as_spec_lint_reads_them`: nine fence plants in a copy of `.agent/spec.md`, each verdict = spec-lint's rc on that copy (the fence-blind checker reds the six fenced plants, each holding `## Fake`, that spec-lint passes). The pointer rule = last `Tasks` line names `.agent/deferred.md` at the top level, no task row (both); agent-spec alone asks for its `- ` bullet. Firing: a copy of `.agent/spec.md` whose last `Tasks` line is a `- [ ]` row naming the file, or the pointer indented → rc 1 `Tasks last line = pointer to .agent/deferred.md`, agent-spec `Tasks must end on the … pointer`; `git show 0eb3dd55:.agent/spec.md` (`Phase` line 1 `MAINTAIN, scope = …`) → rc 1 `Phase line 1 = <PHASE> — <scope> on one line`; a line opening on inline code (```` ```make``` builds it. ````) followed by `## Fake` → rc 1, the finding naming section `Fake` on its own line.
