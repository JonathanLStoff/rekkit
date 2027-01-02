---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-door
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-owned', '@thaumcraft-3-arcane-10', '@thaumcraft-3-config', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Arcane door

Placing both halves with their owner, opening by hand for owner and access, the refusal, opening and closing by an arcane pressure plate beside it, no redstone, saving. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. Third list left for it (detail in issues/<name>/item.md): arcane door glue must override the iron door template's redstone, support and piston behaviour (thaumcraft-3-arcane-41); arcane door must drop its item when wardedStone is off (thaumcraft-3-arcane-42).

Size: ~130k tokens.
Covers: arcane_door
Read first: spec Arcane Door block entity, Owned blocks
Java: BlockArcaneDoor:162-197, BlockArcaneDoor:232-315, ItemArcaneDoor:35-75
Files: mods/thaumrust_3/src/arcane_door.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_door.rs

## Comments

### 2026-12-28T15:01:39Z · @domain-builder

[domain-builder] done: Arcane door: placing, hand use, refusal, plates, no redstone, no support or piston effect, and its drop with wards off. Compiled and unit tested; no scenario played yet.
Files: mods/thaumrust_3/src/arcane_door.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_door.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done
TEST: cargo test: domain crate 725 passed, hooks crate 256 passed. clippy -D warnings on the domain crate: clean. contract-check OWNER=domain-builder: clean. The hooks crate fails clippy -D warnings only on unused code in other tickets' files, none in arcane_door.rs.
NOT PLAYED: none of the 24 scenarios was run; they are for step 8.
HOW: owner, access, keys, creative break, restore, wand and saving are the existing glue/blocks/warding.rs, unchanged. The iron_door template opens when its `powered` differs from the signal, so neighbor_changed_v2 writes `powered` first, without `open`; `powered` can therefore be true on a shut door. This rests on reading horizon-world level/hooks.rs and redstone.rs, not on a game run. Plate changes are queued and acted on at the end of the level tick, after the plates' own tick.
As in the Java: only the top face of a block with a solid top takes a door, and the open/close sound is random whichever way it moves. The sounds are minecraft:block.wooden_door.open/close.
DIFFERENCE: only a change of the pressure plate block makes the door look at its plates; in the Java any block sharing blockWoodenDevice's id did.
With allow_warded_stone off the lower half drops the door (block_drops). No scenario covers this; only the rule is unit tested, not the hook.
ENGINE NOTES: one entry added to blocks.md, which is now 18,954 characters, over its 16,000; it was already over before.
DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T15:01:39Z · @conductor

Arcane door: placing, hand use, refusal, plates, no redstone, no support or piston effect, and its drop with wards off. Compiled and unit tested; no scenario played yet.
