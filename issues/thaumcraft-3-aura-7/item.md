---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-aura-exchange
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-6', '@thaumcraft-3-flux-3']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Aura nodes: regeneration, exchange, pull and merge

Pure logic: one node's update (once per 20 ticks, spread by key) with the random source passed in: exchange with neighbours, pull, merge, overfull flux, and regeneration of 1 vis per AURA_REGEN_TICKS = 1200 ticks up to base, from 0 too. Return the transfers, moves and deletions for the glue to send. Leave foundIMP out. Done: unit tests for each rule, for a lone node going from 0 to its base and for one above base not regenerating. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~130k tokens.
Covers: aura_nodes
Read first: spec Aura node engine, Aura regeneration
Java: AuraCalculationThread#updateNode, AuraWorldTicker#tickEnd
Files: mods/thaumrust_3/src/aura/exchange.rs

## Comments

### 2026-12-28T04:08:51Z · @domain-builder-pro

[domain-builder-pro] done: Aura node updates (exchange, pull, merge, overfull flux, regeneration) are in aura/exchange.rs with unit tests; all aura tests pass, one unrelated test in research/entries_d.rs fails.
Files: mods/thaumrust_3/src/aura/exchange.rs
STATUS: done
FILES: mods/thaumrust_3/src/aura/exchange.rs
TEST: `cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml`: 250 passed, 1 FAILED (research::entries_d::tests::map_bounds_of_the_whole_table, not this ticket's file; it was not in the run just before, which had 250 tests). `cargo clippy ... --all-targets -- -D warnings`: pass.
API: exchange::tick(nodes, tick, rng, loaded, biome) runs once per server tick per level, applies everything to the AuraNodes and returns Update { transfers (from/to positions), changed (keys to send again: level, base, position or flux), deleted (keys to remove at the client) }. It already calls flux::type_flux, so the glue must not call that too. Flux events (flux::roll_event) are not in it. `tick` must be a counter that goes up by 1 per call, not the time of day: turns are (tick + key) % 20 and regeneration (tick + key) % 1200.
CONTRACT NOTES: the two cases aura_nodes.json lists as untestable by scenario already have unit tests in aura/node.rs (a_draw_the_nodes_cannot_pay_in_full_takes_nothing, a_reload_keeps_every_node_and_the_next_key).
DIFFERENCE FROM THE JAVA: a node that merged into a neighbour stops its update there; the original went on with its copy and could give the same vis to a second neighbour.
MERGE FLUX: the spec's 'of a base' is, per AuraCalculationThread#updateNode:154-155 and 184-185, the lost node's base when the survivor is the one updating, else the survivor's new base. Implemented so. A lock does not stop a merge, as in the Java.
DEFERRED: Config.foundIMP, as the ticket says. Contract scenarios not played: they need the glue.
CORE-NEEDS: none required; see the XorShift64 follow_up.

## Resolution

### 2026-12-28T04:08:54Z · @conductor

Aura node updates (exchange, pull, merge, overfull flux, regeneration) are in aura/exchange.rs with unit tests; all aura tests pass, one unrelated test in research/entries_d.rs fails.
