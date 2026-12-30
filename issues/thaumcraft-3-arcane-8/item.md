---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-bore-dig
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-7', '@thaumcraft-3-aura-8', '@truly-astonishing-transport', '@markedly-fixed-cactus', '@thaumcraft-3-message']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Arcane bore: digging and output

The spiral search 64 deep, time per block, 1 vis per third block, drops with fortune, silk touch and clusters, damage on both tools, output through the base, and tool repair with charging and repair. Vis, nodes and flux come from the aura system; put calls to it behind its functions, not a copy. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): arcane_bore_dig.rs must call particle_bore::bore_dig on the client (thaumcraft-3-arcane-31). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~180k tokens.
Covers: arcane_bore, arcane_bore_base
Read first: spec Arcane Bore block entity, Arcane bore
Java: TileArcaneBore#findNextBlockToDig, TileArcaneBore:193-280, TileArcaneBore:117-152
Files: mods/thaumrust_3/src/arcane_bore.rs, mods/thaumrust_3/src/arcane_bore_dig.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_dig.rs

## Comments

### 2026-12-28T15:50:50Z · @domain-builder-pro

[domain-builder-pro] done: The arcane bore digs, pays vis, hands out drops through its base, wears and mends its tools, and shows its digging on clients. Unit tests pass and it compiles; no scenario has been played yet.
Files: mods/thaumrust_3/src/arcane_bore_dig.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_dig.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore.rs, mods/thaumrust_3/src/net.rs, mods/thaumrust_3/hooks/src/glue/net.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done
TEST: cargo test mods/thaumrust_3: 839 passed. cargo clippy --all-targets -D warnings there: clean. cargo test hooks: 300 passed. clippy -D warnings on hooks: nothing in my files, but it fails on other tickets' files (follow_up). cargo fmt --check: clean on both. make contract-check: 117 problems in the mod, none names the bore or its base.
NOT PLAYED: none of the 50 scenarios was run.
OUTSIDE MY FILE LIST: src/net.rs has a new message BoreDug (id 63) and glue/net.rs one line in receive for it; both are the steps src/net.rs asks for. The original has two signals: the dig packet when a block is chosen (BoreDig) and a block event when it is dug (BoreDug), which gives the sound and calls particle_bore::bore_dig.
STATE: what the digging remembers is in the entity's data after the running flag, not saved, as in the original.
DIFFERENCES FROM THE JAVA, all deliberate:
- Raw iron, gold and copper count as the ore for clusters, since ores drop raw metal now; other metals go by the c:ores and c:raw_materials tags.
- With Silk Touch the original turned every stack, also items lying near, into the dug block (TileArcaneBore:229-239). Here the block's silk touch loot is rolled and lying items stay what they are.
- A target that became unbreakable, or lost its collision, while the bore waited is left alone; the original removed it. The tools still wear.
- The rest of a stack that does not fit is thrown out (decided in the spec).
- After a refused vis payment the search stops for that tick, instead of asking for every block.
- Repair times follow the game time, not a counter per bore; the periods are the same.
- The rumble is played by the server, every 24 to 26 ticks, instead of by each client.
KEPT FROM THE JAVA: the hole does not shrink when a Potency wand is replaced by a weaker one until the bore is turned or reloaded (findNextBlockToDig:407-425).
ENGINE LOOK-UPS, added to blocks.md: block_states() destroy_speed / collision / sound, loot plus removal by hand, enchantments on a copied tool, the two Direction types.
DEFERRED: nothing of this ticket.
CORE-NEEDS: none.

## Resolution

### 2026-12-28T15:50:50Z · @conductor

The arcane bore digs, pays vis, hands out drops through its base, wears and mends its tools, and shows its digging on clients. Unit tests pass and it compiles; no scenario has been played yet.
