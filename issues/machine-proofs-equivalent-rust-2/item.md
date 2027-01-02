---
created: 2026-12-26
updated: 2026-12-26
type: task
status: open
priority: high
epic: equivalent-exchange-2
labels:
- mod:equivalent_rust_2
- step:8
---

# equivalent_rust_2: write the missing machine tests, twice and independently

equivalent_rust_2: facts missing on 17 of 17

The names: `make test-gaps MOD=equivalent_rust_2 ARGS=--names`. The proofs and how to write them: planning/test-plan.md.

1. Two fresh test-smiths, neither told of the other. Each writes, from the Java, the facts (`gui.gauges`, `energy` with its sides) and the `sides`, `repeat`, `stall` and `gauge` scenarios of every machine. Writer A adds to `planning/mods/equivalent_rust_2.contract/`; writer B writes `planning/mods/equivalent_rust_2.contract_b/`.
2. `make contract-compare MOD=equivalent_rust_2`; the Java settles each difference; then `ARGS=--merge`.
3. Run them. File each failure as its own bug before fixing any.

Done: `make test-gaps MOD=equivalent_rust_2` exits 0 and the scenarios pass.
