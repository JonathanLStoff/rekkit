---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-cartographer-flight
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-cartographer-data', '@openblocks-empty-map', '@openblocks-empty-map-2', '@openblocks-empty-map-4']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Cartographer: the item's use, the flying entity, owner, smoothing, damage and the sneak pick-up

The item: use in the air on the server spawns the entity from the stack's tag (in creative the stack is kept, else one is taken). The entity: size 0.2, id 705, tracking 64 blocks, update 8, spawn at the player's x + 1.0, eye height, z. The owner is found by name each tick (player_by_name), cached weakly; with no owner the target stays. The target: owner position plus the offset (sin(-yaw), 0, cos(-yaw)) at eye height; while mapping the yaw is random and changes every 35 ticks. Server smoothing: damp 0.5, cutoff 5.0, panic 128 (teleport and stop), minimal 0.01, top speed 2.5 per tick, collision. Client smoothing: damp 0.25, cutoff 1.0, panic 8.0. Any hit (not dead) drops the item with the whole state 0.5 up and dies; a second hit does nothing. Interact: the player sneaks within 3.0 blocks; an empty hand takes the map back and stops mapping; a held empty map or height map gives its map (count 1; an empty map is upgraded), then mapping starts at the chunk corner. Done: the unit tests of the smoothing and the owner offset pass; the entity flies after its owner, drops and picks up in the game.

Size: ~170k tokens.
Covers: cartographer, cartographer_flight
Read first: spec cartographer (item), cartographer (entity), Following and flying (`EntityAssistant` and `EntitySmoothMove`)
Java: ItemCartographer#onItemRightClick, EntityCartographer#attacked, EntityCartographer#interact
Files: mods/openblocks/src/maps/cartographer.rs, mods/openblocks/hooks/src/maps/cartographer.rs

## Comments

### 2026-12-30T20:08:15Z · @domain-builder-pro

[domain-builder-pro] partial: Item, entity, flight, hit and click written; unit tests pass, not yet played. Temporary TRIAL mapping is still in the code
Files: mods/openblocks/src/maps/cartographer.rs, mods/openblocks/hooks/src/maps/cartographer.rs
Item, entity, flight, hit and click written; unit tests pass, not yet played. Temporary TRIAL mapping is still in the code. INTERIM report, written while the first trial run (mapa) is still playing: nothing has been seen to pass in the game yet. It will be replaced.

### 2026-12-30T21:28:33Z · @domain-builder-pro

[domain-builder-pro] partial: The cartographer as item and flying entity; it is one item or one entity at every moment tried.
Files: mods/openblocks/src/maps/cartographer.rs, mods/openblocks/hooks/src/maps/cartographer.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial (the token budget ended the work). LEFT: play again on build 3 or later: owner leaves and follows (failed in mi1a, cause NOT explained: look at this one first), /kill counted by item id, an empty hand takes the map back. Try a wall between it and its owner. Item and entity counted, its map with it (build 3 unless it says build 2): Owner leaves and comes back (mapb on BUILD 2 only); Owner dies, Nether, chunk reload (mi1a); Saved with its chunk (mg3a); /kill (mapb on BUILD 2 only); Full inventory (mi1a); Explosion (mi2a); Hit, picked up, used again, its map comes along (mg2c); Cactus, no owner (mapf); Five hits, five items (mha, mhb, mhc). 21 hits in runs mha, mhb, mhc gave 21 items. Contract scenarios as written, run mapf: summoned, used in survival, used in creative. NOT DONE HERE: 'a summoned cartographer is drawn and still there after its chunk reloads' needs the drawing of the next agent and was not played: the entity is invisible until then. NOT WORKING: arrows (tried, they pass it); mobs were not tried. DIFFERENT: with its owner in another dimension it stays where it is (Java follows his coordinates of the old world); an explosion takes it anywhere in the explosion's box; a held right click gives the map and takes it back again. FOUND AND FIXED: the engine neither teleports nor kills an entity a mod declares: a far jump puts a new entity there and removes the old one in one transaction, /kill is heard through vanilla_game_event; without an owner it skipped the cactus. Lint: make hooks-cargo clippy -D warnings shows nothing in maps, but 4 errors in files of others.

### 2026-12-30T21:28:34Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:29Z · @conductor

Commit 7c26c0e0d. Placing, following in open air, giving and taking the map, hits, pick-up with map, chunk reload played in il2, il3, jl6, jl8 and jl9.
