---
created: 2026-12-26
updated: 2026-12-26
type: task
status: open
priority: high
epic: thermal-expansion
labels:
- mod:thermal_expansion
- step:8
---

# thermal_expansion: write the missing machine tests, twice and independently

thermal_expansion: facts missing on 89 of 89

The names: `make test-gaps MOD=thermal_expansion ARGS=--names`. The proofs and how to write them: planning/test-plan.md.

1. Two fresh test-smiths, neither told of the other. Each writes, from the Java, the facts (`gui.gauges`, `energy` with its sides) and the `sides`, `repeat`, `stall` and `gauge` scenarios of every machine. Writer A adds to `planning/mods/thermal_expansion.contract/`; writer B writes `planning/mods/thermal_expansion.contract_b/`.
2. `make contract-compare MOD=thermal_expansion`; the Java settles each difference; then `ARGS=--merge`.
3. Run them. File each failure as its own bug before fixing any.

Done: `make test-gaps MOD=thermal_expansion` exits 0 and the scenarios pass.
