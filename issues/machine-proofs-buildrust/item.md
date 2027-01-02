---
created: 2026-12-26
updated: 2026-12-26
type: task
status: open
priority: high
epic: absurdly-gabby-corn
labels:
- mod:buildrust
- step:8
---

# buildrust: write the missing machine tests, twice and independently

buildrust: sides missing on 12 of 12; facts missing on 40 of 40; repeat missing on 7 of 7; stall missing on 7 of 7; gauge missing on 7 of 7

The names: `make test-gaps MOD=buildrust ARGS=--names`. The proofs and how to write them: planning/test-plan.md.

1. Two fresh test-smiths, neither told of the other. Each writes, from the Java, the facts (`gui.gauges`, `energy` with its sides) and the `sides`, `repeat`, `stall` and `gauge` scenarios of every machine. Writer A adds to `planning/mods/buildrust.contract/`; writer B writes `planning/mods/buildrust.contract_b/`.
2. `make contract-compare MOD=buildrust`; the Java settles each difference; then `ARGS=--merge`.
3. Run them. File each failure as its own bug before fixing any.

Done: `make test-gaps MOD=buildrust` exits 0 and the scenarios pass.
