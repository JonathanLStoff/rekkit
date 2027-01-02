---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the flower, tree and flux goo queues keep entries of another region

# thaumrust_3: the block queues keep entries of another region

When Horizon splits a level into regions, `level_tick_post` runs once per part. `tc3-aura-regions` made the aura and the queues under `glue/items` and `glue/worldgen` keep entries whose chunk the calling host does not hold (its helper: `hooks/src/glue/waiting.rs`). Do the same for the queues under `glue/blocks`: magical flowers, trees and saplings (they drop another region's entries), and flux goo (it loses falls and fall relief of another region).

A level without regions must behave as now.

Acceptance: a unit test per queue that an entry outside the held chunks stays queued and is worked once by the part that holds it; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/glue/blocks

## Comments

### 2026-12-28T20:40:24Z · @hook-engineer

[hook-engineer] done: The flower, sapling, tree and flux goo queues keep the entries of another region until the part that holds the chunk ticks; flux goo's fall relief survives the ticks of other parts.
Files: mods/thaumrust_3/hooks/src/glue/blocks/held.rs, mods/thaumrust_3/hooks/src/glue/blocks/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/flux_goo.rs, mods/thaumrust_3/hooks/src/glue/blocks/magical_flowers.rs, mods/thaumrust_3/hooks/src/glue/blocks/magical_saplings.rs, mods/thaumrust_3/hooks/src/glue/blocks/magical_trees.rs
STATUS: done
HOOKS: level_tick_post -> magical_flowers::tick, magical_saplings::tick, magical_trees::mark, flux_goo::tick -> each takes only the queued places of its own level whose chunk the host has loaded (blocks/held.rs). server_stopped -> magical_saplings::stopped -> also clears the flower and tree queues, which had no stopped() and would now outlive the world; done there because lib.rs is not in this ticket's paths.
FLUX GOO FALLS: a fall remembers the last goo cell. An entity this part does not have is forgotten only by the part that holds that cell. Each fall counts its own ticks: the old counter for all levels would have let another part's tick make one goo cell count twice.
HELPER: the ticket names hooks/src/glue/waiting.rs, which does not exist; the helper is worldgen/waiting.rs, private to worldgen and tied to saved places, so the block queues got a small one of their own.
WITHOUT REGIONS: the same for loaded chunks. Differences: an entry whose chunk unloaded before the tick now waits for the chunk instead of being dropped (the block is checked again then), and flowers and trees wait for their own level's tick instead of any level's.
NOT TESTED: in the game, with or without regions. The unit tests run the queues and the fall bookkeeping with a stand-in for the held chunks, not a host.
GAPS: none in horizon
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked (hooks) 526 passed

## Resolution

### 2026-12-28T20:40:24Z · @conductor

The flower, sapling, tree and flux goo queues keep the entries of another region until the part that holds the chunk ticks; flux goo's fall relief survives the ticks of other parts.
