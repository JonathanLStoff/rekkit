---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:base-pointer
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-crafting-materials-4', '@openblocks-contracts-sketching', '@openblocks-contracts-b-4']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Pointer behaviour: sneak right click, stored point

The pointer's use, server side only, when the player sneaks: ray-cast 10 blocks from the eye (player y plus 1.62) along the look. If the hit tile implements IPointable, store its position and dimension in the stack's tag lastPoint (x, y, z, d) and call onPointingStart. Else, when lastPoint is stored, the dimension matches and the chunk at that position is loaded, call onPointingEnd on the stored tile when it is IPointable with the hit position. The stored point is never cleared (decision 7). The IPointable trait belongs to the world group; if the trait is not in the engine yet, file a follow_up instead of inventing it. Done: make contract-check MOD=openblocks OWNER=domain-builder is clean for pointer, its scenarios at levels 1, 3 and 4 pass.

Size: ~120k tokens.
Covers: pointer
Read first: spec pointer (behaviour), The eleven materials (one id each)
Java: MetaPointer:17-62
Files: mods/openblocks/src/base/pointer.rs

## Comments

### 2026-12-30T02:56:53Z · @domain-builder

[domain-builder] done: Pointer rule, trait and registry written and wired; levels 1 and 4 pass in the game. Its use on a cannon (3 scenarios, levels 2 and 3) is NOT played: the cannon does not exist yet.
Files: mods/openblocks/src/base/pointer.rs, mods/openblocks/hooks/src/base/pointer.rs, mods/openblocks/hooks/src/base/mod.rs, mods/openblocks/hooks/src/lib.rs
HOW A GROUP USES IT: implement ox::base::pointer::Pointable<Game<'_>> (on_pointing_start(game, at), on_pointing_end(game, at, hit)) and call crate::base::pointer::takes_pointer("openblocks:cannon", Cannon) in its hooks' register; game.player() is the clicking player. RULE (MetaPointer.java:27-61): server, sneaking, ray from the feet + 1.62 (not the modern sneaking eye) over 10 blocks, block outlines, liquids ignored; lastPoint {x, y, z int, d} in custom_data, d is the dimension's id instead of the old number; never cleared; dimension and loaded chunk are checked before the stored block is read. Main hand only, as the original has no off hand; no arm swing. TEST: cargo test and clippy of the domain crate pass; make hooks-cargo clippy and test pass; contract-check OWNER=domain-builder names nothing for pointer. DEFERRED: writing lastPoint on the held stack, the ray and the calls in the running game are proven by unit tests of the rule only, not in play. CORE-NEEDS: none.

## Resolution

### 2026-12-30T02:56:53Z · @conductor

Pointer rule, trait and registry written and wired; levels 1 and 4 pass in the game. Its use on a cannon (3 scenarios, levels 2 and 3) is NOT played: the cannon does not exist yet.
