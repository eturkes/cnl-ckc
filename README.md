# cnl-ckc

cnl-ckc (Controlled Natural Language - Clinical Knowledge Compiler)
turns published clinical guidelines into a computable knowledge base
and records each step from a source passage to its compiled clauses.
Each covered guideline passage is written in Attempto Controlled
English (ACE): sentences that read as plain English and also parse as
formal logic. A compiler turns them into plain Prolog that a standard
Prolog engine can load and query. A reviewer checks each ACE document
beside the exact passage that it came from, every decision stays on
record, and each release states who reviewed it.

## Design

- **One readable source of truth.** Each covered guideline passage
  becomes a short ACE document. The sentences that a reviewer reads are
  the same source that the compiler consumes — there is no second,
  hidden encoding to trust.
- **Plain Prolog as the product.** The compiled knowledge base is
  ordinary Prolog clauses over a small, fixed vocabulary. Modality
  ("should", "must") and negation are recorded as data, not buried in
  code, and a standard Prolog engine can load the result; the project
  tests SWI-Prolog 11.0.4. The file `guidelines/schema.pl` defines the
  numeric comparisons of the conditions. Load it with the documents.
- **Checked compilation.** For every sentence, the compiler makes
  sample facts that satisfy the conditions of the sentence. Before it
  emits anything, it checks that the emitted clauses derive the
  conclusion of the sentence from these facts, for the document alone
  and with the whole guideline loaded. This check finds clauses that do
  not carry their sentence. It does not show that a sentence states
  its passage correctly: the human review checks that. Committed
  questions ship with answers and proof traces that name the exact
  clause lines used.
- **Certified compilation.** `ckc certify` parses every committed
  document again with the upstream ACE parser. It then checks that the
  committed clauses are exactly what the formal specification states
  for that parse. A human therefore does not have to trust the
  compiler program itself.
- **Review against exact versions.** The reviewer site shows each ACE
  document beside its original passage and its compiled Prolog. A
  decision binds to the exact passage and ACE text that the reviewer
  judged, with the meanings that the guideline's word table gives to its
  words. A later change of these marks the decision outdated, and no
  decision is ever deleted. The Prolog is not part of a decision,
  because the certification above ties it to the ACE text.
- **A named trusted base.** The formal specification
  (`rust/ckc-spec/` with the kernel bindings; `ckc trust-audit` counts
  about 20,000 lines) states what the program must do. An AI model
  wrote it, and no human has reviewed it yet. The aim is to make it as
  short as possible and to have a human review it. The kernel of the
  `ckc` program is machine-verified against the specification under a
  pinned verifier. "Audit story" in `docs/REFERENCE.md` lists every
  trusted part and states what the proof shows and what it does not
  show.

## What the repository holds

The original guideline files, stored unchanged with their retrieval
records; the ACE documents, one for each covered guideline passage; the compiled
Prolog; and every review decision. The first guideline in the
collection is the CDC Clinical Practice Guideline for Prescribing
Opioids for Pain (2022). The `rust/` directory holds the `ckc`
program, its formal specification, and its proofs.

## Scope and limits

- The knowledge base reports what the loaded guidelines state. It is
  not clinical advice, and it does not interpret a guideline for a
  patient. The CDC guideline itself states: "Recommendations should
  not be applied as inflexible standards of care across patient
  populations." The document `cdc2022-opioid-s3-02` carries this
  statement.
- Each ACE document is a deliberately simplified projection of its
  passage, not a complete copy. The review pages put the original text
  beside it so that the simplification is always visible.
- Many conditions need clinical judgment, for example whether the
  benefits of a treatment outweigh its risks. The knowledge base reads
  such a condition as an input that the software must supply. It does
  not make the judgment. It marks the words that ask for a judgment, so
  the software can list them for a clinician.
- When the loaded facts lack a fact that a condition needs, the rule
  derives nothing, the same as when the fact is false. The exception is
  a condition with "does not provably", described below.
- The stored questions and answers are prepared demonstrations, not a
  clinical search service.
- In a test with 60 patient cases whose expected answers a GPT
  model wrote, the knowledge base of release candidate
  `kb-2026-10-29-rc.1` gave the expected answer in 26 of the 35 cases
  that the study could state in ACE (21 of them cases where the model
  expected no recommendation) and no answer in the other 9. Software
  must state patient facts with the guideline's category words. The
  test measures agreement with one model's reading, not clinical
  correctness.
- A condition with a number, such as "at least 50 MME/day", matches a
  stated value that meets it: 60 meets it, and "at most 70" does not. A
  plain number in a statement means at least that many. To state a
  measured value, use `exactly`. Seconds, minutes, hours, days and weeks
  convert, and months convert to years. Days and months do not convert.
