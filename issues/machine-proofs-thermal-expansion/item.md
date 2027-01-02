---
created: 2026-12-26
updated: 2026-12-26
type: task
status: open
priority: high
epic: thermal-expansion
labels:
- mod:thermal_rustpansion
- step:8
---

# thermal_rustpansion: write the missing machine tests, twice and independently

thermal_rustpansion: facts missing on 89 of 89

The names: `make test-gaps MOD=thermal_rustpansion ARGS=--names`. The proofs and how to write them: planning/test-plan.md.

1. Two fresh test-smiths, neither told of the other. Each writes, from the Java, the facts (`gui.gauges`, `energy` with its sides) and the `sides`, `repeat`, `stall` and `gauge` scenarios of every machine. Writer A adds to `planning/mods/thermal_rustpansion.contract/`; writer B writes `planning/mods/thermal_rustpansion.contract_b/`.
2. `make contract-compare MOD=thermal_rustpansion`; the Java settles each difference; then `ARGS=--merge`.
3. Run them. File each failure as its own bug before fixing any.

Done: `make test-gaps MOD=thermal_rustpansion` exits 0 and the scenarios pass.
