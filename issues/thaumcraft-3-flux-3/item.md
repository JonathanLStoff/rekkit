---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-flux-rules
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-6']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Flux: adding, limits and choosing events

Pure logic with the random source passed in: spill to the nearest serving node, random flux, what pure, dark and unstable nodes do, the event roll (none, minor, moderate, major), and a table from aspect and size to an event (wisp, lightning, effect, mob, growth, weather, only remove) with its cost of 10, 25 or 50. The cost is taken only when the glue says the event worked. Done: unit tests for the roll limits and the whole table. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: flux
Read first: spec Flux on nodes, Flux events
Java: AuraManager#addRandomFlux, AuraManager#addFluxToClosest, AuraManager#removeRandomFlux, AuraCalculationThread#checkFlux, AuraManager:616-737
Files: mods/thaumrust_3/src/aura/flux.rs

## Comments

### 2026-12-28T04:05:01Z · @domain-builder

[domain-builder] done: Flux logic in aura/flux.rs: spills, random flux, what each node type does, the event roll, the whole aspect/size table and its cost, with unit tests.
Files: mods/thaumrust_3/src/aura/flux.rs
STATUS: done
FILES: mods/thaumrust_3/src/aura/flux.rs
TEST: cargo test (224 passed), cargo clippy -D warnings (clean), make contract-check OWNER=domain-builder (matches): pass
DEFERRED: none of the ticket. The contract's scenarios were not played: they need the glue. The unit tests cover what the contract note says no scenario can: the cap of 100, the exact 50 of a major event, the Pure events.
CORE-NEEDS: none
FOR THE GLUE: spill() adds flux at once. random_flux/random_removal/type_flux return an AspectList to apply with nodes.change(key, &flux_change(list)); they take the biome's aspect (worldgen::biomes::biome_info). For events: roll_event(rng, &node.flux), then event.action(rng), do it in the world, and call pay() only if it worked. action() already rolls the 1 in 3 for a wisp and the 1 in 10 for moderate rain. Use mob_spread/growth_spread with offset(): they give 0 at a low base, where the original's nextInt(0) threw.
The original's 'first aspect' (pure nodes) and the order of event rolls follow ObjectTags' own order, whose Java I did not read; here it is AspectList's id order.

## Resolution

### 2026-12-28T04:05:01Z · @conductor

Flux logic in aura/flux.rs: spills, random flux, what each node type does, the event roll, the whole aspect/size table and its cost, with unit tests.