- A rule that starts with "If a clinician prescribes" covers a planned
  prescription too. The software must state the act that the clinician
  decides about now as that act (`docs/REFERENCE.md`, section "Facts of a
  patient").
- The knowledge base converts the daily dose of each opioid in the CDC
  conversion table to MME per day, with the exact factor of the table. To
  use it, state the dose as an opioid dosage that contains an amount, for
  example `exactly 40 oxycodone-milligrams-per-day`. The conversion does
  not apply to a dosage that serves the management of opioid use
  disorder. The knowledge base does not add the doses of several opioids:
  a total dosage must come from the patient data.
- A guideline can state where its recommendations do not apply, for
  example for patients with cancer-related pain. The compiler turns
  such a statement into a scope exclusion. When the condition of an
  exclusion holds for the patient, the knowledge base derives no
  "should", "must" or "may" statement of that guideline. If no
  exclusion holds, this does not prove that the guideline applies to
  the patient. One set of loaded facts must describe one patient. A
  condition with "does not provably" holds when the loaded facts and
  rules do not establish its content, so a missing record counts as
  absence. When the search of the `ckc` program stops at its limit, it
  establishes nothing, and the answer is `indeterminate(limit)`.
- For the stored questions, the `ckc` program searches for answers in
  its own order. It checks an operator box, such as "should" or a
  negation, after the goal that names the content of the box. A standard
  Prolog engine searches the same clauses from left to right. For the
  documents in this repository, both orders give the same answers when
  both searches end. This rests on an argument, not on a machine-checked
  proof. This search answers the stored questions and the tested
  question whether a dosage reaches 50 MME per day. A broad question
  about a patient, such as every "should" statement, can stop at its
  limit.
- `ckc v1 model` lists every statement that holds for the facts of a
  patient, or answers one question about them. SWI-Prolog computes the
  list. The verified kernel of `ckc` derives the statements itself, and
  the program prints the list only when the two are equal.
- To query the knowledge base with the facts of a patient directly in
  SWI-Prolog, load it as "Loading a whole knowledge base" in
  `docs/REFERENCE.md` states. Without the tables of that section,
  SWI-Prolog does not finish a broad question. With the tables alone, it
  can stop with an error, and a release before 11.0.2 can list a wrong
  statement.
- A computable form of this guideline for electronic health records
  also exists: the "2022 CDC Clinical Practice Guideline for
  Prescribing Opioids Implementation Guide"
  (https://fhir.org/guides/cdc/opioid-cds/), an HL7 FHIR
  implementation guide that CDC publishes with Security Risk
  Solutions. cnl-ckc does not replace it.

## Install

The project supports Linux on x86-64.

1. Install Git, curl, tar, unzip, and a C linker (`cc`).
2. Install SWI-Prolog 11.0.4. The project pins that exact version.
   `docs/REFERENCE.md` states the build recipe.
3. Install `just`. Use your package manager, or the release that
   `rust/tools.lock` records.
4. In the repository root, run `just tools`. This command downloads
   the pinned Rust toolchain, the verifier, the audit tools, and a
   headless browser with Node.js for the phone-layout check into
   `.toolchain/`. It checks every download against its recorded digest.
   The headless browser needs the shared libraries of Google Chrome. On
   Debian or Ubuntu, the file
   `.toolchain/chrome-headless-shell/chrome-headless-shell-linux64/deb.deps`
   lists the packages.
5. Run `just build`. The program is `rust/target/release/ckc`.

## Run

Run each command in the repository root. The examples call the program
`ckc`. Put `rust/target/release` on your `PATH`, or type the full path.

- `ckc check` validates the repository: sources, coverage, lexicon,
  review records, fixtures, proofs, and the release manifest. It
  prints one line per section.
- `ckc compile <guideline-id>` compiles the ACE documents again and
  writes `guidelines/schema.pl`.
  `ckc queries <guideline-id>` derives the answers and the proof
  traces again. The results must equal the committed files.
- `ckc certify <guideline-id>` certifies every committed document and
  question against the formal specification.
- `ckc v1 model <manifest>` lists every statement that holds in the
  documents that the manifest names, for example a guideline and the
  facts of one patient. With a question file as a second argument, it
  answers that question. `ckc v1 model-check <manifest> <list>` checks a
  list that another Prolog engine made. "Verified statements" in
  `docs/REFERENCE.md` describes both commands.
- `ckc ui serve` starts the reviewer site on the local computer.
  `ckc ui render <directory>` writes the same pages to a directory.
- `ckc release-manifest` refreshes `release-manifest/`, and
  `ckc dist build` writes the release archive to `dist/`.
- `just gate` runs the full acceptance gate: format, lint,
  verification, tests, dependency audit, secret scan, workflow scan,
  shell and script checks, phone layout, repository checks, and
  certification. CI runs the same steps on each push to `main`. Its
  repository checks and its certification use a static build of `ckc` in
  the pinned SWI-Prolog container. Once a week, CI also
  looks for new security advisories (`just deny`, `just image-scan`,
  `just lock-advisories`) and for newer versions (`just outdated`), scans
  the workflows with the online audits (`just workflows`), and runs
  `just kani` and `just fuzz`.

## Configure

- `SWIPL` names the SWI-Prolog program. By default, `ckc` uses
  `swipl` from your `PATH`.
- `CKC_TOOLCHAIN` names the directory of the pinned tools. The default
  is `.toolchain/` in the repository root.
- `CKC_BIN` names a prebuilt `ckc` program for `just mobile`,
  `just check`, `just certify`, `just guideline`, and
  `just combination`. If you do not set it, these recipes build `ckc`
  first.
- `CKC_MEMO` names a directory (an absolute path) where `ckc` stores the
  output of each successful compiler run and composition check, and the
  review digests of each commit that a review ledger names. A later run
  with the same inputs repeats the stored output. `just guideline` and
  `just combination` use `rust/target/ckc-memo` by default. Set an empty
  value to start every run. `just check` and `just certify` always start
  every run.
- `CKC_MODEL_DEADLINE_S` sets the time limit of `ckc v1 model` and
  `ckc v1 model-check` in seconds. The default is 1800. `ckc v1 model`
  keeps its working files in a private directory under `TMPDIR`, and
  removes them before it prints.
- `CKC_JOBS` sets how many documents, questions or test cases
  `ckc check`, `ckc compile`, `ckc queries` and `ckc certify` process
  at the same time. The default is the number of processor threads.
- The reviewer site listens on `127.0.0.1` only. To choose the port,
  give a port number to `ckc ui serve`.
- `BROWSER` names the program that opens the reviewer site. If you do
  not set it, `ckc ui serve` uses `xdg-open` on a desktop, or `wslview`
  in WSL.

## Reviewing

Start the site with `ckc ui serve` in a terminal window. The site opens
in your browser. Keep the window open while you review. To open the site
again, press Enter in that window. To stop the site, press Ctrl+C. If no
browser opens, open the address that the window shows.

The site runs only on the local computer, with no accounts. Only a
browser that opened the site from that window can use it. Each document
page asks one question:
does the ACE representation appropriately reflect the original
passage? Record approve or reject, with your name and an optional
comment. The site records the name as typed and does not verify it.
Your name and comment are published with your decision in the
knowledge base and its public repository. The form states this above
the name field.
A word with a solid underline in the ACE text has a fixed meaning in
the vocabulary table of the guideline. Select the word to see how the
compiler reads it. The guideline page lists all of these meanings under
"Word meanings".
When later law, regulation or guidance superseded the statements of a
document, its page shows a notice above the passage with the date and a
link to the source. Review that document like any other: the ACE must
reflect the passage as the guideline states it. The guideline page
lists every superseded passage under "Superseded passages".

## Releases

A release of the knowledge base is a git tag with the name
`kb-YYYY-MM-DD`. Each release publishes the archive of the knowledge
base, `cnl-ckc-kb-only-YYYY-MM-DD.tar.gz`, and its checksum file,
`cnl-ckc-kb-only-YYYY-MM-DD.tar.gz.sha256`. To check a download, put
the two files in one directory and run
`sha256sum -c cnl-ckc-kb-only-YYYY-MM-DD.tar.gz.sha256` there. The
release notes tell what the archive holds and how to load it, and give
the SHA-256 of the archive. A tag that ends in `-rc.1`, `-rc.2`, and so
on is a release candidate. A release candidate publishes its files as
`cnl-ckc-kb-only-YYYY-MM-DD-rc.1.tar.gz` and
`cnl-ckc-kb-only-YYYY-MM-DD-rc.1.tar.gz.sha256`. The review of a
release candidate is not complete. To use the knowledge base in other
software, pin a release tag.

Each tag carries the SSH signature of the maintainer. To check a tag,
run `git -c gpg.ssh.allowedSignersFile=docs/allowed_signers verify-tag kb-YYYY-MM-DD`
in a clone. The output must report a good signature. "Releasing" in
`docs/REFERENCE.md` states how to check the downloaded archive against
the signed notes.

Each release has its own branch, `release/kb-YYYY-MM-DD`. To review a
release candidate, start the reviewer site in a checkout of that
branch. Development continues on `main`. `docs/REFERENCE.md` states the
release procedure in "Releasing".

## Technical reference

`docs/REFERENCE.md` states the pipeline, the checks, the compiled
schema, the operating procedure, and the export format. Each guideline folder
records its source, retrieval date, and rights in its own `README.md`.
`LICENSE` and `NOTICE` state the license terms.
