---
created: 2026-12-26
updated: 2026-12-26
type: task
status: open
priority: high
epic: applied-energistics
labels:
- mod:applied_energistics
- step:8
---

# applied_energistics: write the missing machine tests, twice and independently

applied_energistics: facts missing on 14 of 14; sides missing on 13 of 13; repeat missing on 8 of 8; stall missing on 9 of 9; gauge missing on 9 of 9

The names: `make test-gaps MOD=applied_energistics ARGS=--names`. The proofs and how to write them: planning/test-plan.md.

1. Two fresh test-smiths, neither told of the other. Each writes, from the Java, the facts (`gui.gauges`, `energy` with its sides) and the `sides`, `repeat`, `stall` and `gauge` scenarios of every machine. Writer A adds to `planning/mods/applied_energistics.contract/`; writer B writes `planning/mods/applied_energistics.contract_b/`.
2. `make contract-compare MOD=applied_energistics`; the Java settles each difference; then `ARGS=--merge`.
3. Run them. File each failure as its own bug before fixing any.

Done: `make test-gaps MOD=applied_energistics` exits 0 and the scenarios pass.
