# Review ledger — IMP (patient-question engine, deontic conditions in scoped documents, fixed-witness NAF)

Rows of the IMPLEMENT scope whose verdict took more than their unit. The scope's units record their own reviewers + findings in their commit bodies.

| id | lens | check | verdict | evidence |
|---|---|---|---|---|
| MP-S6r | process law (contract `mp` D5 (a) + (f) → `wfc` D12) | one publication boundary across the verdict, the deadline + a received signal; its finite-capture half retired with the capture | fail→fixed (WFC4) | reviewer-16 F1: a signal that arrived between the producer's end + the publication was lost (the watchdog polled) → one atomic claim, made by the signal's handler itself; F12: files made in the scratch behind the watchdog's removal → every name is made under the run's lock; `wf-cli/process.rs` `terminate_right_before_success`, `terminate_while_the_scratch_fills`, both red on the unfixed shell; re-review pass |
| MP-T11-R2 | process law (`mp` D5 (a) → `wfc` P8) | an expiry inside the load, inside the kernel's check; its two capture cases retired with the capture | fail→fixed (WFC4) | reviewer-16 F4: fixed input sizes miss the phase on a slower or faster host → the input grows on the spot until an undisturbed run shows the phase lasting 3 deadlines, and the cut run must end within 2 (`wf-cli/bounds.rs` `expiry`); red on the shell mutants `claims-only` + `clock-late`; re-review pass |
| MP-T11-R4 | sweep of dead callers' directories (`mp` D5 (e) → `wfc` D12 (e)) | another uid's directory stays | pass | reviewer-16 V2: `sweep` compares the owners of two `lstat` results; making such a directory needs privilege, so no test |
| MP-ACC-STG | ACC staging repair (MAIN wrote the code this suite grades) | `compiled_world` replaces the fixture's leading comment block by the compiler's header alone; oracle + expectations unchanged | pass | reviewer-16 V3, against its author's delivery `67abcfc7` |
