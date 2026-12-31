---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: an item stack that merged into another is still melted by the crucible: aspects from nothing

# thaumrust_3: an item stack that merged into another is still melted by the crucible: aspects from nothing

In a game run three wispy essences of Fire thrown into a boiling crucible (three item entities, two stacks) gave 16 Fire, 4 Spirit and 4 Flux: four essences' worth. The other runs of the same test gave 12.
Likely cause, not proven: `entity_inside` notes both item entities in TOUCHED (glue/blocks/crucible.rs); later in the same tick one merges into the other; `melt` then reads the stack of the one that is gone (its entity still answers,
its stack still says 1) and of the one that grew. Read how the engine merges item entities (read only) and what `entity`, `stack` and `discard` answer for one that was removed.
1. Never melt an entity that was removed (or whose stack is empty), and never one twice.
2. Look at every other place that hears of an item entity in a hook and acts on it later in the tick, or that reads one after it may have merged: infernal furnace, golem pick-up, hungry chest, magic mirrors, void bore, wand of excavation's
   gathering, the elemental tools' following items, brain jar with experience orbs. Correct those with the same fault.

Acceptance
- [ ] A test for the merge case (a hook test with a host that has a removed entity, or the pure part that chooses what melts).
- [ ] The list of 2 with what you found at each.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks/src, mods/thaumrust_3/hooks/tests, mods/thaumrust_3/src, mods/thaumrust_3/tests

## Comments

### 2026-12-29T11:53:03Z · @hook-engineer

[hook-engineer] done: A melted item can no longer merge into its neighbour and melt again: every place that takes a dropped item now uses one helper that makes it unmergeable before discarding it. Found by reading the engine and tested on a model of it; not replayed in a game.
Files: mods/thaumrust_3/hooks/src/glue/lying_item.rs, mods/thaumrust_3/hooks/src/glue/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/hungry_chest.rs, mods/thaumrust_3/hooks/src/glue/blocks/infernal_furnace.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_transport.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_dig.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/gather.rs
STATUS: done

CAUSE: not the one the ticket guessed. An item that merged into another is out of the engine's list before level_tick_post, so its id gives no entity and it cannot melt. The fault is the other order. entity_discard only marks an item (persist.removals); the sweep (native_leaves_flush) comes after the next tick's tick_items, in both game.rs tick_world and runtime/regions.rs. tick_dropped_items and merge_with_neighbours do not ask for the mark, so an item melted in tick N can merge into a neighbour in tick N+1, and the neighbour then melts with its count too. Items merge only every 2nd or 40th tick, which fits it showing in some runs only. This comes from reading the code; it was not reproduced in a game.

FIX: glue/lying_item.rs `remove`: refuses an item that is gone or empty, sets the never-pick-up delay (such an item neither merges nor can be picked up), then discards; puts the delay back if the discard is refused.

THE LIST OF 2:
- crucible: had the fault, corrected.
- infernal furnace: same fault, corrected.
- hungry chest: same fault when it eats a whole stack, corrected. Eating a part uses set_stack on a live item: fine.
- magic mirrors: same fault on both ways out of `send`, corrected.
- arcane (void) bore: same fault in pick_up, corrected.
- golem pick-up: runs in the mobs' tick, and the engine sweeps before the next item pass, so no fault was found; uses the helper anyway. It reads and takes in one call. The remembered target is only walked to, and the pick-up looks again.
- wand of excavation / equal trade: world_wands.rs takes no item entity; the swap hands over block_drops stacks directly. No fault.
- elemental tools' following items: own entity kinds, which the engine's item merge does not touch. No fault.
- brain jar and experience orbs: the orb tick skips orbs marked removed (item_entities.rs, target_removed), and the sweep runs before it. No duplication found. New experience merging into an orb already eaten was not ruled out; that would lose experience, not make any.

LIMITS: (1) A hopper can still take an item already marked removed: suck_item_entities asks for neither the mark nor the delay. The mod cannot prevent that. (2) The API does not roll back a pickup delay when a block entity's tick is rejected, so in that rare case an item the hungry chest or bore tried to take would stay and could not be picked up.

TESTS: 4 in lying_item.rs, on a small model of the engine's pass and sweep: three single items melt as three when one melts a tick earlier, the ticket's merge case, never twice or empty, and the delay is put back on a refusal. All pass.

HOOKS: none added or changed; the takers run from level_tick_post, block_entity_tick and the golem's tick as before.
GAPS: horizon: a discarded item entity still ticks, merges and is taken by hoppers until the next sweep
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass

## Resolution

### 2026-12-29T11:53:03Z · @conductor

A melted item can no longer merge into its neighbour and melt again: every place that takes a dropped item now uses one helper that makes it unmergeable before discarding it. Found by reading the engi
