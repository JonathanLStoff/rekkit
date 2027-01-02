---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun
labels:
- step:1
- mod:gravrust_gun
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: 1 Spec, part entities

## Description

## Comments

### 2026-12-28T15:08:21Z · @spec-writer

[spec-writer] done: Part entities outlined: the block in flight and EntityHelper's targeting, pick up, launch and fuel; 9 tickets, 1100k.
Files: planning/mods/gravrust_gun.parts/entities.md, planning/mods/gravrust_gun.parts/entities.features.json, planning/mods/gravrust_gun.tickets/entities.json
STATUS: done
SPEC: planning/mods/gravrust_gun.parts/entities.md
TICKETS: 9 tickets, 1100k tokens. Keys depended on in other parts: none.
COUNTS (registered, outlined): entities 1, 1 (gravrust_gun:block). EntityHelper is not a registration: 9 methods, 8 outlined, isLookingAtMoon has no caller in EntityHelper or EntityBlock and is left out (the `other` pass should confirm no caller elsewhere). Block entities, mobs, structures, biomes, ores, multiblocks, GUIs in these two files: none. Items, recipes, packets, keys, sounds, config, commands: not in this part's files, left to `items` and `other`.
CHECK: fleet-tickets CHECK=1 exits 1 with 18 lines, all 'no ticket covers' for ids of the parts not written yet; none is about this part's ids or tickets.
FOR THE OTHER PARTS: hooks/src/lib.rs, settings.rs and held.rs are created by entities-wiring; any ticket editing them goes after it, and tickets sharing one of them after each other. `blocks` part: RenderBlock (the renderer of gravrust_gun:block) is in its list, after entities-flying-block. `other` part: keys and packets call try_grab and try_launch (after entities-pick-up, entities-launch); hold and drop per tick, let-go rules, distance pull (use gun.rs block_passes, tag pullable_shapes, flying_block set_age), thrown list, config file loading; the grabBlockMode and grabablePlayers attributes belong to `settings`.
FOUND IN THE JAVA: a thing touching something when launched (a mob standing on the ground) never joins the thrown list, so it does no damage and a creeper does not explode; 2.7 says so only briefly.
HOOKS: all from section 8; new here: entity_displace (a general entity does not move by itself), a synced attachment for the block state (EntityPartState never syncs). Declarations read, nothing run.
CORE: none
OPEN: 3. (1) glass is plain minecraft:glass only; stained glass did not exist in the original. (2) A chest with an unrolled loot table that cannot be placed: its loot is not in Items, so it would be lost on a drop. (3) Whether the harness can set a mod's setting, needed for the fuel-on scenarios.

## Resolution

### 2026-12-28T15:08:22Z · @conductor

Part entities outlined: the block in flight and EntityHelper's targeting, pick up, launch and fuel; 9 tickets, 1100k.
