---
created: 2026-12-26
updated: 2026-12-26
type: task
status: open
priority: high
epic: profoundly-pastoral-force
labels:
- mod:rustyrails
- step:8
---

# rustyrails: write the missing machine tests, twice and independently

rustyrails: facts missing on 148 of 148

The names: `make test-gaps MOD=rustyrails ARGS=--names`. The proofs and how to write them: planning/test-plan.md.

1. Two fresh test-smiths, neither told of the other. Each writes, from the Java, the facts (`gui.gauges`, `energy` with its sides) and the `sides`, `repeat`, `stall` and `gauge` scenarios of every machine. Writer A adds to `planning/mods/rustyrails.contract/`; writer B writes `planning/mods/rustyrails.contract_b/`.
2. `make contract-compare MOD=rustyrails`; the Java settles each difference; then `ARGS=--merge`.
3. Run them. File each failure as its own bug before fixing any.

Done: `make test-gaps MOD=rustyrails` exits 0 and the scenarios pass.
